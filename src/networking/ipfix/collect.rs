//! IPFIX collector runtime

use async_channel::Sender;
use std::net::{SocketAddr, UdpSocket};
use std::time::Instant;
use tokio::sync::broadcast::Receiver;

use crate::mmdb::types::mmdb_reader::MmdbReaders;
use crate::networking::capture::{
    AddressesResolutionState, BackendTrafficMessage, maybe_send_tick, spawn_reverse_dns_pool,
};
use crate::networking::ipfix::baseline_cache::BaselineCache;
use crate::networking::ipfix::flow_record::FlowRecord;
use crate::networking::ipfix::template_cache::TemplateCache;
use crate::networking::ipfix::wire::{Set, decode_data_record, parse_message};
use crate::networking::manage_packets::{modify_or_insert_in_map, update_connection_stats};
use crate::networking::types::address_port_pair::AddressPortPair;
use crate::networking::types::info_traffic::InfoTraffic;
use crate::networking::types::ip_blacklist::IpBlacklist;
use crate::networking::types::ipfix_exporter::IpfixExporter;
use crate::utils::types::timestamp::Timestamp;

/// Buffer size for a single UDP datagram
const RECV_BUF_LEN: usize = 65_535;

/// Max number of datagrams discarded when resuming a capture (queued on the socket while paused)
const MAX_RESUME_DRAIN: usize = 10_000;

/// State the collector needs to carry across datagrams: registered templates and cumulative counters
struct CollectorState {
    templates: TemplateCache,
    baselines: BaselineCache,
}

impl CollectorState {
    fn new(now: Instant) -> Self {
        Self {
            templates: TemplateCache::new(now),
            baselines: BaselineCache::new(now),
        }
    }
}

/// Entry point for the IPFIX collector thread (IPFIX mirror of PCAP's `parse_packets`)
pub(crate) fn collect_ipfix(
    cap_id: usize,
    socket: &UdpSocket,
    mmdb_readers: &MmdbReaders,
    ip_blacklist: &IpBlacklist,
    tx: &Sender<BackendTrafficMessage>,
    freeze_rxs: (Receiver<()>, Receiver<()>),
) {
    let (mut freeze_rx, _) = freeze_rxs;

    let mut info_traffic_msg = InfoTraffic::default();

    let mut resolutions_state = spawn_reverse_dns_pool(mmdb_readers);

    // instant of the first parsed packet plus multiples of 1 second
    let mut first_packet_ticks = None;

    // whether we've already reported to the GUI that a datagram was rejected as undecodable
    let mut rejection_reported = false;
    let mut state = CollectorState::new(Instant::now());
    let mut buf = vec![0u8; RECV_BUF_LEN];

    loop {
        // check if we need to freeze the parsing
        if freeze_rx.try_recv().is_ok() {
            // wait until unfreeze
            let _ = freeze_rx.blocking_recv();
            // discard whatever the socket queued while we were frozen
            if socket.set_nonblocking(true).is_ok() {
                let mut left = MAX_RESUME_DRAIN;
                while left > 0 && socket.recv_from(&mut buf).is_ok() {
                    left -= 1;
                }
                let _ = socket.set_nonblocking(false);
            }
            // reset the first packet ticks, unless no datagram has arrived yet:
            // ticks tell the GUI that something has reached the collector
            first_packet_ticks = first_packet_ticks.map(|_| Instant::now());
        }

        let recv_res = socket.recv_from(&mut buf);

        if tx.is_closed() {
            return;
        }

        maybe_send_tick(
            cap_id,
            &mut info_traffic_msg,
            &mut first_packet_ticks,
            tx,
            &mut resolutions_state,
        );

        if let Ok((len, peer)) = recv_res {
            let Some(datagram) = buf.get(..len) else {
                continue;
            };

            if first_packet_ticks.is_none() {
                first_packet_ticks = Some(Instant::now());
            }

            info_traffic_msg.last_packet_timestamp = current_timestamp();

            let success = process_datagram(
                datagram,
                peer,
                &mut state,
                &mut info_traffic_msg,
                ip_blacklist,
                &mut resolutions_state,
            );

            if !success && !rejection_reported {
                rejection_reported = true;
                let _ = tx.send_blocking(BackendTrafficMessage::IpfixUndecodable(cap_id));
            }
        }
    }
}

fn current_timestamp() -> Timestamp {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    #[allow(clippy::cast_possible_wrap)]
    Timestamp::new(now.as_secs() as i64, i64::from(now.subsec_micros()))
}

/// Process the whole datagram and returns whether the parsing succeeded
fn process_datagram(
    bytes: &[u8],
    peer: SocketAddr,
    state: &mut CollectorState,
    info_traffic_msg: &mut InfoTraffic,
    ip_blacklist: &IpBlacklist,
    resolutions_state: &mut AddressesResolutionState,
) -> bool {
    let Ok((_, message)) = parse_message(bytes) else {
        return false;
    };

    let now = Instant::now();
    let odid = message.header.observation_domain_id;

    // first pass: parse templates so that later data sets in this datagram can reference them
    for set in &message.sets {
        if let Set::Template(records) = set {
            for record in records {
                // UDP collectors must ignore template withdrawals (RFC 7011 8.4)
                if record.fields.is_empty() {
                    continue;
                }
                // fields without bytes carry nothing but would be visited for every record:
                // without them each field takes at least one byte of the datagram
                let fields: Vec<_> = record
                    .fields
                    .iter()
                    .filter(|f| f.length != 0)
                    .copied()
                    .collect();
                state
                    .templates
                    .insert(peer, odid, record.template_id, fields, now);
            }
        }
    }

    // second pass: parse data sets and populate InfoTraffic
    for set in &message.sets {
        if let Set::Data {
            template_id,
            payload,
        } = *set
        {
            let Some(template) = state.templates.get(peer, odid, template_id, now) else {
                // no such template seen
                continue;
            };
            let mut remaining = payload;
            while !remaining.is_empty() {
                let Ok((rest, record)) = decode_data_record(template, remaining) else {
                    break;
                };
                if rest.len() >= remaining.len() {
                    // no progress: guard against infinite loops
                    break;
                }
                remaining = rest;
                // a biflow is accounted as two records
                let reverse = record.get_reverse_record();
                for flow in [Some(record), reverse].into_iter().flatten() {
                    ingest_flow_record(
                        &flow,
                        peer,
                        odid,
                        &mut state.baselines,
                        now,
                        info_traffic_msg,
                        ip_blacklist,
                        resolutions_state,
                    );
                }
            }
        }
    }

    true
}

/// Account a flow record into `InfoTraffic`
#[allow(clippy::too_many_arguments)]
fn ingest_flow_record(
    record: &FlowRecord,
    peer: SocketAddr,
    observation_domain_id: u32,
    baselines: &mut BaselineCache,
    now: Instant,
    info_traffic_msg: &mut InfoTraffic,
    ip_blacklist: &IpBlacklist,
    resolutions_state: &mut AddressesResolutionState,
) {
    let exporter = IpfixExporter {
        addr: peer.ip(),
        observation_domain_id,
    };

    let Some(key) = record.get_key(exporter) else {
        return;
    };

    let (bytes, packets) = resolve_data_amounts(record, &key, baselines, now);

    if bytes == 0 || packets == 0 {
        return;
    }

    let mac_addresses = (record.src_mac, record.dst_mac);
    let timestamps_hint = record.flow_start.zip(record.flow_end);

    let (traffic_direction, service) = modify_or_insert_in_map(
        info_traffic_msg,
        &key,
        &[],
        mac_addresses,
        None,
        record.vlan_id,
        packets,
        bytes,
        ip_blacklist,
        record.direction,
        timestamps_hint,
    );

    update_connection_stats(
        info_traffic_msg,
        resolutions_state,
        &key,
        &[],
        packets,
        bytes,
        traffic_direction,
        service,
    );
}

/// Find out how much data this flow actually carries
fn resolve_data_amounts(
    record: &FlowRecord,
    key: &AddressPortPair,
    baselines: &mut BaselineCache,
    now: Instant,
) -> (u128, u128) {
    // update baseline in any case for potential future delta computations
    let (bytes_from_baseline, packets_from_baseline) =
        baselines.delta(key, record.bytes_total, record.packets_total, now);

    let bytes = if let Some(bytes_delta) = record.bytes_delta {
        bytes_delta
    } else {
        bytes_from_baseline
    };
    let packets = if let Some(packets_delta) = record.packets_delta {
        packets_delta
    } else {
        packets_from_baseline
    };

    (bytes, packets)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Protocol;
    use crate::networking::ipfix::wire::{self, IPFIX_VERSION};
    use crate::networking::types::data_representation::DataRepr;
    use crate::networking::types::traffic_direction::TrafficDirection;
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

    fn peer() -> SocketAddr {
        "203.0.113.9:4739".parse().unwrap()
    }

    /// `peer`'s identity: the test datagrams all declare observation domain 0
    fn exporter() -> IpfixExporter {
        exporter_from(peer(), 0)
    }

    /// The identity of an exporter sending from `peer` and declaring `observation_domain_id`
    fn exporter_from(peer: SocketAddr, observation_domain_id: u32) -> IpfixExporter {
        IpfixExporter {
            addr: peer.ip(),
            observation_domain_id,
        }
    }

    /// The field specifiers `sniffnet-agent` puts in its templates,
    /// after the two address fields that differ between the IPv4 and IPv6 variants
    const AGENT_COMMON_FIELDS: [(u16, u16); 12] = [
        (7, 2),
        (11, 2),
        (4, 1),
        (56, 6),
        (80, 6),
        (243, 2),
        (256, 2),
        (61, 1),
        (352, 8),
        (2, 8),
        (152, 8),
        (153, 8),
    ];

    /// A template using cumulative counters instead of deltas
    const TOTALS_FIELDS: [(u16, u16); 7] = [
        (8, 4),
        (12, 4),
        (7, 2),
        (11, 2),
        (4, 1),
        (85, 8), // octetTotalCount
        (86, 8), // packetTotalCount
    ];

    /// A template with data delta counters doubled up under `pen` (biflow if REVERSE_PEN)
    fn fields_with_pen(pen: u32) -> Vec<(u16, u16, Option<u32>)> {
        let mut fields: Vec<_> = TOTALS_FIELDS[..5]
            .iter()
            .map(|(ie, len)| (*ie, *len, None))
            .collect();
        fields.extend([
            (1, 8, None),
            (2, 8, None),
            (1, 8, Some(pen)),
            (2, 8, Some(pen)),
        ]);
        fields
    }

    fn agent_fields(addr_fields: [(u16, u16); 2]) -> Vec<(u16, u16)> {
        addr_fields.into_iter().chain(AGENT_COMMON_FIELDS).collect()
    }

    fn set(set_id: u16, body: &[u8]) -> Vec<u8> {
        let mut out = set_id.to_be_bytes().to_vec();
        let length = u16::try_from(body.len() + usize::from(wire::SET_HEADER_LEN)).unwrap();
        out.extend_from_slice(&length.to_be_bytes());
        out.extend_from_slice(body);
        out
    }

    fn template_set(template_id: u16, fields: &[(u16, u16)]) -> Vec<u8> {
        let fields: Vec<_> = fields.iter().map(|(ie, len)| (*ie, *len, None)).collect();
        template_set_with_pens(template_id, &fields)
    }

    fn template_set_with_pens(template_id: u16, fields: &[(u16, u16, Option<u32>)]) -> Vec<u8> {
        let mut body = template_id.to_be_bytes().to_vec();
        body.extend_from_slice(&u16::try_from(fields.len()).unwrap().to_be_bytes());
        for (ie, len, pen) in fields {
            let raw_ie = if pen.is_some() { ie | 0x8000 } else { *ie };
            body.extend_from_slice(&raw_ie.to_be_bytes());
            body.extend_from_slice(&len.to_be_bytes());
            if let Some(pen) = pen {
                body.extend_from_slice(&pen.to_be_bytes());
            }
        }
        set(wire::SET_ID_TEMPLATE, &body)
    }

    fn datagram(sets: &[Vec<u8>]) -> Vec<u8> {
        datagram_from_domain(0, sets)
    }

    /// A datagram declaring a specific observation domain in its header
    fn datagram_from_domain(observation_domain_id: u32, sets: &[Vec<u8>]) -> Vec<u8> {
        let mut out = IPFIX_VERSION.to_be_bytes().to_vec();
        out.extend_from_slice(&[0, 0]); // length placeholder
        out.extend_from_slice(&[0; 4]); // export time
        out.extend_from_slice(&[0; 4]); // sequence number
        out.extend_from_slice(&observation_domain_id.to_be_bytes()); // observation domain
        for s in sets {
            out.extend_from_slice(s);
        }
        let len = u16::try_from(out.len()).unwrap().to_be_bytes();
        out[2] = len[0];
        out[3] = len[1];
        out
    }

    /// Record tail shared by both address families, in the agent's field order
    fn record_tail(bytes: u64, packets: u64) -> Vec<u8> {
        let mut r = Vec::new();
        r.extend_from_slice(&443u16.to_be_bytes()); // source port
        r.extend_from_slice(&50_000u16.to_be_bytes()); // destination port
        r.push(6); // protocol
        r.extend_from_slice(&[0xAA; 6]); // source MAC
        r.extend_from_slice(&[0; 6]); // destination MAC
        r.extend_from_slice(&42u16.to_be_bytes()); // dot1qVlanId
        r.extend_from_slice(&0x0800u16.to_be_bytes()); // ethernetType
        r.push(0x00); // flowDirection
        r.extend_from_slice(&bytes.to_be_bytes());
        r.extend_from_slice(&packets.to_be_bytes());
        r.extend_from_slice(&20_000u64.to_be_bytes()); // flow start
        r.extend_from_slice(&25_000u64.to_be_bytes()); // flow end
        r
    }

    /// A record for `TOTALS_FIELDS`
    fn totals_record(bytes: u64, packets: u64) -> Vec<u8> {
        let mut r = Ipv4Addr::new(10, 0, 0, 1).octets().to_vec();
        r.extend_from_slice(&Ipv4Addr::new(8, 8, 8, 8).octets());
        r.extend_from_slice(&443u16.to_be_bytes());
        r.extend_from_slice(&50_000u16.to_be_bytes());
        r.push(6);
        r.extend_from_slice(&bytes.to_be_bytes());
        r.extend_from_slice(&packets.to_be_bytes());
        r
    }

    /// The flow every record built here belongs to
    fn totals_key() -> AddressPortPair {
        AddressPortPair {
            src_ip: IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)),
            src_port: Some(443),
            dst_ip: IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8)),
            dst_port: Some(50_000),
            protocol: Protocol::Tcp,
            exporter: Some(exporter()),
        }
    }

    /// `totals_key`'s same flow, as reported by another exporter
    fn totals_key_from(exporter: IpfixExporter) -> AddressPortPair {
        AddressPortPair {
            exporter: Some(exporter),
            ..totals_key()
        }
    }

    /// `totals_key`'s flow as an already-decoded record
    fn flow_record(bytes_delta: Option<u128>, packets_delta: Option<u128>) -> FlowRecord {
        FlowRecord {
            src_ip: Some(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1))),
            dst_ip: Some(IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8))),
            src_port: Some(443),
            dst_port: Some(50_000),
            protocol: Some(Protocol::Tcp),
            bytes_delta,
            packets_delta,
            ..FlowRecord::default()
        }
    }

    fn agent_datagram(
        template_id: u16,
        addr_fields: [(u16, u16); 2],
        addrs: &[u8],
        bytes: u64,
        packets: u64,
    ) -> Vec<u8> {
        let mut record = addrs.to_vec();
        record.extend_from_slice(&record_tail(bytes, packets));
        datagram(&[
            template_set(template_id, &agent_fields(addr_fields)),
            set(template_id, &record),
        ])
    }

    fn run(bytes: &[u8]) -> (InfoTraffic, AddressesResolutionState) {
        let (info, resolutions, _) = run_all(&[bytes]);
        (info, resolutions)
    }

    /// Feed a sequence of datagrams to one collector.
    /// The last element reports whether every datagram succeeded.
    fn run_all(datagrams: &[&[u8]]) -> (InfoTraffic, AddressesResolutionState, bool) {
        let from_peer: Vec<_> = datagrams.iter().map(|bytes| (peer(), *bytes)).collect();
        run_all_from(&from_peer)
    }

    /// Feed a sequence of datagrams, each sent by its own peer, to one collector.
    /// The last element reports whether every datagram succeeded.
    fn run_all_from(
        datagrams: &[(SocketAddr, &[u8])],
    ) -> (InfoTraffic, AddressesResolutionState, bool) {
        let mut state = CollectorState::new(Instant::now());
        let mut info = InfoTraffic::default();
        let mut resolutions = AddressesResolutionState::new_for_tests();
        let mut all_succeeded = true;
        for (peer, bytes) in datagrams {
            all_succeeded &= process_datagram(
                bytes,
                *peer,
                &mut state,
                &mut info,
                &IpBlacklist::default(),
                &mut resolutions,
            );
        }
        (info, resolutions, all_succeeded)
    }

    /// The waiting page tells "nothing received" from "no flows yet" by whether ticks have arrived
    #[test]
    fn test_collect_ipfix_ticks_only_after_first_datagram() {
        use crate::mmdb::types::mmdb_reader::MmdbReader;
        use std::sync::Arc;
        use std::time::Duration;

        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        socket
            .set_read_timeout(Some(Duration::from_millis(150)))
            .unwrap();
        let collector_addr = socket.local_addr().unwrap();
        let (tx, rx) = async_channel::unbounded();
        let (freeze_tx, freeze_rx) = tokio::sync::broadcast::channel(16);
        let freeze_rxs = (freeze_rx, freeze_tx.subscribe());
        let collector = std::thread::spawn(move || {
            let mmdb_readers = MmdbReaders {
                country: Arc::new(MmdbReader::Empty),
                asn: Arc::new(MmdbReader::Empty),
            };
            let blacklist = IpBlacklist::default();
            collect_ipfix(0, &socket, &mmdb_readers, &blacklist, &tx, freeze_rxs);
        });

        // pausing and resuming before anything arrived doesn't make the collector report
        freeze_tx.send(()).unwrap();
        freeze_tx.send(()).unwrap();
        std::thread::sleep(Duration::from_millis(1500));
        assert!(rx.is_empty());

        // a datagram does, even if none of its flows can be decoded yet
        let no_template_yet = datagram(&[set(256, &[0xAA; 58])]);
        let exporter = UdpSocket::bind("127.0.0.1:0").unwrap();
        exporter.send_to(&no_template_yet, collector_addr).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        let tick = loop {
            if let Ok(msg) = rx.try_recv() {
                break msg;
            }
            assert!(Instant::now() < deadline, "no tick after a datagram");
            std::thread::sleep(Duration::from_millis(50));
        };
        assert!(matches!(tick, BackendTrafficMessage::TickRun(0, ..)));

        drop(rx);
        collector.join().unwrap();
    }

    #[test]
    fn test_current_timestamp() {
        let seconds_now = || {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs()
        };

        let before = i64::try_from(seconds_now()).unwrap();
        let stamped = current_timestamp();
        let after = i64::try_from(seconds_now()).unwrap();

        assert!((before..=after).contains(&stamped.secs()));
    }

    #[test]
    fn test_process_datagram() {
        let mut addrs = Ipv4Addr::new(10, 0, 0, 1).octets().to_vec();
        addrs.extend_from_slice(&Ipv4Addr::new(8, 8, 8, 8).octets());
        let (info, resolutions, succeeded) =
            run_all(&[&agent_datagram(256, [(8, 4), (12, 4)], &addrs, 1500, 10)]);
        assert!(succeeded);

        let entry = info.map.get(&totals_key()).unwrap();
        assert_eq!(entry.bytes, 1500);
        assert_eq!(entry.packets, 10);
        assert_eq!(entry.traffic_direction, TrafficDirection::Incoming);
        assert_eq!(entry.src_mac, Some([0xAA; 6]));
        assert_eq!(entry.dst_mac, None);
        assert_eq!(entry.vlan_id, Some(42));
        assert_eq!(entry.initial_timestamp, Timestamp::new(20, 0));
        assert_eq!(entry.final_timestamp, Timestamp::new(25, 0));

        assert_eq!(info.tot_data_info.tot_data(DataRepr::bytes(false)), 1500);
        assert_eq!(info.tot_data_info.tot_data(DataRepr::packets(false)), 10);
        assert_eq!(info.services.len(), 1);
        // no rDNS threads are running, so the address is left awaiting lookup
        assert_eq!(resolutions.addresses_waiting_resolution.len(), 1);
        assert!(info.hosts.is_empty());

        // a data set coming before its template is still processed
        let mut records = addrs.clone();
        records.extend_from_slice(&record_tail(1500, 10));
        records.extend_from_slice(&Ipv4Addr::new(10, 0, 0, 2).octets());
        records.extend_from_slice(&Ipv4Addr::new(8, 8, 4, 4).octets());
        records.extend_from_slice(&record_tail(600, 4));
        let bytes = datagram(&[
            set(256, &records),
            template_set(256, &agent_fields([(8, 4), (12, 4)])),
        ]);
        let (info, _, succeeded) = run_all(&[&bytes]);
        assert!(succeeded);

        assert_eq!(info.map.len(), 2);
        assert_eq!(info.tot_data_info.tot_data(DataRepr::bytes(false)), 2100);
        assert_eq!(info.tot_data_info.tot_data(DataRepr::packets(false)), 14);

        // a template only has to arrive once: later datagrams may carry data alone
        let mut record = addrs;
        record.extend_from_slice(&record_tail(800, 5));
        let (info, _, succeeded) = run_all(&[&bytes, &datagram(&[set(256, &record)])]);
        assert!(succeeded);
        assert_eq!(info.tot_data_info.tot_data(DataRepr::packets(false)), 19);
        assert_eq!(info.tot_data_info.tot_data(DataRepr::bytes(false)), 2900);
    }

    #[test]
    fn test_process_datagram_arp() {
        let src = Ipv4Addr::new(192, 168, 1, 10);
        let dst = Ipv4Addr::new(192, 168, 1, 1);
        let mut record = src.octets().to_vec();
        record.extend_from_slice(&dst.octets());
        record.extend_from_slice(&0u16.to_be_bytes()); // source port
        record.extend_from_slice(&0u16.to_be_bytes()); // destination port
        record.push(0); // protocol
        record.extend_from_slice(&[0xAA; 6]); // source MAC
        record.extend_from_slice(&[0xFF; 6]); // destination MAC
        record.extend_from_slice(&0u16.to_be_bytes()); // dot1qVlanId
        record.extend_from_slice(&0x0806u16.to_be_bytes()); // ethernetType
        record.push(0x01); // flowDirection
        record.extend_from_slice(&42u64.to_be_bytes());
        record.extend_from_slice(&1u64.to_be_bytes());
        record.extend_from_slice(&20_000u64.to_be_bytes()); // flow start
        record.extend_from_slice(&25_000u64.to_be_bytes()); // flow end

        let bytes = datagram(&[
            template_set(256, &agent_fields([(8, 4), (12, 4)])),
            set(256, &record),
        ]);
        let (info, _, succeeded) = run_all(&[&bytes]);
        assert!(succeeded);

        let key = AddressPortPair {
            src_ip: IpAddr::V4(src),
            src_port: None,
            dst_ip: IpAddr::V4(dst),
            dst_port: None,
            protocol: Protocol::Arp,
            exporter: Some(exporter()),
        };
        let entry = info.map.get(&key).unwrap();
        assert_eq!(entry.bytes, 42);
        assert_eq!(entry.packets, 1);
        assert_eq!(entry.traffic_direction, TrafficDirection::Outgoing);
    }

    #[test]
    fn test_process_datagram_ipv6() {
        let src = Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1);
        let dst = Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 2);
        let mut addrs = src.octets().to_vec();
        addrs.extend_from_slice(&dst.octets());
        let (info, _) = run(&agent_datagram(257, [(27, 16), (28, 16)], &addrs, 800, 4));

        let key = AddressPortPair {
            src_ip: IpAddr::V6(src),
            src_port: Some(443),
            dst_ip: IpAddr::V6(dst),
            dst_port: Some(50_000),
            protocol: Protocol::Tcp,
            exporter: Some(exporter()),
        };
        let entry = info.map.get(&key).unwrap();
        assert_eq!(entry.bytes, 800);
        assert_eq!(entry.packets, 4);
    }

    #[test]
    fn test_process_datagram_biflow() {
        let fields = fields_with_pen(wire::REVERSE_PEN);
        let biflow = |reverse_bytes: u64, reverse_packets: u64| {
            let mut record = totals_record(1500, 10);
            record.extend_from_slice(&reverse_bytes.to_be_bytes());
            record.extend_from_slice(&reverse_packets.to_be_bytes());
            datagram(&[template_set_with_pens(300, &fields), set(300, &record)])
        };

        let (info, _, succeeded) = run_all(&[&biflow(9000, 60)]);
        assert!(succeeded);
        assert_eq!(info.map.len(), 2);

        let forward = info.map.get(&totals_key()).unwrap();
        assert_eq!(forward.bytes, 1500);
        assert_eq!(forward.packets, 10);

        // the reverse half is the same conversation with the tuple swapped
        let reverse_key = AddressPortPair {
            src_ip: totals_key().dst_ip,
            src_port: totals_key().dst_port,
            dst_ip: totals_key().src_ip,
            dst_port: totals_key().src_port,
            protocol: Protocol::Tcp,
            exporter: Some(exporter()),
        };
        let reverse = info.map.get(&reverse_key).unwrap();
        assert_eq!(reverse.bytes, 9000);
        assert_eq!(reverse.packets, 60);

        // ...and it travels the other way
        assert_eq!(forward.traffic_direction, TrafficDirection::Outgoing);
        assert_eq!(reverse.traffic_direction, TrafficDirection::Incoming);

        assert_eq!(info.tot_data_info.tot_data(DataRepr::bytes(false)), 10_500);
        assert_eq!(info.tot_data_info.tot_data(DataRepr::packets(false)), 70);

        // a biflow template on a conversation that only ever went one way
        let (info, _, succeeded) = run_all(&[&biflow(0, 0)]);
        assert!(succeeded);
        assert_eq!(info.map.len(), 1);
        assert_eq!(info.tot_data_info.tot_data(DataRepr::packets(false)), 10);

        // the same shape under a vendor PEN is not a biflow at all
        let vendor = fields_with_pen(9);
        let mut record = totals_record(1500, 10);
        record.extend_from_slice(&9000u64.to_be_bytes());
        record.extend_from_slice(&60u64.to_be_bytes());
        let bytes = datagram(&[template_set_with_pens(300, &vendor), set(300, &record)]);
        let (info, _, succeeded) = run_all(&[&bytes]);
        assert!(succeeded);

        assert_eq!(info.map.len(), 1);
        assert_eq!(info.tot_data_info.tot_data(DataRepr::bytes(false)), 1500);
        assert_eq!(info.tot_data_info.tot_data(DataRepr::packets(false)), 10);
    }

    #[test]
    fn test_process_datagram_cumulative_counters() {
        let first = datagram(&[
            template_set(300, &TOTALS_FIELDS),
            set(300, &totals_record(1500, 10)),
        ]);
        let (info, _, succeeded) = run_all(&[&first]);
        assert!(succeeded);
        let entry = info.map.get(&totals_key()).unwrap();
        assert_eq!(entry.bytes, 1500);
        assert_eq!(entry.packets, 10);

        let grown = datagram(&[set(300, &totals_record(4000, 25))]);
        let unchanged = datagram(&[set(300, &totals_record(4000, 25))]);
        let reset = datagram(&[set(300, &totals_record(1000, 5))]);
        let (info, _, succeeded) = run_all(&[&first, &grown, &unchanged, &reset]);
        assert!(succeeded);

        let entry = info.map.get(&totals_key()).unwrap();
        // 1500 + 2500 + 0 + 1000
        assert_eq!(entry.bytes, 5000);
        assert_eq!(info.tot_data_info.tot_data(DataRepr::bytes(false)), 5000);
        // 10 + 15 + 0 + 5
        assert_eq!(entry.packets, 30);
        assert_eq!(info.tot_data_info.tot_data(DataRepr::packets(false)), 30);
    }

    #[test]
    fn test_process_datagram_separates_exporters() {
        let totals = |observation_domain_id, bytes, packets| {
            datagram_from_domain(
                observation_domain_id,
                &[
                    template_set(300, &TOTALS_FIELDS),
                    set(300, &totals_record(bytes, packets)),
                ],
            )
        };
        let other_peer: SocketAddr = "198.51.100.7:4739".parse().unwrap();

        let (info, _, succeeded) = run_all_from(&[
            (peer(), &totals(0, 1500, 10)),
            (other_peer, &totals(0, 4000, 25)),
            (peer(), &totals(7, 800, 4)),
        ]);
        assert!(succeeded);

        assert_eq!(info.map.len(), 3);

        let entry = info.map.get(&totals_key()).unwrap();
        assert_eq!(entry.bytes, 1500);
        assert_eq!(entry.packets, 10);

        let entry = info
            .map
            .get(&totals_key_from(exporter_from(other_peer, 0)))
            .unwrap();
        assert_eq!(entry.bytes, 4000);
        assert_eq!(entry.packets, 25);

        let entry = info
            .map
            .get(&totals_key_from(exporter_from(peer(), 7)))
            .unwrap();
        assert_eq!(entry.bytes, 800);
        assert_eq!(entry.packets, 4);

        assert_eq!(info.tot_data_info.tot_data(DataRepr::bytes(false)), 6300);
        assert_eq!(info.tot_data_info.tot_data(DataRepr::packets(false)), 39);
    }

    #[test]
    fn test_process_datagram_ignores_exporter_source_port() {
        let totals = |bytes, packets| {
            datagram(&[
                template_set(300, &TOTALS_FIELDS),
                set(300, &totals_record(bytes, packets)),
            ])
        };
        // the same device coming back after a restart: same address, new ephemeral port
        let restarted = SocketAddr::new(peer().ip(), 55_000);

        let (info, _, succeeded) =
            run_all_from(&[(peer(), &totals(1500, 10)), (restarted, &totals(4000, 25))]);
        assert!(succeeded);

        assert_eq!(info.map.len(), 1);

        let entry = info.map.get(&totals_key()).unwrap();
        assert_eq!(entry.bytes, 4000);
        assert_eq!(entry.packets, 25);
        assert_eq!(info.tot_data_info.tot_data(DataRepr::bytes(false)), 4000);
        assert_eq!(info.tot_data_info.tot_data(DataRepr::packets(false)), 25);
    }

    #[test]
    fn test_process_datagram_rejects_undecodable() {
        // wrong version number
        let mut v9 = 9u16.to_be_bytes().to_vec();
        v9.extend_from_slice(&[0; 18]);
        let (info, _, succeeded) = run_all(&[&v9, &v9, &v9]);
        assert!(!succeeded);
        assert!(info.map.is_empty());

        // claims a 200-byte message but carries only the header
        let truncated = vec![0x00, 0x0A, 0x00, 0xC8, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0];
        let (info, _, succeeded) = run_all(&[&truncated, &truncated]);
        assert!(!succeeded);
        assert!(info.map.is_empty());

        // an empty datagram
        let (info, _, succeeded) = run_all(&[&[]]);
        assert!(!succeeded);
        assert!(info.map.is_empty());
    }

    #[test]
    fn test_udp_withdrawal_preserves_template() {
        let definition = datagram(&[template_set(256, &TOTALS_FIELDS)]);
        let withdrawal = template_set(256, &[]);
        let other_definition = template_set(257, &TOTALS_FIELDS);
        let header_len = usize::from(wire::SET_HEADER_LEN);
        let mixed = datagram(&[set(
            wire::SET_ID_TEMPLATE,
            &[&withdrawal[header_len..], &other_definition[header_len..]].concat(),
        )]);
        let withdraw_all = template_set(wire::SET_ID_TEMPLATE, &[]);
        for (message, data_id) in [
            (&datagram(&[withdrawal]), 256),
            (&datagram(&[withdraw_all]), 256),
            (&mixed, 256),
            (&mixed, 257),
        ] {
            let data = datagram(&[set(data_id, &totals_record(1500, 10))]);
            let (info, _, succeeded) = run_all(&[&definition, message, &data]);
            assert!(succeeded);
            assert_eq!(info.map[&totals_key()].packets, 10);
        }
    }

    #[test]
    fn test_malformed_set_discards_entire_message() {
        let mut incomplete_set = set(256, &[0]);
        incomplete_set.pop();
        let (_, _, succeeded) = run_all(&[&datagram(&[incomplete_set.clone()])]);
        assert!(!succeeded);

        let rejected = datagram(&[template_set(256, &TOTALS_FIELDS), incomplete_set]);
        let later_data = datagram(&[set(256, &totals_record(1500, 10))]);
        let (info, _, succeeded) = run_all(&[&rejected, &later_data]);
        assert!(!succeeded);
        assert!(info.map.is_empty());
    }

    #[test]
    fn test_process_datagram_skips_unusable_sets() {
        // data referencing a template that hasn't arrived is skipped silently
        let bytes = datagram(&[set(256, &[0xAA; 58])]);
        let (info, _, succeeded) = run_all(&[&bytes]);
        assert!(succeeded);
        assert!(info.map.is_empty());

        // bytes left over below one record's worth are padding
        let mut record = Ipv4Addr::new(10, 0, 0, 1).octets().to_vec();
        record.extend_from_slice(&Ipv4Addr::new(8, 8, 8, 8).octets());
        record.extend_from_slice(&record_tail(1500, 10));
        record.extend_from_slice(&[0; 3]);
        let bytes = datagram(&[
            template_set(256, &agent_fields([(8, 4), (12, 4)])),
            set(256, &record),
        ]);
        let (info, _) = run(&bytes);
        assert_eq!(info.map.len(), 1);
        assert_eq!(info.tot_data_info.tot_data(DataRepr::packets(false)), 10);
    }

    #[test]
    fn test_data_set_record_loop_terminates() {
        // a variable-length field
        let mut fields: Vec<(u16, u16)> = TOTALS_FIELDS.to_vec();
        fields.push((82, wire::VARIABLE_LENGTH)); // interfaceName
        let mut body = totals_record(1500, 10);
        body.push(0x00); // the variable-length field, empty
        body.extend_from_slice(&[0; 2]); // pad to a 4-byte boundary
        let bytes = datagram(&[template_set(256, &fields), set(256, &body)]);
        let (info, _, succeeded) = run_all(&[&bytes]);
        assert!(succeeded);
        assert_eq!(info.map.len(), 1);
        assert_eq!(info.tot_data_info.tot_data(DataRepr::packets(false)), 10);

        // a record cut short mid-field is dropped
        let bytes = datagram(&[
            template_set(257, &TOTALS_FIELDS),
            set(257, &totals_record(1500, 10)[..20]),
        ]);
        let (info, _, succeeded) = run_all(&[&bytes]);
        assert!(succeeded);
        assert!(info.map.is_empty());

        // templates that consume no bytes would otherwise be decoded forever
        for degenerate in [&[(8, 0)][..], &[]] {
            let bytes = datagram(&[
                template_set(258, degenerate),
                set(258, &totals_record(1500, 10)),
            ]);
            let (info, _, succeeded) = run_all(&[&bytes]);
            assert!(succeeded);
            assert!(info.map.is_empty());
        }
    }

    /// A template can't make the collector burn CPU with fields that carry no bytes
    #[test]
    fn test_process_datagram_hostile_templates() {
        // 16,000 fields without bytes: each record would cost 16,001 field visits for one byte
        let mut empty = vec![(1_u16, 0_u16); 16_000];
        empty.push((1, 1));
        let hostile_template = datagram(&[template_set(256, &empty)]);
        let data = datagram(&[set(256, &vec![0x55; 65_000])]);
        let started = Instant::now();
        let (_, _, succeeded) = run_all(&[&hostile_template, &data, &data]);
        assert!(succeeded);
        assert!(started.elapsed() < std::time::Duration::from_secs(2));

        // zero-length fields are removed rather than merely tolerated by the record loop
        let mut state = CollectorState::new(Instant::now());
        assert!(process_datagram(
            &hostile_template,
            peer(),
            &mut state,
            &mut InfoTraffic::default(),
            &IpBlacklist::default(),
            &mut AddressesResolutionState::new_for_tests(),
        ));
        let fields = state.templates.get(peer(), 0, 256, Instant::now()).unwrap();
        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].length, 1);

        // large templates remain supported as long as their fields consume data
        let template = datagram(&[template_set(257, &vec![(1_u16, 1_u16); 16_000])]);
        assert!(process_datagram(
            &template,
            peer(),
            &mut state,
            &mut InfoTraffic::default(),
            &IpBlacklist::default(),
            &mut AddressesResolutionState::new_for_tests(),
        ));
        assert_eq!(
            state
                .templates
                .get(peer(), 0, 257, Instant::now())
                .map(|fields| fields.len()),
            Some(16_000)
        );
    }

    #[test]
    fn test_ingest_flow_record() {
        let ingest = |record: &FlowRecord| {
            let mut info = InfoTraffic::default();
            let mut resolutions = AddressesResolutionState::new_for_tests();
            let mut baselines = BaselineCache::new(Instant::now());
            ingest_flow_record(
                record,
                peer(),
                0,
                &mut baselines,
                Instant::now(),
                &mut info,
                &IpBlacklist::default(),
                &mut resolutions,
            );
            (info, resolutions)
        };

        // both counters have to be there for the record to be worth accounting
        for (bytes, packets) in [(0, 0), (1500, 0), (0, 10)] {
            let (info, _) = ingest(&flow_record(Some(bytes), Some(packets)));
            assert!(info.map.is_empty());
            assert_eq!(info.tot_data_info.tot_data(DataRepr::bytes(false)), 0);
            assert_eq!(info.tot_data_info.tot_data(DataRepr::packets(false)), 0);
        }

        // and so does a key: a record without a 5-tuple names no flow
        let mut keyless = flow_record(Some(1500), Some(10));
        keyless.protocol = None;
        assert!(ingest(&keyless).0.map.is_empty());

        // IE 61 decides the direction whenever the exporter sends it
        let mut record = flow_record(Some(1500), Some(10));
        record.direction = Some(TrafficDirection::Incoming);
        let (info, resolutions) = ingest(&record);
        let entry = info.map.get(&totals_key()).unwrap();
        assert_eq!(entry.bytes, 1500);
        assert_eq!(entry.packets, 10);
        assert_eq!(entry.traffic_direction, TrafficDirection::Incoming);
        // no rDNS threads are running, so the address is left awaiting lookup
        assert_eq!(resolutions.addresses_waiting_resolution.len(), 1);

        // without direction, the bogon heuristic decides (as it does for PCAP import)
        record.direction = None;
        let (info, _) = ingest(&record);
        let entry = info.map.get(&totals_key()).unwrap();
        assert_eq!(entry.traffic_direction, TrafficDirection::Outgoing);
    }

    #[test]
    fn test_resolve_data_amounts() {
        let now = Instant::now();
        let key = totals_key();
        let mut baselines = BaselineCache::new(now);
        let mut resolve =
            |record: &FlowRecord| resolve_data_amounts(record, &key, &mut baselines, now);

        // deltas are already increments, so they're used as they stand
        assert_eq!(resolve(&flow_record(Some(1500), Some(10))), (1500, 10));

        // cumulative counters are differenced against baselines
        let totals = |bytes: u128, packets: u128| FlowRecord {
            bytes_total: Some(bytes),
            packets_total: Some(packets),
            ..flow_record(None, None)
        };
        assert_eq!(resolve(&totals(1500, 10)), (1500, 10));
        assert_eq!(resolve(&totals(4000, 25)), (2500, 15));
        assert_eq!(resolve(&totals(4000, 25)), (0, 0));

        // a template carrying both updates baselines while still preferring deltas
        let both = FlowRecord {
            bytes_total: Some(6000),
            packets_total: Some(40),
            ..flow_record(Some(900), Some(6))
        };
        assert_eq!(resolve(&both), (900, 6));
        assert_eq!(resolve(&totals(6500, 45)), (500, 5));

        // a record with no counters at all adds nothing
        assert_eq!(resolve(&flow_record(None, None)), (0, 0));
    }
}

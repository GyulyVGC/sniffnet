//! This module defines the behavior of the `TrafficChart` struct, used to display chart in GUI run page

use std::cmp::min;
use std::ops::Range;

use iced::widget::{Column, Row, Space};
use iced::{Element, Length, Padding};
use plotters::prelude::*;
use plotters::series::LineSeries;
use plotters_iced2::{Chart, ChartBuilder, ChartWidget, DrawingBackend};
use splines::Spline;

use crate::chart::types::chart_series::{ChartSeries, sample_spline};
use crate::gui::sniffer::FONT_FAMILY_NAME;
use crate::gui::styles::style_constants::CHARTS_LINE_BORDER;
use crate::gui::styles::types::palette::to_rgba_color;
use crate::gui::types::message::Message;
use crate::networking::types::data_representation::{DataRepr, DataUnit};
use crate::networking::types::info_traffic::InfoTraffic;
use crate::networking::types::traffic_direction::TrafficDirection;
use crate::translations::translations::{incoming_translation, outgoing_translation};
use crate::utils::error_logger::{ErrorLogger, Location};
use crate::utils::formatted_strings::{get_formatted_num_seconds, get_formatted_timestamp};
use crate::utils::types::timestamp::Timestamp;
use crate::{Language, StyleType, location};

/// Maximum number of zero-traffic points pushed to represent a gap between two offline packets
const MAX_OFFLINE_GAP_POINTS: u32 = 86_400; // one day

/// Struct defining the chart to be displayed in gui run page
pub struct TrafficChart {
    /// Current time interval number
    pub ticks: u32,
    /// Sent bytes and their time occurrence
    pub out_bytes: ChartSeries,
    /// Received bytes and their time occurrence
    pub in_bytes: ChartSeries,
    /// Sent packets and their time occurrence
    pub out_packets: ChartSeries,
    /// Received packets and their time occurrence
    pub in_packets: ChartSeries,
    /// Minimum number of bytes per time interval (computed on last 30 intervals)
    pub min_bytes: f32,
    /// Maximum number of bytes per time interval (computed on last 30 intervals)
    pub max_bytes: f32,
    /// Minimum number of packets per time interval (computed on last 30 intervals)
    pub min_packets: f32,
    /// Maximum number of packets per time interval (computed on last 30 intervals)
    pub max_packets: f32,
    /// Language used for the chart legend
    pub language: Language,
    /// Packets or bytes
    pub data_unit: DataUnit,
    /// Style of the chart
    pub style: StyleType,
    /// Whether the chart is for the thumbnail page
    pub thumbnail: bool,
    /// Whether this is a live capture
    pub is_live_capture: bool,
    /// Whether this is a terminated offline capture
    pub pcap_import_complete: bool,
    /// Timestamp of the first packet displayed in the chart
    pub first_packet_timestamp: Timestamp,
}

impl TrafficChart {
    pub fn new(style: StyleType, language: Language, data_unit: DataUnit) -> Self {
        Self {
            ticks: 0,
            out_bytes: ChartSeries::default(),
            in_bytes: ChartSeries::default(),
            out_packets: ChartSeries::default(),
            in_packets: ChartSeries::default(),
            min_bytes: 0.0,
            max_bytes: 0.0,
            min_packets: 0.0,
            max_packets: 0.0,
            language,
            data_unit,
            style,
            thumbnail: false,
            is_live_capture: true,
            pcap_import_complete: false,
            first_packet_timestamp: Timestamp::default(),
        }
    }

    pub fn update_charts_data(
        &mut self,
        info_traffic_msg: &InfoTraffic,
        pcap_import_complete: bool,
    ) {
        self.pcap_import_complete = pcap_import_complete;

        if self.ticks == 0 {
            self.first_packet_timestamp = info_traffic_msg.last_packet_timestamp;
        }

        #[allow(clippy::cast_precision_loss)]
        let tot_seconds = self.ticks as f32;
        self.ticks += 1;

        #[allow(clippy::cast_precision_loss)]
        let out_bytes_entry = -(info_traffic_msg
            .tot_data_info
            .outgoing_data(DataRepr::bytes(false)) as f32);
        #[allow(clippy::cast_precision_loss)]
        let in_bytes_entry = info_traffic_msg
            .tot_data_info
            .incoming_data(DataRepr::bytes(false)) as f32;
        #[allow(clippy::cast_precision_loss)]
        let out_packets_entry = -(info_traffic_msg
            .tot_data_info
            .outgoing_data(DataRepr::packets(false)) as f32);
        #[allow(clippy::cast_precision_loss)]
        let in_packets_entry = info_traffic_msg
            .tot_data_info
            .incoming_data(DataRepr::packets(false)) as f32;

        let out_bytes_point = (tot_seconds, out_bytes_entry);
        let in_bytes_point = (tot_seconds, in_bytes_entry);
        let out_packets_point = (tot_seconds, out_packets_entry);
        let in_packets_point = (tot_seconds, in_packets_entry);

        // update sent bytes traffic data
        self.out_bytes
            .update_series(out_bytes_point, self.is_live_capture, pcap_import_complete);
        self.min_bytes = self.out_bytes.get_min();

        // update received bytes traffic data
        self.in_bytes
            .update_series(in_bytes_point, self.is_live_capture, pcap_import_complete);
        self.max_bytes = self.in_bytes.get_max();

        // update sent packets traffic data
        self.out_packets.update_series(
            out_packets_point,
            self.is_live_capture,
            pcap_import_complete,
        );
        self.min_packets = self.out_packets.get_min();

        // update received packets traffic data
        self.in_packets
            .update_series(in_packets_point, self.is_live_capture, pcap_import_complete);
        self.max_packets = self.in_packets.get_max();
    }

    pub fn push_offline_gap_to_splines(&mut self, gap: u32) {
        // an idle period is a flat line: drawing it doesn't need a point per second
        // a capture containing a huge time jump would stall the GUI and exhaust memory
        let step = gap.div_ceil(MAX_OFFLINE_GAP_POINTS).max(1);

        for i in (0..gap).step_by(step as usize) {
            #[allow(clippy::cast_precision_loss)]
            let point = ((self.ticks + i) as f32, 0.0);
            self.in_bytes.update_series(point, false, false);
            self.out_bytes.update_series(point, false, false);
            self.in_packets.update_series(point, false, false);
            self.out_packets.update_series(point, false, false);
        }
        self.ticks += gap;
    }

    pub fn view(&self) -> Element<'_, Message, StyleType> {
        let x_labels = if self.is_live_capture || self.thumbnail {
            None
        } else {
            let ts_1 = self.first_packet_timestamp;
            let mut ts_2 = ts_1;
            ts_2.add_secs(i64::from(self.ticks) - 1);
            Some(
                Row::new()
                    .padding(Padding::new(8.0).bottom(15).left(55).right(25))
                    .width(Length::Fill)
                    .push(if self.pcap_import_complete {
                        Some(iced::widget::Text::new(get_formatted_timestamp(ts_1)).size(12.5))
                    } else {
                        None
                    })
                    .push(Space::new().width(Length::Fill))
                    .push(iced::widget::Text::new(get_formatted_timestamp(ts_2)).size(12.5)),
            )
        };
        Column::new()
            .push(ChartWidget::new(self))
            .push(x_labels)
            .into()
    }

    pub fn change_kind(&mut self, kind: DataUnit) {
        self.data_unit = kind;
    }

    pub fn change_language(&mut self, language: Language) {
        self.language = language;
    }

    pub fn change_style(&mut self, style: StyleType) {
        self.style = style;
    }

    pub fn change_capture_source(&mut self, is_live_capture: bool) {
        self.is_live_capture = is_live_capture;
    }

    fn set_margins_and_label_areas<DB: DrawingBackend>(
        &self,
        chart_builder: &mut ChartBuilder<DB>,
    ) {
        if self.thumbnail {
            chart_builder.margin_right(0);
            chart_builder.margin_left(0);
            chart_builder.margin_bottom(0);
            chart_builder.margin_top(5);
        } else {
            chart_builder
                .margin_right(25)
                .margin_top(6)
                .set_label_area_size(LabelAreaPosition::Left, 55);
            if self.is_live_capture {
                chart_builder.set_label_area_size(LabelAreaPosition::Bottom, 40);
            }
        }
    }

    fn x_axis_range(&self) -> Range<f32> {
        // if we have only one tick, we need to add a second point to draw the area
        if self.ticks == 1 {
            return 0.0..0.1;
        }

        let first_time_displayed = if self.pcap_import_complete {
            0
        } else {
            self.ticks.saturating_sub(30)
        };
        let last_time_displayed = self.ticks - 1;
        #[allow(clippy::cast_precision_loss)]
        let range = first_time_displayed as f32..last_time_displayed as f32;
        range
    }

    fn y_axis_range(&self) -> Range<f32> {
        let (min, max) = match self.data_unit {
            DataUnit::Packets => (self.min_packets, self.max_packets),
            DataUnit::Bytes => (self.min_bytes, self.max_bytes),
            DataUnit::Bits => (self.min_bytes * 8.0, self.max_bytes * 8.0),
        };
        let fs = max - min;
        let gap = fs * 0.05;
        min - gap..max + gap
    }

    fn font<'a>(&self, size: f64) -> TextStyle<'a> {
        (FONT_FAMILY_NAME, size)
            .into_font()
            .style(FontStyle::Normal)
            .color(&to_rgba_color(self.style.get_palette().text_body))
    }

    fn spline_to_plot(&self, direction: TrafficDirection) -> &Spline<f32, f32> {
        match self.data_unit {
            DataUnit::Packets => match direction {
                TrafficDirection::Incoming => &self.in_packets.spline,
                TrafficDirection::Outgoing => &self.out_packets.spline,
            },
            DataUnit::Bytes | DataUnit::Bits => match direction {
                TrafficDirection::Incoming => &self.in_bytes.spline,
                TrafficDirection::Outgoing => &self.out_bytes.spline,
            },
        }
    }

    fn series_label(&self, direction: TrafficDirection) -> &str {
        match direction {
            TrafficDirection::Incoming => incoming_translation(self.language),
            TrafficDirection::Outgoing => outgoing_translation(self.language),
        }
    }

    fn series_color(&self, direction: TrafficDirection) -> RGBAColor {
        match direction {
            TrafficDirection::Incoming => to_rgba_color(self.style.get_palette().incoming),
            TrafficDirection::Outgoing => to_rgba_color(self.style.get_palette().outgoing),
        }
    }

    fn area_series<DB: DrawingBackend>(
        &self,
        direction: TrafficDirection,
    ) -> AreaSeries<DB, f32, f32> {
        let color = self.series_color(direction);
        let alpha = self.style.get_extension().alpha_chart_badge;
        let spline = self.spline_to_plot(direction);
        let multiplier = if self.data_unit == DataUnit::Bits {
            8.0
        } else {
            1.0
        };

        let data = match spline.keys() {
            // if we have only one tick, we need to add a second point to draw the area
            [k] => vec![(0.0, k.value * multiplier), (0.1, k.value * multiplier)],
            _ => sample_spline(spline, multiplier),
        };

        AreaSeries::new(data, 0.0, color.mix(alpha.into()))
            .border_style(ShapeStyle::from(&color).stroke_width(CHARTS_LINE_BORDER))
    }

    // pub fn sample_for_screenshot(style: StyleType, thumbnail: bool) -> Self {
    //     use crate::translations::types::language::Language;
    //     use splines::{Interpolation, Key};
    //     use std::io::Read;
    //
    //     let get_rand = |delta: f32| {
    //         let mut f = std::fs::File::open("/dev/urandom").unwrap();
    //         let mut buf = [0u8; 1];
    //         f.read_exact(&mut buf).unwrap();
    //         let x = buf[0];
    //         x as f32 / 255.0 * 2.0 * delta - delta
    //     };
    //
    //     let mut chart = TrafficChart::new(style, Language::default(), DataUnit::default());
    //     chart.thumbnail = thumbnail;
    //
    //     chart.ticks = 5 * 60 - 2;
    //     let x_range = chart.ticks - 30..chart.ticks;
    //
    //     let in_base = 35_000.0;
    //     let in_delta = 9_000.0;
    //     let out_base = -15_000.0;
    //     let out_delta = 5_000.0;
    //
    //     chart.in_bytes.spline = Spline::from_vec(
    //         x_range
    //             .clone()
    //             .map(|x| {
    //                 Key::new(
    //                     x as f32,
    //                     in_base + get_rand(in_delta),
    //                     Interpolation::Cosine,
    //                 )
    //             })
    //             .collect(),
    //     );
    //     chart.out_bytes.spline = Spline::from_vec(
    //         x_range
    //             .map(|x| {
    //                 Key::new(
    //                     x as f32,
    //                     out_base + get_rand(out_delta),
    //                     Interpolation::Cosine,
    //                 )
    //             })
    //             .collect(),
    //     );
    //     chart.min_bytes = chart.out_bytes.get_min();
    //     chart.max_bytes = chart.in_bytes.get_max();
    //     chart
    // }
}

impl Chart<Message> for TrafficChart {
    type State = ();

    fn build_chart<DB: DrawingBackend>(
        &self,
        _state: &Self::State,
        mut chart_builder: ChartBuilder<DB>,
    ) {
        if self.ticks < 1 {
            return;
        }

        self.set_margins_and_label_areas(&mut chart_builder);

        let x_axis_range = self.x_axis_range();
        let x_axis_start = x_axis_range.start;
        let x_axis_end = x_axis_range.end;
        let y_axis_range = self.y_axis_range();

        let x_labels = if self.thumbnail || !self.is_live_capture {
            0
        } else if self.ticks == 1 {
            // if we have only one tick, we need to add a second point to draw the area
            2
        } else {
            self.ticks as usize
        };
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let y_labels = if self.thumbnail {
            0
        } else {
            1 + (y_axis_range.end - y_axis_range.start) as usize
        };

        let Ok(mut chart) = chart_builder
            .build_cartesian_2d(x_axis_range, y_axis_range)
            .log_err(location!())
        else {
            return;
        };

        let ext = self.style.get_extension();
        let alpha = ext.alpha_chart_badge;
        let buttons_color = to_rgba_color(ext.buttons_color);

        // chart mesh
        let _ = chart
            .configure_mesh()
            .axis_style(buttons_color)
            .bold_line_style(buttons_color.mix(alpha.into()))
            .light_line_style(buttons_color.mix(0.0))
            .max_light_lines(0)
            .label_style(self.font(12.5))
            .y_labels(min(5, y_labels))
            .y_label_formatter(
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                &|amount| self.data_unit.formatted_string(amount.abs() as u128),
            )
            .x_labels(min(6, x_labels))
            .x_label_formatter(
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                &|seconds| get_formatted_num_seconds(seconds.abs() as u128),
            )
            .draw()
            .log_err(location!());

        // draw incoming and outgoing series
        for direction in [TrafficDirection::Incoming, TrafficDirection::Outgoing] {
            let area_series = self.area_series(direction);
            let label = self.series_label(direction);
            let legend_style = self.series_color(direction).filled();
            let Ok(data_series) = chart.draw_series(area_series).log_err(location!()) else {
                return;
            };
            data_series
                .label(label)
                .legend(move |(x, y)| Rectangle::new([(x, y - 5), (x + 25, y + 5)], legend_style));
        }
        // draw x axis to hide zeroed values
        let _ = chart
            .draw_series(LineSeries::new(
                [(x_axis_start, 0.0), (x_axis_end, 0.0)],
                ShapeStyle::from(&buttons_color).stroke_width(CHARTS_LINE_BORDER),
            ))
            .log_err(location!());

        // chart legend
        if !self.thumbnail {
            let _ = chart
                .configure_series_labels()
                .position(SeriesLabelPosition::UpperRight)
                .background_style(buttons_color.mix(alpha.into()))
                .border_style(buttons_color.stroke_width(CHARTS_LINE_BORDER * 2))
                .label_font(self.font(13.5))
                .draw()
                .log_err(location!());
        }
    }
}

#[cfg(test)]
mod tests {
    use splines::{Interpolation, Key, Spline};

    use crate::chart::types::traffic_chart::{MAX_OFFLINE_GAP_POINTS, sample_spline};
    use crate::networking::types::data_representation::DataUnit;
    use crate::{Language, StyleType, TrafficChart};

    #[test]
    fn test_offline_gap_points_are_capped() {
        let mut chart = TrafficChart::new(StyleType::default(), Language::EN, DataUnit::Bytes);

        // a gap shorter than the cap is represented one point per second
        chart.push_offline_gap_to_splines(10);
        assert_eq!(chart.ticks, 10);
        assert_eq!(chart.in_bytes.all_time.len(), 10);
        chart.push_offline_gap_to_splines(28_800);
        assert_eq!(chart.ticks, 10 + 28_800);
        assert_eq!(chart.in_bytes.all_time.len(), 10 + 28_800);

        // the points stored stay bounded, so the GUI is not stalled
        chart.push_offline_gap_to_splines(1_000_000_000);
        let max_len = 10 + 28_800 + MAX_OFFLINE_GAP_POINTS as usize;
        assert_eq!(chart.ticks, 10 + 28_800 + 1_000_000_000);
        assert!(chart.in_bytes.all_time.len() <= max_len);
    }

    #[test]
    fn test_spline_samples() {
        let vec = vec![
            (0, -500),
            (1, -1000),
            (2, -1000),
            (3, -1000),
            (4, -1000),
            (5, -1000),
            (6, -1000),
            (7, -1000),
            (8, -1000),
            (9, -1000),
            (10, -1000),
            (11, -1000),
            (12, -1000),
            (13, -1000),
            (14, -1000),
            (15, -1000),
            (16, -1000),
            (17, -1000),
            (18, -1000),
            (19, -1000),
            (20, -1000),
            (21, -1000),
            (22, -1000),
            (23, -1000),
            (24, -1000),
            (25, -1000),
            (26, -1000),
            (27, -1000),
            (28, -1000),
        ];
        let spline = Spline::from_vec(
            vec.iter()
                .map(|&(x, y)| Key::new(x as f32, y as f32, Interpolation::Cosine))
                .collect::<Vec<Key<f32, f32>>>(),
        );

        let eps = 0.001;

        let pts = spline.len() * 10;
        let samples = sample_spline(&spline, 1.0);
        assert_eq!(samples.len(), pts);

        let delta = samples[1].0 - samples[0].0;

        assert_eq!(samples[0].0, 0.0);
        assert_eq!(samples[0].1, -500.0);
        for i in 0..pts - 1 {
            assert_eq!(
                (samples[i + 1].0 * 10_000.0 - samples[i].0 * 10_000.0).round() / 10_000.0,
                (delta * 10_000.0).round() / 10_000.0
            );
            assert!(samples[i].1 <= -500.0);
            assert!(samples[i].1 >= -1000.0 - eps);
            assert!(samples[i + 1].1 < samples[i].1 + eps);
        }
        assert_eq!(samples[pts - 1].0, 28.0);
        assert_eq!(samples[pts - 1].1, -1000.0);
    }
}

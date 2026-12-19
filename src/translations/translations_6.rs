#![allow(clippy::match_same_arms)]

use crate::translations::types::language::Language;

pub fn latency_translation(language: Language) -> &'static str {
    match language {
        Language::EN => "Latency",
        Language::IT => "Latenza",
        Language::ZH => "延迟",
        Language::ZH_TW => "延遲",
        Language::RU => "Задержка",
        Language::SQ => "Latenca",
        Language::FR => "Latence",
        Language::ES => "Latencia",
        Language::VI => "Độ trễ",
        // Language::AR => "زمن الاستجابة",
        Language::ID => "Latensi",
        Language::SI => "ගුප්තතාව",
        Language::PL => "Opóźnienie",
        Language::UZ => "Kechikish",
        Language::KO => "지연 시간",
        Language::TR => "Gecikme",
        Language::HU => "Késleltetés",
        Language::PT => "Latência",
        _ => "Latency",
    }
}

pub fn ipfix_exporter_translation(language: Language) -> &'static str {
    match language {
        Language::EN => "IPFIX exporter",
        Language::IT => "Esportatore IPFIX",
        Language::ZH => "IPFIX 导出器",
        Language::ZH_TW => "IPFIX 匯出器",
        Language::RU => "Экспортёр IPFIX",
        Language::SQ => "IPFIX-eksportuesi",
        Language::FR => "Exportateur IPFIX",
        Language::ES => "Exportador IPFIX",
        Language::VI => "Bộ xuất IPFIX",
        // Language::AR => "مُصدِّر IPFIX",
        Language::ID => "Pengekspor IPFIX",
        Language::SI => "IPFIX නිර්යාතකය",
        Language::PL => "Eksporter IPFIX",
        Language::UZ => "IPFIX eksportyori",
        Language::KO => "IPFIX 익스포터",
        Language::TR => "IPFIX dışa aktarıcı",
        Language::HU => "IPFIX exportáló",
        Language::PT => "Exportador IPFIX",
        _ => "IPFIX exporter",
    }
}

pub fn ipfix_collector_translation(language: Language) -> &'static str {
    match language {
        Language::EN => "IPFIX collector",
        Language::IT => "Collettore IPFIX",
        Language::ZH => "IPFIX 收集器",
        Language::ZH_TW => "IPFIX 收集器",
        Language::RU => "Коллектор IPFIX",
        Language::SQ => "IPFIX-koleksionuesi",
        Language::FR => "Collecteur IPFIX",
        Language::ES => "Colector IPFIX",
        Language::VI => "Bộ thu thập IPFIX",
        // Language::AR => "مُجمِّع IPFIX",
        Language::ID => "Pengumpul IPFIX",
        Language::SI => "IPFIX සංග්‍රාහකය",
        Language::PL => "Kolektor IPFIX",
        Language::UZ => "IPFIX kollektori",
        Language::KO => "IPFIX 컬렉터",
        Language::TR => "IPFIX toplayıcı",
        Language::HU => "IPFIX gyűjtő",
        Language::PT => "Coletor IPFIX",
        _ => "IPFIX collector",
    }
}

pub fn waiting_ipfix_connections_translation(language: Language) -> &'static str {
    match language {
        Language::EN => "No traffic has been observed yet. Waiting for IPFIX flows...",
        Language::IT => "Nessun tipo di traffico è stato osservato finora. Attendo flussi IPFIX...",
        Language::ZH => "尚未观察到任何流量。正在等待 IPFIX 流...",
        Language::ZH_TW => "尚未觀察到任何流量。正在等待 IPFIX 流量...",
        Language::RU => "Пока трафик не наблюдался. Ожидание потоков IPFIX...",
        Language::SQ => "Nuk po vërehet ndonjë trafik. Në pritje të flukseve IPFIX...",
        Language::FR => "Aucun trafic n'a encore été observé. En attente de flux IPFIX...",
        Language::ES => "Aún no se ha observado tráfico. Esperando flujos IPFIX...",
        Language::VI => "Chưa ghi nhận lưu lượng nào. Hiện đang chờ các luồng IPFIX...",
        // Language::AR => "لم تُرصد أي حركة مرور بعد. في انتظار تدفقات IPFIX...",
        Language::ID => "Belum ada lalu lintas yang teramati. Menunggu aliran IPFIX...",
        Language::SI => "තවමත් කිසිදු ගමනාගමනයක් නිරීක්‍ෂණය නොවිණි. IPFIX ප්‍රවාහ සඳහා රැඳෙමින්...",
        Language::PL => {
            "Nie zaobserwowano jeszcze żadnego ruchu. Oczekiwanie na przepływy IPFIX..."
        }
        Language::UZ => "Hozircha trafik kuzatilmadi. IPFIX oqimlari kutilmoqda...",
        Language::KO => "아직 관측된 트래픽이 없습니다. IPFIX 플로우를 기다리는 중...",
        Language::TR => "Henüz trafik gözlemlenmedi. IPFIX akışları bekleniyor...",
        Language::HU => "Nem észleltünk még forgalmat. Várakozás IPFIX folyamokra...",
        Language::PT => "Ainda não foi observado nenhum tráfego. Aguardando fluxos IPFIX...",
        _ => "No traffic has been observed yet. Waiting for IPFIX flows...",
    }
}

pub fn invalid_ipfix_received_translation(language: Language) -> &'static str {
    match language {
        Language::EN => "Incoming traffic isn't decodable as IPFIX...",
        Language::IT => "Il traffico in entrata non è decodificabile come IPFIX...",
        Language::ZH => "传入的流量无法解码为 IPFIX...",
        Language::ZH_TW => "傳入的流量無法解碼為 IPFIX...",
        Language::RU => "Входящий трафик невозможно декодировать как IPFIX...",
        Language::SQ => "Trafiku në hyrje nuk mund të deshifrohet si IPFIX...",
        Language::FR => "Le trafic entrant ne peut pas être décodé au format IPFIX...",
        Language::ES => "El tráfico entrante no se puede decodificar como IPFIX...",
        Language::VI => "Lưu lượng truy cập đến không thể giải mã dưới dạng IPFIX...",
        // Language::AR => "يتعذر فك ترميز حركة المرور الواردة بصيغة IPFIX...",
        Language::ID => "Lalu lintas masuk tidak dapat diuraikan sebagai IPFIX...",
        Language::SI => "එන ගමනාගමනය IPFIX ලෙස විකේතනයට නොහැකිය...",
        Language::PL => "Nie można zdekodować ruchu przychodzącego jako IPFIX...",
        Language::UZ => "Kiruvchi trafikni IPFIX sifatida dekodlab bo'lmayapti...",
        Language::KO => "수신 트래픽을 IPFIX로 디코딩할 수 없습니다...",
        Language::TR => "Gelen trafik IPFIX olarak çözümlenemiyor...",
        Language::HU => "A beérkező forgalom nem dekódolható IPFIX-ként...",
        Language::PT => "O tráfego recebido não pode ser decodificado como IPFIX...",
        _ => "Incoming traffic isn't decodable as IPFIX...",
    }
}

pub fn make_sure_valid_ipfix_translation(language: Language) -> &'static str {
    match language {
        Language::EN => "Make sure the exporter is sending valid IPFIX flows to this collector.",
        Language::IT => {
            "Assicurati che l'esportatore stia inviando flussi IPFIX validi a questo collettore."
        }
        Language::ZH => "请确保导出器正在向此收集器发送有效的 IPFIX 流。",
        Language::ZH_TW => "請確保匯出器正在向此收集器傳送有效的 IPFIX 流量。",
        Language::RU => {
            "Убедитесь, что экспортёр отправляет корректные потоки IPFIX на этот коллектор."
        }
        Language::SQ => {
            "Sigurohuni që eksportuesi të dërgojë flukse të sakta IPFIX te koleksionuesi."
        }
        Language::FR => "Vérifiez que l'exportateur envoie des flux IPFIX valides à ce collecteur.",
        Language::ES => {
            "Asegúrese de que el exportador esté enviando flujos IPFIX válidos a este colector."
        }
        Language::VI => {
            "Đảm bảo bên xuất dữ liệu đang gửi các luồng IPFIX hợp lệ tới bộ thu thập này."
        }
        // Language::AR => "تأكد من أن المُصدِّر يرسل تدفقات IPFIX صالحة إلى هذا المُجمِّع.",
        Language::ID => "Pastikan pengekspor mengirim aliran IPFIX yang valid ke pengumpul ini.",
        Language::SI => "නිර්යාතකය මෙම සංග්‍රාහකය වෙත වලංගු IPFIX ප්‍රවාහ යවන බවට වග බලා ගන්න.",
        Language::PL => {
            "Upewnij się, że eksporter wysyła do tego kolektora prawidłowe przepływy IPFIX."
        }
        Language::UZ => {
            "Eksportyor ushbu kollektorga to'g'ri IPFIX oqimlarini yuborayotganiga ishonch hosil qiling."
        }
        Language::KO => "익스포터가 이 컬렉터로 유효한 IPFIX 플로우를 보내는지 확인하세요.",
        Language::TR => {
            "Dışa aktarıcının bu toplayıcıya geçerli IPFIX akışları gönderdiğinden emin ol."
        }
        Language::HU => "Biztosítsd, hogy az exportáló érvényes IPFIX folyamokat küld a gyűjtőnek.",
        Language::PT => "Verifique se o exportador envia fluxos IPFIX válidos para este coletor.",
        _ => "Make sure the exporter is sending valid IPFIX flows to this collector.",
    }
}

pub fn ipfix_nothing_received_translation(language: Language) -> &'static str {
    match language {
        Language::EN => {
            "Nothing has reached this collector yet: also check that no firewall is blocking incoming UDP traffic on its port."
        }
        _ => {
            "Nothing has reached this collector yet: also check that no firewall is blocking incoming UDP traffic on its port."
        }
    }
}

pub fn ipfix_no_flows_yet_translation(language: Language) -> &'static str {
    match language {
        Language::EN => {
            "IPFIX messages are being received, but no flow could be decoded yet. Waiting for the exporter's templates..."
        }
        _ => {
            "IPFIX messages are being received, but no flow could be decoded yet. Waiting for the exporter's templates..."
        }
    }
}

pub fn disable_update_checks_translation(language: Language) -> &'static str {
    match language {
        Language::EN => "Disable update checks",
        Language::IT => "Disattiva il controllo degli aggiornamenti",
        Language::ZH => "禁用更新检查",
        Language::ZH_TW => "停用更新檢查",
        Language::RU => "Отключить проверку обновлений",
        Language::SQ => "Çaktivizoj kontrollin e përditësimeve",
        Language::FR => "Désactiver la recherche de mises à jour",
        Language::ES => "Desactivar comprobación de actualizaciones",
        Language::VI => "Ngừng kiểm tra bản cập nhật mới",
        // Language::AR => "تعطيل التحقق من وجود تحديثات",
        Language::ID => "Nonaktifkan pemeriksaan pembaruan",
        Language::SI => "යාවත්කාල පරීක්‍ෂා අබල කරන්න",
        Language::PL => "Wyłącz sprawdzanie aktualizacji",
        Language::UZ => "Yangilanishlarni tekshirishni o'chirish",
        Language::KO => "업데이트 확인 비활성화",
        Language::TR => "Güncelleme denetimlerini devre dışı bırak",
        Language::HU => "Frissítési ellenőrzések kikapcsolása",
        Language::PT => "Desativar a verificação de atualizações",
        _ => "Disable update checks",
    }
}

pub fn notify_on_updates_translation(language: Language) -> &'static str {
    match language {
        Language::EN => "Notify when updates are available",
        Language::IT => "Avvisami quando sono disponibili aggiornamenti",
        Language::ZH => "有可用更新时通知我",
        Language::ZH_TW => "有可用更新時通知我",
        Language::RU => "Уведомлять о доступных обновлениях",
        Language::SQ => "Njoftoj kur ka përditësime",
        Language::FR => "M'avertir lorsque des mises à jour sont disponibles",
        Language::ES => "Notificarme cuando haya actualizaciones disponibles",
        Language::VI => "Thông báo khi có bản cập nhật mới",
        // Language::AR => "إشعاري عند توفر تحديثات",
        Language::ID => "Beri tahu saat pembaruan tersedia",
        Language::SI => "යාවත්කාල තිබෙන විට දන්වන්න",
        Language::PL => "Powiadamiaj o dostępnych aktualizacjach",
        Language::UZ => "Yangilanish chiqqanda xabardor qilish",
        Language::KO => "업데이트가 있을 때 알림",
        Language::TR => "Güncelleme olduğunda bildir",
        Language::HU => "Értesítés megjelenő frissítésekről",
        Language::PT => "Notificar quando houver atualizações disponíveis",
        _ => "Notify when updates are available",
    }
}

pub fn update_status_translation(language: Language) -> &'static str {
    match language {
        Language::EN => "Update status",
        Language::IT => "Stato degli aggiornamenti",
        Language::ZH => "更新状态",
        Language::ZH_TW => "更新狀態",
        Language::RU => "Статус обновлений",
        Language::SQ => "Statusi i përditësimeve",
        Language::FR => "État des mises à jour",
        Language::ES => "Estado de las actualizaciones",
        Language::VI => "Cập nhật trạng thái",
        // Language::AR => "حالة التحديث",
        Language::ID => "Status pembaruan",
        Language::SI => "යාවත්කාල තත්‍වය",
        Language::PL => "Stan aktualizacji",
        Language::UZ => "Yangilanish holati",
        Language::KO => "업데이트 상태",
        Language::TR => "Güncelleme durumu",
        Language::HU => "Frissítési státusz",
        Language::PT => "Estado das atualizações",
        _ => "Update status",
    }
}

pub fn up_to_date_translation(language: Language) -> &'static str {
    match language {
        Language::EN => "You are up to date!",
        Language::IT => "Sei aggiornato!",
        Language::ZH => "您已是最新版本！",
        Language::ZH_TW => "您已是最新版本！",
        Language::RU => "У вас актуальная версия!",
        Language::SQ => "Keni versionin e fundit!",
        Language::FR => "Vous êtes à jour !",
        Language::ES => "¡Estás al día!",
        Language::VI => "Bạn đang dùng phiên bản mới nhất!",
        // Language::AR => "أنت تستخدم أحدث إصدار!",
        Language::ID => "Anda sudah menggunakan versi terbaru!",
        Language::SI => "ඔබ යාවත්කාලීනයි!",
        Language::PL => "Masz najnowszą wersję!",
        Language::UZ => "Dasturingiz so'nggi versiyada!",
        Language::KO => "최신 버전입니다!",
        Language::TR => "En son sürümü kullanıyorsun!",
        Language::HU => "Naprakész",
        Language::PT => "Tudo atualizado!",
        _ => "You are up to date!",
    }
}

pub fn expanded_view_translation(language: Language) -> &'static str {
    match language {
        Language::EN => "Expanded view",
        Language::IT => "Vista espansa",
        Language::ZH => "展开视图",
        Language::ZH_TW => "展開檢視",
        Language::RU => "Расширенный вид",
        Language::SQ => "Dritare e zgjeruar",
        Language::FR => "Vue développée",
        Language::ES => "Vista expandida",
        Language::VI => "Chế độ xem mở rộng",
        // Language::AR => "العرض الموسع",
        Language::ID => "Tampilan diperluas",
        Language::SI => "විහිදි දැක්ම",
        Language::PL => "Widok rozszerzony",
        Language::UZ => "Kengaytirilgan ko'rinish",
        Language::KO => "확장 보기",
        Language::TR => "Genişletilmiş görünüm",
        Language::HU => "Kibővített nézet",
        Language::PT => "Visão expandida",
        _ => "Expanded view",
    }
}

pub fn totals_translation(language: Language) -> &'static str {
    match language {
        Language::EN => "Totals",
        Language::IT | Language::SQ => "Totali",
        Language::ZH => "总计",
        Language::ZH_TW => "總計",
        Language::RU => "Итого",
        Language::FR => "Totaux",
        Language::ES => "Totales",
        Language::VI => "Tổng cộng",
        // Language::AR => "الإجماليات",
        Language::ID => "Total",
        Language::SI => "මුළු",
        Language::PL => "Łącznie",
        Language::UZ => "Jami",
        Language::KO => "총계",
        Language::TR => "Toplamlar",
        Language::HU => "Összes eddigi",
        Language::PT => "Totais",
        _ => "Totals",
    }
}

pub fn current_rates_translation(language: Language) -> &'static str {
    match language {
        Language::EN => "Current rates",
        Language::IT => "Intensità attuale",
        Language::ZH => "当前速率",
        Language::ZH_TW => "目前速率",
        Language::RU => "Текущие скорости",
        Language::SQ => "Intensiteti aktual",
        Language::FR => "Débits actuels",
        Language::ES => "Tasas actuales",
        Language::VI => "Mức phí hiện tại",
        // Language::AR => "معدلات النقل الحالية",
        Language::ID => "Laju saat ini",
        Language::SI => "වත්මන් අනුපාත",
        Language::PL => "Bieżące prędkości",
        Language::UZ => "Joriy tezlik",
        Language::KO => "현재 속도",
        Language::TR => "Anlık hızlar",
        Language::HU => "Élő forgalom",
        Language::PT => "Taxas atuais",
        _ => "Current rates",
    }
}

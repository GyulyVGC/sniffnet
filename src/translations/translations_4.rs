#![allow(clippy::match_same_arms, clippy::match_wildcard_for_single_variants)]

use crate::translations::types::language::Language;

pub fn reserved_address_translation(language: Language, info: &str) -> String {
    match language {
        Language::EN => format!("Reserved address ({info})"),
        Language::CS => format!("Rezervovaná adresa ({info})"),
        // Language::FA => format!("آدرس رزرو شده ({info})"),
        Language::IT => format!("Indirizzo riservato ({info})"),
        Language::JA => format!("予約済みアドレス ({info})"),
        Language::PT => format!("Endereço reservado ({info})"),
        Language::UK => format!("Зарезервована адреса ({info})"),
        Language::ZH => format!("预留地址 ({info})"),
        Language::ZH_TW => format!("保留的網路位址 ({info})"),
        Language::FR => format!("Adresse réservée ({info})"),
        Language::NL => format!("Gereserveerd adres ({info})"),
        Language::ES => format!("Dirección reservada ({info})"),
        Language::RO => format!("Adresă rezervată ({info})"),
        Language::DE => format!("Reservierte Adresse ({info})"),
        Language::UZ => format!("Rezervlangan manzil ({info})"),
        Language::ID => format!("Alamat disimpan ({info})"),
        Language::EL => format!("Δεσμευμένη διεύθυνση ({info})"),
        Language::VI => format!("Địa chỉ dự trữ ({info})"),
        Language::TR => format!("Rezerve edilmiş adres ({info})"),
        Language::SQ => format!("Adresa e rezervuar ({info})"),
        Language::SV => format!("Reserverad adress ({info})"),
        Language::HU => format!("Foglalt cím ({info})"),
        Language::SI => format!("වෙන්කළ ලිපිනය ({info})"),
        Language::RU => format!("Зарезервированный адрес ({info})"),
        // Language::AR => format!("عنوان محجوز ({info})"),
        Language::PL => format!("Adres zarezerwowany ({info})"),
        Language::KO => format!("예약된 주소 ({info})"),
        _ => format!("Reserved address ({info})"),
    }
}

// pub fn share_feedback_translation(language: Language) -> &'static str {
//     match language {
//         Language::EN => "Share your feedback",
//         Language::CS => "Sdílejte své hodnocení",
//         // Language::FA => "اشتراک‌گذاری بازخورد",
//         Language::IT => "Condividi il tuo feedback",
//         Language::JA => "フィードバックを共有",
//         Language::ZH => "分享您的反馈",
//         Language::ZH_TW => "分享您的意見回饋",
//         Language::FR => "Partagez vos commentaires",
//         Language::NL => "Deel uw feedback",
//         Language::ES => "Comparte tus comentarios",
//         Language::RO => "Împărtășiți feedback-ul dvs",
//         Language::DE => "Feedback geben",
//         Language::UZ => "Fikr-mulohazalaringizni ulashing",
//         Language::ID => "Berikan masukanmu",
//         Language::EL => "Μοιραστείτε τα σχόλιά σας",
//         Language::VI => "Chia sẻ phản hồi của bạn",
//         Language::TR => "Geri bildirimlerinizi paylaşın",
//         Language::UK => "Надіслати відгук",
//         Language::SQ => "Jepni mendimin tuaj",
//         Language::SV => "Dela din feedback",
//         Language::HU => "Visszajelzés megosztása",
//         Language::SI => "ඔබේ අදහස් ලබා දෙන්න",
//         Language::RU => "Оставить отзыв",
//         Language::AR => "شارك ملاحظاتك",
//         _ => "Share your feedback",
//     }
// }

// refers to bytes or packets excluded because of the filters
// pub fn excluded_translation(language: Language) -> &'static str {
//     match language {
//         Language::EN => "Excluded",
//         Language::CS => "Vyloučeno",
//         Language::FA => "حذف‌شده",
//         Language::IT => "Esclusi",
//         Language::JA => "除外",
//         Language::ZH => "已被过滤",
//         Language::UZ => "Chiqarib tashlangan",
//         Language::ZH_TW => "已排除",
//         Language::FR => "Exclus",
//         Language::NL => "Uitgesloten",
//         Language::DE => "Herausgefiltert",
//         Language::EL => "Εξαιρούμενα",
//         Language::RO => "Excluși",
//         Language::ID => "Kecuali",
//         Language::ES => "Excluidos",
//         Language::VI => "Loại trừ",
//         Language::SQ => "Përjashtimet",
//         Language::TR => "Hariç tutulan",
//         Language::HU => "Kizárva",
//         Language::RU => "Исключено",
//         Language::AR => "مستبعد",
//         _ => "Excluded",
//     }
// }

pub fn capture_file_translation(language: Language) -> &'static str {
    match language {
        Language::EN => "Capture file",
        Language::CS => "Soubor zachycení",
        // Language::FA => "فایل ضبط",
        Language::IT => "File di cattura",
        Language::FR => "Fichier de capture",
        Language::JA => "キャプチャファイル",
        Language::ZH => "捕获文件",
        Language::NL => "Capture bestand",
        Language::DE => "Aufzeichnungsdatei",
        Language::UZ => "Tahlil faylini",
        Language::EL => "Αρχείο καταγραφής",
        Language::RO => "Fișierul de captură",
        Language::ZH_TW => "擷取文件",
        Language::ID => "File tangkapan",
        Language::ES => "Archivo de captura",
        Language::VI => "Bắt tệp tin",
        Language::TR => "Yakalama dosyası",
        Language::UK => "Захопити файл",
        Language::SQ => "Skedari arkivor",
        Language::SV => "Inspelningsfil",
        Language::HU => "Adatforgalmi fájl",
        Language::SI => "ග්‍රහණ ගොනුව",
        Language::RU => "Файл захвата",
        // Language::AR => "ملف الالتقاط",
        Language::PL => "Plik przechwytywania",
        Language::KO => "캡처 파일",
        Language::PT => "Arquivo de captura",
        _ => "Capture file",
    }
}

pub fn select_file_translation(language: Language) -> &'static str {
    match language {
        Language::EN => "Select file",
        Language::CS => "Výběr souboru",
        // Language::FA => "انتخاب فایل",
        Language::IT => "Seleziona file",
        Language::FR => "Sélectionner fichier",
        Language::JA => "ファイルを選択",
        Language::ZH => "选择文件",
        Language::NL => "Selecteer bestand",
        Language::ES => "Seleccionar archivo",
        Language::RO => "Selectează fișierul",
        Language::DE => "Datei auswählen",
        Language::UZ => "Faylini tanlang",
        Language::ID => "Pilih file",
        Language::ZH_TW => "選擇文件",
        Language::EL => "Επιλογή αρχείου",
        Language::VI => "Chọn tệp",
        Language::TR => "Dosya seç",
        Language::UK => "Обрати файл",
        Language::SQ => "Përzgjidhni skedarin",
        Language::SV => "Välj fil",
        Language::HU => "Fájl kiválasztása",
        Language::SI => "ගොනුව තෝරන්න",
        Language::RU => "Выбрать файл",
        // Language::AR => "اختيار ملف",
        Language::PL => "Wybierz plik",
        Language::KO => "파일 선택",
        Language::PT => "Selecionar arquivo",
        _ => "Select file",
    }
}

#[allow(clippy::too_many_lines)]
pub fn reading_from_pcap_translation(language: Language) -> &'static str {
    match language {
        Language::EN => {
            "Reading packets from file...\n\n\
                                 Are you sure the file you selected isn't empty?"
        }
        Language::KO => {
            "파일에서 패킷을 읽는 중...\n\n\
                                 선택한 파일이 비어 있지 않은지 확인하셨나요?"
        }
        Language::CS => {
            "Čtení paketů ze souuboru...\n\n\
                                 Jste si jistý že vybraný soubor není prázdný?"
        }
        //  Language::FA => {
        //     "در حال خواندن بسته‌ها از فایل...\n\n\
        //      مطمئن هستید فایلی که انتخاب کرده‌اید خالی نیست؟"
        // }
        Language::IT => {
            "Lettura pacchetti da file...\n\n\
                                Sei sicuro che il file che hai selezionato non sia vuoto?"
        }
        Language::FR => {
            "Lecture des paquets depuis le fichier...\n\n\
                                 Êtes-vous sûr que le fichier sélectionné n'est pas vide?"
        }
        Language::JA => {
            "ファイルからパケットを読み込み中...\n\n\
                                 選択したファイルが空でないことを確認しましたか？"
        }
        Language::ZH => {
            "从文件中读取数据包...\n\n\
                                您确定选中的文件不是空的吗?"
        }
        Language::NL => {
            "Pakketten lezen uit bestand...\n\n\
                                 Weet je zeker dat het geselecteerde bestand niet leeg is?"
        }
        Language::ES => {
            "Leyendo paquetes desde el archivo...\n\n\
                                ¿Seguro que el archivo seleccionado no está vacío?"
        }
        Language::RO => {
            "Citirea pachetelor din fișier...\n\n\
                                 Ești sigur că fișierul selectat nu este gol?"
        }
        Language::DE => {
            "Pakete aus Datei laden... \n\n\
                                Bist du sicher, dass die gewählte Datei nicht leer ist?"
        }
        Language::UZ => {
            "Faylni o'qish...\n\n\
                                Fayl bo'sh emasligiga aminmisiz?"
        }
        Language::ID => {
            "Membaca paket dari berkas...\n\n\
                                Apa kamu yakin berkasnya tidak kosong?"
        }
        Language::ZH_TW => {
            "從檔案讀取資料包...\n\n\
                                您確定您選擇的檔案不是空的嗎？"
        }
        Language::EL => {
            "Ανάγνωση πακέτων από αρχείο...\n\n\
                                 Είστε βέβαιοι ότι το επιλεγμένο αρχείο δεν είναι κενό;"
        }
        Language::VI => {
            "Đang đọc gói tin từ tệp...\n\n\
                                 Bạn có chắc tệp tin đã chọn không bị trống?"
        }
        Language::TR => {
            "Paketler dosyadan okunuyor...\n\n\
                                 Seçilen dosyanın boş olmadığından emin misiniz?"
        }
        Language::UK => {
            "Читання пакетів із файлу...\n\n\
                                 Ви впевнені, що вибраний файл не порожній?"
        }
        Language::SQ => {
            "Lexon paketat nga skedari...\n\n\
                                 Jeni të sigurt që skedari i përzgjedhur nuk është bosh?"
        }
        Language::SV => {
            "Läser paket från fil...\n\n\
                                Är du säker på att filen du valde inte är tom?"
        }
        Language::HU => {
            "Csomagok olvasása fájlból...\n\n\
                                Biztos, hogy a kiválasztott fájl nem üres?"
        }
        Language::SI => {
            "ගොනුවෙන් පැකට් කියවමින්...\n\n\
                                ඔබ තේරූ ගොනුව හිස් නොවන බව විශ්වාසද?"
        }
        Language::RU => {
            "Чтение пакетов из файла...\n\n\
                                 Вы уверены, что выбранный файл не пуст?"
        }
        // Language::AR => {
        //     "جارٍ قراءة الحزم من الملف...\n\n\
        //                          هل أنت متأكد من أن الملف الذي حددته ليس فارغًا؟"
        // }
        Language::PL => {
            "Odczytywanie pakietów z pliku...\n\n\
                                Upewnij się, że wybrany plik nie jest pusty."
        }
        Language::PT => {
            "Leitura de pacotes do arquivo...\n\n\
                                Verifique se o arquivo selecionado não está vazio."
        }
        _ => {
            "Reading packets from file...\n\n\
                                Are you sure the file you selected isn't empty?"
        }
    }
}

pub fn data_exceeded_translation(language: Language) -> &'static str {
    match language {
        Language::EN => "Data threshold exceeded",
        Language::CS => "Překročen limit dat",
        // Language::FA => "محدودیت داده فراتر رفت",
        Language::IT => "Soglia di dati superata",
        Language::FR => "Seuil de données dépassé",
        Language::JA => "データの閾値を超えました",
        Language::ZH => "已超出数据阈值",
        Language::ZH_TW => "已超出數據閾值",
        Language::NL => "Gegevenslimiet overschreden",
        Language::ES => "Umbral de datos superado",
        Language::RO => "Limita de date depășită",
        Language::DE => "Daten-Grenzwert überschritten",
        Language::UZ => "Ma'lumotlar chegarasidan oshib ketdi",
        Language::ID => "Ambang batas data terlampaui",
        Language::EL => "Υπέρβαση ορίου δεδομένων",
        Language::VI => "Đã vượt ngưỡng dữ liệu",
        Language::TR => "Veri limiti aşıldı",
        Language::UK => "Перевищено ліміт даних",
        Language::SQ => "Kapërcej pragun e të dhënave",
        Language::SV => "Datagräns överskriden",
        Language::HU => "Adatküszöb túllépve",
        Language::SI => "දත්ත එළිපත් සීමාව ඉක්මවා ඇත",
        Language::RU => "Превышен лимит данных",
        // Language::AR => "تم تجاوز حد البيانات",
        Language::PL => "Przekroczono próg danych",
        Language::KO => "데이터 임계값 초과",
        Language::PT => "Limite de dados excedido",
        _ => "Data threshold exceeded",
    }
}

pub fn bits_exceeded_translation(language: Language) -> &'static str {
    match language {
        Language::EN => "Bits threshold exceeded",
        Language::CS => "Překročen limit bitů",
        // Language::FA => "محدودیت بیت فراتر رفت",
        Language::IT => "Soglia di bit superata",
        Language::FR => "Seuil de bits dépassé",
        Language::JA => "ビットの閾値を超えました",
        Language::ZH => "已超出比特阈值",
        Language::NL => "Bits limiet overschreden",
        Language::ES => "Umbral de bits superado",
        Language::RO => "Limita de biți depășită",
        Language::DE => "Bit-Grenzwert überschritten",
        Language::UZ => "Bitlar chegarasidan oshib ketdi",
        Language::ID => "Ambang batas bit terlampaui",
        Language::ZH_TW => "超出數據界限",
        Language::EL => "Υπέρβαση ορίου δυφίων",
        Language::VI => "Đã vượt ngưỡng bit",
        Language::TR => "Bit limiti aşıldı",
        Language::UK => "Перевищено ліміт бітів",
        Language::SQ => "U kapërcye pragu i bitëve",
        Language::SV => "Bitgräns överskriden",
        Language::HU => "Bitküszöb túllépve",
        Language::SI => "බිටු එළිපත් සීමාව ඉක්මවා ඇත",
        Language::RU => "Превышен лимит битов",
        // Language::AR => "تم تجاوز حد البتات",
        Language::PL => "Przekroczono próg bitów",
        Language::KO => "비트 임계값 초과",
        Language::PT => "Limite de bits excedido",
        _ => "Bits threshold exceeded",
    }
}

pub fn bits_translation(language: Language) -> &'static str {
    match language {
        Language::EN
        | Language::IT
        | Language::NL
        | Language::DE
        | Language::FR
        | Language::ID
        | Language::ES
        | Language::SV
        | Language::PT => "Bits",
        Language::CS => "Bity",
        // Language::FA => "بیت",
        Language::JA => "ビット",
        Language::ZH => "比特",
        Language::UZ => "Bitlar",
        Language::EL => "Δυφία",
        Language::RO => "Biți",
        Language::SQ => "Bitë",
        Language::ZH_TW => "位元",
        Language::VI | Language::TR => "Bit",
        Language::UK => "Біти",
        Language::HU => "Bitek",
        Language::SI => "බිටු",
        Language::RU => "Биты",
        // Language::AR => "بتات",
        Language::PL => "Bity",
        Language::KO => "비트",
        _ => "Bits",
    }
}

#[allow(dead_code)]
pub fn pause_translation(language: Language) -> &'static str {
    match language {
        Language::EN | Language::DE | Language::FR => "Pause",
        Language::CS => "Pauza",
        // Language::FA => "توقف",
        Language::IT | Language::ES | Language::SV => "Pausa",
        Language::JA => "一時停止",
        Language::ZH => "暂停",
        Language::NL => "Pauzeren",
        Language::RO => "Pauză",
        Language::SQ => "Pushoj",
        Language::UZ => "To'xtatish",
        Language::ID => "Dijeda",
        Language::ZH_TW => "暫停",
        Language::EL => "Παύση",
        Language::VI => "Tạm dừng",
        Language::TR => "Duraklat",
        Language::UK | Language::RU => "Пауза",
        Language::HU => "Szüneteltetés",
        Language::SI => "විරාමය",
        // Language::AR => "إيقاف مؤقت",
        Language::PL => "Wstrzymaj",
        Language::KO => "일시정지",
        Language::PT => "Pausar",
        _ => "Pause",
    }
}

#[allow(dead_code)]
pub fn resume_translation(language: Language) -> &'static str {
    match language {
        Language::EN => "Resume",
        Language::CS => "Obnovit",
        // Language::FA => "ادامه",
        Language::IT => "Riprendi",
        Language::FR => "Reprendre",
        Language::JA => "再開",
        Language::ZH => "恢复",
        Language::NL => "Hervatten",
        Language::ES => "Reanudar",
        Language::RO => "Continuă",
        Language::DE => "Fortsetzen",
        Language::UZ => "Davom ettirish",
        Language::ID => "Dilanjut",
        Language::ZH_TW => "繼續",
        Language::EL => "Συνέχεια",
        Language::VI => "Tiếp tục",
        Language::TR => "Devam et",
        Language::UK => "Продовжити",
        Language::SQ => "Rifilloj",
        Language::SV => "Återuppta",
        Language::HU => "Folytatás",
        Language::SI => "නැවතත්",
        Language::RU => "Продолжить",
        // Language::AR => "استئناف",
        Language::PL => "Wznów",
        Language::KO => "재개",
        Language::PT => "Retomar",
        _ => "Resume",
    }
}

use std::fmt;

use iced::widget::Svg;
use iced::widget::svg::Handle;
use serde::{Deserialize, Serialize};

use crate::StyleType;
use crate::countries::flags_pictures::{
    AL, CN, CZ, DE, ES, FI, FR, GB, GR, HU, ICONS_SIZE_BIG, ID, IT, JP, KR, LK, NL, PL, PT, RO, RU,
    SE, TR, TW, UA, UZ, VN,
};

/// This enum defines the available languages.
#[derive(PartialEq, Eq, Clone, Copy, Debug, Serialize, Deserialize, Hash, Default)]
pub enum Language {
    /// English.
    #[default]
    EN,
    /// Italian.
    IT,
    /// French.
    FR,
    /// Spanish.
    ES,
    /// Polish.
    PL,
    /// German,
    DE,
    /// Ukrainian
    UK,
    /// Simplified Chinese
    ZH,
    /// Traditional Chinese
    #[allow(non_camel_case_types)]
    ZH_TW,
    /// Romanian
    RO,
    /// Korean
    KO,
    /// Portuguese
    PT,
    /// Turkish
    TR,
    /// Russian
    RU,
    /// Greek
    EL,
    // /// Persian
    // FA,
    /// Albanian
    SQ,
    /// Swedish
    SV,
    /// Finnish
    FI,
    /// Japanese
    JA,
    /// Uzbek
    UZ,
    /// Vietnamese
    VI,
    /// Indonesian
    ID,
    /// Dutch
    NL,
    /// Czech
    CS,
    /// Hungarian
    HU,
    /// Sinhala
    SI,
    // /// Arabic
    // AR,
}

impl Language {
    pub const ALL: [Language; 26] = [
        Language::EN,
        Language::CS,
        Language::DE,
        Language::EL,
        Language::ES,
        Language::FI,
        Language::FR,
        Language::HU,
        Language::ID,
        Language::IT,
        Language::JA,
        Language::KO,
        Language::NL,
        Language::PL,
        Language::PT,
        Language::RO,
        Language::RU,
        Language::SI,
        Language::SQ,
        Language::SV,
        Language::TR,
        Language::UK,
        Language::UZ,
        Language::VI,
        Language::ZH,
        Language::ZH_TW,
    ];

    pub fn get_flag<'a>(self) -> Svg<'a, StyleType> {
        Svg::new(Handle::from_memory(Vec::from(match self {
            Language::ZH => CN,
            Language::ZH_TW => TW,
            Language::DE => DE,
            Language::ES => ES,
            Language::FR => FR,
            Language::EN => GB,
            Language::IT => IT,
            Language::KO => KR,
            Language::PL => PL,
            Language::PT => PT,
            Language::RO => RO,
            Language::RU => RU,
            Language::TR => TR,
            Language::UK => UA,
            Language::EL => GR,
            // Language::FA => IR,
            Language::SQ => AL,
            Language::SV => SE,
            Language::FI => FI,
            Language::JA => JP,
            Language::UZ => UZ,
            Language::VI => VN,
            Language::ID => ID,
            Language::NL => NL,
            Language::CS => CZ,
            Language::HU => HU,
            Language::SI => LK,
            // Language::AR => SA,
        })))
        .width(ICONS_SIZE_BIG)
    }

    pub fn is_up_to_date(self) -> bool {
        matches!(
            self,
            Language::EN
                | Language::IT
                | Language::ZH
                | Language::ZH_TW
                | Language::FR
                | Language::RU
                | Language::SQ
                | Language::VI
                | Language::ES
                | Language::ID
                | Language::UZ
                | Language::PL
                | Language::SI
                | Language::KO
                | Language::HU
                | Language::TR
                | Language::PT
        )
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let lang_str = match self {
            Language::EN => "English",
            Language::IT => "Italiano",
            Language::FR => "Français",
            Language::ES => "Español",
            Language::PL => "Polski",
            Language::DE => "Deutsch",
            Language::UK => "Українська",
            Language::ZH => "简体中文",
            Language::ZH_TW => "繁體中文",
            Language::RO => "Română",
            Language::KO => "한국어",
            Language::TR => "Türkçe",
            Language::RU => "Русский",
            Language::PT => "Português",
            Language::EL => "Ελληνικά",
            // Language::FA => "فارسی",
            Language::SQ => "Shqip",
            Language::SV => "Svenska",
            Language::FI => "Suomi",
            Language::JA => "日本語",
            Language::UZ => "O'zbekcha",
            Language::VI => "Tiếng Việt",
            Language::ID => "Bahasa Indonesia",
            Language::NL => "Nederlands",
            Language::CS => "Čeština",
            Language::HU => "Magyar",
            Language::SI => "සිංහල",
            // Language::AR => "العربية",
        };
        write!(f, "{self:?} - {lang_str}")
    }
}

#![allow(clippy::unreadable_literal)]

//! Dracula
//! Dark uses the base and bright ANSI colors from <https://github.com/dracula/visual-studio-code/blob/master/src/dracula.yml>.
//! Light uses Dracula.min Light and Light Darker from <https://github.com/AshGrowem/Dracula.min/blob/master/colors-used-table.md>.

use iced::color;

use crate::gui::styles::types::palette::Palette;
use crate::gui::styles::types::palette_extension::PaletteExtension;

pub static DRACULA_DARK_PALETTE: std::sync::LazyLock<Palette> = std::sync::LazyLock::new(|| {
    let header = color!(0xff92df);
    let text_header = color!(0x282a36);

    Palette {
        background: color!(0x282a36),
        accent: color!(0xbd93f9),
        header,
        footer: header,
        text_body: color!(0xf8f8f2),
        text_header,
        text_footer: text_header,
        gradient: color!(0xd6acff), // Bright purple
        incoming: color!(0xff79c6),
        outgoing: color!(0x8be9fd),
        danger: color!(0xff5555),
    }
});

pub static DRACULA_DARK_PALETTE_EXTENSION: std::sync::LazyLock<PaletteExtension> =
    std::sync::LazyLock::new(|| DRACULA_DARK_PALETTE.generate_palette_extension());

pub static DRACULA_LIGHT_PALETTE: std::sync::LazyLock<Palette> = std::sync::LazyLock::new(|| {
    let header = color!(0xc13f8e);
    let text_header = color!(0xf8f8f2);

    Palette {
        background: color!(0xf8f8f2),
        accent: color!(0x64429e),
        header,
        footer: header,
        text_body: color!(0x282a36),
        text_header,
        text_footer: text_header,
        gradient: color!(0x8762ae), // Light purple
        incoming: color!(0x9f1670),
        outgoing: color!(0x005d6f),
        danger: color!(0xae001c),
    }
});

pub static DRACULA_LIGHT_PALETTE_EXTENSION: std::sync::LazyLock<PaletteExtension> =
    std::sync::LazyLock::new(|| DRACULA_LIGHT_PALETTE.generate_palette_extension());

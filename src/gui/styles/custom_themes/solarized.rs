#![allow(clippy::unreadable_literal)]

//! Solarized
//! <https://ethanschoonover.com/solarized/>

use iced::color;

use crate::gui::styles::types::palette::Palette;
use crate::gui::styles::types::palette_extension::PaletteExtension;

pub static SOLARIZED_DARK_PALETTE: std::sync::LazyLock<Palette> = std::sync::LazyLock::new(|| {
    let header = color!(0x839496);
    let text_header = color!(0x002b36);

    Palette {
        background: color!(0x002b36),
        accent: color!(0x93a1a1),
        header,
        footer: header,
        text_body: color!(0xeee8d5),
        text_header,
        text_footer: text_header,
        gradient: color!(0x2aa198), // Cyan
        incoming: color!(0x859900),
        outgoing: color!(0x268bd2),
        danger: color!(0xdc322f),
    }
});

pub static SOLARIZED_DARK_PALETTE_EXTENSION: std::sync::LazyLock<PaletteExtension> =
    std::sync::LazyLock::new(|| SOLARIZED_DARK_PALETTE.generate_palette_extension());

pub static SOLARIZED_LIGHT_PALETTE: std::sync::LazyLock<Palette> = std::sync::LazyLock::new(|| {
    let header = color!(0x073642);
    let text_header = color!(0xfdf6e3);

    Palette {
        background: color!(0xfdf6e3),
        accent: color!(0x002b36),
        header,
        footer: header,
        text_body: color!(0x002b36),
        text_header,
        text_footer: text_header,
        gradient: color!(0x586e75), // Base01
        incoming: color!(0xcb4b16),
        outgoing: color!(0x268bd2),
        danger: color!(0xdc322f),
    }
});

pub static SOLARIZED_LIGHT_PALETTE_EXTENSION: std::sync::LazyLock<PaletteExtension> =
    std::sync::LazyLock::new(|| SOLARIZED_LIGHT_PALETTE.generate_palette_extension());

#![allow(clippy::unreadable_literal)]

//! Solarized
//! <https://ethanschoonover.com/solarized/>

use iced::color;

use crate::gui::styles::types::palette::Palette;
use crate::gui::styles::types::palette_extension::PaletteExtension;

pub static SOLARIZED_DARK_PALETTE: std::sync::LazyLock<Palette> = std::sync::LazyLock::new(|| {
    let header = color!(0x839496); // base0
    let text_header = color!(0x002b36); // base03

    Palette {
        background: color!(0x002b36), // base03
        accent: color!(0x93a1a1),     // base1
        header,
        footer: header,
        text_body: color!(0xeee8d5), // base2
        text_header,
        text_footer: text_header,
        gradient: color!(0x2aa198), // cyan
        incoming: color!(0x859900), // green
        outgoing: color!(0x268bd2), // blue
        danger: color!(0xdc322f),   // red
    }
});

pub static SOLARIZED_DARK_PALETTE_EXTENSION: std::sync::LazyLock<PaletteExtension> =
    std::sync::LazyLock::new(|| SOLARIZED_DARK_PALETTE.generate_palette_extension());

pub static SOLARIZED_LIGHT_PALETTE: std::sync::LazyLock<Palette> = std::sync::LazyLock::new(|| {
    let header = color!(0x073642); // base02
    let text_header = color!(0xfdf6e3); // base3

    Palette {
        background: color!(0xfdf6e3), // base3
        accent: color!(0x002b36),     // base03
        header,
        footer: header,
        text_body: color!(0x002b36), // base03
        text_header,
        text_footer: text_header,
        gradient: color!(0x586e75), // base01
        incoming: color!(0xcb4b16), // orange
        outgoing: color!(0x268bd2), // blue
        danger: color!(0xdc322f),   // red
    }
});

pub static SOLARIZED_LIGHT_PALETTE_EXTENSION: std::sync::LazyLock<PaletteExtension> =
    std::sync::LazyLock::new(|| SOLARIZED_LIGHT_PALETTE.generate_palette_extension());

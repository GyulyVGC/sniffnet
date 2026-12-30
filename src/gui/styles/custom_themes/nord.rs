#![allow(clippy::unreadable_literal)]

//! Nord
//! <https://www.nordtheme.com/docs/colors-and-palettes>

use iced::color;

use crate::gui::styles::types::palette::Palette;
use crate::gui::styles::types::palette_extension::PaletteExtension;

pub static NORD_DARK_PALETTE: std::sync::LazyLock<Palette> = std::sync::LazyLock::new(|| {
    let header = color!(0x81a1c1);
    let text_header = color!(0x2e3440);

    Palette {
        background: color!(0x2e3440),
        accent: color!(0x88c0d0),
        header,
        footer: header,
        text_body: color!(0xd8dee9),
        text_header,
        text_footer: text_header,
        gradient: color!(0x8fbcbb), // Frost (nord7)
        incoming: color!(0xa3be8c),
        outgoing: color!(0xb48ead),
        danger: color!(0xbf616a),
    }
});

pub static NORD_DARK_PALETTE_EXTENSION: std::sync::LazyLock<PaletteExtension> =
    std::sync::LazyLock::new(|| NORD_DARK_PALETTE.generate_palette_extension());

pub static NORD_LIGHT_PALETTE: std::sync::LazyLock<Palette> = std::sync::LazyLock::new(|| {
    let header = color!(0x3b4252);
    let text_header = color!(0xeceff4);

    Palette {
        background: color!(0xeceff4),
        accent: color!(0x2e3440),
        header,
        footer: header,
        text_body: color!(0x2e3440),
        text_header,
        text_footer: text_header,
        gradient: color!(0x4c566a), // Polar Night (nord3)
        incoming: color!(0x5e81ac),
        outgoing: color!(0x434c5e),
        danger: color!(0xbf616a),
    }
});

pub static NORD_LIGHT_PALETTE_EXTENSION: std::sync::LazyLock<PaletteExtension> =
    std::sync::LazyLock::new(|| NORD_LIGHT_PALETTE.generate_palette_extension());

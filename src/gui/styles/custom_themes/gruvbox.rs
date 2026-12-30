#![allow(clippy::unreadable_literal)]

//! Gruvbox
//! <https://github.com/morhetz/gruvbox>

use iced::color;

use crate::gui::styles::types::palette::Palette;
use crate::gui::styles::types::palette_extension::PaletteExtension;

pub static GRUVBOX_DARK_PALETTE: std::sync::LazyLock<Palette> = std::sync::LazyLock::new(|| {
    let header = color!(0xd79921);
    let text_header = color!(0x1d2021);

    Palette {
        background: color!(0x282828),
        accent: color!(0xfabd2f),
        header,
        footer: header,
        text_body: color!(0xebdbb2),
        text_header,
        text_footer: text_header,
        gradient: color!(0xfe8019), // Bright orange
        incoming: color!(0xd3869b),
        outgoing: color!(0x8ec07c),
        danger: color!(0xfb4934),
    }
});

pub static GRUVBOX_DARK_PALETTE_EXTENSION: std::sync::LazyLock<PaletteExtension> =
    std::sync::LazyLock::new(|| GRUVBOX_DARK_PALETTE.generate_palette_extension());

pub static GRUVBOX_LIGHT_PALETTE: std::sync::LazyLock<Palette> = std::sync::LazyLock::new(|| {
    let header = color!(0x665c54);
    let text_header = color!(0xf9f5d7);

    Palette {
        background: color!(0xfbf1c7),
        accent: color!(0x504945),
        header,
        footer: header,
        text_body: color!(0x282828),
        text_header,
        text_footer: text_header,
        gradient: color!(0xaf3a03), // Faded orange
        incoming: color!(0x8f3f71),
        outgoing: color!(0x427b58),
        danger: color!(0x9d0006),
    }
});

pub static GRUVBOX_LIGHT_PALETTE_EXTENSION: std::sync::LazyLock<PaletteExtension> =
    std::sync::LazyLock::new(|| GRUVBOX_LIGHT_PALETTE.generate_palette_extension());

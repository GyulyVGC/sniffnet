#![allow(clippy::unreadable_literal)]

//! Themes optimized for Accessibility
//! <https://github.com/GyulyVGC/sniffnet/pull/785>

use crate::gui::styles::style_constants::{RED_ALERT_COLOR_DAILY, RED_ALERT_COLOR_NIGHTLY};
use crate::gui::styles::types::palette::Palette;
use crate::gui::styles::types::palette_extension::PaletteExtension;
use iced::color;

pub static A11Y_DARK_PALETTE: std::sync::LazyLock<Palette> = std::sync::LazyLock::new(|| Palette {
    background: color!(0x0f1e3c),
    accent: color!(0xFCB608),
    outgoing: color!(0x0BB1FC),
    text_header: color!(0x081020),
    header: color!(0xFCB608),
    footer: color!(0xFCB608),
    incoming: color!(0xFCB608),
    text_footer: color!(0x081020),
    gradient: color!(0xb35900),
    text_body: color!(0xdddddd),
    danger: RED_ALERT_COLOR_NIGHTLY,
});

pub static A11Y_DARK_PALETTE_EXTENSION: std::sync::LazyLock<PaletteExtension> =
    std::sync::LazyLock::new(|| A11Y_DARK_PALETTE.generate_palette_extension());

pub static A11Y_LIGHT_PALETTE: std::sync::LazyLock<Palette> =
    std::sync::LazyLock::new(|| Palette {
        background: color!(0xFFFFFF),
        accent: color!(0xB30000),
        outgoing: color!(0x004ECC),
        text_header: color!(0xFFFFFF),
        header: color!(0xB30000),
        footer: color!(0xB30000),
        incoming: color!(0xB30000),
        text_footer: color!(0xFFFFFF),
        gradient: color!(0xb35900),
        text_body: color!(0x081020),
        danger: RED_ALERT_COLOR_DAILY,
    });

pub static A11Y_LIGHT_PALETTE_EXTENSION: std::sync::LazyLock<PaletteExtension> =
    std::sync::LazyLock::new(|| A11Y_LIGHT_PALETTE.generate_palette_extension());

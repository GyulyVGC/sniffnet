#![allow(clippy::unreadable_literal)]

//! Original light and dark themes for Sniffnet
//! Both variants retain their original button colors and opacities.

use crate::gui::styles::style_constants::{RED_ALERT_COLOR_DAILY, RED_ALERT_COLOR_NIGHTLY};
use crate::gui::styles::types::palette::Palette;
use crate::gui::styles::types::palette_extension::PaletteExtension;
use iced::color;

pub static YETI_DARK_PALETTE: std::sync::LazyLock<Palette> = std::sync::LazyLock::new(|| Palette {
    background: color!(0x333333),
    accent: color!(0xb35900),
    outgoing: color!(0x0059b3),
    text_header: color!(0x000000),
    header: color!(0xb35900),
    footer: color!(0xb35900),
    incoming: color!(0xb35900),
    text_footer: color!(0x000000),
    gradient: color!(0x0059b3),
    text_body: color!(0xffffff),
    danger: RED_ALERT_COLOR_NIGHTLY,
});

pub static YETI_DARK_PALETTE_EXTENSION: std::sync::LazyLock<PaletteExtension> =
    std::sync::LazyLock::new(|| PaletteExtension {
        buttons_color: color!(0x1f1f1f),
        text_on_accent: color!(0x000000),
        alpha_chart_badge: 0.15,
        alpha_round_borders: 0.4,
        alpha_round_containers: 0.3,
        ..YETI_DARK_PALETTE.generate_palette_extension()
    });

pub static YETI_LIGHT_PALETTE: std::sync::LazyLock<Palette> =
    std::sync::LazyLock::new(|| Palette {
        background: color!(0xffffff),
        accent: color!(0x0059b3),
        outgoing: color!(0xb35900),
        text_header: color!(0xffffff),
        header: color!(0x0059b3),
        footer: color!(0x0059b3),
        incoming: color!(0x0059b3),
        text_footer: color!(0xffffff),
        gradient: color!(0xb35900),
        text_body: color!(0x000000),
        danger: RED_ALERT_COLOR_DAILY,
    });

pub static YETI_LIGHT_PALETTE_EXTENSION: std::sync::LazyLock<PaletteExtension> =
    std::sync::LazyLock::new(|| PaletteExtension {
        buttons_color: color!(0xcccccc),
        alpha_chart_badge: 0.75,
        alpha_round_borders: 0.45,
        alpha_round_containers: 0.2,
        ..YETI_LIGHT_PALETTE.generate_palette_extension()
    });

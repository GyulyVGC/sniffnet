use std::hash::{Hash, Hasher};

use crate::gui::styles::types::color::color_hash;
use crate::gui::styles::types::style_type::StyleType;
use iced::Color;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaletteExtension {
    pub is_nightly: bool,
    pub alpha_chart_badge: f32,
    pub alpha_round_borders: f32,
    pub alpha_round_containers: f32,
    pub buttons_color: Color,
    pub text_on_accent: Color,
}

impl Default for PaletteExtension {
    fn default() -> Self {
        <StyleType as std::default::Default>::default().get_extension()
    }
}

impl Hash for PaletteExtension {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let PaletteExtension {
            is_nightly,
            alpha_chart_badge,
            alpha_round_borders,
            alpha_round_containers,
            buttons_color,
            text_on_accent,
        } = self;

        is_nightly.hash(state);
        #[allow(clippy::cast_possible_truncation)]
        (997 * (alpha_chart_badge + alpha_round_borders + alpha_round_containers) as i32)
            .hash(state);
        color_hash(*buttons_color, state);
        color_hash(*text_on_accent, state);
    }
}

//! Text style

#![allow(clippy::module_name_repetitions)]

use crate::StyleType;
use crate::gui::styles::types::palette::mix_colors;
use crate::gui::types::message::Message;
use iced::Color;
use iced::widget::text::{Catalog, Style};
use iced::widget::{Column, Text};

#[derive(Copy, Clone, Default, PartialEq)]
pub enum TextType {
    #[default]
    Standard,
    Incoming,
    Outgoing,
    Title,
    Subtitle,
    Danger,
    Welcome(f32),
    Dimmed,
    DimmedIncoming,
    DimmedOutgoing,
}

/// Returns a formatted caption followed by subtitle, new line, tab, and desc
impl TextType {
    pub fn highlighted_subtitle_with_desc<'a>(
        subtitle: &str,
        desc: &str,
    ) -> Column<'a, Message, StyleType> {
        Column::new()
            .push(Text::new(format!("{subtitle}:")).class(TextType::Subtitle))
            .push(Text::new(format!("   {desc}")))
    }

    fn appearance(self, style: &StyleType) -> Style {
        Style {
            color: if self == TextType::Standard {
                None
            } else {
                Some(highlight(style, self))
            },
        }
    }
}

pub fn highlight(style: &StyleType, element: TextType) -> Color {
    let colors = style.get_palette();
    let ext = style.get_extension();
    let accent = colors.accent;
    match element {
        TextType::Title | TextType::Subtitle => {
            let (base, title_weight, subtitle_weight) = if ext.is_nightly {
                (Color::WHITE, 0.6, 0.4)
            } else {
                (Color::from_rgb(0.7, 0.7, 0.7), 0.9, 0.6)
            };
            let weight = if element == TextType::Title {
                title_weight
            } else {
                subtitle_weight
            };
            Color {
                a: accent.a,
                ..mix_colors(base, accent, weight)
            }
        }
        TextType::Welcome(mut n) => {
            if !(0.0..=1.0).contains(&n) {
                n = 1.0;
            }
            accent.scale_alpha(n)
        }
        TextType::Incoming => colors.incoming,
        TextType::Outgoing => colors.outgoing,
        TextType::Danger => colors.danger,
        TextType::Standard => colors.text_body,
        TextType::Dimmed => colors.text_body.scale_alpha(ext.alpha_chart_badge),
        TextType::DimmedIncoming => colors.incoming.scale_alpha(ext.alpha_chart_badge),
        TextType::DimmedOutgoing => colors.outgoing.scale_alpha(ext.alpha_chart_badge),
    }
}

impl Catalog for StyleType {
    type Class<'a> = TextType;

    fn default<'a>() -> Self::Class<'a> {
        Self::Class::default()
    }

    fn style(&self, class: &Self::Class<'_>) -> Style {
        class.appearance(self)
    }
}

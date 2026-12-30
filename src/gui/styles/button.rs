//! Buttons style

#![allow(clippy::module_name_repetitions)]

use iced::border::Radius;
use iced::widget::button;
use iced::widget::button::{Catalog, Status, Style};
use iced::{Background, Border, Color, Degrees, Gradient, Shadow, Vector};

use crate::StyleType;
use crate::gui::styles::style_constants::{
    BORDER_BUTTON_RADIUS, BORDER_ROUNDED_RADIUS, BORDER_WIDTH,
};
use crate::gui::styles::types::palette::{Palette, mix_colors};

#[derive(Default)]
pub enum ButtonType {
    #[default]
    Standard,
    BorderedRound,
    BorderedRoundSelected,
    TabActive,
    TabInactive,
    Starred,
    NotStarred,
    Neutral,
    Alert,
    Gradient(bool),
    SortArrows,
    SortArrowActive,
    Thumbnail,
}

impl ButtonType {
    fn active(&self, style: &StyleType) -> Style {
        let colors = style.get_palette();
        let ext = style.get_extension();
        button::Style {
            background: Some(match self {
                ButtonType::TabActive | ButtonType::BorderedRoundSelected => {
                    Background::Color(mix_colors(colors.background, ext.buttons_color))
                }
                ButtonType::BorderedRound => {
                    Background::Color(ext.buttons_color.scale_alpha(ext.alpha_round_containers))
                }
                ButtonType::Neutral
                | ButtonType::Thumbnail
                | ButtonType::Starred
                | ButtonType::NotStarred
                | ButtonType::SortArrows
                | ButtonType::SortArrowActive => Background::Color(Color::TRANSPARENT),
                ButtonType::Gradient(false) => Background::Color(colors.accent),
                ButtonType::Gradient(true) => {
                    Background::Gradient(get_button_gradient(&colors, 1.0))
                }
                _ => Background::Color(ext.buttons_color),
            }),
            border: Border {
                radius: match self {
                    ButtonType::Neutral => 0.0.into(),
                    ButtonType::TabActive | ButtonType::TabInactive => Radius::new(0).bottom(30),
                    ButtonType::BorderedRound
                    | ButtonType::BorderedRoundSelected
                    | ButtonType::Gradient(_) => BORDER_ROUNDED_RADIUS.into(),
                    ButtonType::Starred | ButtonType::NotStarred => 100.0.into(),
                    _ => BORDER_BUTTON_RADIUS.into(),
                },
                width: match self {
                    ButtonType::TabActive
                    | ButtonType::TabInactive
                    | ButtonType::SortArrows
                    | ButtonType::SortArrowActive
                    | ButtonType::Starred
                    | ButtonType::NotStarred
                    | ButtonType::Neutral
                    | ButtonType::Thumbnail => 0.0,
                    ButtonType::BorderedRound => BORDER_WIDTH * 2.0,
                    _ => BORDER_WIDTH,
                },
                color: match self {
                    ButtonType::Alert => colors.danger,
                    ButtonType::BorderedRound => {
                        ext.buttons_color.scale_alpha(ext.alpha_round_borders)
                    }
                    _ => colors.accent,
                },
            },
            text_color: match self {
                ButtonType::Starred => colors.accent,
                ButtonType::SortArrows => colors.text_body.scale_alpha(ext.alpha_chart_badge),
                ButtonType::SortArrowActive => colors.accent,
                ButtonType::Gradient(_) => ext.text_on_accent,
                ButtonType::Thumbnail => mix_colors(colors.text_header, colors.header),
                _ => colors.text_body,
            },
            shadow: match self {
                ButtonType::TabActive | ButtonType::TabInactive => Shadow {
                    color: Color::BLACK,
                    offset: Vector::new(3.0, 2.0),
                    blur_radius: 4.0,
                },
                _ => Shadow::default(),
            },
            snap: true,
        }
    }

    fn hovered(&self, style: &StyleType) -> Style {
        let colors = style.get_palette();
        let ext = style.get_extension();
        button::Style {
            shadow: match self {
                ButtonType::Neutral
                | ButtonType::SortArrows
                | ButtonType::SortArrowActive
                | ButtonType::Thumbnail => Shadow::default(),
                _ => Shadow {
                    color: Color::BLACK,
                    offset: match self {
                        ButtonType::TabActive | ButtonType::TabInactive => Vector::new(3.0, 3.0),
                        _ => Vector::new(0.0, 2.0),
                    },
                    blur_radius: match self {
                        ButtonType::TabActive | ButtonType::TabInactive => 4.0,
                        _ => 2.0,
                    },
                },
            },
            background: Some(match self {
                ButtonType::SortArrows | ButtonType::SortArrowActive | ButtonType::Thumbnail => {
                    Background::Color(Color::TRANSPARENT)
                }
                ButtonType::Neutral => {
                    Background::Color(ext.buttons_color.scale_alpha(ext.alpha_round_borders))
                }
                ButtonType::Gradient(false) => {
                    // TODO: Lighten or darken the accent on hover to improve contrast with text_on_accent.
                    Background::Color(mix_colors(colors.background, colors.accent))
                }
                ButtonType::Gradient(true) => {
                    Background::Gradient(get_button_hovered_gradient(&colors))
                }
                ButtonType::BorderedRoundSelected => Background::Color(ext.buttons_color),
                _ => Background::Color(mix_colors(colors.background, ext.buttons_color)),
            }),
            border: Border {
                radius: match self {
                    ButtonType::Neutral => 0.0.into(),
                    ButtonType::TabActive | ButtonType::TabInactive => Radius::new(0).bottom(30),
                    ButtonType::BorderedRound
                    | ButtonType::BorderedRoundSelected
                    | ButtonType::Gradient(_) => BORDER_ROUNDED_RADIUS.into(),
                    ButtonType::Starred | ButtonType::NotStarred => 100.0.into(),
                    _ => BORDER_BUTTON_RADIUS.into(),
                },
                width: match self {
                    ButtonType::Starred
                    | ButtonType::NotStarred
                    | ButtonType::TabActive
                    | ButtonType::SortArrows
                    | ButtonType::SortArrowActive
                    | ButtonType::TabInactive
                    | ButtonType::Thumbnail
                    | ButtonType::BorderedRound => 0.0,
                    _ => BORDER_WIDTH,
                },
                color: match self {
                    ButtonType::Alert => colors.danger,
                    ButtonType::BorderedRound => {
                        ext.buttons_color.scale_alpha(ext.alpha_round_borders)
                    }
                    ButtonType::Neutral => ext.buttons_color,
                    _ => colors.accent,
                },
            },
            text_color: match self {
                ButtonType::Starred => colors.accent,
                ButtonType::Gradient(_) => ext.text_on_accent,
                ButtonType::Thumbnail => colors.text_header,
                ButtonType::SortArrowActive | ButtonType::SortArrows => colors.accent,
                _ => colors.text_body,
            },
            snap: true,
        }
    }

    fn disabled(&self, style: &StyleType) -> Style {
        let colors = style.get_palette();
        let ext = style.get_extension();
        match self {
            ButtonType::Gradient(_) => Style {
                background: Some(match self {
                    ButtonType::Gradient(false) => {
                        Background::Color(colors.accent.scale_alpha(ext.alpha_chart_badge))
                    }
                    ButtonType::Gradient(true) => {
                        Background::Gradient(get_button_gradient(&colors, ext.alpha_chart_badge))
                    }
                    _ => Background::Color(ext.buttons_color),
                }),
                border: Border {
                    radius: BORDER_ROUNDED_RADIUS.into(),
                    width: BORDER_WIDTH,
                    color: colors.accent.scale_alpha(ext.alpha_chart_badge),
                },
                text_color: ext.text_on_accent.scale_alpha(0.5),
                shadow: Shadow::default(),
                snap: true,
            },
            ButtonType::Standard => Style {
                background: Some(Background::Color(
                    ext.buttons_color.scale_alpha(ext.alpha_chart_badge),
                )),
                border: Border {
                    radius: BORDER_BUTTON_RADIUS.into(),
                    width: BORDER_WIDTH,
                    color: colors.accent.scale_alpha(ext.alpha_chart_badge),
                },
                text_color: colors.text_body.scale_alpha(ext.alpha_chart_badge),
                shadow: Shadow::default(),
                snap: true,
            },
            _ => self.active(style),
        }
    }
}

impl Catalog for StyleType {
    type Class<'a> = ButtonType;

    fn default<'a>() -> Self::Class<'a> {
        Self::Class::default()
    }

    fn style(&self, class: &Self::Class<'_>, status: Status) -> Style {
        match status {
            Status::Active | Status::Pressed => class.active(self),
            Status::Hovered => class.hovered(self),
            Status::Disabled => class.disabled(self),
        }
    }
}

fn get_button_gradient(colors: &Palette, alpha: f32) -> Gradient {
    Gradient::Linear(
        iced::gradient::Linear::new(Degrees(135.0))
            .add_stop(0.0, colors.gradient.scale_alpha(alpha))
            .add_stop(1.0, colors.accent.scale_alpha(alpha)),
    )
}

fn get_button_hovered_gradient(colors: &Palette) -> Gradient {
    Gradient::Linear(
        iced::gradient::Linear::new(Degrees(135.0))
            .add_stop(0.0, colors.accent)
            .add_stop(1.0, colors.gradient),
    )
}

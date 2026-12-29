//! Containers style

#![allow(clippy::module_name_repetitions)]

use iced::border::Radius;
use iced::widget::container::{Catalog, Style};
use iced::{Background, Border, Color, Degrees, Gradient, Shadow};

use crate::StyleType;
use crate::gui::styles::style_constants::{BORDER_ROUNDED_RADIUS, BORDER_WIDTH};

#[derive(Default)]
pub enum ContainerType {
    #[default]
    Standard,
    BorderedRound,
    Tooltip,
    Badge,
    BadgeInfo,
    Palette,
    Header(bool),
    Footer(bool),
    Modal,
    Highlighted,
    HighlightedOnHeader,
    ModalBackground,
    AdapterAddress,
}

impl ContainerType {
    fn appearance(&self, style: &StyleType) -> Style {
        let colors = style.get_palette();
        let ext = style.get_extension();
        Style {
            text_color: Some(match self {
                ContainerType::Highlighted => colors.text_header, // TODO: text on accent
                ContainerType::Header(_) => colors.text_header,
                ContainerType::Footer(_) => colors.text_footer,
                _ => colors.text_body,
            }),
            background: Some(match self {
                ContainerType::Highlighted => Background::Color(colors.accent),
                ContainerType::Header(false) => Background::Color(colors.header),
                ContainerType::Footer(false) => Background::Color(colors.footer),
                ContainerType::Tooltip => Background::Color(ext.buttons_color),
                ContainerType::BorderedRound => Background::Color(Color {
                    a: ext.alpha_round_containers,
                    ..ext.buttons_color
                }),
                ContainerType::Badge | ContainerType::BadgeInfo => Background::Color(Color {
                    a: ext.alpha_chart_badge,
                    ..colors.accent
                }),
                ContainerType::Header(true) => {
                    Background::Gradient(get_container_gradient(colors.gradient, colors.header))
                }
                ContainerType::Footer(true) => {
                    Background::Gradient(get_container_gradient(colors.gradient, colors.footer))
                }
                ContainerType::Modal | ContainerType::HighlightedOnHeader => {
                    Background::Color(colors.background)
                }
                ContainerType::Standard | ContainerType::Palette => {
                    Background::Color(Color::TRANSPARENT)
                }
                ContainerType::ModalBackground => Background::Color(Color {
                    a: 0.75,
                    ..Color::BLACK
                }),
                ContainerType::AdapterAddress => Background::Color(Color {
                    a: if ext.is_nightly { 0.4 } else { 0.7 },
                    ..ext.buttons_color
                }),
            }),
            border: Border {
                radius: match self {
                    ContainerType::BorderedRound => BORDER_ROUNDED_RADIUS.into(),
                    ContainerType::Modal => Radius::new(0).bottom(BORDER_ROUNDED_RADIUS),
                    ContainerType::Tooltip => 7.0.into(),
                    ContainerType::Badge
                    | ContainerType::AdapterAddress
                    | ContainerType::BadgeInfo
                    | ContainerType::Highlighted
                    | ContainerType::HighlightedOnHeader => 100.0.into(),
                    _ => 0.0.into(),
                },
                width: match self {
                    ContainerType::Standard
                    | ContainerType::ModalBackground
                    | ContainerType::Header(_)
                    | ContainerType::Footer(_)
                    | ContainerType::HighlightedOnHeader
                    | ContainerType::Highlighted => 0.0,
                    ContainerType::Tooltip => BORDER_WIDTH / 2.0,
                    ContainerType::BorderedRound => BORDER_WIDTH * 2.0,
                    _ => BORDER_WIDTH,
                },
                color: match self {
                    ContainerType::AdapterAddress => colors.background,
                    ContainerType::Palette => Color::BLACK,
                    ContainerType::BadgeInfo => colors.accent,
                    ContainerType::Modal => ext.buttons_color,
                    _ => Color {
                        a: ext.alpha_round_borders,
                        ..ext.buttons_color
                    },
                },
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

impl Catalog for StyleType {
    type Class<'a> = ContainerType;

    fn default<'a>() -> Self::Class<'a> {
        Self::Class::default()
    }

    fn style(&self, class: &Self::Class<'_>) -> Style {
        class.appearance(self)
    }
}

fn get_container_gradient(gradient: Color, background: Color) -> Gradient {
    Gradient::Linear(
        iced::gradient::Linear::new(Degrees(90.0))
            .add_stop(0.0, gradient)
            .add_stop(0.3, background)
            .add_stop(0.7, background)
            .add_stop(1.0, gradient),
    )
}

use std::hash::{Hash, Hasher};
use std::path::Path;

use iced::Color;
use iced::theme::palette::is_dark;
use plotters::style::RGBAColor;
use serde::{Deserialize, Serialize};

use super::color_remote::{deserialize_color, deserialize_color_inner, serialize_color};
use crate::gui::styles::style_constants::{RED_ALERT_COLOR_DAILY, RED_ALERT_COLOR_NIGHTLY};
use crate::gui::styles::types::color_remote::color_hash;
use crate::gui::styles::types::palette_extension::PaletteExtension;
use crate::gui::styles::types::style_type::StyleType;

/// Set of colors to apply to GUI
///
/// Best practices:
/// - `primary` should be a kind of neutral color
/// - `secondary` and `outgoing` should be complementary colors if possible
/// - `text_headers` should be black or white and must have a strong contrast with `secondary`
/// - `text_body` should be black or white and must have a strong contrast with `primary`
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Palette {
    /// Main color of the GUI (background, hovered buttons, active tab)
    #[serde(
        deserialize_with = "deserialize_color",
        serialize_with = "serialize_color"
    )]
    pub background: Color,
    /// Secondary color of the GUI (incoming connections, header, footer, buttons' borders, radio selection)
    #[serde(
        deserialize_with = "deserialize_color",
        serialize_with = "serialize_color"
    )]
    pub accent: Color,
    /// Color of outgoing connections
    #[serde(
        deserialize_with = "deserialize_color",
        serialize_with = "serialize_color"
    )]
    pub outgoing: Color,
    /// Color of body and buttons text
    #[serde(
        deserialize_with = "deserialize_color",
        serialize_with = "serialize_color"
    )]
    pub text_body: Color,
    /// Color of header and footer text
    #[serde(
        deserialize_with = "deserialize_color",
        serialize_with = "serialize_color"
    )]
    pub text_header: Color,
    #[serde(
        deserialize_with = "deserialize_color",
        serialize_with = "serialize_color"
    )]
    pub header: Color,
    #[serde(
        deserialize_with = "deserialize_color",
        serialize_with = "serialize_color"
    )]
    pub footer: Color,
    #[serde(
        deserialize_with = "deserialize_color",
        serialize_with = "serialize_color"
    )]
    pub incoming: Color,
    #[serde(
        deserialize_with = "deserialize_color",
        serialize_with = "serialize_color"
    )]
    pub text_footer: Color,
    #[serde(
        deserialize_with = "deserialize_color",
        serialize_with = "serialize_color"
    )]
    pub gradient: Color,
    #[serde(
        deserialize_with = "deserialize_color",
        serialize_with = "serialize_color"
    )]
    pub danger: Color,
}

impl Palette {
    pub(crate) fn generate_text_on_accent(self) -> Color {
        // Strict comparison keeps ties in header, body, footer order.
        let mut best = self.text_header;
        let mut contrast = self.accent.relative_contrast(best);
        for candidate in [self.text_body, self.text_footer] {
            let ratio = self.accent.relative_contrast(candidate);
            if ratio > contrast {
                best = candidate;
                contrast = ratio;
            }
        }
        best
    }

    fn generate_buttons_color(self, is_nightly: bool) -> Color {
        const TARGET: f32 = 1.4;
        let background = self.background;

        // Interpolating sRGB channels toward white or black preserves HSL hue
        // without clipping saturated channels. Contrast varies monotonically.
        let end = if is_nightly { 1.0 } else { 0.0 };
        let (mut low, mut high) = (0.0, 1.0);
        let mut color = background;
        for _ in 0..16 {
            let amount = f32::midpoint(low, high);
            let shift = |channel: f32| channel + (end - channel) * amount;
            color = Color::from_rgb(
                shift(background.r),
                shift(background.g),
                shift(background.b),
            );
            if background.relative_contrast(color) < TARGET {
                low = amount;
            } else {
                high = amount;
            }
        }
        color
    }

    pub fn generate_palette_extension(self) -> PaletteExtension {
        let is_nightly = is_dark(self.background);
        let alpha_chart_badge = if is_nightly { 0.3 } else { 0.5 };
        let alpha_round_borders = if is_nightly { 0.3 } else { 0.6 };
        let alpha_round_containers = if is_nightly { 0.12 } else { 0.24 };
        let buttons_color = self.generate_buttons_color(is_nightly);
        let text_on_accent = self.generate_text_on_accent();

        PaletteExtension {
            is_nightly,
            alpha_chart_badge,
            alpha_round_borders,
            alpha_round_containers,
            buttons_color,
            text_on_accent,
        }
    }

    /// Deserialize [`Palette`] from `path`.
    ///
    /// # Arguments
    /// * `path` - Path to a UTF-8 encoded file containing a custom style as TOML.
    pub fn from_file<P>(path: P) -> Option<Self>
    where
        P: AsRef<Path>,
    {
        let toml_str = std::fs::read_to_string(path).ok()?;

        // manually deserialize it,
        // because using the derived impl accepts as valid everything (for config purposes)
        let toml: toml::Value = toml::from_str(&toml_str).ok()?;

        let extract_color = |key: &str| deserialize_color_inner(toml.get(key)?.clone());

        // mandatory colors
        let background = extract_color("background").or_else(|| extract_color("primary"))?;
        let accent = extract_color("accent").or_else(|| extract_color("secondary"))?;
        let outgoing = extract_color("outgoing")?;
        let text_body = extract_color("text_body")?;
        let text_header = extract_color("text_header").or_else(|| extract_color("text_headers"))?;

        // optional colors
        let header = extract_color("header").unwrap_or(accent);
        let footer = extract_color("footer").unwrap_or(header);
        let incoming = extract_color("incoming").unwrap_or(accent);
        let text_footer = extract_color("text_footer").unwrap_or(text_header);
        let gradient = extract_color("gradient").unwrap_or(outgoing);
        let danger = extract_color("danger").unwrap_or_else(|| {
            if is_dark(background) {
                RED_ALERT_COLOR_NIGHTLY
            } else {
                RED_ALERT_COLOR_DAILY
            }
        });

        Some(Self {
            background,
            accent,
            outgoing,
            text_body,
            text_header,
            header,
            footer,
            incoming,
            text_footer,
            gradient,
            danger,
        })
    }
}

impl Default for Palette {
    fn default() -> Self {
        <StyleType as std::default::Default>::default().get_palette()
    }
}

impl Hash for Palette {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let Palette {
            background,
            accent,
            outgoing,
            text_body,
            text_header,
            header,
            footer,
            incoming,
            text_footer,
            gradient,
            danger,
        } = self;

        color_hash(*background, state);
        color_hash(*accent, state);
        color_hash(*outgoing, state);
        color_hash(*text_body, state);
        color_hash(*text_header, state);
        color_hash(*header, state);
        color_hash(*footer, state);
        color_hash(*incoming, state);
        color_hash(*text_footer, state);
        color_hash(*gradient, state);
        color_hash(*danger, state);
    }
}

pub fn to_rgba_color(color: Color) -> RGBAColor {
    let [r, g, b, _] = color.into_rgba8();
    RGBAColor(r, g, b, f64::from(color.a))
}

/// Returns the midpoint of the two colors, including their opacity.
pub fn mix_colors(color_1: Color, color_2: Color) -> Color {
    Color {
        r: f32::midpoint(color_1.r, color_2.r),
        g: f32::midpoint(color_1.g, color_2.g),
        b: f32::midpoint(color_1.b, color_2.b),
        a: f32::midpoint(color_1.a, color_2.a),
    }
}

#[cfg(test)]
mod tests {
    use iced::Color;
    use iced::color;

    use crate::gui::styles::style_constants::RED_ALERT_COLOR_NIGHTLY;
    use crate::gui::styles::types::palette_extension::PaletteExtension;

    use super::{Palette, StyleType};

    fn style_path(name: &str) -> String {
        format!(
            "{}/resources/themes/{}.toml",
            env!("CARGO_MANIFEST_DIR"),
            name
        )
    }

    // NOTE: This has to be updated if `resources/themes/catppuccin.toml` changes
    fn catppuccin_style() -> Palette {
        Palette {
            background: color!(0x30, 0x34, 0x46),
            accent: color!(0xa6, 0xd1, 0x89),
            outgoing: color!(0xf4, 0xb8, 0xe4),
            header: color!(0xa6, 0xd1, 0x89),
            footer: color!(0xa6, 0xd1, 0x89),
            incoming: color!(0xa6, 0xd1, 0x89),
            gradient: color!(0xf4, 0xb8, 0xe4),
            danger: RED_ALERT_COLOR_NIGHTLY,
            text_header: color!(0x23, 0x26, 0x34),
            text_footer: color!(0x23, 0x26, 0x34),
            text_body: color!(0xc6, 0xd0, 0xf5),
        }
    }

    #[test]
    fn custompalette_from_file_de() {
        let style = catppuccin_style();
        let style_de = Palette::from_file(style_path("catppuccin")).unwrap();
        assert_eq!(style, style_de);
    }

    #[test]
    fn text_on_accent_prefers_highest_contrast_then_header_body_footer() {
        let mut palette = Palette {
            accent: Color::BLACK,
            text_header: Color::BLACK,
            text_body: color!(128, 128, 128),
            text_footer: Color::WHITE,
            ..Palette::default()
        };
        assert_eq!(palette.generate_text_on_accent(), palette.text_footer);

        // Equal RGB with distinct alpha makes the tie winner observable.
        palette.text_body = Color::WHITE.scale_alpha(0.75);
        assert_eq!(palette.generate_text_on_accent(), palette.text_body);
        palette.text_header = Color::WHITE.scale_alpha(0.5);
        assert_eq!(palette.generate_text_on_accent(), palette.text_header);

        palette.accent = Color::WHITE;
        palette.text_body = Color::BLACK;
        assert_eq!(palette.generate_text_on_accent(), palette.text_body);
    }

    #[test]
    fn test_nightly_uses_perceptual_lightness() {
        let palette = Palette {
            background: color!(120, 120, 120),
            ..Palette::default()
        };
        assert!(palette.generate_palette_extension().is_nightly);
    }

    #[test]
    fn built_in_button_colors() {
        for &style in StyleType::all_styles() {
            let buttons = style.get_extension().buttons_color;
            match style {
                StyleType::YetiDark => assert_eq!(buttons, color!(31, 31, 31)),
                StyleType::YetiLight => assert_eq!(buttons, color!(204, 204, 204)),
                _ => {
                    let palette = style.get_palette();
                    assert!(
                        (palette.background.relative_contrast(buttons) - 1.4).abs() < 0.001,
                        "{style:?}"
                    );
                    assert!(
                        palette.text_body.relative_contrast(buttons) >= 4.5,
                        "{style:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn buttons_preserve_hue_and_follow_theme_direction() {
        for (background, text_body, nightly) in [
            (color!(80, 100, 140), Color::WHITE, true),
            (color!(120, 140, 180), Color::BLACK, false),
        ] {
            let palette = Palette {
                background,
                text_body,
                ..Palette::default()
            };
            let extension = palette.generate_palette_extension();
            let buttons = extension.buttons_color;
            assert_eq!(extension.is_nightly, nightly);
            assert_eq!(buttons.b > background.b, nightly);
            assert!((background.relative_contrast(buttons) - 1.4).abs() < 0.001);
            assert!(((buttons.b - buttons.g) / (buttons.g - buttons.r) - 2.0).abs() < 0.001);
        }
    }

    #[test]
    fn test_generate_palette_extension_dark() {
        let palette = Palette {
            background: color!(0, 0, 255),
            ..Palette::default()
        };

        let extension = palette.generate_palette_extension();
        let buttons_color = extension.buttons_color;
        assert!((palette.background.relative_contrast(buttons_color) - 1.4).abs() < 0.001);
        assert_eq!(
            extension,
            PaletteExtension {
                is_nightly: true,
                alpha_chart_badge: 0.3,
                alpha_round_borders: 0.3,
                alpha_round_containers: 0.12,
                buttons_color,
                text_on_accent: palette.text_header,
            }
        )
    }

    #[test]
    fn test_generate_palette_extension_light() {
        let palette = Palette {
            background: color!(0, 255, 0),
            ..Palette::default()
        };

        let extension = palette.generate_palette_extension();
        let buttons_color = extension.buttons_color;
        assert!((palette.background.relative_contrast(buttons_color) - 1.4).abs() < 0.001);
        assert_eq!(
            extension,
            PaletteExtension {
                is_nightly: false,
                alpha_chart_badge: 0.5,
                alpha_round_borders: 0.6,
                alpha_round_containers: 0.24,
                buttons_color,
                text_on_accent: palette.text_header,
            }
        )
    }

    #[test]
    fn test_palette_from_not_existing_file_fails() {
        let result = Palette::from_file("non_existent_file.toml");
        assert!(result.is_none());
    }

    #[test]
    fn test_palette_from_invalid_file_fails() {
        let result = Palette::from_file("Cargo.toml");
        assert!(result.is_none());
    }
}

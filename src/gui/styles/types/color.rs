use std::hash::{Hash, Hasher};

use iced::Color;

// #aabbcc is seven bytes long
const HEX_STR_BASE_LEN: usize = 7;
// #aabbccdd is nine bytes long
const HEX_STR_ALPHA_LEN: usize = 9;

pub(super) fn parse_hex_color(hex: &str) -> Option<Color> {
    let hex_len = hex.len();
    if hex_len == HEX_STR_BASE_LEN || hex_len == HEX_STR_ALPHA_LEN {
        let digits_str = hex.strip_prefix('#')?;

        // from_str_radix also accepts a leading '+' on individual channels.
        if !digits_str.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }

        let r_str = digits_str.get(0..2)?;
        let g_str = digits_str.get(2..4)?;
        let b_str = digits_str.get(4..6)?;
        let a_str = digits_str.get(6..8).unwrap_or("ff");

        let r = u8::from_str_radix(r_str, 16).ok()?;
        let g = u8::from_str_radix(g_str, 16).ok()?;
        let b = u8::from_str_radix(b_str, 16).ok()?;
        let a = u8::from_str_radix(a_str, 16).ok()?;

        Some(Color {
            r: f32::from(r) / 255.0,
            g: f32::from(g) / 255.0,
            b: f32::from(b) / 255.0,
            a: f32::from(a) / 255.0,
        })
    } else {
        None
    }
}

/// Hash delegate for [`iced::Color`] that hashes RGBA in lieu of floats.
#[inline]
pub(super) fn color_hash<H: Hasher>(color: Color, state: &mut H) {
    // Hash isn't implemented for floats, so I hash the color as RGBA instead.
    let color = color.into_rgba8();
    color.hash(state);
}

#[cfg(test)]
mod tests {
    use super::parse_hex_color;
    use iced::color;

    #[test]
    fn rgb_defaults_to_opaque() {
        assert_eq!(parse_hex_color("#f5c2e7"), Some(color!(0xf5, 0xc2, 0xe7)));
    }

    #[test]
    fn rgba_preserves_alpha() {
        assert_eq!(
            parse_hex_color("#F5c2E780"),
            Some(color!(0xf5, 0xc2, 0xe7, 128.0 / 255.0))
        );
        assert_eq!(parse_hex_color("#00000000"), Some(color!(0, 0, 0, 0.0)));
    }

    #[test]
    fn rejects_malformed_colors() {
        for hex in [
            "%f5c2e7",
            "#c2e7",
            "#f5c2e7f",
            "#f5c2e7f5c2e7f5",
            "#cal✘",
            "#gg0000",
            "#f5c2e7zz",
            "#+1c2e7",
        ] {
            assert_eq!(parse_hex_color(hex), None, "{hex}");
        }
    }
}

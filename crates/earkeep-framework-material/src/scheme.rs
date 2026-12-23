//! A whole colour scheme from one brand colour, as Material makes it: tonal palettes in HCT, the
//! hue and chroma of CAM16 with the tone of CIE L*.
//!
//! ```
//! use earkeep_framework::style::Color;
//! use earkeep_framework_material::scheme;
//!
//! let light = scheme::light(Color::hex(0x0f766eff));
//! # light;
//! ```
//!
//! The palettes are those of `CorePalette` in Google's material-color-utilities (Apache-2.0), and
//! the tone of each role is from Compose Material 3's `ColorLightTokens` and `ColorDarkTokens`.

use earkeep_framework::style::{Color, ColorToken, Theme, hct};

use crate::theme::token;

/// One hue and chroma in all tones, from 0, black, to 100, white.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub hue: f64,
    pub chroma: f64,
}
impl Palette {
    pub fn tone(&self, tone: u8) -> Color {
        hct::color(self.hue, self.chroma, f64::from(tone))
    }
}

/// The key palettes of a scheme.
#[derive(Clone, Copy, Debug)]
pub struct Palettes {
    pub primary: Palette,
    pub secondary: Palette,
    pub tertiary: Palette,
    pub neutral: Palette,
    pub neutral_variant: Palette,
    pub error: Palette,
}

pub fn palettes(seed: Color) -> Palettes {
    let (hue, chroma) = hct::hue_and_chroma(seed);
    let of = |hue: f64, chroma: f64| Palette { hue: hue.rem_euclid(360.0), chroma };
    Palettes {
        primary: of(hue, chroma.max(48.0)),
        secondary: of(hue, 16.0),
        tertiary: of(hue + 60.0, 24.0),
        neutral: of(hue, 6.0),
        neutral_variant: of(hue, 8.0),
        error: of(25.0, 84.0),
    }
}

/// Every role with its palette and its tones in the light and the dark.
fn roles(p: &Palettes) -> [(ColorToken, Palette, u8, u8); 48] {
    let (a, b, c, n, v, e) = (p.primary, p.secondary, p.tertiary, p.neutral, p.neutral_variant, p.error);
    [
        (token::accent, a, 40, 80),
        (token::on_accent, a, 100, 20),
        (token::primary_container, a, 90, 30),
        (token::on_primary_container, a, 10, 90),
        (token::primary_fixed, a, 90, 90),
        (token::primary_fixed_dim, a, 80, 80),
        (token::on_primary_fixed, a, 10, 10),
        (token::on_primary_fixed_variant, a, 30, 30),
        (token::secondary, b, 40, 80),
        (token::on_secondary, b, 100, 20),
        (token::secondary_container, b, 90, 30),
        (token::on_secondary_container, b, 10, 90),
        (token::secondary_fixed, b, 90, 90),
        (token::secondary_fixed_dim, b, 80, 80),
        (token::on_secondary_fixed, b, 10, 10),
        (token::on_secondary_fixed_variant, b, 30, 30),
        (token::tertiary, c, 40, 80),
        (token::on_tertiary, c, 100, 20),
        (token::tertiary_container, c, 90, 30),
        (token::on_tertiary_container, c, 10, 90),
        (token::tertiary_fixed, c, 90, 90),
        (token::tertiary_fixed_dim, c, 80, 80),
        (token::on_tertiary_fixed, c, 10, 10),
        (token::on_tertiary_fixed_variant, c, 30, 30),
        (token::danger, e, 40, 80),
        (token::on_danger, e, 100, 20),
        (token::danger_container, e, 90, 30),
        (token::on_danger_container, e, 10, 90),
        (token::paper, n, 98, 6),
        (token::ink, n, 10, 90),
        (token::surface_variant, v, 90, 30),
        (token::text_2, v, 30, 80),
        (token::text_3, v, 50, 60),
        (token::border, v, 80, 30),
        (token::surface_dim, n, 87, 6),
        (token::surface_bright, n, 98, 24),
        (token::surface_lowest, n, 100, 4),
        (token::surface_low, n, 96, 10),
        (token::surface_container, n, 94, 12),
        (token::surface_high, n, 92, 17),
        (token::surface_highest, n, 90, 22),
        (token::inverse_surface, n, 20, 90),
        (token::inverse_ink, n, 95, 20),
        (token::inverse_primary, a, 80, 40),
        (token::surface, n, 98, 6),
        (token::primary, a, 40, 80),
        (token::on_primary, a, 100, 20),
        (token::outline, v, 50, 60),
    ]
}

fn scheme(seed: Color, is_dark: bool) -> Theme {
    let mut theme = if is_dark { token::dark() } else { token::light() };
    for (name, palette, light, dark) in roles(&palettes(seed)) {
        let tone = if is_dark { dark } else { light };
        theme = theme.with_color(name, hct::color(palette.hue, palette.chroma, f64::from(tone)));
    }
    let border = theme.color(&token::border);
    theme.with_color(token::outline_variant, border)
}

/// The light scheme of a brand colour, with every role set.
pub fn light(seed: Color) -> Theme {
    scheme(seed, false)
}
/// The dark scheme of a brand colour.
pub fn dark(seed: Color) -> Theme {
    scheme(seed, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Color, b: u32, by: u8) -> bool {
        let b = Color::hex((b << 8) | 0xff);
        a.r.abs_diff(b.r) <= by && a.g.abs_diff(b.g) <= by && a.b.abs_diff(b.b) <= by
    }

    /// The baseline scheme of Material 3 comes from `#6750a4`.
    #[test]
    fn the_baseline_seed_gives_the_baseline_scheme() {
        let (light, dark) = (light(Color::hex(0x6750a4ff)), dark(Color::hex(0x6750a4ff)));
        let expected = [
            (token::accent, 0x6750a4, 0xd0bcff),
            (token::primary_container, 0xeaddff, 0x4f378b),
            (token::secondary_container, 0xe8def8, 0x4a4458),
            (token::tertiary_container, 0xffd8e4, 0x633b48),
            (token::paper, 0xfef7ff, 0x141218),
            (token::ink, 0x1d1b20, 0xe6e0e9),
            (token::surface_container, 0xf3edf7, 0x211f26),
            (token::text_2, 0x49454f, 0xcac4d0),
            (token::text_3, 0x79747e, 0x938f99),
        ];
        for (name, in_light, in_dark) in expected {
            let (a, b) = (light.color(&name), dark.color(&name));
            assert!(close(a, in_light, 4), "{}: {a} and not {in_light:06x}", name.name);
            assert!(close(b, in_dark, 4), "{}: {b} and not {in_dark:06x} in the dark", name.name);
        }
    }

    /// Out of the box, and with the seed as the brand, the tokens are the baseline too.
    #[test]
    fn the_default_tokens_are_the_baseline() {
        let branded = token::light().with_color(token::accent, Color::hex(0x6750a4ff));
        for theme in [token::light(), branded] {
            for (name, expected) in [
                (token::primary_container, 0xeaddff),
                (token::secondary_container, 0xe8def8),
                (token::tertiary_container, 0xffd8e4),
                (token::paper, 0xfef7ff),
                (token::surface_container, 0xf3edf7),
                (token::surface_highest, 0xe6e0e9),
                (token::text_2, 0x49454f),
            ] {
                let found = theme.color(&name);
                assert!(close(found, expected, 5), "{}: {found}", name.name);
            }
            // The error colours are the baseline's own, not tones of `danger`.
            for (name, expected) in
                [(token::danger, 0xb3261e), (token::danger_container, 0xf9dedc), (token::on_danger_container, 0x410e0b)]
            {
                assert!(close(theme.color(&name), expected, 0), "{}", name.name);
            }
        }
        let dark = token::dark();
        for (name, expected) in [
            (token::primary_container, 0x4f378b),
            (token::secondary_container, 0x4a4458),
            (token::paper, 0x141218),
            (token::surface_container, 0x211f26),
        ] {
            let found = dark.color(&name);
            assert!(close(found, expected, 5), "{}: {found}", name.name);
        }
    }

    #[test]
    fn tones_run_from_black_to_white() {
        let palette = palettes(Color::hex(0x0f766eff)).primary;
        assert_eq!(palette.tone(0), Color::BLACK);
        assert_eq!(palette.tone(100), Color::WHITE);
        assert!(palette.tone(40).contrast(Color::WHITE) > 4.5);
    }
}

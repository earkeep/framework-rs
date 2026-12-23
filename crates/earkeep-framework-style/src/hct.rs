//! HCT, the colour space of Material Design 3: the hue and chroma of CAM16 with the tone of CIE L*.
//! [`Derived::Tone`](crate::Derived::Tone) uses it, so that a theme with one brand colour has a
//! whole scheme.
//!
//! A port of what [material-color-utilities](https://github.com/material-foundation/material-color-utilities)
//! (Apache-2.0, Copyright Google LLC) does.

use std::{cell::RefCell, collections::HashMap, f64::consts::PI};

use crate::Color;

/// sRGB's white, D65, on a scale of 100.
const WHITE: [f64; 3] = [95.047, 100.0, 108.883];
const TO_XYZ: [[f64; 3]; 3] =
    [[0.4124564, 0.3575761, 0.1804375], [0.2126729, 0.7151522, 0.0721750], [0.0193339, 0.1191920, 0.9503041]];
const FROM_XYZ: [[f64; 3]; 3] =
    [[3.2404542, -1.5371385, -0.4985314], [-0.9692660, 1.8760108, 0.0415560], [0.0556434, -0.2040259, 1.0572252]];
const TO_CONE: [[f64; 3]; 3] =
    [[0.401288, 0.650173, -0.051461], [-0.250268, 1.204414, 0.045854], [-0.002079, 0.048952, 0.953127]];
const FROM_CONE: [[f64; 3]; 3] =
    [[1.8620678, -1.0112547, 0.1491867], [0.3875265, 0.6214474, -0.0089740], [-0.0158415, -0.0341229, 1.0499644]];

fn times(m: &[[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|r| m[r][0] * v[0] + m[r][1] * v[1] + m[r][2] * v[2])
}
fn to_linear(c: u8) -> f64 {
    let c = f64::from(c) / 255.0;
    100.0 * if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}
fn from_linear(c: f64) -> u8 {
    let c = (c / 100.0).clamp(0.0, 1.0);
    let c = if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (c * 255.0).round() as u8
}
fn luminance_of(tone: f64) -> f64 {
    let f = (tone + 16.0) / 116.0;
    if tone > 8.0 { 100.0 * f * f * f } else { tone / 903.2962962 * 100.0 }
}

/// The viewing conditions of HCT: an average surround, and grey of tone 50 around.
struct Seen {
    n: f64,
    aw: f64,
    nbb: f64,
    c: f64,
    nc: f64,
    z: f64,
    fl: f64,
    adapt: [f64; 3],
}

fn seen() -> Seen {
    let background = luminance_of(50.0);
    let adapting = 200.0 / PI * background / 100.0;
    let (f, c, nc) = (1.0, 0.69, 1.0);
    let cone = times(&TO_CONE, WHITE);
    let d = (f * (1.0 - (1.0 / 3.6) * ((-adapting - 42.0) / 92.0).exp())).clamp(0.0, 1.0);
    let adapt = cone.map(|w| d * (100.0 / w) + 1.0 - d);
    let k = 1.0 / (5.0 * adapting + 1.0);
    let fl = 0.2 * k.powi(4) * 5.0 * adapting + 0.1 * (1.0 - k.powi(4)).powi(2) * (5.0 * adapting).cbrt();
    let n = background / WHITE[1];
    let nbb = 0.725 / n.powf(0.2);
    let [r, g, b] = std::array::from_fn(|i| compress(adapt[i] * cone[i], fl));
    Seen { n, aw: (2.0 * r + g + 0.05 * b) * nbb, nbb, c, nc, z: 1.48 + n.sqrt(), fl, adapt }
}

fn compress(value: f64, fl: f64) -> f64 {
    let t = (fl * value.abs() / 100.0).powf(0.42);
    value.signum() * 400.0 * t / (t + 27.13)
}
fn expand(value: f64, fl: f64) -> f64 {
    let t = (27.13 * value.abs() / (400.0 - value.abs())).max(0.0);
    value.signum() * 100.0 / fl * t.powf(1.0 / 0.42)
}

/// Hue in degrees and chroma.
fn hue_chroma(color: Color, seen: &Seen) -> (f64, f64) {
    let xyz = times(&TO_XYZ, [color.r, color.g, color.b].map(to_linear));
    let cone = times(&TO_CONE, xyz);
    let [r, g, b] = std::array::from_fn(|i| compress(seen.adapt[i] * cone[i], seen.fl));
    let a = (11.0 * r - 12.0 * g + b) / 11.0;
    let bb = (r + g - 2.0 * b) / 9.0;
    let hue = bb.atan2(a).to_degrees().rem_euclid(360.0);
    let p2 = (2.0 * r + g + 0.05 * b) * seen.nbb;
    let j = 100.0 * (p2 / seen.aw).powf(seen.c * seen.z);
    let e = 0.25 * ((hue.to_radians() + 2.0).cos() + 3.8);
    let u = (20.0 * r + 20.0 * g + 21.0 * b) / 20.0;
    let t = 50000.0 / 13.0 * e * seen.nc * seen.nbb * a.hypot(bb) / (u + 0.305);
    let alpha = t.powf(0.9) * (1.64 - 0.29f64.powf(seen.n)).powf(0.73);
    (hue, alpha * (j / 100.0).sqrt())
}

/// Linear RGB of a colour with this lightness `j`, chroma and hue.
fn from_jch(j: f64, chroma: f64, hue: f64, seen: &Seen) -> [f64; 3] {
    let h = hue.to_radians();
    let alpha = if j == 0.0 { 0.0 } else { chroma / (j / 100.0).sqrt() };
    let t = (alpha / (1.64 - 0.29f64.powf(seen.n)).powf(0.73)).powf(1.0 / 0.9);
    let e = 0.25 * ((h + 2.0).cos() + 3.8);
    let p1 = e * 50000.0 / 13.0 * seen.nc * seen.nbb;
    let p2 = seen.aw * (j / 100.0).powf(1.0 / seen.c / seen.z) / seen.nbb;
    let gamma = 23.0 * (p2 + 0.305) * t / (23.0 * p1 + 11.0 * t * h.cos() + 108.0 * t * h.sin());
    let (a, b) = (gamma * h.cos(), gamma * h.sin());
    let adapted = [
        (460.0 * p2 + 451.0 * a + 288.0 * b) / 1403.0,
        (460.0 * p2 - 891.0 * a - 261.0 * b) / 1403.0,
        (460.0 * p2 - 220.0 * a - 6300.0 * b) / 1403.0,
    ];
    let cone = std::array::from_fn(|i| expand(adapted[i], seen.fl) / seen.adapt[i]);
    times(&FROM_XYZ, times(&FROM_CONE, cone))
}

/// The colour of a hue and tone, with this chroma or as much of it as a screen can show.
fn solve(hue: f64, chroma: f64, tone: f64, seen: &Seen) -> Color {
    let y = luminance_of(tone);
    let grey = from_linear(y);
    if chroma < 0.5 || !(0.5..99.5).contains(&tone) {
        return Color { r: grey, g: grey, b: grey, a: 255 };
    }
    // The lightness that gives the tone's luminance, for one chroma; `None` outside the gamut.
    let with = |chroma: f64| {
        let (mut low, mut high) = (0.0, 100.0);
        let mut rgb = [0.0; 3];
        for _ in 0..40 {
            let j = (low + high) / 2.0;
            rgb = from_jch(j, chroma, hue, seen);
            let found = TO_XYZ[1][0] * rgb[0] + TO_XYZ[1][1] * rgb[1] + TO_XYZ[1][2] * rgb[2];
            if found < y { low = j } else { high = j }
        }
        rgb.iter().all(|c| (-0.01..=100.01).contains(c)).then_some(rgb)
    };
    let rgb = with(chroma).unwrap_or_else(|| {
        let (mut low, mut high) = (0.0, chroma);
        let mut best = [y; 3];
        for _ in 0..20 {
            let middle = (low + high) / 2.0;
            match with(middle) {
                Some(rgb) => (low, best) = (middle, rgb),
                None => high = middle,
            }
        }
        best
    });
    Color { r: from_linear(rgb[0]), g: from_linear(rgb[1]), b: from_linear(rgb[2]), a: 255 }
}

/// Hue in degrees and chroma.
pub fn hue_and_chroma(color: Color) -> (f64, f64) {
    hue_chroma(color, &seen())
}

/// The colour of a hue and tone, from 0, black, to 100, white, with this chroma or as much of it as a
/// screen can show.
pub fn color(hue: f64, chroma: f64, tone: f64) -> Color {
    solve(hue, chroma, tone, &seen())
}

/// The hue of `of` turned by `turn` degrees, at `tone`. The chroma is `chroma`, or that of `of` if it
/// is larger and `at_least` is set. A grey stays grey: it has no hue to take. What is asked again is remembered: a theme is asked for every
/// colour that is painted.
pub fn toned(of: Color, turn: f32, chroma: f32, at_least: bool, tone: f32) -> Color {
    type Key = ([u8; 3], u32, u32, bool, u32);
    thread_local!(static FOUND: RefCell<HashMap<Key, Color>> = RefCell::default());
    let key = ([of.r, of.g, of.b], turn.to_bits(), chroma.to_bits(), at_least, tone.to_bits());
    if let Some(found) = FOUND.with_borrow(|found| found.get(&key).copied()) {
        return found;
    }
    let seen = seen();
    let (hue, own) = hue_chroma(of, &seen);
    let chroma = if of.r == of.g && of.g == of.b {
        0.0
    } else if at_least {
        own.max(f64::from(chroma))
    } else {
        f64::from(chroma)
    };
    let color = solve((hue + f64::from(turn)).rem_euclid(360.0), chroma, f64::from(tone), &seen);
    // An animated brand colour must not fill the memory.
    FOUND.with_borrow_mut(|found| {
        if found.len() >= 4096 {
            found.clear();
        }
        found.insert(key, color);
    });
    color
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tones_of_a_seed() {
        let seed = Color::hex(0x6750a4ff);
        assert_eq!(toned(seed, 0.0, 48.0, true, 0.0), Color::BLACK);
        assert_eq!(toned(seed, 0.0, 48.0, true, 100.0), Color::WHITE);
        let container = toned(seed, 0.0, 48.0, true, 90.0);
        assert!(
            container.r.abs_diff(0xea) <= 3 && container.g.abs_diff(0xdd) <= 3 && container.b.abs_diff(0xff) <= 3,
            "{container}"
        );
    }
}

use earkeep_framework_scene::Font;
use swash::{
    FontRef,
    scale::{Render, ScaleContext, Source, StrikeWith, image::Content},
    zeno::{Angle, Cap, Format, Join, Mask, Stroke, Transform, Vector},
};

/// A drawn glyph or icon. `left` and `top` say where it goes from the pen, `top` upwards.
pub struct Bitmap {
    pub width: u32,
    pub height: u32,
    pub left: i32,
    pub top: i32,
    /// Four bytes per pixel in colour, multiplied by the coverage, as for emoji, or one of coverage.
    pub color: bool,
    pub data: Vec<u8>,
}

#[derive(Default)]
pub struct Rasterizer {
    scale: ScaleContext,
}

impl Rasterizer {
    /// `size` is in physical pixels and `offset` a part of one, to the right.
    pub fn glyph(
        &mut self,
        font: &Font,
        size: f32,
        coords: &[i16],
        id: u32,
        offset: f32,
        embolden: bool,
        skew: Option<f32>,
    ) -> Option<Bitmap> {
        let data = (*font.data).as_ref();
        if let Some(emoji) = crate::color::glyph(data, font.index, size, coords, id, offset, skew) {
            return Some(emoji);
        }
        let font_ref = FontRef::from_index(data, font.index as usize)?;
        #[cfg(target_vendor = "apple")]
        if self.no_picture(font, font_ref, size, id)
            && let Some(emoji) = crate::apple::glyph(&font_ref, size, id, offset, skew)
        {
            return Some(emoji);
        }
        let mut scaler = self
            .scale
            .builder_with_id(font_ref, [font.id, font.index as u64])
            .size(size)
            .normalized_coords(coords)
            .build();
        let mut image =
            Render::new(&[Source::ColorOutline(0), Source::ColorBitmap(StrikeWith::BestFit), Source::Outline])
                .format(Format::Alpha)
                .offset(Vector::new(offset, 0.0))
                .embolden(if embolden { size / 24.0 } else { 0.0 })
                .transform(skew.map(|s| Transform::skew(Angle::from_degrees(s), Angle::ZERO)))
                .render(&mut scaler, id as u16)?;
        if matches!(image.source, Source::ColorBitmap(_)) {
            // As it is in the font's PNG. The renderer takes colours multiplied by the coverage.
            for pixel in image.data.as_chunks_mut::<4>().0 {
                let coverage = u16::from(pixel[3]);
                pixel[..3].iter_mut().for_each(|c| *c = ((u16::from(*c) * coverage + 127) / 255) as u8);
            }
        }
        Some(Bitmap {
            width: image.placement.width,
            height: image.placement.height,
            left: image.placement.left,
            top: image.placement.top,
            color: image.content == Content::Color,
            data: image.data,
        })
    }

    /// Whether a font has pictures, and none for this glyph that can be read here.
    #[cfg(target_vendor = "apple")]
    fn no_picture(&mut self, font: &Font, font_ref: FontRef, size: f32, id: u32) -> bool {
        if font_ref.color_strikes().next().is_none() {
            return false;
        }
        let mut scaler = self.scale.builder_with_id(font_ref, [font.id, font.index as u64]).size(size).build();
        scaler.scale_color_bitmap(id as u16, StrikeWith::BestFit).is_none()
    }

    /// An SVG path, scaled by `scale`, filled or drawn with a round pen of `stroke` units.
    pub fn path(&mut self, path: &str, scale: f32, stroke: Option<f32>) -> Bitmap {
        let path = spelled_out(path);
        let mut mask = Mask::new(path.as_str());
        mask.transform(Some(Transform::scale(scale, scale)));
        if let Some(width) = stroke {
            let mut stroke = Stroke::new(width);
            stroke.join(Join::Round).cap(Cap::Round);
            mask.style(stroke);
        }
        let (data, placement) = mask.render();
        Bitmap {
            width: placement.width,
            height: placement.height,
            left: placement.left,
            top: placement.top,
            color: false,
            data,
        }
    }
}

/// The same path with the letter of each arc. SVG lets one arc follow another without it, and icons are full of that; the
/// parser here drops all but the first. It does not know exponents either.
fn spelled_out(path: &str) -> String {
    let (bytes, mut out) = (path.as_bytes(), String::with_capacity(path.len() * 2));
    // The letter of the arc, and which of its seven arguments is next.
    let (mut arc, mut i) = (None, 0);
    while let Some(&c) = bytes.get(i) {
        let start = i;
        i += 1;
        match c {
            b' ' | b',' | b'\t' | b'\n' | b'\r' => continue,
            b'0'..=b'9' | b'.' | b'-' | b'+' => {
                // The two flags are one digit each, with or without something between them.
                if !matches!(arc, Some((_, 3 | 4))) {
                    i = end_of_number(bytes, start);
                }
                if let Some((letter, 7)) = arc {
                    out.push(letter);
                    out.push(' ');
                    arc = Some((letter, 0));
                }
                arc = arc.map(|(letter, n)| (letter, n + 1));
            }
            _ if c.is_ascii() => arc = matches!(c, b'a' | b'A').then_some((c as char, 0)),
            // No path at all: as it is, for the parser to refuse.
            _ => return path.to_owned(),
        }
        let word = &path[start..i];
        match word.parse::<f32>() {
            Ok(number) if word.contains(['e', 'E']) => out.push_str(&number.to_string()),
            _ => out.push_str(word),
        }
        out.push(' ');
    }
    out
}
fn end_of_number(bytes: &[u8], start: usize) -> usize {
    let (mut has_dot, mut has_e, mut i) = (bytes[start] == b'.', false, start + 1);
    while let Some(&c) = bytes.get(i) {
        match c {
            b'0'..=b'9' => {}
            b'.' if !has_dot && !has_e => has_dot = true,
            b'e' | b'E' if !has_e => has_e = true,
            b'-' | b'+' if matches!(bytes[i - 1], b'e' | b'E') => {}
            _ => break,
        }
        i += 1;
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_arc_may_follow_another_without_its_letter() {
        assert_eq!(spelled_out("M2.1-3.5a1 1 0 010 .8Z"), "M 2.1 -3.5 a 1 1 0 0 1 0 .8 Z ");
        assert_eq!(spelled_out("a1,1 0 01-6 0 1 1 0 116 0"), "a 1 1 0 0 1 -6 0 a 1 1 0 1 1 6 0 ");
        assert_eq!(spelled_out("l1e-3.5"), "l 0.001 .5 ");
        // Lucide's eye as it comes, and with everything written out.
        let short = "M2.062 12.348a1 1 0 010-.696 10.75 10.75 0 0119.876 0 1 1 0 010 .696 10.75 10.75 0 01-19.876 0";
        let long = "M 2.062 12.348 a 1 1 0 0 1 0 -0.696 a 10.75 10.75 0 0 1 19.876 0 a 1 1 0 0 1 0 0.696 a 10.75 10.75 0 0 1 -19.876 0";
        let draw = |path: &str| {
            let mask = Mask::new(spelled_out(path).as_str()).style(Stroke::new(2.0)).render();
            (mask.1.width, mask.1.height, mask.0)
        };
        assert!(draw(short).0 > 20 && draw(short) == draw(long));
    }
}

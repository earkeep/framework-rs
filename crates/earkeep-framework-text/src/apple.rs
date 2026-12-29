//! Emoji that only Apple's own code can draw. The font of iOS has its pictures in a format that Apple keeps to itself, and
//! the one of macOS has a few that say no more than that they are another one mirrored.

use std::{cell::RefCell, ptr::NonNull};

use objc2_core_foundation::{CFRetained, CFString, CGAffineTransform, CGPoint, CGRect};
use objc2_core_graphics::{CGBitmapContextCreate, CGColorSpace, CGContext, CGImageAlphaInfo};
use objc2_core_text::{CTFont, CTFontOrientation};
use swash::{FontRef, StringId, TableProvider, tag_from_bytes};

use crate::raster::Bitmap;

thread_local! {
    /// The last font that was asked for, by its name and size, and what there was for it.
    static LAST: RefCell<Option<(String, f32, Option<CFRetained<CTFont>>)>> = const { RefCell::new(None) };
}

/// The font of the system that is the same as this one, or `None` if it is not one of the system's.
fn system_font(font: &FontRef, size: f32) -> Option<CFRetained<CTFont>> {
    let name = font.localized_strings().find_by_id(StringId::PostScript, None)?.to_string();
    // The emoji have a second face for the system's own use, with the same glyphs. It is not found by its name.
    let name = if name == ".AppleColorEmojiUI" { "AppleColorEmoji".to_owned() } else { name };
    LAST.with_borrow_mut(|last| {
        if let Some((_, _, font)) = last.as_ref().filter(|(n, s, _)| *n == name && *s == size) {
            return font.clone();
        }
        // SAFETY: there is no matrix, which may be null.
        let found = unsafe { CTFont::with_name(&CFString::from_str(&name), size.into(), std::ptr::null()) };
        // Another font would come for a name that is not known, and another version may have its glyphs in another order.
        // SAFETY: both only read.
        let (is_same, count) = unsafe { (found.post_script_name().to_string() == name, found.glyph_count()) };
        let found = (is_same && count == font.metrics(&[]).glyph_count as isize).then_some(found);
        *last = Some((name, size, found.clone()));
        found
    })
}

/// A glyph of a font with pictures. `offset` is a part of a pixel to the right, and `skew` in degrees.
pub fn glyph(font: &FontRef, size: f32, id: u32, offset: f32, skew: Option<f32>) -> Option<Bitmap> {
    font.table_by_tag(tag_from_bytes(b"sbix"))?;
    let font = system_font(font, size)?;
    let id = u16::try_from(id).ok()?;
    let mut bounds = CGRect::default();
    // SAFETY: there is one glyph, and room for one rectangle.
    unsafe { font.bounding_rects_for_glyphs(CTFontOrientation::Horizontal, NonNull::from(&id), &mut bounds, 1) };
    if bounds.size.width <= 0.0 || bounds.size.height <= 0.0 {
        return None;
    }
    let (low, high) = (bounds.origin.y, bounds.origin.y + bounds.size.height);
    let lean = skew.map_or(0.0, |degrees| f64::from(degrees).to_radians().tan());
    let ends = [bounds.origin.x, bounds.origin.x + bounds.size.width].map(|x| x + f64::from(offset));
    // A pixel more on each side, for edges that are smoothed.
    let left = (ends[0] + (low * lean).min(high * lean)).floor() as i32 - 1;
    let right = (ends[1] + (low * lean).max(high * lean)).ceil() as i32 + 1;
    let (bottom, top) = (low.floor() as i32 - 1, high.ceil() as i32 + 1);
    let (width, height) = ((right - left) as usize, (top - bottom) as usize);
    let mut data = vec![0_u8; width * height * 4];
    let space = CGColorSpace::new_device_rgb()?;
    // SAFETY: the pixels are there until after the last use of the context, and have the size that is said.
    let context = unsafe {
        CGBitmapContextCreate(
            data.as_mut_ptr().cast(),
            width,
            height,
            8,
            width * 4,
            Some(&space),
            CGImageAlphaInfo::PremultipliedLast.0,
        )
    }?;
    let matrix = CGAffineTransform {
        a: 1.0,
        b: 0.0,
        c: lean,
        d: 1.0,
        tx: f64::from(offset) - f64::from(left),
        ty: -f64::from(bottom),
    };
    CGContext::concat_ctm(Some(&context), matrix);
    // SAFETY: there is one glyph and one place.
    unsafe { font.draw_glyphs(NonNull::from(&id), NonNull::from(&CGPoint::ZERO), 1, &context) };
    drop(context);
    Some(Bitmap { width: width as u32, height: height as u32, left, top, color: true, data })
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use earkeep_framework_scene::Font;

    use super::*;
    use crate::{Paragraph, Rasterizer, Span, TextStyle};

    fn style() -> TextStyle {
        TextStyle {
            families: "".into(),
            size: 64.0,
            weight: 400.0,
            italic: false,
            line_height: None,
            letter_spacing: 0.0,
            underline: false,
            line_through: false,
        }
    }
    fn glyphs(text: &str) -> Vec<(Font, u32)> {
        let span = Span { text: text.into(), style: style() };
        let mut paragraph = Paragraph::new(vec![span], None, earkeep_framework_style::TextAlign::Start);
        paragraph.fit(None);
        let runs = paragraph.runs(|_| earkeep_framework_style::Color::BLACK).0;
        runs.into_iter()
            .flat_map(|run| run.glyphs.iter().map(|g| (run.font.clone(), g.id)).collect::<Vec<_>>())
            .collect()
    }

    fn font_of(text: &str) -> String {
        let (font, id) = glyphs(text).remove(0);
        assert_ne!(id, 0, "{text} is no box");
        let font = FontRef::from_index((*font.data).as_ref(), font.index as usize).unwrap();
        font.localized_strings().find_by_id(StringId::PostScript, None).unwrap().to_string()
    }

    #[test]
    fn signs_have_a_font_and_are_pictures_where_the_text_says_so() {
        for sign in ["☂", "❤", "☎", "✓", "★", "→"] {
            assert_ne!(font_of(sign), "AppleColorEmoji", "{sign}");
        }
        for emoji in ["😀", "❤️", "☂️", "👍🏽", "🇨🇿", "1️⃣"] {
            assert_eq!(font_of(emoji), "AppleColorEmoji", "{emoji}");
        }
        assert_eq!(font_of("1 ❤️"), font_of("a"));
    }
    #[test]
    fn an_emoji_that_is_another_one_mirrored_is_drawn() {
        let (font, id) = glyphs("🏃‍♂️‍➡️").remove(0);
        let drawn = Rasterizer::default().glyph(&font, 32.0, &[], id, 0.0, false, None).unwrap();
        assert!(drawn.color && drawn.data.iter().any(|v| *v > 200));
    }
    #[test]
    fn the_face_for_the_system_has_the_same_pictures() {
        let (font, id) = glyphs("😀").remove(0);
        let faces = [0, 1].map(|i| FontRef::from_index((*font.data).as_ref(), i).unwrap());
        let [a, b] = faces.map(|face| glyph(&face, 32.0, id, 0.0, None).unwrap().data);
        assert!(a == b && a.iter().any(|v| *v > 200));
    }
    #[test]
    fn an_emoji_is_the_same_as_the_picture_in_the_font() {
        for text in ["😀", "👍", "❤️"] {
            let (font, id) = glyphs(text).remove(0);
            let theirs = Rasterizer::default().glyph(&font, 64.0, &[], id, 0.0, false, None).unwrap();
            let font = FontRef::from_index((*font.data).as_ref(), font.index as usize).unwrap();
            let ours = glyph(&font, 64.0, id, 0.0, None).unwrap();
            assert!(ours.color && theirs.color);
            for y in 0..theirs.height as i32 {
                for x in 0..theirs.width as i32 {
                    let at = |b: &Bitmap, x: i32, y: i32| {
                        let start = ((y * b.width as i32 + x) * 4) as usize;
                        [0, 1, 2, 3].map(|i| i32::from(b.data[start + i]))
                    };
                    let (a, b) = (at(&theirs, x, y), at(&ours, x + theirs.left - ours.left, y - theirs.top + ours.top));
                    assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() <= 2), "{text} at {x}, {y}: {a:?} {b:?}");
                }
            }
        }
    }
}

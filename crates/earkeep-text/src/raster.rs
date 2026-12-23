use earkeep_scene::Font;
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
    /// Four bytes per pixel in colour, as for emoji, or one of coverage.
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
        let font_ref = FontRef::from_index(data, font.index as usize)?;
        let mut scaler = self
            .scale
            .builder_with_id(font_ref, [font.id, font.index as u64])
            .size(size)
            .normalized_coords(coords)
            .build();
        let image = Render::new(&[Source::ColorOutline(0), Source::ColorBitmap(StrikeWith::BestFit), Source::Outline])
            .format(Format::Alpha)
            .offset(Vector::new(offset, 0.0))
            .embolden(if embolden { size / 24.0 } else { 0.0 })
            .transform(skew.map(|s| Transform::skew(Angle::from_degrees(s), Angle::ZERO)))
            .render(&mut scaler, id as u16)?;
        Some(Bitmap {
            width: image.placement.width,
            height: image.placement.height,
            left: image.placement.left,
            top: image.placement.top,
            color: image.content == Content::Color,
            data: image.data,
        })
    }

    /// An SVG path, scaled by `scale`, filled or drawn with a round pen of `stroke` units.
    pub fn path(&mut self, path: &str, scale: f32, stroke: Option<f32>) -> Bitmap {
        let mut mask = Mask::new(path);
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

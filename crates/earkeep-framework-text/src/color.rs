//! Emoji drawn from layers with gradients (version 1 of COLR), as Android's are. swash knows the older kinds.

use skrifa::{
    FontRef, GlyphId, MetadataProvider,
    color::{Brush, ColorGlyphFormat, ColorPainter, ColorStop, CompositeMode, Extend, Transform as Matrix},
    instance::{NormalizedCoord, Size},
    outline::{DrawSettings, OutlinePen},
    raw::types::{BoundingBox, Point as FontPoint},
};
use tiny_skia::{
    BlendMode, Color, FillRule, GradientStop, LinearGradient, Mask, Paint, Path, PathBuilder, Pixmap, PixmapPaint,
    Point, RadialGradient, Rect, Shader, SpreadMode, SweepGradient, Transform,
};

use crate::Bitmap;

/// Larger ones have no room in an atlas.
const LARGEST: f32 = 2048.0;

/// `None` if the font has no such picture for the glyph.
pub fn glyph(
    data: &[u8],
    index: u32,
    size: f32,
    coords: &[i16],
    id: u32,
    offset: f32,
    skew: Option<f32>,
) -> Option<Bitmap> {
    let font = FontRef::from_index(data, index).ok()?;
    let picture = font.color_glyphs().get_with_format(GlyphId::new(id), ColorGlyphFormat::ColrV1)?;
    let coords: Vec<_> = coords.iter().map(|&c| NormalizedCoord::from_bits(c)).collect();
    let em = f32::from(font.metrics(Size::unscaled(), coords.as_slice()).units_per_em);
    // Fonts need not say how large a picture is. This is more than any takes, and the rest is cut off below.
    let bounds = picture.bounding_box(coords.as_slice(), Size::unscaled()).unwrap_or(BoundingBox {
        x_min: -em,
        y_min: -em,
        x_max: 2.0 * em,
        y_max: 2.0 * em,
    });
    let scale = size / em;
    let slant = skew.map_or(0.0, |degrees| degrees.to_radians().tan());
    let place = Transform::from_row(scale, 0.0, slant * scale, -scale, offset, 0.0);
    let bounds = rect(bounds)?.transform(place)?;
    let (left, top) = (bounds.left().floor(), bounds.top().floor());
    let (width, height) = (bounds.right().ceil() - left, bounds.bottom().ceil() - top);
    if width > LARGEST || height > LARGEST {
        return None;
    }
    let mut painter = Painter {
        palette: font.color_palettes().get(0)?.colors().iter().map(|c| [c.red, c.green, c.blue, c.alpha]).collect(),
        coords: &coords,
        layers: vec![Pixmap::new(width as u32, height as u32)?],
        places: vec![place.post_translate(-left, -top)],
        clips: vec![None],
        font,
    };
    picture.paint(coords.as_slice(), &mut painter).ok()?;
    trimmed(&painter.layers.pop()?, left as i32, -top as i32)
}

/// Without what is empty around it.
fn trimmed(image: &Pixmap, left: i32, top: i32) -> Option<Bitmap> {
    let (width, height) = (image.width() as usize, image.height() as usize);
    let is_drawn = |x: usize, y: usize| image.pixels()[y * width + x].alpha() > 0;
    let (mut rows, mut columns) = (height..0, width..0);
    for y in 0..height {
        for x in (0..width).filter(|&x| is_drawn(x, y)) {
            rows = rows.start.min(y)..y + 1;
            columns = columns.start.min(x)..columns.end.max(x + 1);
        }
    }
    if rows.is_empty() {
        return None;
    }
    let row = |y: usize| &image.data()[(y * width + columns.start) * 4..(y * width + columns.end) * 4];
    Some(Bitmap {
        width: columns.len() as u32,
        height: rows.len() as u32,
        left: left + columns.start as i32,
        top: top - rows.start as i32,
        color: true,
        data: rows.clone().flat_map(row).copied().collect(),
    })
}

struct Painter<'a> {
    font: FontRef<'a>,
    palette: Vec<[u8; 4]>,
    coords: &'a [NormalizedCoord],
    /// The last of each is the one in use.
    layers: Vec<Pixmap>,
    places: Vec<Transform>,
    clips: Vec<Option<Mask>>,
}

impl Painter<'_> {
    fn place(&self) -> Transform {
        *self.places.last().expect("the first stays")
    }

    fn outline(&self, id: GlyphId) -> Option<Path> {
        let mut pen = Pen(PathBuilder::new());
        let settings = DrawSettings::unhinted(Size::unscaled(), self.coords);
        self.font.outline_glyphs().get(id)?.draw(settings, &mut pen).ok()?;
        pen.0.finish()
    }

    /// What has no outline lets nothing through.
    fn clip(&mut self, path: Option<Path>) {
        let (canvas, place) = (self.layers.last().expect("the first stays"), self.place());
        let mut mask = self.clips.last().cloned().flatten();
        if let Some(path) = &path
            && let Some(mask) = &mut mask
        {
            mask.intersect_path(path, FillRule::Winding, true, place);
        } else {
            mask = Mask::new(canvas.width(), canvas.height());
            if let (Some(path), Some(mask)) = (&path, &mut mask) {
                mask.fill_path(path, FillRule::Winding, true, place);
            }
        }
        self.clips.push(mask);
    }

    fn color(&self, index: u16, alpha: f32) -> Color {
        // One that is not there is the colour of the text, which is not known here. swash takes the same grey.
        let [r, g, b, a] = self.palette.get(usize::from(index)).copied().unwrap_or([128, 128, 128, 255]);
        let mut color = Color::from_rgba8(r, g, b, a);
        color.apply_opacity(alpha.clamp(0.0, 1.0));
        color
    }

    /// `None` for one that draws nothing.
    fn shader(&self, brush: &Brush<'_>, place: Transform) -> Option<Shader<'static>> {
        let colors = |stops: &[ColorStop]| -> Vec<(f32, Color)> {
            stops.iter().map(|s| (s.offset, self.color(s.palette_index, s.alpha))).collect()
        };
        match *brush {
            Brush::Solid { palette_index, alpha } => Some(Shader::SolidColor(self.color(palette_index, alpha))),
            Brush::LinearGradient { p0, p1, color_stops, extend } => {
                LinearGradient::new(point(p0), point(p1), shades(&colors(color_stops)), spread(extend), place)
            }
            Brush::RadialGradient { c0, r0, c1, r1, color_stops, extend } => {
                let mut stops = colors(color_stops);
                let (from, to) = seen(r0, r1, extend, &mut stops)?;
                let center = |t: f32| Point::from_xy(c0.x + (c1.x - c0.x) * t, c0.y + (c1.y - c0.y) * t);
                let radius = |t: f32| (r0 + (r1 - r0) * t).max(0.0);
                let (start, end) = (center(from), center(to));
                RadialGradient::new(start, radius(from), end, radius(to), shades(&stops), spread(extend), place)
            }
            Brush::SweepGradient { c0, start_angle, end_angle, color_stops, extend } => {
                let mut stops = colors(color_stops);
                let (mut start, mut end) = (start_angle, end_angle);
                if start > end {
                    (start, end) = (end, start);
                    stops.reverse();
                    stops.iter_mut().for_each(|(at, _)| *at = 1.0 - *at);
                }
                // All of the colours in one place: the first is before it, and the last after.
                if start == end && extend == Extend::Pad {
                    start -= 0.01;
                }
                // The angles go clockwise, and the font has y upwards.
                let center = Point::from_xy(c0.x, -c0.y);
                SweepGradient::new(center, start, end, shades(&stops), spread(extend), place.pre_scale(1.0, -1.0))
            }
        }
    }

    fn draw(&mut self, path: &Path, brush: &Brush<'_>, of_brush: Transform, place: Transform) {
        let Some(shader) = self.shader(brush, of_brush) else { return };
        let paint = Paint { shader, ..Paint::default() };
        let clip = self.clips.last().and_then(Option::as_ref);
        let canvas = self.layers.last_mut().expect("the first stays");
        canvas.fill_path(path, &paint, FillRule::Winding, place, clip);
    }
}

impl ColorPainter for Painter<'_> {
    fn push_transform(&mut self, by: Matrix) {
        self.places.push(self.place().pre_concat(transform(by)));
    }

    fn pop_transform(&mut self) {
        self.places.pop();
    }

    fn push_clip_glyph(&mut self, id: GlyphId) {
        self.clip(self.outline(id));
    }

    fn push_clip_box(&mut self, bounds: BoundingBox<f32>) {
        self.clip(rect(bounds).map(PathBuilder::from_rect));
    }

    fn pop_clip(&mut self) {
        self.clips.pop();
    }

    fn fill(&mut self, brush: Brush<'_>) {
        let canvas = self.layers.last().expect("the first stays");
        if let Some(all) = Rect::from_xywh(0.0, 0.0, canvas.width() as f32, canvas.height() as f32) {
            self.draw(&PathBuilder::from_rect(all), &brush, self.place(), Transform::identity());
        }
    }

    fn fill_glyph(&mut self, id: GlyphId, of_brush: Option<Matrix>, brush: Brush<'_>) {
        if let Some(path) = self.outline(id) {
            self.draw(&path, &brush, of_brush.map_or(Transform::identity(), transform), self.place());
        }
    }

    /// The clip counts once, when the layer is put on the one below.
    fn push_layer(&mut self, _mode: CompositeMode) {
        let below = self.layers.last().expect("the first stays");
        let layer = Pixmap::new(below.width(), below.height()).expect("as large as the one below");
        self.layers.push(layer);
        self.clips.push(None);
    }

    fn pop_layer_with_mode(&mut self, mode: CompositeMode) {
        self.clips.pop();
        let layer = self.layers.pop().expect("pushed before");
        let paint = PixmapPaint { blend_mode: blend(mode), ..PixmapPaint::default() };
        let clip = self.clips.last().and_then(Option::as_ref);
        let below = self.layers.last_mut().expect("the first stays");
        below.draw_pixmap(0, 0, layer.as_ref(), &paint, Transform::identity(), clip);
    }
}

/// Which part of a gradient between circles to draw, where 0 is the first and 1 the last, and the stops for that part.
/// A radius may be less than nothing, and what has such a one is not seen.
fn seen(r0: f32, r1: f32, extend: Extend, stops: &mut Vec<(f32, Color)>) -> Option<(f32, f32)> {
    let (grows, least) = (r1 - r0, r0.min(r1));
    if least >= 0.0 {
        return Some((0.0, 1.0));
    }
    if grows == 0.0 {
        return None;
    }
    if extend != Extend::Pad {
        // It looks the same some rounds further.
        let rounds = (-least / grows.abs()).ceil();
        let rounds = if extend == Extend::Reflect { (rounds / 2.0).ceil() * 2.0 } else { rounds } * grows.signum();
        return Some((rounds, rounds + 1.0));
    }
    let nothing = -r0 / grows;
    let (from, to) = if grows > 0.0 {
        (nothing, if nothing < 1.0 { 1.0 } else { nothing + 1.0 })
    } else {
        (if nothing > 0.0 { 0.0 } else { nothing - 1.0 }, nothing)
    };
    let (first, last) = (color_at(stops, from)?, color_at(stops, to)?);
    stops.retain(|&(at, _)| from < at && at < to);
    stops.iter_mut().for_each(|(at, _)| *at = (*at - from) / (to - from));
    stops.insert(0, (0.0, first));
    stops.push((1.0, last));
    Some((from, to))
}

fn color_at(stops: &[(f32, Color)], at: f32) -> Option<Color> {
    let after = stops.iter().position(|&(offset, _)| offset > at);
    let (before, after) = match after {
        Some(0) => return Some(stops[0].1),
        Some(after) => (stops[after - 1], stops[after]),
        None => return stops.last().map(|s| s.1),
    };
    let part = (at - before.0) / (after.0 - before.0);
    let mix = |a: f32, b: f32| a + (b - a) * part;
    let (a, b) = (before.1, after.1);
    Color::from_rgba(
        mix(a.red(), b.red()),
        mix(a.green(), b.green()),
        mix(a.blue(), b.blue()),
        mix(a.alpha(), b.alpha()),
    )
}

/// A little before the end is early enough for a colour that another follows there: that one is then seen after it.
const NEARLY: f32 = 0.9999;

fn shades(stops: &[(f32, Color)]) -> Vec<GradientStop> {
    let last = stops.len().saturating_sub(1);
    let place = |(i, &(at, color))| GradientStop::new(if i < last { f32::min(at, NEARLY) } else { at }, color);
    stops.iter().enumerate().map(place).collect()
}

struct Pen(PathBuilder);
impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, y);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.0.quad_to(x1, y1, x, y);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.0.cubic_to(x1, y1, x2, y2, x, y);
    }
    fn close(&mut self) {
        self.0.close();
    }
}

fn point(p: FontPoint<f32>) -> Point {
    Point::from_xy(p.x, p.y)
}

fn rect(b: BoundingBox<f32>) -> Option<Rect> {
    Rect::from_ltrb(b.x_min, b.y_min, b.x_max, b.y_max)
}

fn transform(m: Matrix) -> Transform {
    Transform::from_row(m.xx, m.yx, m.xy, m.yy, m.dx, m.dy)
}

fn spread(extend: Extend) -> SpreadMode {
    match extend {
        Extend::Repeat => SpreadMode::Repeat,
        Extend::Reflect => SpreadMode::Reflect,
        _ => SpreadMode::Pad,
    }
}

fn blend(mode: CompositeMode) -> BlendMode {
    match mode {
        CompositeMode::Clear => BlendMode::Clear,
        CompositeMode::Src => BlendMode::Source,
        CompositeMode::Dest => BlendMode::Destination,
        CompositeMode::DestOver => BlendMode::DestinationOver,
        CompositeMode::SrcIn => BlendMode::SourceIn,
        CompositeMode::DestIn => BlendMode::DestinationIn,
        CompositeMode::SrcOut => BlendMode::SourceOut,
        CompositeMode::DestOut => BlendMode::DestinationOut,
        CompositeMode::SrcAtop => BlendMode::SourceAtop,
        CompositeMode::DestAtop => BlendMode::DestinationAtop,
        CompositeMode::Xor => BlendMode::Xor,
        CompositeMode::Plus => BlendMode::Plus,
        CompositeMode::Screen => BlendMode::Screen,
        CompositeMode::Overlay => BlendMode::Overlay,
        CompositeMode::Darken => BlendMode::Darken,
        CompositeMode::Lighten => BlendMode::Lighten,
        CompositeMode::ColorDodge => BlendMode::ColorDodge,
        CompositeMode::ColorBurn => BlendMode::ColorBurn,
        CompositeMode::HardLight => BlendMode::HardLight,
        CompositeMode::SoftLight => BlendMode::SoftLight,
        CompositeMode::Difference => BlendMode::Difference,
        CompositeMode::Exclusion => BlendMode::Exclusion,
        CompositeMode::Multiply => BlendMode::Multiply,
        CompositeMode::HslHue => BlendMode::Hue,
        CompositeMode::HslSaturation => BlendMode::Saturation,
        CompositeMode::HslColor => BlendMode::Color,
        CompositeMode::HslLuminosity => BlendMode::Luminosity,
        _ => BlendMode::SourceOver,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use font_test_data::{COLRV0V1, COLRV1_NO_CLIPLIST};

    use super::*;

    fn draw(font: &[u8], id: u32) -> Option<Bitmap> {
        glyph(font, 0, 64.0, &[], id, 0.0, None)
    }

    #[test]
    fn layers_and_gradients_are_drawn() {
        // A circle whose colours go around it.
        let image = draw(COLRV0V1, 60).unwrap();
        assert!(image.color && image.data.len() == (image.width * image.height * 4) as usize);
        let colors: HashSet<_> = image.data.chunks(4).filter(|c| c[3] == 255).collect();
        assert!(colors.len() > 100, "{}", colors.len());

        let drawn = (0..221).filter(|&id| draw(COLRV0V1, id).is_some()).count();
        assert!(drawn > 150, "{drawn}");
        assert!(draw(COLRV0V1, 0).is_none(), "what is no picture is left to swash");
    }

    #[test]
    fn a_picture_whose_size_is_not_told_has_nothing_empty_around_it() {
        let image = draw(COLRV1_NO_CLIPLIST, 1).unwrap();
        assert!(image.width < 100 && image.height < 100, "{} {}", image.width, image.height);
        let row = |y: u32| &image.data[(y * image.width * 4) as usize..][..(image.width * 4) as usize];
        assert!(row(0).iter().any(|&b| b > 0) && row(image.height - 1).iter().any(|&b| b > 0));
    }

    #[test]
    fn a_circle_of_less_than_nothing_is_cut_off() {
        let (red, blue) = (Color::from_rgba8(255, 0, 0, 255), Color::from_rgba8(0, 0, 255, 255));
        let part = |r0, r1, extend| {
            let mut stops = vec![(0.0, red), (1.0, blue)];
            seen(r0, r1, extend, &mut stops).map(|part| (part, stops[0].1.red(), stops.last().unwrap().1.red()))
        };
        assert_eq!(part(1.0, 2.0, Extend::Pad), Some(((0.0, 1.0), 1.0, 0.0)));
        assert_eq!(part(-1.0, 1.0, Extend::Pad), Some(((0.5, 1.0), 0.5, 0.0)));
        assert_eq!(part(1.0, -1.0, Extend::Pad), Some(((0.0, 0.5), 1.0, 0.5)));
        assert_eq!(part(-2.0, -1.0, Extend::Pad), Some(((2.0, 3.0), 0.0, 0.0)), "only what follows the last");
        assert_eq!(part(-1.0, 1.0, Extend::Repeat), Some(((1.0, 2.0), 1.0, 0.0)));
        assert_eq!(part(-1.0, 1.0, Extend::Reflect), Some(((2.0, 3.0), 1.0, 0.0)));
        assert_eq!(part(-1.0, -1.0, Extend::Pad), None);
    }
}

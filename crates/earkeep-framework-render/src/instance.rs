use bytemuck::{Pod, Zeroable};
use earkeep_framework_scene::{Affine, Fill, Image, Prim, Rect, Scene, Shape};
use earkeep_framework_style::Color;

use crate::atlas::{Atlas, Place};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Instance {
    rect: [f32; 4],
    radii: [f32; 4],
    border: [f32; 4],
    /// The colours of the fill, or of the glyph, icon or shadow in the first place.
    colors: [u32; 4],
    stops: [f32; 4],
    border_colors: [u32; 4],
    /// The turning and scaling part of the transform.
    matrix: [f32; 4],
    /// Where it moves to, the opacity, and what kind of thing this is.
    place: [f32; 4],
    clip: [f32; 4],
    clip_radii: [f32; 4],
    /// Where the bitmap is in its atlas, in pixels.
    source: [f32; 4],
    /// The gradient's direction, its number of stops, and the shadow's blur.
    more: [f32; 4],
}

impl Instance {
    pub const ATTRIBUTES: [wgpu::VertexAttribute; 12] = wgpu::vertex_attr_array![
        0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Uint32x4, 4 => Float32x4, 5 => Uint32x4,
        6 => Float32x4, 7 => Float32x4, 8 => Float32x4, 9 => Float32x4, 10 => Float32x4, 11 => Float32x4
    ];

    fn new(rect: Rect, prim: &Prim, kind: f32) -> Self {
        let [a, b, c, d, e, f] = prim.transform.0;
        Self {
            rect: four(rect),
            matrix: [a, b, c, d],
            place: [e, f, prim.opacity, kind],
            clip: four(prim.clip.rect),
            clip_radii: prim.clip.radii,
            ..Zeroable::zeroed()
        }
    }

    /// What lays down the picture of a group.
    pub fn picture(rect: Rect, opacity: f32) -> Self {
        Self {
            rect: four(rect),
            matrix: [1.0, 0.0, 0.0, 1.0],
            place: [0.0, 0.0, opacity, PICTURE],
            clip: four(rect),
            ..Zeroable::zeroed()
        }
    }

    /// Takes out the opacity that the group around it has.
    pub fn unfade(&mut self, opacity: f32) {
        self.place[2] = (self.place[2] / opacity).min(1.0);
    }

    pub fn is_mask(&self) -> bool {
        self.place[3] == MASK
    }
    pub fn is_hole(&self) -> bool {
        self.place[3] == HOLE
    }
    pub fn is_page(&self) -> bool {
        self.place[3] == PAGE
    }
    pub fn is_picture(&self) -> bool {
        self.place[3] == PICTURE
    }

    /// [`Self::bounds`] with the soft edges and the blur around it.
    pub fn reach(&self) -> Rect {
        let around = if self.is_shadow() { self.more[2] * 3.0 + 1.0 } else { 1.0 };
        let [x, y, w, h] = self.rect;
        let rect = Rect::new(x, y, w, h).grow(around);
        Self { rect: four(rect), ..*self }.bounds()
    }

    pub fn is_shadow(&self) -> bool {
        [SHADOW, OUTER_SHADOW].contains(&self.place[3])
    }

    /// Where it can draw, in logical pixels of the window.
    pub fn bounds(&self) -> Rect {
        let rect = |[x, y, w, h]: [f32; 4]| Rect::new(x, y, w, h);
        let [a, b, c, d] = self.matrix;
        let [e, f, ..] = self.place;
        Affine([a, b, c, d, e, f]).bounds(rect(self.rect)).intersect(rect(self.clip))
    }

    /// Where a backdrop finds what it shows: `shown`, in logical pixels of the window, is at
    /// `slot` of the small picture.
    pub fn reads(&mut self, shown: [f32; 4], slot: [f32; 4]) {
        (self.stops, self.source) = (shown, slot);
    }
}

const BOX: f32 = 0.0;
const SHADOW: f32 = 1.0;
const MASK: f32 = 2.0;
const COLOR: f32 = 3.0;
const DOTS: f32 = 4.0;
const OUTER_SHADOW: f32 = 5.0;
const INSET_SHADOW: f32 = 6.0;
const BACKDROP: f32 = 7.0;
const RIM: f32 = 8.0;
const PICTURE: f32 = 9.0;
const HOLE: f32 = 10.0;
const PAGE: f32 = 11.0;

/// A `backdrop-filter` among the instances, for [`crate::glass`].
pub struct Backdrop {
    pub instance: usize,
    /// The first instance that is drawn only after it is filled: itself, or the start of its group.
    pub from: usize,
    /// The pixels of the frame that are seen through it.
    pub region: [u32; 4],
    /// The blur, in pixels of the frame.
    pub sigma: f32,
}

/// In physical pixels. What is larger is drawn from a smaller bitmap: the atlas has room for so much.
const LARGEST_GLYPH: f32 = 256.0;
const LARGEST_ICON: f32 = 512.0;
const LARGEST_SVG: f32 = 1024.0;
/// Too small to see.
const SMALLEST_GLYPH: f32 = 1.5;
/// Where in a pixel a larger letter starts makes no difference.
const SUBPIXEL_UNTIL: f32 = 48.0;

fn four(r: Rect) -> [f32; 4] {
    [r.x, r.y, r.w, r.h]
}
fn pack(c: Color) -> u32 {
    u32::from_le_bytes([c.r, c.g, c.b, c.a])
}

/// What is behind everything, and how many of the first shapes that takes the place of. Clearing
/// to a colour costs the GPU nothing, and painting the whole window with it does.
pub fn background(scene: &Scene) -> (Color, usize) {
    let window = Rect::new(0.0, 0.0, scene.size.0, scene.size.1);
    let covers = |rect: Rect| rect.intersect(window) == window;
    let mut found = (scene.background, 0);
    for (i, prim) in scene.prims.iter().enumerate() {
        let Shape::Quad { rect, radii, fill: Fill::Solid(color), border, .. } = &prim.shape else { break };
        let plain = [radii, border, &prim.clip.radii].into_iter().flatten().all(|v| *v == 0.0);
        let whole = covers(prim.transform.bounds(*rect)) && covers(prim.clip.rect);
        if !(plain && whole && prim.transform.is_upright() && prim.opacity == 1.0 && color.a == 255) {
            break;
        }
        found = (*color, i + 1);
    }
    found
}

/// What there is to draw.
pub struct Collected {
    pub list: Vec<Instance>,
    pub backdrops: Vec<Backdrop>,
    /// At which instance each primitive starts, and where the last one ends.
    pub marks: Vec<usize>,
    /// The pictures of the pages of the web, in the order of their instances.
    pub pages: Vec<(u64, Image)>,
}

/// `frame` is the size of the target in pixels. `cuts` says whether pages of the web are seen through it.
pub fn collect(scene: &Scene, from: usize, atlas: &mut Atlas, frame: (u32, u32), cuts: bool) -> Collected {
    let scale = scene.scale;
    let mut out = Vec::with_capacity(scene.prims.len());
    let mut backdrops = Vec::new();
    let mut pages = Vec::new();
    let window = Rect::new(0.0, 0.0, scene.size.0, scene.size.1);
    let mut marks = vec![0; from];
    for prim in &scene.prims[from..] {
        marks.push(out.len());
        if prim.clip.rect.is_empty() {
            continue;
        }
        match &prim.shape {
            Shape::Quad { rect, radii, fill, border, border_colors } => {
                let mut it = Instance {
                    radii: *radii,
                    border: *border,
                    border_colors: border_colors.map(pack),
                    ..Instance::new(*rect, prim, BOX)
                };
                match fill {
                    Fill::None => {}
                    Fill::Solid(color) => (it.colors[0], it.more[1]) = (pack(*color), 1.0),
                    Fill::Linear { angle, stops } => {
                        it.more = [angle.sin(), stops.len().min(4) as f32, 0.0, -angle.cos()];
                        for (i, (color, at)) in stops.iter().take(4).enumerate() {
                            (it.colors[i], it.stops[i]) = (pack(*color), *at);
                        }
                    }
                }
                out.push(it);
            }
            Shape::Shadow { rect, radii, blur, color } => {
                let mut it = Instance { radii: *radii, ..Instance::new(*rect, prim, SHADOW) };
                it.colors[0] = pack(*color);
                it.more[2] = blur / 2.0;
                out.push(it);
            }
            Shape::CutShadow { rect, radii, edge, edge_radii, blur, color, inset } => {
                let (quad, quad_radii, other, other_radii, kind) = if *inset {
                    (edge, edge_radii, rect, radii, INSET_SHADOW)
                } else {
                    (rect, radii, edge, edge_radii, OUTER_SHADOW)
                };
                let mut it = Instance { radii: *quad_radii, ..Instance::new(*quad, prim, kind) };
                (it.stops, it.source) = (four(*other), *other_radii);
                it.colors[0] = pack(*color);
                it.more[2] = blur / 2.0;
                out.push(it);
            }
            Shape::Backdrop { rect, radii, blur, saturate, brightness, refraction } => {
                // A lens sees past its edge.
                let seen = prim.transform.bounds(rect.grow(*refraction)).intersect(prim.clip.rect).intersect(window);
                let shows = prim.transform.bounds(*rect).intersect(prim.clip.rect).intersect(window);
                let per = (frame.0 as f32 / window.w, frame.1 as f32 / window.h);
                let (left, top) = ((seen.x * per.0).floor() as u32, (seen.y * per.1).floor() as u32);
                let right = ((seen.right() * per.0).ceil() as u32).min(frame.0);
                let bottom = ((seen.bottom() * per.1).ceil() as u32).min(frame.1);
                if shows.is_empty() || right <= left || bottom <= top || prim.opacity <= 0.0 {
                    continue;
                }
                let mut it = Instance { radii: *radii, ..Instance::new(*rect, prim, BACKDROP) };
                it.more = [*refraction, *saturate, *brightness, 0.0];
                backdrops.push(Backdrop {
                    instance: out.len(),
                    from: out.len(),
                    region: [left, top, right - left, bottom - top],
                    sigma: blur * prim.transform.zoom() * scale,
                });
                out.push(it);
            }
            Shape::Rim { rect, radii, strength } => {
                let mut it = Instance { radii: *radii, ..Instance::new(*rect, prim, RIM) };
                it.more[0] = *strength;
                out.push(it);
            }
            Shape::Glyphs(run) => {
                let to = Pixels::of(prim, scale);
                let sharpest = LARGEST_GLYPH / (run.size * scale).max(0.01);
                let (raster, ratio) = to.raster(sharpest);
                let size = run.size * to.zoom * scale;
                if size < SMALLEST_GLYPH {
                    continue;
                }
                for glyph in &run.glyphs {
                    let (x, y) = to.point(glyph.x, glyph.y);
                    if !to.shows(Rect::new(x - size, y - size * 2.0, size * 4.0, size * 4.0)) {
                        continue;
                    }
                    let fine = ratio == 1.0 && size <= SUBPIXEL_UNTIL;
                    // On whole pixels, so that they are sharp. Across, a quarter of a pixel is as
                    // fine as anyone sees.
                    let quarters = (x * 4.0).round();
                    let (x, y, part) = if fine {
                        ((quarters / 4.0).floor(), y.round(), quarters.rem_euclid(4.0) as u8)
                    } else {
                        (x, y, 0)
                    };
                    let Some(place) = atlas.glyph(run, glyph.id, raster * scale, part) else { continue };
                    out.push(to.bitmap(x, y, ratio, &place, run.color));
                }
            }
            Shape::Icon { path, rect, view_box, stroke, color } => {
                let to = Pixels::of(prim, scale);
                let size = rect.w.min(rect.h);
                let (raster, ratio) = to.raster(LARGEST_ICON / (size * scale).max(0.01));
                let Some(place) = atlas.icon(path, size * raster * scale / view_box, *stroke) else { continue };
                let (x, y) = to.point(rect.x + (rect.w - size) / 2.0, rect.y + (rect.h - size) / 2.0);
                let (x, y) = if ratio == 1.0 { (x.round(), y.round()) } else { (x, y) };
                // From its top down, and not up from a line as letters.
                out.push(to.bitmap(x, y, ratio, &Place { top: -place.top, ..place }, *color));
            }
            Shape::Dots { rect, at, step, radius, color } => {
                let mut it = Instance::new(*rect, prim, DOTS);
                it.colors[0] = pack(*color);
                it.more = [at.x, *step, *radius, at.y];
                out.push(it);
            }
            Shape::Svg { svg, rect, source, radii, color } => {
                let to = Pixels::of(prim, scale);
                let (raster, _) = to.raster(f32::MAX);
                let whole = |part: f32, of: f32| (part * raster * scale / of.max(0.0001)).round().max(1.0);
                let (w, h) = (whole(rect.w, source.w), whole(rect.h, source.h));
                let less = (LARGEST_SVG / w.max(h)).min(1.0);
                let size = ((w * less).round().max(1.0) as u32, (h * less).round().max(1.0) as u32);
                let Some(place) = atlas.svg(svg, size, *color) else { continue };
                let mut it = Instance { radii: *radii, ..Instance::new(*rect, prim, COLOR) };
                if prim.transform.is_upright() && !prim.moving {
                    // On whole pixels, as the drawing is.
                    let snapped = prim.transform.bounds(*rect).snap(scale);
                    it = Instance { radii: radii.map(|r| r * to.zoom), ..Instance::new(snapped, prim, COLOR) };
                    (it.matrix, it.place[0], it.place[1]) = ([1.0, 0.0, 0.0, 1.0], 0.0, 0.0);
                }
                it.source = part_of(&place, source);
                out.push(it);
            }
            Shape::Image { image, rect, source, radii } => {
                let Some(place) = atlas.image(image) else { continue };
                let mut it = Instance { radii: *radii, ..Instance::new(*rect, prim, COLOR) };
                it.source = part_of(&place, source);
                out.push(it);
            }
            Shape::Web { page, rect, radii, picture: Some(picture) } => {
                let mut it = Instance { radii: *radii, ..Instance::new(*rect, prim, PAGE) };
                it.source = [0.0, 0.0, picture.width() as f32, picture.height() as f32];
                out.push(it);
                pages.push((*page, picture.clone()));
            }
            Shape::Web { rect, radii, .. } if cuts => {
                out.push(Instance { radii: *radii, ..Instance::new(*rect, prim, HOLE) });
            }
            Shape::Web { .. } => {}
        }
    }
    marks.push(out.len());
    Collected { list: out, backdrops, marks, pages }
}

fn part_of(place: &Place, source: &Rect) -> [f32; 4] {
    let (w, h) = (place.w as f32, place.h as f32);
    [place.x as f32 + source.x * w, place.y as f32 + source.y * h, source.w * w, source.h * h]
}

/// How a primitive's own coordinates and the display's pixels relate.
struct Pixels<'a> {
    prim: &'a Prim,
    scale: f32,
    zoom: f32,
    /// Bitmaps can be put on the display's pixels. What is turned cannot: its bitmaps are placed
    /// in its own space, `zoom` times as large, and the GPU turns them.
    upright: bool,
    clip: Rect,
}

impl<'a> Pixels<'a> {
    fn of(prim: &'a Prim, scale: f32) -> Self {
        let clip = prim.clip.rect;
        let clip = Rect::new(clip.x * scale, clip.y * scale, clip.w * scale, clip.h * scale);
        Self { prim, scale, zoom: prim.transform.zoom(), upright: prim.transform.is_upright(), clip }
    }

    /// At which zoom to make a bitmap, `most` being the limit, and how much larger to draw it.
    /// While the zoom changes, a few sizes serve for all, or each frame would need new bitmaps.
    fn raster(&self, most: f32) -> (f32, f32) {
        let zoom = self.zoom.max(0.001);
        let wanted = if self.prim.moving { 2f32.powf((zoom.log2() * 2.0).round() / 2.0) } else { zoom };
        let raster = wanted.min(most);
        (raster, if raster == zoom { 1.0 } else { zoom / raster })
    }

    fn point(&self, x: f32, y: f32) -> (f32, f32) {
        let [.., e, f] = self.prim.transform.0;
        let (e, f) = if self.upright { (e, f) } else { (0.0, 0.0) };
        ((x * self.zoom + e) * self.scale, (y * self.zoom + f) * self.scale)
    }
    fn shows(&self, pixels: Rect) -> bool {
        !self.upright || !pixels.intersect(self.clip).is_empty()
    }

    /// A bitmap with its pen at `x`, `y`.
    fn bitmap(&self, x: f32, y: f32, ratio: f32, place: &Place, color: Color) -> Instance {
        let by = if self.upright { self.scale } else { self.scale * self.zoom };
        let (left, top) = (x + place.left as f32 * ratio, y - place.top as f32 * ratio);
        let rect = Rect::new(left / by, top / by, place.w as f32 * ratio / by, place.h as f32 * ratio / by);
        let mut it = Instance::new(rect, self.prim, if place.color { COLOR } else { MASK });
        if self.upright {
            (it.matrix, it.place[0], it.place[1]) = ([1.0, 0.0, 0.0, 1.0], 0.0, 0.0);
        }
        it.colors[0] = pack(color);
        it.source = [place.x as f32, place.y as f32, place.w as f32, place.h as f32];
        it
    }
}

#[cfg(test)]
mod tests {
    use earkeep_framework_scene::Clip;

    use super::*;

    fn quad(rect: Rect, radius: f32, color: Color) -> Prim {
        let shape = Shape::Quad {
            rect,
            radii: [radius; 4],
            fill: Fill::Solid(color),
            border: [0.0; 4],
            border_colors: [Color::TRANSPARENT; 4],
        };
        let clip = Clip::new(Rect::new(0.0, 0.0, 100.0, 50.0));
        Prim { shape, transform: Affine::IDENTITY, clip, opacity: 1.0, moving: false }
    }

    #[test]
    fn only_what_hides_the_whole_window_becomes_its_background() {
        let window = Rect::new(0.0, 0.0, 100.0, 50.0);
        let (red, blue) = (Color::hex(0xff0000ff), Color::hex(0x0000ffff));
        let found = |prims: Vec<Prim>| {
            background(&Scene {
                size: (100.0, 50.0),
                scale: 1.0,
                background: Color::hex(0x010203ff),
                prims,
                ..Scene::default()
            })
        };
        assert_eq!(found(vec![]), (Color::hex(0x010203ff), 0));
        assert_eq!(found(vec![quad(window, 0.0, red), quad(window, 0.0, blue)]), (blue, 2));
        assert_eq!(found(vec![quad(window, 4.0, red)]).1, 0, "round corners show what is behind");
        assert_eq!(found(vec![quad(Rect::new(0.0, 0.0, 99.0, 50.0), 0.0, red)]).1, 0, "a gap");
        let half = Color { a: 128, ..red };
        assert_eq!(found(vec![quad(window, 0.0, blue), quad(window, 0.0, half)]), (blue, 1), "seen through");
        let faint = Prim { opacity: 0.5, ..quad(window, 0.0, red) };
        assert_eq!(found(vec![faint]).1, 0);
    }
}

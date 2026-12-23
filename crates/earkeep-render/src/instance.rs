use bytemuck::{Pod, Zeroable};
use earkeep_scene::{Affine, Fill, Prim, Rect, Scene, Shape};
use earkeep_style::Color;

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
}

const BOX: f32 = 0.0;
const SHADOW: f32 = 1.0;
const MASK: f32 = 2.0;
const COLOR: f32 = 3.0;

fn four(r: Rect) -> [f32; 4] {
    [r.x, r.y, r.w, r.h]
}
fn pack(c: Color) -> u32 {
    u32::from_le_bytes([c.r, c.g, c.b, c.a])
}

pub fn collect(scene: &Scene, atlas: &mut Atlas) -> Vec<Instance> {
    let scale = scene.scale;
    let mut out = Vec::with_capacity(scene.prims.len());
    for prim in &scene.prims {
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
            Shape::Glyphs(run) => {
                // Without turning or scaling, glyphs go on whole pixels, so that they are sharp.
                let [a, b, c, d, e, f] = prim.transform.0;
                let straight = [a, b, c, d] == [1.0, 0.0, 0.0, 1.0];
                let (dx, dy) = if straight { (e, f) } else { (0.0, 0.0) };
                let prim =
                    &Prim { transform: if straight { Affine::IDENTITY } else { prim.transform }, ..prim.clone_head() };
                for glyph in &run.glyphs {
                    let (x, y) = ((glyph.x + dx) * scale, ((glyph.y + dy) * scale).round());
                    // A quarter of a pixel is as fine as anyone sees.
                    let quarters = (x * 4.0).round();
                    let (whole, part) = ((quarters / 4.0).floor(), quarters.rem_euclid(4.0) as u8);
                    let Some(place) = atlas.glyph(run, glyph.id, scale, part) else { continue };
                    let rect =
                        Rect::new(whole + place.left as f32, y - place.top as f32, place.w as f32, place.h as f32);
                    out.push(bitmap(rect, scale, &place, prim, run.color));
                }
            }
            Shape::Icon { path, rect, view_box, stroke, color } => {
                let size = rect.w.min(rect.h);
                let Some(place) = atlas.icon(path, size * scale / view_box, *stroke) else { continue };
                let x = ((rect.x + (rect.w - size) / 2.0) * scale).round() + place.left as f32;
                let y = ((rect.y + (rect.h - size) / 2.0) * scale).round() + place.top as f32;
                out.push(bitmap(Rect::new(x, y, place.w as f32, place.h as f32), scale, &place, prim, *color));
            }
            Shape::Image { image, rect, source, radii } => {
                let Some(place) = atlas.image(image) else { continue };
                let mut it = Instance { radii: *radii, ..Instance::new(*rect, prim, COLOR) };
                let (w, h) = (place.w as f32, place.h as f32);
                it.source = [place.x as f32 + source.x * w, place.y as f32 + source.y * h, source.w * w, source.h * h];
                out.push(it);
            }
        }
    }
    out
}

fn bitmap(physical: Rect, scale: f32, place: &Place, prim: &Prim, color: Color) -> Instance {
    let rect = Rect::new(physical.x / scale, physical.y / scale, physical.w / scale, physical.h / scale);
    let mut it = Instance::new(rect, prim, if place.color { COLOR } else { MASK });
    it.colors[0] = pack(color);
    it.source = [place.x as f32, place.y as f32, place.w as f32, place.h as f32];
    it
}

trait CloneHead {
    fn clone_head(&self) -> Prim;
}
impl CloneHead for Prim {
    /// The primitive without its shape, which may be long.
    fn clone_head(&self) -> Prim {
        let nothing = Shape::Shadow { rect: Rect::default(), radii: [0.0; 4], blur: 0.0, color: Color::TRANSPARENT };
        Prim { shape: nothing, transform: self.transform, clip: self.clip, opacity: self.opacity }
    }
}

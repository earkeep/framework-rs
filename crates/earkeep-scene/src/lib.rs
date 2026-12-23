//! A finished frame: a list of primitives in paint order.
//!
//! It is plain `Send` data with no way back into the element tree, so any thread can draw it.
//! [`Scene::to_text`] writes it down, for tests that compare what was painted on any machine,
//! with or without a GPU.

mod geometry;
mod image;

pub use geometry::{Affine, Point, Rect};
pub use image::{Image, ImageError};

use std::{fmt, fmt::Write, sync::Arc};

use earkeep_style::Color;

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub prims: Vec<Prim>,
    /// In logical pixels.
    pub size: (f32, f32),
    /// Physical pixels per logical one.
    pub scale: f32,
    pub background: Color,
}

#[derive(Clone, Debug)]
pub struct Prim {
    pub shape: Shape,
    pub transform: Affine,
    pub clip: Clip,
    pub opacity: f32,
}

/// A rounded rectangle in window coordinates, outside of which nothing is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clip {
    pub rect: Rect,
    pub radii: [f32; 4],
}

impl Clip {
    pub fn new(rect: Rect) -> Self {
        Self { rect, radii: [0.0; 4] }
    }

    /// Both clips. Where two rounded ones meet, the inner one's corners are kept.
    pub fn and(&self, other: Clip) -> Clip {
        let rect = self.rect.intersect(other.rect);
        let radii = if rect == other.rect {
            other.radii
        } else if rect == self.rect {
            self.radii
        } else {
            let corner = |i: usize, x: fn(&Rect) -> f32, y: fn(&Rect) -> f32| {
                let at = |clip: &Clip| x(&clip.rect) == x(&rect) && y(&clip.rect) == y(&rect);
                if at(&other) {
                    other.radii[i]
                } else if at(self) {
                    self.radii[i]
                } else {
                    0.0
                }
            };
            [
                corner(0, |r| r.x, |r| r.y),
                corner(1, Rect::right, |r| r.y),
                corner(2, Rect::right, Rect::bottom),
                corner(3, |r| r.x, Rect::bottom),
            ]
        };
        Clip { rect, radii }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fill {
    None,
    Solid(Color),
    /// The angle in radians, 0 pointing up; two to four colours with their places from 0 to 1.
    Linear {
        angle: f32,
        stops: Vec<(Color, f32)>,
    },
}

#[derive(Clone, Debug)]
pub enum Shape {
    Quad {
        rect: Rect,
        /// Top left, top right, bottom right, bottom left.
        radii: [f32; 4],
        fill: Fill,
        /// Top, right, bottom, left.
        border: [f32; 4],
        border_colors: [Color; 4],
    },
    Shadow {
        rect: Rect,
        radii: [f32; 4],
        blur: f32,
        color: Color,
    },
    Glyphs(GlyphRun),
    Icon {
        path: Arc<str>,
        rect: Rect,
        view_box: f32,
        stroke: Option<f32>,
        color: Color,
    },
    Image {
        image: Image,
        rect: Rect,
        /** Which part of the image, from 0 to 1. */
        source: Rect,
        radii: [f32; 4],
    },
}

#[derive(Clone, Debug)]
pub struct GlyphRun {
    pub font: Font,
    pub size: f32,
    /// The variable font's axes, normalised.
    pub coords: Vec<i16>,
    /// For a font without the wanted weight or slant.
    pub embolden: bool,
    pub skew: Option<f32>,
    pub color: Color,
    pub glyphs: Vec<Glyph>,
    /// What it says, for [`Scene::to_text`].
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glyph {
    pub id: u32,
    pub x: f32,
    /// On the baseline.
    pub y: f32,
}

#[derive(Clone)]
pub struct Font {
    /// Unique for the data.
    pub id: u64,
    pub data: Arc<dyn AsRef<[u8]> + Send + Sync>,
    /// Which font of a collection.
    pub index: u32,
}
impl fmt::Debug for Font {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Font({}, {})", self.id, self.index)
    }
}

impl Scene {
    /// One line per primitive, in paint order, rounded to a tenth of a pixel. Leaves out
    /// what is outside its clip.
    pub fn to_text(&self) -> String {
        let mut out = format!("{} x {} on {}\n", self.size.0, self.size.1, self.background);
        let n = |v: f32| (v * 10.0).round() / 10.0 + 0.0;
        let at = |r: &Rect| format!("{},{} {}x{}", n(r.x), n(r.y), n(r.w), n(r.h));
        let corners = |r: &[f32; 4]| if *r == [0.0; 4] { String::new() } else { format!(" radius {:?}", r.map(n)) };
        for prim in &self.prims {
            match &prim.shape {
                Shape::Quad { rect, radii, fill, border, border_colors } => {
                    write!(out, "quad {}{}", at(rect), corners(radii)).unwrap();
                    match fill {
                        Fill::None => {}
                        Fill::Solid(color) => write!(out, " fill {color}").unwrap(),
                        Fill::Linear { angle, stops } => {
                            write!(out, " gradient {}deg {stops:?}", n(angle.to_degrees())).unwrap();
                        }
                    }
                    if *border != [0.0; 4] {
                        write!(out, " border {:?} {}", border.map(n), border_colors[0]).unwrap();
                    }
                }
                Shape::Shadow { rect, radii, blur, color } => {
                    write!(out, "shadow {}{} blur {} {color}", at(rect), corners(radii), n(*blur)).unwrap();
                }
                Shape::Glyphs(run) => {
                    let (x, y) = run.glyphs.first().map_or((0.0, 0.0), |g| (g.x, g.y));
                    write!(out, "text {},{} {:?} {}px {}", n(x), n(y), run.text, n(run.size), run.color).unwrap();
                }
                Shape::Icon { path, rect, color, .. } => write!(out, "icon {} {color} {path:?}", at(rect)).unwrap(),
                Shape::Image { image, rect, .. } => {
                    write!(out, "image {} of {}x{}", at(rect), image.width(), image.height()).unwrap();
                }
            }
            if prim.opacity < 1.0 {
                write!(out, " opacity {}", (prim.opacity * 100.0).round() / 100.0).unwrap();
            }
            if prim.transform != Affine::IDENTITY {
                write!(out, " transform {:?}", prim.transform.0.map(|v| (v * 100.0).round() / 100.0)).unwrap();
            }
            out.push('\n');
        }
        out
    }
}

const _: fn() = || {
    fn send<T: Send>() {}
    send::<Scene>();
};

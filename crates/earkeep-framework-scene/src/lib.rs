//! A finished frame: a list of primitives in paint order.
//!
//! It is plain `Send` data with no way back into the element tree, so any thread can draw it.
//! [`Scene::to_text`] writes it down, for tests that compare what was painted on any machine,
//! with or without a GPU.

mod geometry;
mod image;
mod svg;

pub use geometry::{Affine, Point, Rect};
pub use image::{Image, ImageError};
pub use svg::{Picture, Svg};

use std::{fmt, fmt::Write, ops::Range, sync::Arc};

use earkeep_framework_style::Color;

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub prims: Vec<Prim>,
    /// What fades as one picture, a group in another one before that.
    pub groups: Vec<Group>,
    /// In logical pixels.
    pub size: (f32, f32),
    /// Physical pixels per logical one.
    pub scale: f32,
    pub background: Color,
}

impl Scene {
    /// The same picture with room around it, in a window of this size: for a page that does not reach the edges, because
    /// the system has something there.
    pub fn set_in(mut self, left: f32, top: f32, size: (f32, f32)) -> Self {
        let by = Affine::translate(left, top);
        if (left, top) != (0.0, 0.0) {
            for prim in &mut self.prims {
                prim.transform = by.then_inner(&prim.transform);
                prim.clip = prim.clip.through(&by);
            }
        }
        self.size = size;
        self
    }
}

/// Primitives that are drawn as if on a sheet of their own, which then gets the opacity: none of
/// them shows through another. From `opacity` on what holds them.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub prims: Range<usize>,
    pub opacity: f32,
}

#[derive(Clone, Debug)]
pub struct Prim {
    pub shape: Shape,
    pub transform: Affine,
    pub clip: Clip,
    /// With that of the groups it is in.
    pub opacity: f32,
    /// Its transform changes from frame to frame: drawing it fast matters more than drawing it
    /// sharp. From `will-change: transform`.
    pub moving: bool,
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

    /// The clip of something that is drawn with `transform`, around what it cuts.
    pub fn through(&self, transform: &Affine) -> Self {
        let zoom = transform.zoom();
        Self { rect: transform.bounds(self.rect), radii: self.radii.map(|r| r * zoom) }
    }

    /// Both clips. A corner that they share is as round as the rounder one's.
    pub fn and(&self, other: Clip) -> Clip {
        let rect = self.rect.intersect(other.rect);
        let corner = |i: usize, x: fn(&Rect) -> f32, y: fn(&Rect) -> f32| {
            // The same place, computed in two ways.
            let meets = |a: f32, b: f32| (a - b).abs() < 0.01;
            let at = |clip: &Clip| meets(x(&clip.rect), x(&rect)) && meets(y(&clip.rect), y(&rect));
            [self, &other].into_iter().filter(|c| at(c)).map(|c| c.radii[i]).fold(0.0, f32::max)
        };
        let radii = [
            corner(0, |r| r.x, |r| r.y),
            corner(1, Rect::right, |r| r.y),
            corner(2, Rect::right, Rect::bottom),
            corner(3, |r| r.x, Rect::bottom),
        ];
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
    /// A box shadow, which is not seen under the box itself, or an `inset` one.
    CutShadow {
        /// The rectangle that is blurred.
        rect: Rect,
        radii: [f32; 4],
        /// An inset shadow is seen inside this box and outside the blurred rectangle. Another
        /// one is seen outside this box and inside the rectangle.
        edge: Rect,
        edge_radii: [f32; 4],
        blur: f32,
        color: Color,
        inset: bool,
    },
    /// What was drawn before it, filtered, inside a rounded rectangle: `backdrop-filter`.
    Backdrop {
        rect: Rect,
        radii: [f32; 4],
        /// The standard deviation of a Gaussian.
        blur: f32,
        saturate: f32,
        brightness: f32,
        /// How wide the edge that bends it is, as of a lens. 0 bends nothing.
        refraction: f32,
    },
    /// The highlight on the edge of glass.
    Rim {
        rect: Rect,
        radii: [f32; 4],
        /// From 0 to 1.
        strength: f32,
    },
    Glyphs(GlyphRun),
    Icon {
        path: Arc<str>,
        rect: Rect,
        view_box: f32,
        stroke: Option<f32>,
        color: Color,
    },
    /// A grid of dots without an end, seen through `rect`.
    Dots {
        rect: Rect,
        /// Where one of the dots is.
        at: Point,
        /// From one to the next, both ways.
        step: f32,
        radius: f32,
        color: Color,
    },
    Svg {
        svg: Svg,
        rect: Rect,
        /// Which part of the drawing, from 0 to 1.
        source: Rect,
        radii: [f32; 4],
        /// What `currentColor` is in it.
        color: Color,
    },
    Image {
        image: Image,
        rect: Rect,
        /** Which part of the image, from 0 to 1. */
        source: Rect,
        radii: [f32; 4],
    },
    /// A page of the web. The system draws it under the window's own picture, which has a hole here, or gives a
    /// `picture` of it. What was drawn before it is only seen where there is neither.
    Web {
        /// Which one, for who draws it.
        page: u64,
        rect: Rect,
        radii: [f32; 4],
        picture: Option<Image>,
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
                Shape::CutShadow { rect, radii, edge, edge_radii, blur, color, inset } => {
                    let kind = if *inset { "inset shadow" } else { "outer shadow" };
                    write!(out, "{kind} {}{} of {}{}", at(rect), corners(radii), at(edge), corners(edge_radii))
                        .unwrap();
                    write!(out, " blur {} {color}", n(*blur)).unwrap();
                }
                Shape::Backdrop { rect, radii, blur, saturate, brightness, refraction } => {
                    write!(out, "backdrop {}{}", at(rect), corners(radii)).unwrap();
                    let filters = [
                        ("blur", blur, 0.0),
                        ("saturate", saturate, 1.0),
                        ("brightness", brightness, 1.0),
                        ("refraction", refraction, 0.0),
                    ];
                    for (name, value, none) in filters {
                        if *value != none {
                            write!(out, " {name} {}", (value * 100.0).round() / 100.0).unwrap();
                        }
                    }
                }
                Shape::Rim { rect, radii, strength } => {
                    write!(out, "rim {}{} {}", at(rect), corners(radii), (strength * 100.0).round() / 100.0).unwrap();
                }
                Shape::Glyphs(run) => {
                    let (x, y) = run.glyphs.first().map_or((0.0, 0.0), |g| (g.x, g.y));
                    write!(out, "text {},{} {:?} {}px {}", n(x), n(y), run.text, n(run.size), run.color).unwrap();
                }
                Shape::Icon { path, rect, color, .. } => write!(out, "icon {} {color} {path:?}", at(rect)).unwrap(),
                Shape::Dots { rect, step, radius, color, .. } => {
                    write!(out, "dots {} every {} radius {} {color}", at(rect), n(*step), n(*radius)).unwrap();
                }
                Shape::Svg { svg, rect, color, .. } => {
                    let (w, h) = svg.size();
                    write!(out, "svg {} of {}x{}", at(rect), n(w), n(h)).unwrap();
                    if svg.is_tinted() {
                        write!(out, " {color}").unwrap();
                    }
                }
                Shape::Image { image, rect, .. } => {
                    write!(out, "image {} of {}x{}", at(rect), image.width(), image.height()).unwrap();
                }
                Shape::Web { rect, radii, .. } => write!(out, "web page {}{}", at(rect), corners(radii)).unwrap(),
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

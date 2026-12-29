//! Text: [`Paragraph`] shapes and breaks lines, [`Editor`] is what `input` and `textarea` edit
//! with, and [`Rasterizer`] turns glyphs and icon paths into bitmaps for a renderer's atlas.
//!
//! No type of Parley, swash, skrifa or tiny-skia appears in the public API, so any can be replaced.

#[cfg(target_vendor = "apple")]
mod apple;
mod color;
mod editor;
mod lines;
mod paragraph;
mod raster;

pub use editor::{Editor, Move};
pub use paragraph::{Paragraph, Span, TextStyle, register_font};
pub use raster::{Bitmap, Rasterizer};

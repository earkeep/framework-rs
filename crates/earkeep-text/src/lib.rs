//! Text: [`Paragraph`] shapes and breaks lines, [`Editor`] is what `input` and `textarea` edit
//! with, and [`Rasterizer`] turns glyphs and icon paths into bitmaps for a renderer's atlas.
//!
//! No type of Parley or swash appears in the public API, so either can be replaced.

mod editor;
mod paragraph;
mod raster;

pub use editor::{Editor, Move};
pub use paragraph::{Paragraph, Span, TextStyle, register_font};
pub use raster::{Bitmap, Rasterizer};

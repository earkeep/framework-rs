//! What fills the disk of this computer. It only reads: nothing here can delete or change a file.
//!
//! - `tree.rs` holds what was found, `disk.rs` finds it on several threads, `treemap.rs` lays it out.
//! - `model.rs` is what the views share: which scan, which folder.
//! - `top.rs`, `list.rs` and `map.rs` are the views, and `app.rs` puts them together.

pub mod app;
pub mod disk;
pub mod icons;
pub mod list;
pub mod map;
pub mod model;
pub mod theme;
pub mod top;
pub mod tree;
pub mod treemap;
pub mod words;

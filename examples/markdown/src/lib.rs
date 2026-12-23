//! A markdown editor with suggestions and comments, after the one in Earkeep.
//!
//! - `md` reads and prints markdown with CriticMarkup, and holds the rules of changing it.
//! - `editor` is the editor without a window: the caret, the modes, what each key does.
//! - `model.rs` holds the open file and writes it, `files.rs` says where.
//! - `page.rs`, `margin.rs`, `toolbar.rs` and `properties.rs` draw it; `app.rs` puts them together.

pub mod app;
pub mod editor;
pub mod files;
pub mod icons;
pub mod margin;
pub mod md;
pub mod model;
pub mod page;
pub mod places;
pub mod properties;
pub mod theme;
pub mod toolbar;

//! A markdown editor with suggestions and comments, after the one in Earkeep.
//!
//! - `md` reads and prints markdown with CriticMarkup, and holds the rules of changing it.
//! - `editor` is the editor without a window: the caret, the modes, what each key does.
//! - `workbench.rs` knows the windows, one for each folder; `folders.rs` lists what is in one.
//! - `model.rs` holds the open file and writes it, `files.rs` says where.
//! - `page.rs`, `margin.rs`, `toolbar.rs` and `properties.rs` draw it; `document.rs` puts them together.
//! - `app.rs` is a window: the folder in `sidebar.rs` beside the document, or `welcome.rs`.

pub mod app;
pub mod document;
pub mod editor;
pub mod files;
pub mod folders;
pub mod icons;
pub mod margin;
pub mod md;
pub mod model;
pub mod page;
pub mod places;
pub mod properties;
pub mod sidebar;
pub mod theme;
pub mod toolbar;
pub mod welcome;
pub mod workbench;

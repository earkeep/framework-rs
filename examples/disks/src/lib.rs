//! What fills the disk of this computer. It changes nothing by itself: what one selects is removed after a question.
//!
//! - `tree.rs` holds what was found, `disk.rs` finds it on several threads, `treemap.rs` lays it out.
//! - `shared.rs` sees to it that copies which share their space count once, `removal.rs` takes files away.
//! - `places.rs` knows the drives of the computer, and asks for a folder.
//! - `model.rs` is what the views share: which scan, which folder.
//! - `start.rs` is what one sees first, to choose what to scan. `top.rs`, `list.rs`, `map.rs` and `basket.rs` are the views, and `app.rs` puts them together.

pub mod app;
pub mod basket;
pub mod disk;
pub mod icons;
pub mod list;
pub mod map;
pub mod model;
pub mod places;
pub mod removal;
pub mod shared;
pub mod start;
pub mod theme;
pub mod top;
pub mod tree;
pub mod treemap;
pub mod words;

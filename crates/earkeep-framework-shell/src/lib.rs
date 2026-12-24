//! Windows, on macOS, Windows and Linux.

mod access;
mod app;
mod film;
mod icon;
mod keys;
#[doc(hidden)]
pub mod line;
#[doc(hidden)]
pub mod live;
#[doc(hidden)]
pub mod pilot;
#[doc(hidden)]
pub mod restart;
#[doc(hidden)]
pub mod titlebar;

pub use app::{App, Window};

//! Windows, and what an app has outside of them, on macOS, Windows and Linux.

mod access;
mod app;
mod desktop;
mod film;
mod hotkeys;
mod icon;
mod keys;
#[doc(hidden)]
pub mod line;
#[doc(hidden)]
pub mod live;
mod main_menu;
mod menus;
#[doc(hidden)]
pub mod pilot;
#[doc(hidden)]
pub mod restart;
#[doc(hidden)]
pub mod titlebar;
mod tray;

pub use app::{App, Window};
pub use desktop::{hide_window, quit, show_window, toggle_window};
pub use hotkeys::Hotkey;
pub use main_menu::MainMenu;
pub use menus::MenuEntry;
pub use tray::Tray;

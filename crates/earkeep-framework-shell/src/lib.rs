//! Windows, and what an app has outside of them, on macOS, Windows and Linux, and the screen of Android.

mod access;
#[cfg(target_os = "android")]
#[doc(hidden)]
pub mod android;
mod app;
mod desktop;
mod film;
#[cfg_attr(target_os = "android", allow(dead_code))]
mod hotkeys;
mod icon;
mod keys;
#[doc(hidden)]
pub mod line;
#[doc(hidden)]
pub mod live;
#[cfg_attr(target_os = "android", allow(dead_code))]
mod main_menu;
#[cfg_attr(target_os = "android", allow(dead_code))]
mod menus;
#[doc(hidden)]
pub mod pilot;
#[doc(hidden)]
pub mod restart;
#[doc(hidden)]
pub mod titlebar;
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
mod touch;
#[cfg_attr(target_os = "android", allow(dead_code))]
mod tray;
mod windows;

pub use app::{App, Window};
pub use desktop::{hide_window, quit, show_window, toggle_window};
pub use hotkeys::Hotkey;
pub use main_menu::MainMenu;
pub use menus::MenuEntry;
pub use tray::Tray;
pub use windows::Windows;

//! Windows, and what an app has outside of them, on macOS, Windows and Linux, and the screens of Android and iOS.

mod access;
#[cfg(target_os = "android")]
mod activity;
#[cfg(target_os = "android")]
#[doc(hidden)]
pub mod android;
mod app;
mod desktop;
#[cfg(target_os = "ios")]
mod field;
mod film;
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
mod hotkeys;
mod icon;
#[cfg(target_os = "ios")]
#[doc(hidden)]
pub mod ios;
mod keys;
#[doc(hidden)]
pub mod line;
#[doc(hidden)]
pub mod live;
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
mod main_menu;
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
mod menus;
mod phase;
#[doc(hidden)]
pub mod pilot;
#[doc(hidden)]
pub mod restart;
#[doc(hidden)]
pub mod titlebar;
#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
mod touch;
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
mod tray;
#[cfg(any(target_os = "android", target_os = "ios", test))]
#[cfg_attr(target_os = "android", allow(dead_code))]
mod typed;
mod web;
mod windows;

pub use app::{App, Window};
pub use desktop::{hide_window, quit, show_window, toggle_window};
pub use earkeep_framework_view::keyboard_height;
pub use hotkeys::Hotkey;
pub use main_menu::MainMenu;
pub use menus::MenuEntry;
pub use phase::Phase;
pub use tray::Tray;
pub use windows::Windows;

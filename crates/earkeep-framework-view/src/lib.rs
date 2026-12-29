//! Views and what they draw.
//!
//! A [`View`] renders a [`Template`] once. The template's holes are parts: each runs again on
//! its own when something it read changes, and changes only what it made (VW-3). When a part
//! gives a template of another shape, what is alike stays, with its state, focus and scroll.
//!
//! `template!` writes the calls to the builder in [`el`]; without macros you can write them yourself.

mod builder;
mod keyboard;
mod motion;
mod mount;
mod near;
mod template;
mod view;

pub use builder::{Bind, El, IntoHandler, IntoPart, Live, PartOf, conv, el, handler, live, styles};
pub use keyboard::keyboard_height;
#[doc(hidden)]
pub use keyboard::set_keyboard_height;
pub use motion::{Animate, Animated, Motion, Spring, set_reduced_motion};
pub use mount::{Root, mount};
pub use template::{Children, IntoTemplate, Key, Template, dynamic, fragment, repeat, repeat_near};
pub use view::{Callback, View, component, scoped};

/// A clone, for `template!`: what it gives away once, it may have to give away again.
#[doc(hidden)]
pub fn again<T: Clone>(value: &T) -> T {
    value.clone()
}

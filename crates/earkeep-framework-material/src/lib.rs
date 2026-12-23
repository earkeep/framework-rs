//! Components in the style of Material 3 Expressive.
//!
//! ```no_run
//! use earkeep_framework::prelude::*;
//! use earkeep_framework_material::{Button, Kind, Switch, token};
//!
//! #[derive(Default)]
//! struct Page {
//!     is_on: Value<bool>,
//! }
//! #[component]
//! impl View for Page {
//!     fn render(self: Rc<Self>) -> Template {
//!         view! {
//!             <Switch label="Sync" bind={self.is_on.clone()} />
//!             <Button kind={Kind::Primary} on:click={|_| self.is_on.set(true)}>"Turn on"</Button>
//!         }
//!     }
//! }
//! fn main() {
//!     App::new(()).themes(token::light, token::dark).tokens(token::find).run::<Page>();
//! }
//! ```
//!
//! The components that every kit made with `earkeep-framework-kit` has go by the same names and take
//! the same props. The others are Material's own.
//!
//! # Making it yours
//!
//! Every colour, font and size that a brand would change is a token in [`token`]. [`scheme`] derives
//! all of the colours from one brand colour, the way Material does:
//!
//! ```
//! use earkeep_framework::style::Color;
//! use earkeep_framework_material::scheme;
//!
//! # let _ =
//! scheme::light(Color::hex(0x0f766eff));
//! ```
//!
//! Or change them one by one:
//!
//! ```
//! use earkeep_framework::style::{Color, Theme};
//! use earkeep_framework_material::token;
//!
//! fn light() -> Theme {
//!     token::light().with_color(token::accent, Color::hex(0x0f766eff)).with_length(token::radius, 10.0)
//! }
//! # light();
//! ```
//!
//! Text styles are in [`typography`], shadows in [`elevation`] and springs in [`motion`]. For a change
//! to one element, every component takes a `style`.

mod buttons;
mod choices;
mod feedback;
mod full_screen;
mod looks;
mod macros;
pub mod motion;
mod navigation;
mod pickers;
mod places;
mod ripple;
pub mod scheme;
mod shapes;
mod style;
mod tabs;
mod theme;

pub use buttons::*;
pub use choices::*;
pub use feedback::*;
pub use full_screen::*;
pub use navigation::*;
pub use pickers::*;
pub use places::*;
pub use style::{elevation, typography};
pub use theme::token;
// The sliders, the switch and the chips.
mod selection;
pub use selection::*;
pub use tabs::*;

#[doc(no_inline)]
pub use earkeep_framework_kit::{
    ControlSize, Corners, Entry, Kind, MenuItem, Place, Time, Tone, calendar::Date, drawer::Side, toast::Toast,
    toast::Toasts,
};

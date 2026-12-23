//! Components in the style of Apple's desktop.
//!
//! ```no_run
//! use earkeep_framework::prelude::*;
//! use earkeep_apple::{Button, Kind, Switch, token};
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
//! The components have the names and props of every kit made with `earkeep-kit`; Stepper and SearchField are this
//! kit's own.
//!
//! # Making it yours
//!
//! Every colour, font and size that a brand would change is a token in [`token`]. Change some in a theme:
//!
//! ```
//! use earkeep_framework::style::{Color, Theme};
//! use earkeep_apple::token;
//!
//! fn light() -> Theme {
//!     token::light().with_color(token::accent, Color::hex(0x0f766eff)).with_length(token::radius, 10.0)
//! }
//! # light();
//! ```
//!
//! or start your own set from them, with new ones for your own views:
//!
//! ```
//! # use earkeep_framework::prelude::*;
//! tokens! {
//!     pub brand: earkeep_apple::token {
//!         accent: color = light_dark("#0f766e", "#5eead4"),
//!         on-accent: color = light_dark("#ffffff", "#042f2e"),
//!         highlight: color = mix(accent, paper 80%),
//!     }
//! }
//! # fn main() {}
//! ```
//!
//! Colours such as the one under the pointer are made from others, so they follow. For a change
//! to one element, every component takes a `style`.

mod extras;
pub mod looks;
mod theme;

pub use extras::{SearchField, SearchFieldProps, Stepper, StepperProps};
pub use theme::token;

earkeep_kit::components!(crate::looks);

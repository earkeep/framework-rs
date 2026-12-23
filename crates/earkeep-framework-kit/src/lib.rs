//! What UI kits share.
//!
//! A kit is a set of components that behave the same as those of any other kit and look like one
//! platform or design system. This crate has the part that is the same: the [props](mod@props), and the
//! [parts] that build each component, with its keyboard, its pointer and its names for
//! screen readers. How a component looks is data, a struct of styles from [`looks`].
//!
//! `earkeep-framework-apple`, `earkeep-framework-material`, `earkeep-framework-fluent` and
//! `earkeep-framework-shadcn` are made this way. To make one of
//! your own, write the looks and let [`components!`] do the rest:
//!
//! ```ignore
//! earkeep_framework_kit::components!(crate::looks);
//! ```

pub mod calendar;
pub mod context_menu;
pub mod drawer;
pub mod looks;
mod macros;
pub mod menu;
pub mod menu_bar;
pub mod number;
pub mod outline;
pub mod parts;
pub mod press;
pub mod props;
pub mod sheet;
pub mod split;
pub mod suggest;
pub mod time;
pub mod toast;

pub use calendar::CalendarProps;
pub use context_menu::ContextMenuProps;
pub use menu::Entry;
pub use menu_bar::MenuBarProps;
pub use number::NumberProps;
pub use outline::{Column, OutlineProps, OutlineRow, Sort};
pub use press::{Press, Touch};
pub use props::*;
pub use sheet::{PopoverProps, SheetProps};
pub use split::SplitProps;
pub use suggest::{SuggestProps, TokensProps};
pub use time::{Time, TimeProps};

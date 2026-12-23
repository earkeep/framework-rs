//! What UI kits share.
//!
//! A kit is a set of components that behave the same as those of any other kit and look like one
//! platform. This crate has the part that is the same: the [props](mod@props), and the
//! [parts] that build each component, with its keyboard, its pointer and its names for
//! screen readers. How a component looks is data, a struct of styles from [`looks`].
//!
//! `earkeep-apple`, `earkeep-material` and `earkeep-fluent` are made this way. To make one of
//! your own, write the looks and let [`components!`] do the rest:
//!
//! ```ignore
//! earkeep_kit::components!(crate::looks);
//! ```

pub mod looks;
mod macros;
pub mod parts;
pub mod props;

pub use props::*;

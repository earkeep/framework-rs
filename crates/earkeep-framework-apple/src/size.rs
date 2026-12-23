//! The control sizes of AppKit and SwiftUI: mini, small, regular, large and extra large. Regular is
//! what a button is by itself. A button takes another as its `size`; these styles are for the same on
//! anything else, or as a `style`:
//!
//! ```ignore
//! <Button kind={Kind::Primary} size={ControlSize::ExtraLarge}>"Get started"</Button>
//! ```
//!
//! Large and extra large are capsules, as in macOS 26. Apple publishes no heights; these are
//! measured on macOS 26.7, and tokens.

use earkeep_framework::prelude::*;

use crate::theme::token;

pub const MINI: Style = css! { height: $control-mini; padding: 0 8px; border-radius: 4px; font-size: 9px; };
pub const SMALL: Style = css! { height: $control-small; padding: 0 10px; border-radius: 5px; font-size: $text-small; };
pub const LARGE: Style = css! { height: $control-large; padding: 0 14px; border-radius: 999px; font-size: $text-size; };
pub const EXTRA_LARGE: Style =
    css! { height: $control-extra-large; padding: 0 18px; border-radius: 999px; font-size: $text-size; };

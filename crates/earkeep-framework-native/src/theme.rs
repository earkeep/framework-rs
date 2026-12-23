use earkeep_framework::{prelude::tokens, style::AnyToken};

/// The names that the three kits share and the framework does not have.
mod shared {
    use super::tokens;

    tokens! {
        pub token {
            warning: color = light_dark("#9d5d00", "#fce100"),
            shadow-strong: color = light_dark("#00000038", "#00000099"),
            text-size: length = 14px,
            text-small: length = 12px,
            title-size: length = 20px,
            control-height: length = 32px,
            control-padding: length = 12px,
            radius-panel: length = 12px,
        }
    }
}

/// The tokens that the views of an app can use whichever kit is in force. What they stand for is the
/// kit's: [`light`](token::light) and [`dark`](token::dark) are the themes of the kit in force.
///
/// An app adds its own and its brand on top, and they hold in every kit:
///
/// ```
/// use earkeep_framework::prelude::*;
///
/// tokens! {
///     pub brand: earkeep_framework_native::token {
///         accent: color = light_dark("#0f766e", "#5eead4"),
///         on-accent: color = light_dark("#ffffff", "#042f2e"),
///         row: length = 44px,
///     }
/// }
/// # fn main() {}
/// ```
pub mod token {
    pub use super::shared::token::*;
    use super::{AnyToken, shared};
    use crate::{Kit, kit};
    use earkeep_framework::prelude::Theme;

    pub fn light() -> Theme {
        kit().theme(false)
    }
    pub fn dark() -> Theme {
        kit().theme(true)
    }
    /// A token by its CSS name, of the kit in force or else of any.
    pub fn find(name: &str) -> Option<AnyToken> {
        let others = Kit::ALL.into_iter().find_map(|k| k.find(name));
        kit().find(name).or(others).or_else(|| shared::token::find(name))
    }
}

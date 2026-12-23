//! Liquid Glass for views of your own, as `glassEffect`, the glass button styles and
//! `GlassEffectContainer` are in SwiftUI. The components of this kit use it already. It belongs to
//! controls and navigation that float over the content, not to the content.
//!
//! ```ignore
//! <Button style={glass::BUTTON}>"Glass"</Button>
//! <box style={[glass::REGULAR, ROW]}>..</box>
//! ```
//!
//! A theme turned by [`reduce_transparency`](crate::reduce_transparency) makes all of it solid.

use earkeep_framework::prelude::*;

use crate::theme::token;

/// The regular variant, for most controls.
pub const REGULAR: Style = css! {
    background: $glass; backdrop-filter: blur($glass-blur) saturate(180%); glass: refraction(14px) rim(0.6);
    box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 8px 24px $shadow;
};
/// For what carries much text, such as a panel.
pub const THICK: Style = css! {
    background: $glass-thick; backdrop-filter: blur($glass-blur) saturate(180%); glass: refraction(14px) rim(0.6);
    box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 10px 32px $shadow-strong;
};
/// The clear variant, only over pictures and videos.
pub const CLEAR: Style = css! {
    background: $glass-clear; backdrop-filter: blur($glass-blur-clear) saturate(140%); glass: refraction(18px) rim(0.8);
    box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 6px 20px $shadow;
};
/// The `glass` button style: a capsule of glass. Give it as the `style` of a button.
pub const BUTTON: Style = css! {
    height: $control-large; padding: 0 14px; border-radius: 999px; background: $glass; backdrop-filter: blur($glass-blur) saturate(180%); glass: refraction(14px) rim(0.6); color: $ink;
    box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 4px 14px $shadow;
    &:hover { background: $glass-thick; } &:active { transform: scale(1.06); }
};
/// Glass with a tint of the accent, as `Glass.regular.tint` in SwiftUI. Give it as the `style` of a button.
pub const TINTED: Style = css! {
    height: $control-large; padding: 0 14px; border-radius: 999px; background: $glass-tint; backdrop-filter: blur($glass-blur) saturate(180%); glass: refraction(14px) rim(0.6); color: $on-accent;
    box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 4px 14px $shadow;
    &:hover { background: $accent; } &:active { transform: scale(1.06); }
};
/// The `glassProminent` button style: tinted with the accent.
pub const PROMINENT: Style = css! {
    height: $control-large; padding: 0 14px; border-radius: 999px; background: $accent; color: $on-accent;
    box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 4px 14px $shadow;
    &:hover { background: $accent-strong; } &:active { transform: scale(1.06); }
};
/// Buttons on one pane of glass, as a `GlassEffectContainer` with a `glassEffectUnion`.
pub const CONTAINER: Style = css! {
    display: flex; align-items: center; gap: 2px; padding: 3px; border-radius: 999px; background: $glass; backdrop-filter: blur($glass-blur) saturate(180%); glass: refraction(14px) rim(0.6);
    box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 8px 24px $shadow;
};

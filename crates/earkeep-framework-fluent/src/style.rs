//! The styles of Windows that are not of one component: the type ramp, the materials and elevation.

use earkeep_framework::prelude::*;

use crate::theme::token;

/// The type ramp. Sizes and line heights are those of `TextBlock_themeresources.xaml`.
pub mod type_ramp {
    use super::*;

    pub const CAPTION: Style =
        css! { font-family: $sans; font-size: $text-small; line-height: 16px; font-weight: 400; color: $ink; };
    pub const BODY: Style =
        css! { font-family: $sans; font-size: $text-size; line-height: 20px; font-weight: 400; color: $ink; };
    pub const BODY_STRONG: Style =
        css! { font-family: $sans; font-size: $text-size; line-height: 20px; font-weight: 600; color: $ink; };
    pub const BODY_LARGE: Style =
        css! { font-family: $sans; font-size: $text-large; line-height: 24px; font-weight: 400; color: $ink; };
    pub const SUBTITLE: Style = css! { font-family: $sans-display; font-size: $subtitle-size; line-height: 28px; font-weight: 600; color: $ink; };
    pub const TITLE: Style = css! { font-family: $sans-display; font-size: $heading-size; line-height: 36px; font-weight: 600; color: $ink; };
    pub const TITLE_LARGE: Style = css! { font-family: $sans-display; font-size: $title-large-size; line-height: 52px; font-weight: 600; color: $ink; };
    pub const DISPLAY: Style = css! { font-family: $sans-display; font-size: $display-size; line-height: 92px; font-weight: 600; color: $ink; };
}

/// Mica is the tint of the desktop's wallpaper behind a whole window. An app cannot read the
/// wallpaper, so this is the colour Windows falls back to.
pub const MICA: Style = css! { background: $mica; };
/// Mica Alt, for a window whose title bar has tabs in it.
pub const MICA_ALT: Style = css! { background: $mica-alt; };

/// Acrylic, the material of what is up for a moment: flyouts, menus and tool tips blur what is
/// behind them. Opaque where the system asks for less transparency.
pub const ACRYLIC: Style = css! {
    background: $acrylic; backdrop-filter: blur(30px) saturate(125%);
    @media (prefers-reduced-transparency: reduce) { backdrop-filter: none; background: $flyout; }
};

/// Elevation: a shadow and a stroke. The numbers are those of the depth of each surface.
pub mod elevation {
    use super::*;

    /// 8: a card that lifts.
    pub const CARD: Style = css! { box-shadow: 0 2px 4px $shadow; };
    /// 16: a tooltip.
    pub const TOOLTIP: Style = css! { box-shadow: 0 4px 8px $shadow; };
    /// 32: flyouts and menus.
    pub const FLYOUT: Style = css! { box-shadow: 0 8px 16px $shadow; };
    /// 128: dialogs and windows.
    pub const DIALOG: Style = css! { box-shadow: 0 32px 64px $shadow-strong; };
}

/// Motion, as durations of `Common_themeresources_any.xaml`: `ControlFasterAnimationDuration`,
/// `ControlFastAnimationDuration` and `ControlNormalAnimationDuration`, with the curve
/// `cubic-bezier(0, 0, 0, 1)`.
pub mod motion {
    pub const FASTER_MS: u32 = 83;
    pub const FAST_MS: u32 = 167;
    pub const NORMAL_MS: u32 = 250;
}

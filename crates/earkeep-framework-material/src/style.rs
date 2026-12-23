//! What Material shares between components: elevation, the type scale and icons.

pub mod elevation {
    //! The five levels above the page, as shadows.
    use crate::theme::token;
    use earkeep_framework::prelude::*;

    pub const LEVEL1: Style = css! { box-shadow: 0 1px 2px $shadow-strong, 0 1px 3px 1px $shadow; };
    pub const LEVEL2: Style = css! { box-shadow: 0 1px 2px $shadow-strong, 0 2px 6px 2px $shadow; };
    pub const LEVEL3: Style = css! { box-shadow: 0 1px 3px $shadow-strong, 0 4px 8px 3px $shadow; };
    pub const LEVEL4: Style = css! { box-shadow: 0 2px 3px $shadow-strong, 0 6px 10px 4px $shadow; };
    pub const LEVEL5: Style = css! { box-shadow: 0 4px 4px $shadow-strong, 0 8px 12px 6px $shadow; };
}

/// The type scale: fifteen styles and their emphasized forms. None of them sets a colour.
///
/// Sizes, line heights, weights and tracking are those of Compose Material 3's `TypeScaleTokens`.
/// Display and headline styles and the large title use the `brand` font, the rest `sans`.
pub mod typography {
    use crate::theme::token;
    use earkeep_framework::prelude::*;

    pub const DISPLAY_LARGE: Style =
        css! { font-family: $brand; font-size: 57px; line-height: 64px; font-weight: 400; letter-spacing: -0.25px; };
    pub const DISPLAY_LARGE_EMPHASIZED: Style =
        css! { font-family: $brand; font-size: 57px; line-height: 64px; font-weight: 500; letter-spacing: -0.25px; };
    pub const DISPLAY_MEDIUM: Style =
        css! { font-family: $brand; font-size: 45px; line-height: 52px; font-weight: 400; letter-spacing: 0px; };
    pub const DISPLAY_MEDIUM_EMPHASIZED: Style =
        css! { font-family: $brand; font-size: 45px; line-height: 52px; font-weight: 500; letter-spacing: 0px; };
    pub const DISPLAY_SMALL: Style =
        css! { font-family: $brand; font-size: 36px; line-height: 44px; font-weight: 400; letter-spacing: 0px; };
    pub const DISPLAY_SMALL_EMPHASIZED: Style =
        css! { font-family: $brand; font-size: 36px; line-height: 44px; font-weight: 500; letter-spacing: 0px; };
    pub const HEADLINE_LARGE: Style =
        css! { font-family: $brand; font-size: 32px; line-height: 40px; font-weight: 400; letter-spacing: 0px; };
    pub const HEADLINE_LARGE_EMPHASIZED: Style =
        css! { font-family: $brand; font-size: 32px; line-height: 40px; font-weight: 500; letter-spacing: 0px; };
    pub const HEADLINE_MEDIUM: Style =
        css! { font-family: $brand; font-size: 28px; line-height: 36px; font-weight: 400; letter-spacing: 0px; };
    pub const HEADLINE_MEDIUM_EMPHASIZED: Style =
        css! { font-family: $brand; font-size: 28px; line-height: 36px; font-weight: 500; letter-spacing: 0px; };
    pub const HEADLINE_SMALL: Style =
        css! { font-family: $brand; font-size: 24px; line-height: 32px; font-weight: 400; letter-spacing: 0px; };
    pub const HEADLINE_SMALL_EMPHASIZED: Style =
        css! { font-family: $brand; font-size: 24px; line-height: 32px; font-weight: 500; letter-spacing: 0px; };
    pub const TITLE_LARGE: Style =
        css! { font-family: $brand; font-size: 22px; line-height: 28px; font-weight: 400; letter-spacing: 0px; };
    pub const TITLE_LARGE_EMPHASIZED: Style =
        css! { font-family: $brand; font-size: 22px; line-height: 28px; font-weight: 500; letter-spacing: 0px; };
    pub const TITLE_MEDIUM: Style =
        css! { font-family: $sans; font-size: 16px; line-height: 24px; font-weight: 500; letter-spacing: 0.15px; };
    pub const TITLE_MEDIUM_EMPHASIZED: Style =
        css! { font-family: $sans; font-size: 16px; line-height: 24px; font-weight: 700; letter-spacing: 0.15px; };
    pub const TITLE_SMALL: Style =
        css! { font-family: $sans; font-size: 14px; line-height: 20px; font-weight: 500; letter-spacing: 0.1px; };
    pub const TITLE_SMALL_EMPHASIZED: Style =
        css! { font-family: $sans; font-size: 14px; line-height: 20px; font-weight: 700; letter-spacing: 0.1px; };
    pub const BODY_LARGE: Style =
        css! { font-family: $sans; font-size: 16px; line-height: 24px; font-weight: 400; letter-spacing: 0.5px; };
    pub const BODY_LARGE_EMPHASIZED: Style =
        css! { font-family: $sans; font-size: 16px; line-height: 24px; font-weight: 500; letter-spacing: 0.5px; };
    pub const BODY_MEDIUM: Style =
        css! { font-family: $sans; font-size: 14px; line-height: 20px; font-weight: 400; letter-spacing: 0.25px; };
    pub const BODY_MEDIUM_EMPHASIZED: Style =
        css! { font-family: $sans; font-size: 14px; line-height: 20px; font-weight: 500; letter-spacing: 0.25px; };
    pub const BODY_SMALL: Style =
        css! { font-family: $sans; font-size: 12px; line-height: 16px; font-weight: 400; letter-spacing: 0.4px; };
    pub const BODY_SMALL_EMPHASIZED: Style =
        css! { font-family: $sans; font-size: 12px; line-height: 16px; font-weight: 500; letter-spacing: 0.4px; };
    pub const LABEL_LARGE: Style =
        css! { font-family: $sans; font-size: 14px; line-height: 20px; font-weight: 500; letter-spacing: 0.1px; };
    pub const LABEL_LARGE_EMPHASIZED: Style =
        css! { font-family: $sans; font-size: 14px; line-height: 20px; font-weight: 700; letter-spacing: 0.1px; };
    pub const LABEL_MEDIUM: Style =
        css! { font-family: $sans; font-size: 12px; line-height: 16px; font-weight: 500; letter-spacing: 0.5px; };
    pub const LABEL_MEDIUM_EMPHASIZED: Style =
        css! { font-family: $sans; font-size: 12px; line-height: 16px; font-weight: 700; letter-spacing: 0.5px; };
    pub const LABEL_SMALL: Style =
        css! { font-family: $sans; font-size: 11px; line-height: 16px; font-weight: 500; letter-spacing: 0.5px; };
    pub const LABEL_SMALL_EMPHASIZED: Style =
        css! { font-family: $sans; font-size: 11px; line-height: 16px; font-weight: 700; letter-spacing: 0.5px; };
}

pub(crate) mod paths {
    pub const CHECK: &str = "M5 12.5l4.5 4.5L19 7.5";
    pub const CROSS: &str = "M6 6l12 12M18 6L6 18";
    pub const PLUS: &str = "M12 5v14M5 12h14";
    pub const DOWN: &str = "M7 10l5 5 5-5";
    pub const SEARCH: &str = "M11 4a7 7 0 1 0 0 14a7 7 0 1 0 0-14M20 20l-4-4";
}

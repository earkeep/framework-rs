use earkeep_framework::{
    prelude::tokens,
    style::{Color, Theme},
};

tokens! {
    /// The colours of WinUI, by shorter names, and sizes. States follow `accent` and `ink`. Set one
    /// with `token::light().with_color(token::accent, …)`, or start your own tokens from these with
    /// `tokens! { pub token: earkeep_framework_fluent::token { … } }`.
    ///
    /// The values are those of `Common_themeresources_any.xaml` of microsoft-ui-xaml.
    pub token {
        accent: color = light_dark("#005fb8", "#60cdff"),
        on-accent: color = light_dark("#ffffff", "#000000"),
        /// SolidBackgroundFillColorBase
        paper: color = light_dark("#f3f3f3", "#202020"),
        /// TextFillColorPrimary
        ink: color = light_dark("#000000e4", "#ffffff"),
        /// TextFillColorSecondary
        text-2: color = light_dark("#0000009e", "#ffffffc5"),
        /// TextFillColorTertiary
        text-3: color = light_dark("#00000072", "#ffffff87"),
        /// TextFillColorDisabled
        text-disabled: color = light_dark("#0000005c", "#ffffff5d"),
        danger: color = light_dark("#c42b1c", "#ff99a4"),
        success: color = light_dark("#0f7b0f", "#6ccb5f"),
        warning: color = light_dark("#9d5d00", "#fce100"),

        /// The text of a link.
        link: color = same(accent),
        /// AccentFillColorSecondary and Tertiary
        accent-hover: color = fade(accent, 90%),
        accent-press: color = fade(accent, 80%),
        /// AccentFillColorDisabled
        accent-disabled: color = light_dark("#00000037", "#ffffff28"),
        /// `TextOnAccentFillColorDisabled`.
        on-accent-disabled: color = light_dark("#ffffff", "#ffffff87"),
        /// ControlFillColorDefault, Secondary, Tertiary and InputActive
        control: color = light_dark("#ffffffb3", "#ffffff0f"),
        control-hover: color = light_dark("#f9f9f980", "#ffffff15"),
        control-press: color = light_dark("#f9f9f94d", "#ffffff08"),
        control-input: color = light_dark("#ffffff", "#1e1e1eb3"),
        /// ControlSolidFillColorDefault
        control-solid: color = light_dark("#ffffff", "#454545"),
        /// ControlStrokeColorDefault and Secondary
        control-edge: color = light_dark("#0000000f", "#ffffff12"),
        control-edge-low: color = light_dark("#00000029", "#ffffff18"),
        /// ControlStrongStrokeColorDefault and ControlStrongFillColorDefault
        strong-edge: color = light_dark("#00000072", "#ffffff8b"),
        /// ControlAltFillColorSecondary and Tertiary
        control-alt: color = light_dark("#00000006", "#00000019"),
        control-alt-hover: color = light_dark("#0000000f", "#ffffff0b"),
        /// SubtleFillColorSecondary and Tertiary
        subtle-hover: color = light_dark("#00000009", "#ffffff0f"),
        subtle-press: color = light_dark("#00000006", "#ffffff0a"),
        /// CardBackgroundFillColorDefault, on the base
        card: color = light_dark("#fbfbfb", "#2b2b2b"),
        card-edge: color = light_dark("#0000000f", "#00000019"),
        border: color = light_dark("#0000000f", "#ffffff15"),
        /// DividerStrokeColorDefault
        divider: color = light_dark("#0000000f", "#ffffff15"),
        /// LayerFillColorDefault, the content over Mica
        layer-fill: color = light_dark("#ffffff80", "#3a3a3a4c"),
        /// SolidBackgroundFillColorQuarternary
        flyout: color = light_dark("#ffffff", "#2c2c2c"),
        flyout-edge: color = light_dark("#0000000f", "#00000033"),
        /// The tint of Mica where the wallpaper cannot be sampled: SolidBackgroundFillColorBase.
        mica: color = same(paper),
        mica-alt: color = light_dark("#dadada", "#0a0a0a"),
        /// AcrylicBackgroundFillColorDefault, as one colour over the blur.
        acrylic: color = light_dark("#fcfcfcd9", "#2c2c2cf5"),
        knob: color = light_dark("#ffffff", "#454545"),
        soft: color = same(subtle-hover),
        accent-strong: color = same(accent-hover),
        accent-soft: color = fade(accent, 14% 20%),
        neutral-back: color = light_dark("#f6f6f6", "#2e2e2e"),
        danger-back: color = light_dark("#fde7e9", "#442726"),
        success-back: color = light_dark("#dff6dd", "#393d1b"),
        warning-back: color = light_dark("#fff4ce", "#433519"),
        smoke: color = "#0000004d",
        shadow: color = light_dark("#00000024", "#00000042"),
        shadow-strong: color = light_dark("#00000030", "#00000066"),
        /// FocusStrokeColorOuter and Inner: the two colours of the focus rectangle.
        focus-outer: color = light_dark("#000000e4", "#ffffff"),
        focus-inner: color = light_dark("#ffffffb3", "#000000b3"),

        sans: font = "Segoe UI Variable Text, Segoe UI, system-ui, sans-serif",
        sans-display: font = "Segoe UI Variable Display, Segoe UI, system-ui, sans-serif",
        text-size: length = 14px,
        text-small: length = 12px,
        text-large: length = 18px,
        subtitle-size: length = 20px,
        title-size: length = 20px,
        heading-size: length = 28px,
        title-large-size: length = 40px,
        display-size: length = 68px,
        control-height: length = 32px,
        /// ButtonPadding.
        control-padding: length = 11px,
        /// ControlCornerRadius
        radius: length = 4px,
        /// OverlayCornerRadius
        radius-panel: length = 8px,
    }
}

/// The colours of the contrast theme that Windows calls Aquatic, for people who turn contrast on.
/// Windows tells apps the colours that somebody chose; the framework cannot read them, so an app
/// offers this theme itself.
///
/// The colours are the `SystemColor*` swatches of the contrast themes page of the Windows docs, and
/// which colour goes where is the `HighContrast` dictionary of `Common_themeresources_any.xaml`.
pub fn high_contrast() -> Theme {
    contrast(token::dark(), [0x202020ff, 0xffffffff, 0x8ee3f0ff, 0x263b50ff, 0xa6a6a6ff, 0x75e9fcff])
}

/// The one Windows calls Desert, light. The docs give no table for it, so these are not checked
/// against them.
pub fn high_contrast_light() -> Theme {
    contrast(token::light(), [0xfffaefff, 0x3d3d3dff, 0x903909ff, 0xfff5e3ff, 0x676767ff, 0x1c5e75ff])
}

fn contrast(theme: Theme, [back, text, chosen, on_chosen, off, link]: [u32; 6]) -> Theme {
    let (back, text) = (Color::hex(back), Color::hex(text));
    let (chosen, on_chosen, off) = (Color::hex(chosen), Color::hex(on_chosen), Color::hex(off));
    let clear = Color::hex(0x00000000);
    let mut theme = theme.with_color(token::accent, chosen).with_color(token::on_accent, on_chosen);
    theme = theme.with_color(token::link, Color::hex(link)).with_color(token::on_accent_disabled, back);
    for back_token in [
        token::paper,
        token::card,
        token::flyout,
        token::control,
        token::control_input,
        token::control_solid,
        token::control_alt,
        token::layer_fill,
        token::mica,
        token::mica_alt,
        token::acrylic,
        token::knob,
        token::neutral_back,
        token::danger_back,
        token::success_back,
        token::warning_back,
    ] {
        theme = theme.with_color(back_token, back);
    }
    for text_token in [
        token::ink,
        token::text_2,
        token::text_3,
        token::danger,
        token::success,
        token::warning,
        token::control_edge,
        token::control_edge_low,
        token::strong_edge,
        token::card_edge,
        token::border,
        token::divider,
        token::flyout_edge,
        token::focus_outer,
    ] {
        theme = theme.with_color(text_token, text);
    }
    theme
        .with_color(token::text_disabled, off)
        .with_color(token::accent_disabled, off)
        .with_color(token::accent_hover, chosen)
        .with_color(token::accent_press, chosen)
        .with_color(token::focus_inner, back)
        .with_color(token::shadow, clear)
        .with_color(token::shadow_strong, clear)
}

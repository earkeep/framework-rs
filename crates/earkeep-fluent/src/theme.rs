use earkeep_framework::prelude::tokens;

tokens! {
    /// The colours of WinUI, by shorter names, and sizes. States follow `accent` and `ink`. Set one
    /// with `token::light().with_color(token::accent, …)`, or start your own tokens from these with
    /// `tokens! { pub token: earkeep_fluent::token { … } }`.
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
        danger: color = light_dark("#c42b1c", "#ff99a4"),
        success: color = light_dark("#0f7b0f", "#6ccb5f"),
        warning: color = light_dark("#9d5d00", "#fce100"),

        /// AccentFillColorSecondary and Tertiary
        accent-hover: color = fade(accent, 90%),
        accent-press: color = fade(accent, 80%),
        /// ControlFillColorDefault, Secondary, Tertiary and InputActive
        control: color = light_dark("#ffffffb3", "#ffffff0f"),
        control-hover: color = light_dark("#f9f9f980", "#ffffff15"),
        control-press: color = light_dark("#f9f9f94d", "#ffffff08"),
        control-input: color = light_dark("#ffffff", "#1e1e1eb3"),
        /// ControlStrokeColorDefault and Secondary
        control-edge: color = light_dark("#0000000f", "#ffffff12"),
        control-edge-low: color = light_dark("#00000029", "#ffffff18"),
        /// ControlStrongStrokeColorDefault
        strong-edge: color = light_dark("#00000072", "#ffffff8b"),
        /// ControlAltFillColorSecondary
        control-alt: color = light_dark("#00000006", "#00000019"),
        /// SubtleFillColorSecondary and Tertiary
        subtle-hover: color = light_dark("#00000009", "#ffffff0f"),
        subtle-press: color = light_dark("#00000006", "#ffffff0a"),
        /// CardBackgroundFillColorDefault, on the base
        card: color = light_dark("#fbfbfb", "#2b2b2b"),
        card-edge: color = light_dark("#0000000f", "#00000019"),
        border: color = light_dark("#0000000f", "#ffffff15"),
        /// SolidBackgroundFillColorQuarternary
        flyout: color = light_dark("#ffffff", "#2c2c2c"),
        flyout-edge: color = light_dark("#0000000f", "#00000033"),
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

        sans: font = "Segoe UI Variable Text, Segoe UI, system-ui, sans-serif",
        text-size: length = 14px,
        text-small: length = 12px,
        title-size: length = 20px,
        control-height: length = 32px,
        control-padding: length = 12px,
        /// ControlCornerRadius
        radius: length = 4px,
        /// OverlayCornerRadius
        radius-panel: length = 8px,
    }
}

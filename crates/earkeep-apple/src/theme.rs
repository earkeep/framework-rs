use earkeep_framework::prelude::tokens;

tokens! {
    /// Everything about the kit that an app may want to change. Set one with
    /// `token::light().with_color(token::accent, …)`, or start your own tokens from these with
    /// `tokens! { pub token: earkeep_apple::token { … } }`.
    pub token {
        paper: color = light_dark("#f4f4f6", "#1e1e20"),
        card: color = light_dark("#ffffff", "#2a2a2d"),
        ink: color = light_dark("#1d1d1f", "#f2f2f4"),
        accent: color = light_dark("#007aff", "#0a84ff"),
        on-accent: color = "#ffffff",
        danger: color = light_dark("#ff3b30", "#ff453a"),
        success: color = light_dark("#34c759", "#30d158"),
        warning: color = light_dark("#ff9500", "#ff9f0a"),

        text-2: color = fade(ink, 60%),
        text-3: color = fade(ink, 48%),
        border: color = fade(ink, 11%),
        soft: color = mix(paper, ink 5% 7%),
        accent-strong: color = mix(accent, ink 14% 12%),
        accent-soft: color = fade(accent, 16% 26%),
        danger-soft: color = fade(danger, 13% 22%),
        success-soft: color = fade(success, 16% 22%),
        warning-soft: color = fade(warning, 16% 22%),
        /// Text in a tone, dark enough to read on its soft version.
        danger-ink: color = mix(danger, ink 40%),
        success-ink: color = mix(success, ink 60%),
        warning-ink: color = mix(warning, ink 60%),
        accent-ink: color = mix(accent, ink 30%),
        /// Buttons, fields and selects.
        control: color = light_dark("#ffffff", "#48484c"),
        control-press: color = mix(control, ink 8%),
        /// What is behind segments, switches and sliders.
        well: color = fade(ink, 9% 14%),
        /// The chosen segment, and thumbs.
        thumb: color = light_dark("#ffffff", "#7c7c82"),
        knob: color = "#ffffff",
        sidebar: color = mix(paper, ink 3% 4%),
        menu: color = light_dark("#fbfbfc", "#323236"),
        scrim: color = light_dark("#00000033", "#00000066"),
        shadow: color = light_dark("#0000001f", "#00000066"),
        shadow-strong: color = light_dark("#00000038", "#00000099"),

        sans: font = "-apple-system, SF Pro Text, system-ui, sans-serif",
        text-size: length = 13px,
        text-small: length = 11px,
        title-size: length = 15px,
        control-height: length = 26px,
        control-padding: length = 12px,
        radius: length = 7px,
        radius-small: length = 5px,
        radius-card: length = 12px,
        radius-panel: length = 16px,
    }
}

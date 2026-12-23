use earkeep_framework::{
    prelude::tokens,
    style::{Color, Derived, Theme},
};

tokens! {
    /// Everything about the kit that an app may want to change. Set one with
    /// `token::light().with_color(token::accent, …)`, or start your own tokens from these with
    /// `tokens! { pub token: earkeep_framework_apple::token { … } }`.
    pub token {
        paper: color = light_dark("#ffffff", "#1e1e1e"),
        card: color = light_dark("#ffffff", "#282828"),
        ink: color = light_dark("#1d1d1f", "#f5f5f7"),
        /// The system colours of macOS 26, as the Human Interface Guidelines list them.
        accent: color = light_dark("#0088ff", "#0091ff"),
        on-accent: color = "#ffffff",
        danger: color = light_dark("#ff383c", "#ff4245"),
        success: color = light_dark("#34c759", "#30d158"),
        warning: color = light_dark("#ff8d28", "#ff9230"),
        highlight: color = light_dark("#ffcc00", "#ffd600"),

        text-2: color = fade(ink, 60%),
        text-3: color = fade(ink, 48%),
        border: color = fade(ink, 10%),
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
        accent-ink: color = mix(accent, ink 42%),
        /// Buttons, fields and selects in the content.
        control: color = fade(ink, 8%),
        control-press: color = fade(ink, 15%),
        /// What is behind segments, switches and sliders.
        well: color = fade(ink, 9% 14%),
        /// The chosen segment.
        thumb: color = light_dark("#ffffff", "#6c6c72"),
        knob: color = "#ffffff",
        sidebar: color = mix(paper, ink 3% 4%),
        /// Every other row of a table.
        stripe: color = fade(ink, 4% 5%),
        /// The selected row while the focus is elsewhere.
        selection-idle: color = light_dark("#dcdcdc", "#464646"),
        /// The selected row of a list or table that has the focus.
        selection: color = light_dark("#0064e1", "#0059d1"),
        scrim: color = light_dark("#0000002e", "#00000066"),
        shadow: color = light_dark("#0000001f", "#00000066"),
        shadow-strong: color = light_dark("#00000038", "#00000099"),

        /// Liquid Glass: the material of controls and navigation that float over the content. This is
        /// the regular variant. Never for the content itself.
        glass: color = light_dark("#ffffff8c", "#3c3c408c"),
        /// For what has much text, such as menus, popovers, sidebars and alerts.
        glass-thick: color = light_dark("#f8f8facc", "#2a2a2ed9"),
        /// The clear variant, for controls over pictures and videos. In the dark it dims what is
        /// behind by 35%, as the guidelines ask for bright content.
        glass-clear: color = light_dark("#ffffff52", "#00000059"),
        /// Glass with a tint of the accent.
        glass-tint: color = fade(accent, 72% 72%),
        /// A field on glass: opaque enough for its placeholder to read over anything.
        glass-field: color = light_dark("#ffffffdb", "#232327c7"),
        /// A knob that has turned into glass while it is held. Solid and white where glass is not wanted.
        glass-knob: color = light_dark("#ffffff66", "#ffffff33"),
        /// The dark, translucent panel over pictures and videos, and its title.
        hud: color = light_dark("#1c1c1ecc", "#1c1c1ecc"),
        on-hud: color = light_dark("#ffffff", "#ffffff"),
        /// The bright hairline around glass, and the dark one around that.
        glass-rim: color = light_dark("#ffffffd9", "#ffffff30"),
        glass-edge: color = light_dark("#0000001a", "#00000066"),
        /// How far glass blurs what is behind it, the standard deviation. Estimated.
        glass-blur: length = 20px,
        glass-blur-clear: length = 6px,

        sans: font = "-apple-system, SF Pro Text, system-ui, sans-serif",
        mono: font = "SF Mono, ui-monospace, Menlo, monospace",
        /// The body size of macOS, from the typography page of the guidelines.
        text-size: length = 13px,
        text-small: length = 11px,
        title-size: length = 15px,
        large-title-size: length = 26px,

        /// The control sizes of AppKit: mini, small, regular, large and extra large. Measured on
        /// macOS 26.7; Apple does not publish them.
        control-mini: length = 16px,
        control-small: length = 20px,
        control-height: length = 24px,
        control-large: length = 28px,
        control-extra-large: length = 36px,
        control-padding: length = 12px,
        /// Of a toolbar item and of the glass around a group of them. Estimated.
        toolbar-item: length = 30px,

        /// Corners. Those of controls are measured on macOS 26.7 (large ones are capsules), those of
        /// panes are estimated. Nested ones are concentric: the outer one less the space between.
        radius: length = 6px,
        radius-small: length = 5px,
        radius-card: length = 12px,
        radius-menu: length = 13px,
        radius-popover: length = 16px,
        radius-sidebar: length = 18px,
        radius-panel: length = 26px,
    }
}

/// The theme as it is with "Reduce transparency": every glass is solid, and nothing is blurred.
pub fn reduce_transparency(theme: Theme) -> Theme {
    theme
        // What has `glass:` becomes opaque by this too, and `@media (prefers-reduced-transparency)` applies.
        .with_reduced_transparency()
        .with_derived(token::glass_field, Derived::Same(token::card))
        .with_derived(token::glass_tint, Derived::Same(token::accent))
        .with_derived(token::glass_knob, Derived::Same(token::knob))
        .with_derived(token::glass, Derived::Same(token::card))
        .with_derived(token::glass_thick, Derived::Same(token::card))
        .with_derived(token::glass_clear, Derived::Same(token::card))
        .with_derived(token::glass_edge, Derived::Fade(token::ink, [0.22, 0.3]))
        .with_length(token::glass_blur, 0.0)
        .with_length(token::glass_blur_clear, 0.0)
}

/// The theme as it is with "Increase contrast": solid surfaces, outlines that show, darker text and
/// the accessible system colours.
pub fn increase_contrast(theme: Theme) -> Theme {
    let dark = theme.dark;
    let pick = |light: u32, dim: u32| Color::hex(if dark { dim } else { light });
    reduce_transparency(theme)
        .with_derived(token::glass_edge, Derived::Fade(token::ink, [0.6, 0.6]))
        .with_derived(token::border, Derived::Fade(token::ink, [0.55, 0.55]))
        .with_derived(token::text_2, Derived::Fade(token::ink, [0.85, 0.85]))
        .with_derived(token::text_3, Derived::Fade(token::ink, [0.75, 0.75]))
        .with_derived(token::well, Derived::Fade(token::ink, [0.18, 0.24]))
        .with_color(token::accent, pick(0x1e6ef4ff, 0x5cb8ffff))
        .with_color(token::on_accent, pick(0xffffffff, 0x000000ff))
        .with_color(token::danger, pick(0xe9152dff, 0xff6165ff))
        .with_color(token::success, pick(0x008932ff, 0x4ad968ff))
        .with_color(token::warning, pick(0xc55300ff, 0xffa056ff))
}

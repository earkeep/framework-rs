use earkeep_framework::prelude::tokens;

tokens! {
    /// The colour roles of Material 3, the shape scale and a few sizes.
    ///
    /// The defaults are Material's baseline scheme. Each role is a tone of the hue of `accent`, in
    /// HCT as Material's tonal palettes have them, so a theme that sets `accent` to a brand colour
    /// has a whole scheme. `accent` itself stays the colour that was set;
    /// [`scheme`](crate::scheme) also moves it to its tone. The containers of `tertiary` follow it,
    /// and the error colours are the baseline's own. Set a role with
    /// `token::light().with_color(token::paper, …)`, or start your own tokens from these with
    /// `tokens! { pub token: earkeep_framework_material::token { … } }`.
    ///
    /// Material's names for some of them: `accent` is primary, `paper` surface, `ink` on-surface,
    /// `text-2` on-surface-variant, `text-3` outline, `border` outline-variant and `danger` error.
    pub token {
        accent: color = light_dark("#6750a4", "#d0bcff"),
        on-accent: color = tone(accent, 0, 48+, 100 20),
        paper: color = tone(accent, 0, 6, 98 6),
        ink: color = tone(accent, 0, 6, 10 90),
        text-2: color = tone(accent, 0, 8, 30 80),
        text-3: color = tone(accent, 0, 8, 50 60),
        border: color = tone(accent, 0, 8, 80 30),
        tertiary: color = tone(accent, 60, 24, 40 80),
        danger: color = light_dark("#b3261e", "#f2b8b5"),
        on-danger: color = light_dark("#ffffff", "#601410"),
        success: color = light_dark("#256b3a", "#8ad79b"),
        warning: color = light_dark("#7a5900", "#f0c048"),

        primary: color = same(accent),
        on-primary: color = same(on-accent),
        primary-container: color = tone(accent, 0, 48+, 90 30),
        on-primary-container: color = tone(accent, 0, 48+, 10 90),
        primary-fixed: color = tone(accent, 0, 48+, 90 90),
        primary-fixed-dim: color = tone(accent, 0, 48+, 80 80),
        on-primary-fixed: color = tone(accent, 0, 48+, 10 10),
        on-primary-fixed-variant: color = tone(accent, 0, 48+, 30 30),
        secondary: color = tone(accent, 0, 16, 40 80),
        on-secondary: color = tone(accent, 0, 16, 100 20),
        secondary-container: color = tone(accent, 0, 16, 90 30),
        on-secondary-container: color = tone(accent, 0, 16, 10 90),
        secondary-fixed: color = tone(accent, 0, 16, 90 90),
        secondary-fixed-dim: color = tone(accent, 0, 16, 80 80),
        on-secondary-fixed: color = tone(accent, 0, 16, 10 10),
        on-secondary-fixed-variant: color = tone(accent, 0, 16, 30 30),
        on-tertiary: color = tone(tertiary, 0, 24+, 100 20),
        tertiary-container: color = tone(tertiary, 0, 24+, 90 30),
        on-tertiary-container: color = tone(tertiary, 0, 24+, 10 90),
        tertiary-fixed: color = tone(tertiary, 0, 24+, 90 90),
        tertiary-fixed-dim: color = tone(tertiary, 0, 24+, 80 80),
        on-tertiary-fixed: color = tone(tertiary, 0, 24+, 10 10),
        on-tertiary-fixed-variant: color = tone(tertiary, 0, 24+, 30 30),
        danger-container: color = light_dark("#f9dedc", "#8c1d18"),
        on-danger-container: color = light_dark("#410e0b", "#f9dedc"),

        surface: color = same(paper),
        surface-variant: color = tone(accent, 0, 8, 90 30),
        surface-dim: color = tone(accent, 0, 6, 87 6),
        surface-bright: color = tone(accent, 0, 6, 98 24),
        surface-lowest: color = tone(accent, 0, 6, 100 4),
        surface-low: color = tone(accent, 0, 6, 96 10),
        surface-container: color = tone(accent, 0, 6, 94 12),
        surface-high: color = tone(accent, 0, 6, 92 17),
        surface-highest: color = tone(accent, 0, 6, 90 22),
        outline: color = same(text-3),
        outline-variant: color = same(border),
        inverse-surface: color = tone(accent, 0, 6, 20 90),
        inverse-ink: color = tone(accent, 0, 6, 95 20),
        inverse-primary: color = tone(accent, 0, 48+, 80 40),

        success-container: color = mix(paper, success 16% 26%),
        warning-container: color = mix(paper, warning 18% 26%),
        state-hover: color = fade(ink, 8%),
        state-press: color = fade(ink, 10%),
        state-drag: color = fade(ink, 16%),
        primary-state: color = fade(accent, 8%),
        danger-state: color = fade(danger, 8%),

        primary-hover: color = mix(accent, on-accent 8%),
        primary-press: color = mix(accent, on-accent 10%),
        secondary-container-hover: color = mix(secondary-container, on-secondary-container 8%),
        card: color = same(surface-low),
        soft: color = same(surface-container),
        accent-strong: color = same(primary-hover),
        accent-soft: color = same(secondary-container),
        scrim: color = "#00000052",
        shadow: color = light_dark("#00000026", "#00000055"),
        shadow-strong: color = light_dark("#0000004d", "#00000080"),

        sans: font = "Roboto Flex, Roboto, Google Sans Text, system-ui, sans-serif",
        brand: font = "Roboto Flex, Roboto, Google Sans, system-ui, sans-serif",

        text-size: length = 14px,
        text-small: length = 12px,
        text-large: length = 16px,
        title-size: length = 22px,
        field-height: length = 56px,

        radius-extra-small: length = 4px,
        radius: length = 8px,
        radius-medium: length = 12px,
        radius-large: length = 16px,
        radius-large-increased: length = 20px,
        radius-extra-large: length = 28px,
        radius-extra-large-increased: length = 32px,
        radius-extra-extra-large: length = 48px,
        radius-field: length = 4px,
        radius-button: length = 20px,
        radius-card: length = 12px,
        radius-fab: length = 16px,
        radius-panel: length = 28px,
    }
}

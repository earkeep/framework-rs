use earkeep_framework::prelude::tokens;

tokens! {
    /// The variables of shadcn/ui with its neutral base colour. Set one with
    /// `token::light().with_color(token::accent, …)`, or start your own tokens from these with
    /// `tokens! { pub token: earkeep_framework_shadcn::token { … } }`.
    ///
    /// Three names differ, so that they mean the same as in the other kits: `--background` is `paper`,
    /// `--foreground` is `ink`, and `--primary` is `accent`. What shadcn calls `--accent`, the grey under
    /// the pointer, is `hover`.
    pub token {
        /// `--primary`
        accent: color = light_dark("#171717", "#e5e5e5"),
        /// `--primary-foreground`
        on-accent: color = light_dark("#fafafa", "#171717"),
        /// `--background`
        paper: color = light_dark("#ffffff", "#0a0a0a"),
        /// `--foreground`
        ink: color = light_dark("#0a0a0a", "#fafafa"),
        /// `--muted-foreground`
        text-2: color = light_dark("#737373", "#a1a1a1"),
        text-3: color = same(text-2),
        /// `--destructive`
        danger: color = light_dark("#e7000b", "#ff6467"),
        /// Behind the text of a destructive button: `bg-destructive`, and `/60` in the dark.
        danger-fill: color = fade(danger, 100% 60%),
        danger-hover: color = fade(danger, 90% 50%),
        on-danger: color = "#ffffff",
        /// `bg-destructive/10`, and `/20` in the dark: under the pointer in a menu.
        danger-soft: color = fade(danger, 10% 20%),
        /// Around a field with an error: `ring-destructive/20`, and `/40` in the dark.
        danger-ring: color = fade(danger, 20% 40%),
        /// shadcn has no colours for these two. They are Tailwind's green and amber.
        success: color = light_dark("#008236", "#05df72"),
        warning: color = light_dark("#bb4d00", "#ffb900"),
        success-soft: color = fade(success, 10% 20%),
        warning-soft: color = fade(warning, 10% 20%),

        /// `bg-primary/90`
        accent-hover: color = fade(accent, 90%),
        accent-strong: color = same(accent-hover),
        /// `bg-primary/20`: what is left of a progress bar.
        accent-soft: color = fade(accent, 20%),
        /// `--secondary`
        secondary: color = light_dark("#f5f5f5", "#262626"),
        secondary-hover: color = fade(secondary, 80%),
        /// `--secondary-foreground`
        on-secondary: color = light_dark("#171717", "#fafafa"),
        /// `--muted`
        muted: color = light_dark("#f5f5f5", "#262626"),
        soft: color = same(muted),
        /// `--accent`: under the pointer.
        hover: color = light_dark("#f5f5f5", "#262626"),
        /// `hover:bg-accent`, and `/50` in the dark, for a button without a surface.
        ghost-hover: color = fade(hover, 100% 50%),
        /// `hover:bg-muted/50`: a row of a table.
        row-hover: color = fade(muted, 50%),
        /// `--card`
        card: color = light_dark("#ffffff", "#171717"),
        /// `--popover`
        popover: color = light_dark("#ffffff", "#171717"),
        /// `--border`
        border: color = light_dark("#e5e5e5", "#ffffff1a"),
        /// `--input`: the edge of a field, and the track of a switch that is off.
        input: color = light_dark("#e5e5e5", "#ffffff26"),
        /// In a field: `bg-background`, as its shadow would show through nothing, and `bg-input/30` in the dark.
        field: color = light_dark("#ffffff", "#ffffff0b"),
        /// An outlined button and a select under the pointer: `accent`, and `bg-input/50` in the dark.
        field-hover: color = light_dark("#f5f5f5", "#ffffff13"),
        /// The knob of a switch that is off.
        knob: color = light_dark("#ffffff", "#fafafa"),
        /// The chosen one of `Tabs`.
        tab: color = light_dark("#ffffff", "#ffffff0b"),
        /// Around it: nothing, and `border-input` in the dark.
        tab-border: color = light_dark("#ffffff00", "#ffffff26"),
        /// `--ring`
        ring: color = light_dark("#a1a1a1", "#737373"),
        /// `ring-ring/50`: around what has the focus.
        focus-ring: color = fade(ring, 50%),
        /// `--sidebar`, `--sidebar-accent` and `--sidebar-border`
        sidebar: color = light_dark("#fafafa", "#171717"),
        sidebar-hover: color = light_dark("#f5f5f5", "#262626"),
        sidebar-border: color = light_dark("#e5e5e5", "#ffffff1a"),
        /// `bg-black/50`: behind a dialog.
        scrim: color = "#00000080",
        /// Tailwind's `shadow-xs`, and one layer of its larger ones.
        shadow-low: color = "#0000000d",
        shadow: color = "#0000001a",

        sans: font = "Geist, Inter, system-ui, sans-serif",
        mono: font = "Geist Mono, ui-monospace, Menlo, Consolas, monospace",
        /// `text-xs`, `text-sm` and `text-lg`
        text-small: length = 12px,
        text-size: length = 14px,
        text-large: length = 18px,
        /// `h-9`
        control-height: length = 36px,
        /// `rounded-md`, `--radius` less 2: buttons and fields.
        radius: length = 8px,
        /// `rounded-sm`, less 4: a line of a menu.
        radius-small: length = 6px,
        /// `rounded-lg`, `--radius` itself: dialogs and alerts.
        radius-panel: length = 10px,
        /// `rounded-xl`, 4 more: cards.
        radius-card: length = 14px,
    }
}

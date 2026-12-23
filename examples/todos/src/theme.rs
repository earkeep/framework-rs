use earkeep_framework::prelude::tokens;

tokens! {
    /// The framework's tokens, with the app's own accent and what else it needs.
    pub token {
        accent: color = light_dark("#0b6e4f", "#5fd3a5"),
        accent-strong: color = light_dark("#095a41", "#7be0b8"),
        accent-soft: color = light_dark("#dcefe7", "#1d3a30"),
        on-accent: color = light_dark("#ffffff", "#08241a"),
        backdrop: color = light_dark("#1f1a1266", "#00000099"),
        row: length = 44px,
    }
}

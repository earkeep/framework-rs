use earkeep_framework::prelude::tokens;

tokens! {
    /// The tokens of the kit in force, with those that only this app needs.
    pub token: earkeep_framework_native::token {
        accent: color = light_dark("#0b6e4f", "#5fd3a5"),
        accent-strong: color = light_dark("#095a41", "#7be0b8"),
        accent-soft: color = light_dark("#dcefe7", "#1d3a30"),
        on-accent: color = light_dark("#ffffff", "#08241a"),
        added: color = light_dark("#0a6b45", "#6fdcae"),
        added-soft: color = light_dark("#dff3e9", "#1b3a2d"),
        removed: color = light_dark("#a8322a", "#f0938b"),
        removed-soft: color = light_dark("#fbe6e3", "#432521"),
        noted: color = light_dark("#fbeeb8", "#4a3f14"),
        noted-strong: color = light_dark("#f3d864", "#7a6718"),
        tip: color = light_dark("#0b6e4f", "#5fd3a5"),
        warning: color = light_dark("#94610a", "#e5b655"),
        link: color = light_dark("#1f5fae", "#86b6f5"),
    }
}

use earkeep_framework::prelude::tokens;

tokens! {
    /// The tokens of the kit in force, and those of the map: one hue, stronger for what takes more. Text on
    /// all of it is `ink`.
    pub token: earkeep_framework_native::token {
        tile-low: color = light_dark("#dbe9fb", "#16304f"),
        tile-high: color = light_dark("#86b6ef", "#1d5aa3"),
        tile-in: color = light_dark("#ffffff8c", "#ffffff14"),
        tile-rest: color = light_dark("#e4dccf", "#3d3731"),
        track: color = light_dark("#cde2fb", "#1f3450"),
        full: color = light_dark("#b3261e", "#e5675d"),
        full-track: color = light_dark("#f6d9d6", "#4a2623"),
    }
}

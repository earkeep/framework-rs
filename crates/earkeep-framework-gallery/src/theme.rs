//! The looks of the gallery itself. The ground is a neutral gray on purpose: it is the table that
//! the stories lie on and no part of them.
use earkeep_framework::prelude::*;

tokens! {
    pub token {
        ground: color = light_dark("#e4e4e4", "#121212"),
        dot: color = light_dark("#b0b0b0", "#454545"),
        // Earkeep's own, from its `tokens.css`.
        paper: color = light_dark("#fdfbf7", "#1c1a17"),
        bg: color = light_dark("#e7e4dd", "#141310"),
        card: color = light_dark("#ffffff", "#2a2723"),
        card-alt: color = light_dark("#f7f3ea", "#25221e"),
        border: color = light_dark("#e6ddcd", "#3a352e"),
        border-input: color = light_dark("#ddd5c6", "#48423a"),
        ink: color = light_dark("#322e27", "#ece6dc"),
        text-2: color = light_dark("#6f685b", "#b5ac9c"),
        text-3: color = light_dark("#9a9182", "#8f8778"),
        text-4: color = light_dark("#bcb3a1", "#635c51"),
        accent: color = light_dark("#4a9eff", "#4a9eff"),
        accent-strong: color = light_dark("#1668d8", "#1668d8"),
        accent-soft: color = light_dark("#4a9eff38", "#4a9eff4d"),
        on-accent: color = light_dark("#ffffff", "#ffffff"),
        soft: color = light_dark("#4a9eff12", "#4a9eff1a"),
        success-soft: color = light_dark("#eef5ec", "#1f281b"),
        danger: color = light_dark("#c0584c", "#e27d71"),
        // The paper of the story, for what a phone draws behind its keyboard.
        behind: color = light_dark("#ffffff", "#000000"),
    }
}

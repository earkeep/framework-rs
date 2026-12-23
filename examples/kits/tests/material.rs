//! How the Material kit behaves: keyboard, pointer, roles and names.

use std::{fs, path::Path};

use earkeep_framework::{
    prelude::*,
    testing::{check_stories, mount_story},
};
use earkeep_framework_material::token;
use kits as _;

/// Every story of the kit is rendered, and every one is pictured when asked for.
#[test]
fn material_stories_are_sound() {
    check_stories("Material", token::light(), token::dark());
}

/// With `SCREENSHOTS` set to a folder, each story as a picture, light and dark.
#[test]
fn material_stories_are_pictured() {
    let Some(folder) = std::env::var_os("SCREENSHOTS") else { return };
    for group in earkeep_framework::stories::all().into_iter().filter(|g| g.title.starts_with("Material/")) {
        for entry in group.stories {
            for (theme, suffix) in [(token::light(), ""), (token::dark(), "-dark")] {
                let ui = mount_story((entry.make)());
                ui.set_theme(theme);
                ui.advance(Duration::from_millis(900));
                let name =
                    format!("{}-{}{suffix}.png", group.title.replace(['/', ' '], "_"), entry.label.replace(' ', "_"));
                fs::write(Path::new(&folder).join(name), ui.screenshot().to_png()).unwrap();
                ui.close();
            }
        }
    }
}

//! The stories of the Apple kit: light and dark, with "Increase contrast" and with "Reduce
//! transparency". `SCREENSHOTS=folder` keeps a picture of each.

use std::{fs, path::Path};

use earkeep_framework::{
    prelude::*,
    style::Theme,
    testing::{check_stories, mount_story},
};
use earkeep_framework_apple::{increase_contrast, reduce_transparency, token};
use kits as _;

#[test]
fn stories_hold_up_with_increased_contrast() {
    check_stories("Apple/", increase_contrast(token::light()), increase_contrast(token::dark()));
}

#[test]
fn stories_hold_up_with_reduced_transparency() {
    check_stories("Apple/", reduce_transparency(token::light()), reduce_transparency(token::dark()));
}

fn themes() -> [(&'static str, Theme); 6] {
    [
        ("light", token::light()),
        ("dark", token::dark()),
        ("contrast-light", increase_contrast(token::light())),
        ("contrast-dark", increase_contrast(token::dark())),
        ("opaque-light", reduce_transparency(token::light())),
        ("opaque-dark", reduce_transparency(token::dark())),
    ]
}

#[test]
fn every_story_can_be_drawn() {
    let Some(folder) = std::env::var_os("SCREENSHOTS") else { return };
    for group in earkeep_framework::stories::all() {
        if !group.title.starts_with("Apple/") {
            continue;
        }
        for entry in group.stories {
            for (mode, theme) in themes() {
                let ui = mount_story((entry.make)());
                ui.set_theme(theme);
                ui.advance(Duration::from_millis(500));
                let name = format!("{}-{}-{mode}", &group.title[6..], entry.label).replace([' ', '/'], "_");
                fs::write(Path::new(&folder).join(format!("{name}.png")), ui.screenshot().to_png()).unwrap();
                ui.close();
            }
        }
    }
}

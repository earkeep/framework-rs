//! The switch between the kits in the gallery.

use std::{fs, path::Path};

use earkeep_framework::{container::Store, prelude::*, view::component};
use earkeep_framework_gallery::{
    Gallery, Themes,
    comments::{CommentStore, InMemory},
    light,
    memory::{Forgetful, Memory},
    reload::Reload,
};

fn shot(ui: &Ui, name: &str) {
    if let Some(folder) = std::env::var_os("SCREENSHOTS") {
        fs::write(Path::new(&folder).join(format!("{name}.png")), ui.screenshot().to_png()).unwrap();
    }
}

fn gallery(memory: &Rc<dyn Memory>) -> Ui {
    let memory = memory.clone();
    let store = Store::root("test", |entries| {
        entries.value::<Themes>(Rc::new(Themes { kits: &kits::KITS, ..Themes::new() }));
        entries.value::<dyn CommentStore>(Rc::new(InMemory::new()));
        entries.value::<dyn Memory>(memory);
        entries.value::<Reload>(Rc::new(Reload::new()));
    });
    let ui = Ui::new(store, component::<Gallery>(()), None, (1280.0, 860.0));
    ui.set_theme(light());
    settle(&ui);
    ui
}
fn settle(ui: &Ui) {
    ui.advance(Duration::from_millis(600));
}
fn switch(ui: &Ui, kit: &str) {
    ui.by_role(Role::Button, kit).click();
    settle(ui);
}

#[test]
fn a_canvas_is_shown_in_each_kit() {
    let ui = gallery(&(Rc::new(Forgetful::new()) as _));
    // Six canvases, and not those of all kits.
    for name in ["Pages", "Buttons", "Choices", "Fields", "Messages", "Lists"] {
        assert_eq!(ui.all_by_role(Role::Button).iter().filter(|b| b.name() == name).count(), 1, "{name}");
    }
    shot(&ui, "index");
    for name in ["Buttons", "Choices", "Fields", "Messages", "Lists", "Pages"] {
        ui.press("]");
        while !ui.has_text(name) || ui.all_by_role(Role::Main).iter().all(|m| !m.name().ends_with(name)) {
            ui.press("]");
        }
        for kit in ["Material", "Windows", "shadcn", "Apple"] {
            switch(&ui, kit);
            assert_eq!(ui.all_by_role(Role::Main)[0].name(), format!("{kit}/{name}"));
            shot(&ui, &format!("{name}-{kit}"));
        }
    }
}

#[test]
fn a_switch_keeps_the_place_and_the_story() {
    let ui = gallery(&(Rc::new(Forgetful::new()) as _));
    ui.by_role(Role::Button, "Buttons").click();
    settle(&ui);
    let place = |ui: &Ui| ui.by_role(Role::Group, "Icon button").semantics().bounds;
    let whole = place(&ui);
    ui.press("+");
    settle(&ui);
    let near = place(&ui);
    assert_ne!(whole, near);
    ui.press("k");
    settle(&ui);
    assert_eq!(ui.all_by_role(Role::Main)[0].name(), "Material/Buttons");
    assert_eq!(place(&ui), near, "the camera stays, so that kits can be compared");
}

#[test]
fn it_opens_with_the_kit_that_was_left() {
    let memory: Rc<dyn Memory> = Rc::new(Forgetful::new());
    let ui = gallery(&memory);
    ui.by_role(Role::Button, "Fields").click();
    settle(&ui);
    switch(&ui, "Windows");
    ui.close();
    let ui = gallery(&memory);
    assert_eq!(ui.all_by_role(Role::Main)[0].name(), "Windows/Fields");
}

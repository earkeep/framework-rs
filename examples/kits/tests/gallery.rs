//! The gallery of the app, and the switch between the kits with the canvases of each.

use std::{fs, path::Path};

use earkeep_framework::{
    container::Store,
    prelude::*,
    style::Color,
    testing::{check_stories, mount_story},
    view::component,
};
use earkeep_framework_gallery::{
    Gallery, Look, Themes,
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
    open(Rc::new(Themes { kits: &kits::KITS, ..Themes::new() }), memory)
}
fn open(themes: Rc<Themes>, memory: &Rc<dyn Memory>) -> Ui {
    let memory = memory.clone();
    let store = Store::root("test", |entries| {
        entries.value::<Themes>(themes);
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
    // Those of this kit, and not of all of them.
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

/// The gallery as the program opens it.
fn of_the_app() -> (Ui, Rc<Themes>) {
    let themes = kits::gallery::themes("");
    kits::gallery::follow(&themes);
    (open(themes.clone(), &(Rc::new(Forgetful::new()) as _)), themes)
}

#[test]
fn it_shows_the_app_and_not_the_components() {
    let (ui, _) = of_the_app();
    let has = |name: &str| ui.all_by_role(Role::Button).iter().any(|b| b.name() == name);
    for name in ["Window", "Navigation", "Settings", "Page of a component"] {
        assert!(has(name), "{name}");
    }
    assert!(!has("Buttons") && !has("Pages"));
    shot(&ui, "app-index");
    for name in ["Navigation", "Window", "Settings", "Page of a component"] {
        while ui.all_by_role(Role::Main).iter().all(|m| !m.name().ends_with(&format!("/{name}"))) {
            ui.press("]");
        }
        for kit in ["Material", "Windows", "shadcn", "Apple"] {
            switch(&ui, kit);
            shot(&ui, &format!("app-{name}-{kit}"));
        }
    }
}

#[test]
fn its_stories_are_sound_in_every_kit() {
    let themes = kits::gallery::themes("");
    kits::gallery::follow(&themes);
    for (i, kit) in kits::KITS.iter().enumerate() {
        themes.kit.set(i);
        for title in ["Screens/", "Components/"] {
            check_stories(title, (kit.light)(), (kit.dark)());
        }
    }
}

#[test]
fn the_switches_in_a_story_are_those_of_the_gallery() {
    let themes = kits::gallery::themes("");
    kits::gallery::follow(&themes);
    let all = earkeep_framework::stories::all();
    let bar = all.iter().find(|t| t.title == "Components/Settings").unwrap().stories[0];
    let ui = mount_story((bar.make)());
    ui.set_theme((themes.kits[0].light)());
    ui.by_role(Role::Switch, "Dark").click();
    assert!(themes.is_dark());
    themes.look.set(Look::Light);
    ui.settle();
    assert!(!ui.by_role(Role::Switch, "Dark").is_checked());
    themes.kit.set(3);
    ui.settle();
    ui.by_role(Role::Switch, "Dark").click();
    assert!(themes.is_dark());
}

#[test]
fn whole_windows_have_the_buttons_of_the_system_and_parts_do_not() {
    let (ui, _) = of_the_app();
    // What is in a story is not in the tree of the gallery, but it is drawn. The first is the red of macOS, and the
    // room on the left is its as well.
    let has_lights = || format!("{:?}", ui.scene()).contains(&format!("{:?}", Color::hex(0xff5f_57ff)));
    ui.by_role(Role::Button, "Window of macOS").click();
    ui.by_role(Role::Button, "Navigation").click();
    settle(&ui);
    assert!(!has_lights(), "a part of a window");
    while ui.all_by_role(Role::Main).iter().all(|m| m.name() != "Screens/Window") {
        ui.press("]");
    }
    settle(&ui);
    assert!(has_lights());
    shot(&ui, "window-mac");
    let bar = ui.by_role(Role::Group, "Gallery").semantics().bounds;
    // The fonts of Linux may be wider, and it then takes a second line.
    assert!(bar.h < 50.0 || cfg!(target_os = "linux"), "one line: {bar:?}");
    ui.by_role(Role::Button, "Window of Windows").click();
    settle(&ui);
    assert!(!has_lights());
    shot(&ui, "window-windows");
    ui.by_role(Role::Button, "None: only the app").click();
    settle(&ui);
    assert!(!has_lights());
    shot(&ui, "window-none");
    ui.by_role(Role::Button, "Window of macOS").click();
    ui.by_role(Role::Button, "Phone").click();
    settle(&ui);
    assert!(!has_lights() && !ui.has_role(Role::Button, "Window of macOS"), "a phone has none");
    // The island of an iPhone, and the camera of the other.
    let has_camera = || format!("{:?}", ui.scene()).contains(&format!("Solid({:?})", Color::hex(0x0000_00ff)));
    for (name, is_there) in [("Phone with iOS", true), ("Phone with Android", true), ("None: only the app", false)] {
        ui.by_role(Role::Button, name).click();
        settle(&ui);
        assert_eq!(has_camera(), is_there, "{name}");
        shot(&ui, &format!("phone-{}", name.rsplit(' ').next().unwrap()));
    }
    // Each target keeps its own.
    ui.by_role(Role::Button, "Desktop").click();
    settle(&ui);
    assert!(ui.by_role(Role::Button, "Window of macOS").is_checked() && has_lights());
    ui.by_role(Role::Button, "Phone").click();
    assert!(ui.by_role(Role::Button, "None: only the app").is_checked());
}

#[test]
fn only_what_the_app_is_made_for_is_offered() {
    use earkeep_framework_gallery::{Target, memory::Picks};
    let of = |targets: &'static [Target], picked: Option<Target>| {
        let memory = Forgetful::new();
        memory.write(&Picks { target: picked, ..Picks::default() });
        open(Rc::new(Themes { kits: &kits::KITS, targets, ..Themes::new() }), &(Rc::new(memory) as _))
    };
    let has = |ui: &Ui, name: &str| ui.has_role(Role::Button, name);
    let ui = of(&[Target::Desktop], Some(Target::Phone));
    assert!(has(&ui, "Window of Windows") && !has(&ui, "Desktop") && !has(&ui, "Phone"));
    let ui = of(&[Target::Phone], None);
    assert!(has(&ui, "Phone with Android") && !has(&ui, "Desktop") && !has(&ui, "Phone"));
    let ui = of(&[Target::Phone, Target::Desktop], None);
    assert!(ui.by_role(Role::Button, "Phone").is_checked() && has(&ui, "Desktop"));
}

/// Both leave the page the room that they say they take.
#[test]
fn the_drawn_buttons_are_within_their_room() {
    use earkeep_framework::shell::titlebar::System;
    for (system, last) in [(System::MacOs, "Zoom"), (System::Windows, "Minimize")] {
        let ui = Ui::new(Store::root("test", |_| ()), system.buttons(Some(48.0)), None, (600.0, 400.0));
        ui.set_theme(light());
        let (area, last) = (system.area(Some(48.0)), ui.by_role(Role::Button, last).semantics().bounds);
        match system {
            System::MacOs => assert!(last.right() < area.left, "{last:?} {area:?}"),
            System::Windows => assert_eq!(last.x, 600.0 - area.right),
        }
        assert_eq!(last.center().y, 24.0);
    }
}

//! The gallery, showing the app's stories.

use earkeep_framework::{
    prelude::*,
    scene::{Point, Rect},
    testing::mount,
    tree::{Button, KeyPress, Modifiers},
};
use earkeep_framework_gallery::{
    Gallery, Themes,
    comments::{CommentStore, Folder, InMemory},
    dark, light,
    memory::{Forgetful, Memory},
    reload::Reload,
};
// Links the app, and so its stories.
use todos as _;

container! { Outside { provides: [Themes, InMemory => dyn CommentStore, Forgetful => dyn Memory, Reload] } }

fn shot(ui: &Ui, name: &str) {
    if let Some(folder) = std::env::var_os("SCREENSHOTS") {
        std::fs::write(std::path::Path::new(&folder).join(name), ui.screenshot().to_png()).unwrap();
    }
}
fn index() -> Ui {
    let ui = mount::<Gallery, Outside>(());
    ui.set_theme(light());
    ui.resize(1180.0, 800.0);
    ui.advance(Duration::from_millis(300));
    ui
}
/// A canvas, and the comments on it.
fn open(name: &str) -> (Ui, Rc<dyn CommentStore>) {
    let ui = index();
    ui.by_role(Role::Button, name).click();
    ui.advance(Duration::from_millis(500));
    let store = ui.get::<dyn CommentStore>();
    (ui, store)
}
fn frame(ui: &Ui, name: &str) -> Rect {
    ui.by_role(Role::Group, name).semantics().bounds
}
fn zoom(ui: &Ui) -> f32 {
    let text = ui.tree().text_of(ui.tree().root());
    let (before, _) = text.split_once('%').unwrap();
    let digits: String = before.chars().rev().take_while(char::is_ascii_digit).collect();
    digits.chars().rev().collect::<String>().parse::<f32>().unwrap() / 100.0
}
fn press_at(ui: &Ui, x: f32, y: f32) {
    let p = Point::new(x, y);
    ui.tree().pointer_moved(p, Modifiers::NONE);
    ui.tree().pointer_pressed(p, Button::Left, Modifiers::NONE);
    ui.tree().pointer_released(p, Button::Left, Modifiers::NONE);
}
fn settle(ui: &Ui) {
    ui.advance(Duration::from_millis(600));
}
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1.0
}

#[test]
fn the_index_leads_to_every_canvas() {
    let ui = index();
    shot(&ui, "index.png");
    assert!(ui.tree().text_of(ui.tree().root()).contains("With todos · Nothing to show"));
    for name in ["Todos", "All"] {
        ui.by_role(Role::Button, name).click();
        settle(&ui);
        assert!(ui.has_role(Role::Heading, name) && !ui.has_text("panicked"));
        shot(&ui, &format!("canvas-{}.png", name.replace(' ', "-").to_lowercase()));
        ui.by_role(Role::Button, "All canvases").click();
    }
    // From the last one to the first.
    ui.press("[");
    assert!(ui.has_role(Role::Heading, "All"));
    ui.press("]");
    assert!(ui.has_role(Role::Heading, "Todos"));
    ui.close();
}

#[test]
fn the_canvas_pans_and_zooms() {
    let (ui, _) = open("All");
    let (start, first) = (frame(&ui, "With items"), zoom(&ui));
    let (cx, cy) = (590.0, 500.0);
    // The wheel pans.
    ui.tree().wheel(Point::new(cx, cy), Point::new(30.0, 50.0), Modifiers::NONE);
    settle(&ui);
    let r = frame(&ui, "With items");
    assert!(near(r.x, start.x - 30.0) && near(r.y, start.y - 50.0), "{start:?} {r:?}");
    // With Cmd it zooms, and what is under the pointer stays there.
    let p = Point::new(r.x + r.w / 2.0, r.y + r.h / 2.0);
    let cmd = Modifiers { meta: true, ..Modifiers::NONE };
    ui.tree().wheel(p, Point::new(0.0, -40.0), cmd);
    settle(&ui);
    let notch = frame(&ui, "With items").w / r.w;
    assert!((1.05..1.15).contains(&notch), "one notch is a small step: {notch}");
    ui.tree().wheel(p, Point::new(0.0, -400.0), cmd);
    settle(&ui);
    let fast = frame(&ui, "With items").w / r.w / notch;
    assert!(fast < 1.2, "so is a fast turn: {fast}");
    for _ in 0..5 {
        ui.tree().wheel(p, Point::new(0.0, -40.0), cmd);
    }
    settle(&ui);
    let big = frame(&ui, "With items");
    assert!(big.w > r.w * 1.9 && near(big.x + big.w / 2.0, p.x) && near(big.y + big.h / 2.0, p.y), "{r:?} {big:?}");
    shot(&ui, "zoomed.png");
    // A drag moves it, also when it starts on a story.
    ui.tree().pointer_pressed(p, Button::Left, Modifiers::NONE);
    ui.tree().pointer_moved(Point::new(p.x + 40.0, p.y - 20.0), Modifiers::NONE);
    ui.tree().pointer_released(Point::new(p.x + 40.0, p.y - 20.0), Button::Left, Modifiers::NONE);
    settle(&ui);
    let moved = frame(&ui, "With items");
    assert!(near(moved.x, big.x + 40.0) && near(moved.y, big.y - 20.0), "{big:?} {moved:?}");
    ui.press("0");
    settle(&ui);
    assert_eq!(zoom(&ui), 1.0);
    ui.press("1");
    settle(&ui);
    assert!(near(frame(&ui, "With items").x, start.x) && zoom(&ui) == first);
    // Far away, everything is still drawn.
    for _ in 0..12 {
        ui.press("-");
    }
    settle(&ui);
    assert_eq!(zoom(&ui), 0.05);
    shot(&ui, "far.png");
    ui.close();
}

#[test]
fn a_story_is_selected_entered_and_left() {
    let (ui, _) = open("All");
    let r = frame(&ui, "With items");
    press_at(&ui, r.x + r.w / 2.0, r.y + r.h / 2.0);
    ui.press("2");
    settle(&ui);
    assert!(ui.has_role(Role::Button, "Story: With todos · With items"), "{}", ui.semantics().to_text());
    let r = frame(&ui, "With items");
    assert!(near(r.w, 422.0) && near(r.x + r.w / 2.0, 590.0), "at 100% in the middle: {r:?}");
    shot(&ui, "selected.png");
    // Entered, keys are the story's.
    settle(&ui);
    let (x, y) = (r.x + r.w / 2.0, r.y + r.h - 10.0);
    press_at(&ui, x, y);
    press_at(&ui, x, y);
    settle(&ui);
    let before = zoom(&ui);
    ui.press("-");
    settle(&ui);
    assert_eq!(zoom(&ui), before, "the canvas does not zoom while a story is used");
    shot(&ui, "entered.png");
    ui.press("Escape");
    ui.press("-");
    settle(&ui);
    assert!(zoom(&ui) < before);
    ui.close();
}

#[test]
fn search_goes_to_a_story_of_another_canvas() {
    let (ui, _) = open("Todos");
    ui.press("/");
    ui.by_role(Role::TextBox, "Search stories").type_text("cannot");
    settle(&ui);
    shot(&ui, "search.png");
    ui.press("Enter");
    settle(&ui);
    assert!(ui.has_role(Role::Heading, "All") && !ui.has_role(Role::Dialog, "Search stories"));
    assert!(ui.has_role(Role::Button, "Story: Nothing to show · Cannot be read"));
    let r = frame(&ui, "Cannot be read");
    assert!(r.x >= 0.0 && r.right() <= 1180.0, "{r:?}");
    // The pickers do the same with the pointer.
    ui.by_role(Role::Button, "Canvas: Components · All").click();
    settle(&ui);
    shot(&ui, "picker.png");
    ui.by_role(Role::Button, "Screens · Todos").click();
    settle(&ui);
    assert!(ui.has_role(Role::Heading, "Todos"));
    ui.close();
}

#[test]
fn looks_widths_and_the_help() {
    let (ui, _) = open("All");
    let wide = frame(&ui, "With items").w / zoom(&ui);
    ui.by_role(Role::Button, "Phone").click();
    settle(&ui);
    let narrow = frame(&ui, "With items").w / zoom(&ui);
    assert!(narrow < 330.0 && wide > 400.0, "{narrow} {wide}");
    ui.press("d");
    assert!(ui.by_role(Role::Button, "Dark").is_checked());
    ui.press("?");
    assert!(ui.has_role(Role::Dialog, "Shortcuts"));
    ui.set_theme(dark());
    settle(&ui);
    shot(&ui, "dark.png");
    ui.press("Escape");
    assert!(!ui.has_role(Role::Dialog, "Shortcuts"));
    ui.close();
}

#[test]
fn comments_on_an_element_of_a_story() {
    let (ui, store) = open("All");
    let k = zoom(&ui);
    let Rect { x, y, .. } = frame(&ui, "With items");
    // Where it is in the story, at whatever zoom.
    let place = |dx: f32, dy: f32| (x + dx * k, y + dy * k);
    ui.press("c");
    let (px, py) = place(60.0, 80.0);
    ui.move_pointer(px, py);
    shot(&ui, "comment-hover.png");
    press_at(&ui, px, py);
    settle(&ui);
    assert!(ui.has_role(Role::Dialog, "Comment"), "{}", ui.semantics().to_text());
    // The field has the focus, and a `c` in it is a letter.
    ui.press("c");
    ui.by_role(Role::TextBox, "Comment").type_text("alm down");
    shot(&ui, "comment-card.png");
    ui.press("cmd+Enter");

    let [saved] = &store.list()[..] else { panic!("{:?}", store.list()) };
    assert_eq!((&*saved.comment, &*saved.canvas), ("calm down", "Components/All"));
    let target = &saved.target;
    assert!(!target.components.is_empty() && !target.path.is_empty(), "{target:?}");
    let source = target.source.clone().unwrap();
    let (file, line) = source.rsplit_once(':').unwrap();
    let code = std::fs::read_to_string(format!("{}/../../{file}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let tag = target.element.split(' ').next().unwrap();
    let line = code.lines().nth(line.parse::<usize>().unwrap() - 1).unwrap();
    assert!(line.contains(&format!("<{tag}")), "{source} does not hold {tag}: {line}");

    // Its pin opens it, and Escape leaves the card first and then the mode.
    ui.advance(Duration::from_secs(1));
    ui.by_role(Role::Button, "Comment 1: calm down").click();
    assert!(ui.has_text("calm down"));
    shot(&ui, "comment-pin.png");
    ui.press("Escape");
    assert!(!ui.has_role(Role::Dialog, "Comment"));
    ui.press("Escape");

    // Someone has done it.
    store.remove(&saved.id).unwrap();
    ui.advance(Duration::from_secs(2));
    assert!(!ui.has_role(Role::Button, "Comment 1: calm down"));
}

#[test]
fn a_draft_is_not_lost_and_new_words_can_be_proposed() {
    let (ui, store) = open("All");
    let k = zoom(&ui);
    ui.by_role(Role::Button, "Comment (c)").click();
    // Bringing the card into view may move the canvas.
    let click = |dx: f32, dy: f32| {
        let r = frame(&ui, "With items");
        press_at(&ui, r.x + dx * k, r.y + dy * k);
        settle(&ui);
    };
    click(60.0, 80.0);
    ui.by_role(Role::TextBox, "Comment").type_text("mine");
    click(20.0, 5.0);
    assert_eq!(ui.by_role(Role::TextBox, "Comment").value(), "mine");
    ui.press("Escape");
    assert!(!ui.has_role(Role::Dialog, "Comment") && store.list().is_empty());
    // Every place until one is a piece of text.
    let texts = (0..40).find(|i| {
        click(60.0, 5.0 + *i as f32 * 8.0);
        ui.has_role(Role::TextBox, "Proposed text")
    });
    assert!(texts.is_some());
    ui.by_role(Role::TextBox, "Proposed text").fill("Other words");
    ui.by_role(Role::Button, "Comment").click();
    let saved = &store.list()[0];
    assert_eq!(saved.proposed_text.as_deref(), Some("Other words"));
    assert!(saved.to_file().contains("Replace the text with the proposed text."));
}

/// Tests run in the folder of their crate, and `cargo run` where it is called.
#[test]
fn the_comments_are_in_the_workspace() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
    assert_eq!(Folder::of_project().path(), root.join(".gallery/annotations"));
}

/// As after a rebuild: the same picks, and a new gallery.
#[test]
fn it_opens_where_it_was_left() {
    use earkeep_framework_gallery::{Camera, Target, memory::Picks};
    #[derive(Default)]
    struct Left(Forgetful);
    #[service]
    impl Left {
        pub fn new() -> Self {
            let this = Self::default();
            let camera = Camera { x: 100.0, y: -50.0, scale: 0.8 };
            this.0.write(&Picks {
                canvas: Some("Components/All".into()),
                target: Some(Target::Phone),
                cameras: [("Components/All".to_owned(), camera)].into(),
                ..Default::default()
            });
            this
        }
    }
    impl Memory for Left {
        fn read(&self) -> Picks {
            self.0.read()
        }
        fn write(&self, picks: &Picks) {
            self.0.write(picks);
        }
    }
    container! { Again { provides: [Themes, InMemory => dyn CommentStore, Left => dyn Memory, Reload] } }
    let ui = mount::<Gallery, Again>(());
    ui.set_theme(light());
    ui.resize(1180.0, 800.0);
    settle(&ui);
    assert!(ui.has_role(Role::Heading, "All") && ui.by_role(Role::Button, "Phone").is_checked());
    assert_eq!(zoom(&ui), 0.8);
    ui.press("]");
    settle(&ui);
    ui.press("0");
    settle(&ui);
    let picks = ui.get::<dyn Memory>().read();
    assert_eq!((picks.canvas.as_deref(), picks.cameras["Screens/Todos"].scale), (Some("Screens/Todos"), 1.0));
    assert_eq!(picks.cameras["Components/All"].x, 100.0);
    ui.close();
}

/// As on a phone.
#[test]
fn a_narrow_window_has_room_for_the_page_and_back_goes_back() {
    let ui = index();
    ui.resize(412.0, 840.0);
    settle(&ui);
    let at = |role: Role, name: &str| ui.by_role(role, name).semantics().bounds;
    let (bar, help) = (at(Role::Group, "Gallery"), at(Role::Button, "Shortcuts (?)"));
    assert!(bar.h < 50.0 && bar.right() <= 412.0, "one line: {bar:?}");
    assert!(help.y >= bar.bottom() && help.right() <= 412.0, "{help:?}");
    assert!(ui.tree().scrolls_by_touch(Point::new(200.0, bar.center().y)), "the rest of the line can be reached");
    let canvas = at(Role::Button, "Canvas: All canvases");
    assert!(canvas.w > 150.0, "it can be read: {canvas:?}");
    let card = ui.all_by_role(Role::Button).iter().find(|b| b.name() == "Todos").unwrap().semantics().bounds;
    assert!(card.y >= help.bottom(), "nothing lies over the first card: {card:?} {help:?}");
    shot(&ui, "narrow-index.png");

    let back = || ui.tree().go_back();
    ui.by_role(Role::Button, "All").click();
    settle(&ui);
    // The first of two fingers is put down on a story, and then it is a pinch.
    let on = frame(&ui, "With items").center();
    ui.tree().pointer_pressed(on, Button::Left, Modifiers::NONE);
    ui.tree().pointer_cancelled();
    ui.settle();
    assert!(ui.has_role(Role::Button, "Story: Whole canvas"), "a pinch chooses no story");
    shot(&ui, "narrow-canvas.png");
    assert!(ui.has_role(Role::Group, "With items"));
    ui.by_role(Role::Button, "Shortcuts (?)").click();
    assert!(back(), "it closes the help");
    ui.settle();
    assert!(ui.has_role(Role::Group, "With items"));
    assert!(back(), "it leaves the canvas");
    settle(&ui);
    assert!(!ui.has_role(Role::Group, "With items"));
    assert!(!back(), "there is nothing before the index");
    let escape = KeyPress { key: "Escape".into(), ..KeyPress::default() };
    assert!(!ui.tree().key_pressed(escape));
}

/// The canvas goes up to the top edge of the window, and the window is moved by it there.
#[test]
fn the_bar_lies_beside_the_buttons_of_the_window() {
    let (ui, _) = open("All");
    let beside = Point::new(1000.0, 4.0);
    assert!(!ui.tree().drags_window(beside), "there is a title bar");
    for (left, right) in [(100.0, 0.0), (0.0, 138.0)] {
        ui.set_titlebar(58.0, left, right);
        let bar = ui.by_role(Role::Group, "Gallery").semantics().bounds;
        let help = ui.by_role(Role::Button, "Shortcuts (?)").semantics().bounds;
        assert!(bar.x >= left && help.right() <= 1180.0 - right && bar.right() <= help.x, "{bar:?} {help:?}");
        assert!(ui.tree().drags_window(beside));
        assert!(!ui.tree().drags_window(Point::new(1000.0, 400.0)));
    }
    let before = frame(&ui, "With items");
    ui.tree().wheel(beside, Point::new(0.0, 30.0), Modifiers::NONE);
    settle(&ui);
    assert_eq!(frame(&ui, "With items").y, before.y - 30.0, "it still scrolls there");
}

#[test]
fn says_how_the_new_build_goes_and_gives_way_to_it() {
    use earkeep_framework::{container::Store, shell::restart, view::component};
    use earkeep_framework_gallery::reload::Building;
    use std::sync::{Arc, Mutex};

    let state = Arc::new(Mutex::new(Building::No));
    let store = Store::root("test", |entries| {
        entries.value::<Themes>(Rc::new(Themes::new()));
        entries.value::<dyn CommentStore>(Rc::new(InMemory::new()));
        entries.value::<dyn Memory>(Rc::new(Forgetful::new()));
        entries.value::<Reload>(Rc::new(Reload::told_by(state.clone())));
    });
    let ui = Ui::new(store, component::<Gallery>(()), None, (1180.0, 800.0));
    ui.set_theme(light());
    settle(&ui);
    let now = |building| {
        *state.lock().unwrap() = building;
        settle(&ui);
    };
    now(Building::Yes);
    assert!(ui.has_text("Building…"));
    now(Building::Failed("error[E0425]: cannot find value `x`\n --> src/item.rs:3:5".into()));
    assert!(ui.has_role(Role::Alert, "Build") && ui.has_text("It does not compile. This is still the build before."));
    shot(&ui, "gallery-broken.png");
    now(Building::No);
    assert!(!ui.has_role(Role::Alert, "Build"));

    // What is being written to a comment would be lost.
    ui.by_role(Role::Button, "Todos").click();
    settle(&ui);
    ui.press("c");
    let at = frame(&ui, "Whole app");
    press_at(&ui, at.x + 40.0, at.y + 20.0);
    settle(&ui);
    assert!(ui.has_role(Role::Dialog, "Comment"));
    now(Building::Ready("/new/gallery".into()));
    assert!(ui.has_text("The new build opens when the comment is closed") && restart::asked().is_none());
    ui.press("Escape");
    settle(&ui);
    assert_eq!(restart::asked(), Some("/new/gallery".into()));
}

/// The story `typing`, on each phone, and with text in every size.
#[test]
fn a_story_on_a_phone_has_the_keyboard_and_is_used() {
    use earkeep_framework::style::Color;
    let (ui, _) = open("Todos");
    ui.by_role(Role::Button, "Phone").click();
    ui.resize(1500.0, 1000.0);
    settle(&ui);
    ui.press("/");
    ui.by_role(Role::TextBox, "Search stories").type_text("typing");
    ui.press("Enter");
    settle(&ui);
    let drawn = || format!("{:?}", ui.scene());
    let has = |color: u32| drawn().contains(&format!("{:?}", Color::hex(color)));
    // It is typed only once the story is seen.
    ui.advance(Duration::from_secs(3));
    assert!(drawn().contains("Call the bank"));
    for (name, light, dark) in
        [("Phone with iOS", 0xe2e3_e8ff, 0x2b2b_2eff), ("Phone with Android", 0xeeed_f4ff, 0x1e1f_25ff)]
    {
        ui.by_role(Role::Button, name).click();
        for (look, back) in [("Light", light), ("Dark", dark)] {
            ui.by_role(Role::Button, look).click();
            settle(&ui);
            assert!(has(back), "{name}, {look}");
            shot(&ui, &format!("keyboard-{}-{look}.png", name.rsplit(' ').next().unwrap()));
        }
    }
    ui.by_role(Role::Button, "Largest text").click();
    settle(&ui);
    assert!(drawn().contains("Call the bank"), "what was done stays");
    shot(&ui, "largest-text.png");
    ui.by_role(Role::Button, "None: only the app").click();
    settle(&ui);
    assert!(!has(0x1e1f_25ff), "only the app");
    ui.by_role(Role::Button, "Desktop").click();
    settle(&ui);
    assert!(!ui.has_role(Role::Button, "Largest text"));
}

/// Parts of an app that is only for phones keep the width that they were written with.
#[test]
fn parts_are_as_wide_as_the_phone_where_there_are_only_phones() {
    use earkeep_framework::{container::Store, view::component};
    use earkeep_framework_gallery::Target;
    let width = |targets: &'static [Target]| {
        let store = Store::root("test", |entries| {
            entries.value::<Themes>(Rc::new(Themes { targets, ..Themes::new() }));
            entries.value::<dyn CommentStore>(Rc::new(InMemory::new()));
            entries.value::<dyn Memory>(Rc::new(Forgetful::new()));
            entries.value::<Reload>(Rc::new(Reload::new()));
        });
        let ui = Ui::new(store, component::<Gallery>(()), None, (1180.0, 800.0));
        settle(&ui);
        ui.by_role(Role::Button, "All").click();
        settle(&ui);
        ui.press("0");
        settle(&ui);
        frame(&ui, "With items").w
    };
    // With the border on both sides.
    let (both, alone) = (width(&[Target::Phone, Target::Desktop]), width(&[Target::Phone]));
    assert!(near(both, 322.0) && near(alone, 395.0), "{both} {alone}");
}

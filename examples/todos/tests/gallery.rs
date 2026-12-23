//! The gallery, showing the app's stories.

use earkeep_framework::{
    prelude::*,
    scene::Point,
    testing::mount,
    tree::{Button, Modifiers},
};
use earkeep_gallery::{
    Gallery, Themes,
    comments::{CommentStore, Folder, InMemory},
};
// Links the app, and so its stories.
use todos as _;

container! { Outside { provides: [Themes, InMemory => dyn CommentStore] } }

#[test]
fn shows_every_group() {
    let ui = mount::<Gallery, Outside>(());
    ui.resize(1180.0, 800.0);
    for title in ["App", "Components/Edit dialog", "Components/Sidebar", "Components/Todo", "Components/Todo list"] {
        let row = ui
            .all_by_role(Role::Button)
            .into_iter()
            .find(|b| b.name().rsplit_once(' ').is_some_and(|(t, _)| t == title));
        row.unwrap_or_else(|| panic!("no {title}:\n{}", ui.semantics().to_text())).click();
        ui.advance(Duration::from_secs(1));
        assert!(ui.has_role(Role::Heading, title));
        assert!(!ui.has_text("panicked"));
        if let Some(folder) = std::env::var_os("SCREENSHOTS") {
            let file = format!("gallery-{}.png", title.replace(['/', ' '], "-").to_lowercase());
            std::fs::write(std::path::Path::new(&folder).join(file), ui.screenshot().to_png()).unwrap();
        }
    }
    ui.by_role(Role::TextBox, "Search").type_text("sideb");
    assert!(!ui.has_text("Components/Edit dialog"));
    assert!(ui.has_text("Components/Sidebar"));
    ui.by_role(Role::Checkbox, "Dark").click();
    ui.by_role(Role::Checkbox, "Narrow").click();
    ui.close();
}

/// A page that shows a group of stories, and its comments.
fn open(title: &str) -> (Ui, Rc<dyn CommentStore>) {
    let ui = mount::<Gallery, Outside>(());
    ui.resize(1180.0, 800.0);
    let row = ui.all_by_role(Role::Button).into_iter().find(|b| b.name().starts_with(&format!("{title} ")));
    row.unwrap().click();
    let store = ui.get::<dyn CommentStore>();
    (ui, store)
}
fn shot(ui: &Ui, name: &str) {
    if let Some(folder) = std::env::var_os("SCREENSHOTS") {
        std::fs::write(std::path::Path::new(&folder).join(name), ui.screenshot().to_png()).unwrap();
    }
}
/// The middle of the first story.
fn story(ui: &Ui) -> (f32, f32) {
    let all = ui.semantics();
    let mut found = None;
    all.walk(&mut |s| {
        if s.role == Role::Group && found.is_none() && !s.name.is_empty() && s.bounds.w > 100.0 {
            found = Some(s.bounds);
        }
    });
    let r = found.unwrap();
    (r.x, r.y)
}

#[test]
fn comments_on_an_element_of_a_story() {
    let (ui, store) = open("Components/Todo list");
    let (x, y) = story(&ui);
    let press = |x: f32, y: f32| {
        ui.tree().pointer_moved(Point::new(x, y), Modifiers::NONE);
        ui.tree().pointer_pressed(Point::new(x, y), Button::Left, Modifiers::NONE);
        ui.tree().pointer_released(Point::new(x, y), Button::Left, Modifiers::NONE);
        ui.advance(Duration::from_millis(300));
    };
    ui.press("c");
    ui.move_pointer(x + 60.0, y + 80.0);
    shot(&ui, "comment-hover.png");
    press(x + 60.0, y + 80.0);
    assert!(ui.has_role(Role::Dialog, "Comment"), "{}", ui.semantics().to_text());
    // The field has the focus, and a `c` in it is a letter.
    ui.press("c");
    ui.by_role(Role::TextBox, "Comment").type_text("alm down");
    shot(&ui, "comment-card.png");
    ui.press("cmd+Enter");

    let [saved] = &store.list()[..] else { panic!("{:?}", store.list()) };
    assert_eq!((&*saved.comment, &*saved.canvas), ("calm down", "Components/Todo list"));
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
    let (ui, store) = open("Components/Todo list");
    let (x, y) = story(&ui);
    ui.by_role(Role::Button, "Comment (C)").click();
    let click = |x: f32, y: f32| {
        ui.tree().pointer_pressed(Point::new(x, y), Button::Left, Modifiers::NONE);
        ui.tree().pointer_released(Point::new(x, y), Button::Left, Modifiers::NONE);
        ui.advance(Duration::from_millis(300));
    };
    click(x + 60.0, y + 80.0);
    ui.by_role(Role::TextBox, "Comment").type_text("mine");
    click(x + 20.0, y + 5.0);
    assert_eq!(ui.by_role(Role::TextBox, "Comment").value(), "mine");
    ui.press("Escape");
    assert!(!ui.has_role(Role::Dialog, "Comment") && store.list().is_empty());
    // Every place until one is a piece of text.
    let texts = (0..40).find(|i| {
        click(x + 60.0, y + 5.0 + *i as f32 * 8.0);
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

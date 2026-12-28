use std::rc::Rc;

use earkeep_framework::{
    prelude::*,
    testing::{assert_text, check_all_stories, mount, mount_story},
};
use todos::{
    app::{TestOutside, TodoApp},
    list::{TodoListStub, with_items},
    model::Appearance,
    storage::{FakeStorage, FileStorage, Saved, Storage},
    theme::token,
};

fn open() -> (Ui, Rc<FakeStorage>) {
    let ui = mount::<TodoApp, TestOutside>(());
    let storage = ui.get::<FakeStorage>();
    (ui, storage)
}
fn rows(ui: &Ui) -> Vec<String> {
    ui.all_by_role(Role::ListItem).iter().map(|r| r.name().to_owned()).collect()
}

#[test]
fn adds_checks_filters_and_clears() {
    let (ui, _) = open();
    assert_eq!(rows(&ui), ["Buy milk", "Water the plants", "Write to Alex"]);
    assert!(ui.by_role(Role::TextBox, "New todo").is_focused(), "one can type at once");
    ui.by_role(Role::TextBox, "New todo").type_text("  Bread ");
    ui.press("Enter");
    assert!(ui.has_text("3 left"));
    ui.all_by_role(Role::Checkbox)[0].click();
    assert!(ui.has_text("2 left"));
    ui.by_role(Role::Button, "Open, 2").click();
    assert_eq!(rows(&ui), ["Write to Alex", "Bread"]);
    ui.by_role(Role::Button, "Done, 2").click();
    assert_eq!(rows(&ui), ["Buy milk", "Water the plants"]);
    ui.by_role(Role::Button, "Clear done").click();
    assert!(ui.has_text("Nothing here."));
    ui.by_role(Role::Button, "All, 2").click();
    assert_eq!(rows(&ui), ["Write to Alex", "Bread"]);
}

#[test]
fn a_long_list_scrolls_in_every_kit() {
    use earkeep_framework::{scene::Point, tree::Modifiers};
    use earkeep_framework_native::{Kit, set_kit};
    for kit in Kit::ALL {
        set_kit(kit);
        let (ui, _) = open();
        ui.set_theme(kit.theme(false));
        ui.resize(400.0, 700.0);
        for i in 0..20 {
            ui.by_role(Role::TextBox, "New todo").fill(&format!("Todo {i}"));
            ui.press("Enter");
        }
        let place = |name: &str| ui.by_text(name).semantics().bounds;
        let (first, last) = (place("Buy milk"), place("Todo 19"));
        assert!(ui.tree().scrolls_by_touch(first.center()), "{kit:?}");
        ui.tree().wheel(first.center(), Point::new(0.0, 5000.0), Modifiers::NONE);
        ui.settle();
        assert!(place("Todo 19").y < last.y && place("Todo 19").y < 700.0, "{kit:?}: {:?}", place("Todo 19"));
    }
}

#[test]
fn edits_in_a_dialog() {
    let (ui, storage) = open();
    ui.by_text("Buy milk").double_click();
    ui.advance(Duration::from_secs(1));
    assert!(ui.has_role(Role::Dialog, "Edit todo"));
    assert!(!ui.has_role(Role::Button, "Add"), "what is below the dialog is out of reach");
    let title = ui.by_role(Role::TextBox, "Title");
    assert!(title.is_focused());
    title.fill("Buy oat milk");
    ui.by_role(Role::TextBox, "Notes").type_text("Two litres");
    ui.press("Escape");
    assert_eq!(rows(&ui)[0], "Buy milk", "Escape forgets it");

    ui.all_by_role(Role::Button).iter().find(|b| b.name() == "Edit").unwrap().click();
    ui.advance(Duration::from_secs(1));
    ui.by_role(Role::TextBox, "Title").fill("");
    assert!(ui.by_role(Role::Button, "Save").is_disabled());
    ui.by_role(Role::TextBox, "Title").fill("Buy oat milk");
    ui.by_role(Role::Button, "Save").click();
    assert_eq!(rows(&ui)[0], "Buy oat milk");
    ui.advance(Duration::from_secs(1));
    assert_eq!(storage.todos.borrow()[0].title, "Buy oat milk");
}

#[test]
fn it_is_laid_out_for_a_window_and_for_a_phone() {
    use earkeep_framework_native::{Kit, set_kit};
    for kit in Kit::ALL {
        set_kit(kit);
        let (ui, _) = open();
        ui.set_theme(kit.theme(false));
        ui.resize(760.0, 480.0);
        ui.settle();
        let place = |name: &str| ui.by_role(Role::Button, name).semantics().bounds;
        let field = ui.by_role(Role::TextBox, "New todo").semantics().bounds;
        assert_eq!((place("Add").y, place("Add").h), (field.y, field.h), "{kit:?}");
        assert!(place("All, 3").x < field.x, "{kit:?}");
        // Windows has no phones: that is the narrowest its window gets.
        let width = if kit == Kit::Windows { 420.0 } else { 320.0 };
        ui.resize(width, 640.0);
        ui.settle();
        let list = ui.by_role(Role::Main, "Everything").semantics().bounds;
        for name in ["All, 3", "Open, 2", "Done, 1", "Settings"] {
            let at = place(name);
            assert!(at.y >= list.bottom() && at.bottom() <= 640.0, "{kit:?}: {name} at {at:?}");
            assert!(at.x >= 0.0 && at.right() <= width, "{kit:?}: {name} at {at:?}");
        }
        assert!(place("Done, 1").right() <= place("Settings").x, "{kit:?}");

        ui.by_role(Role::Button, "Settings").click();
        ui.advance(Duration::from_secs(1));
        let is_dark = || ui.get::<Appearance>().is_dark();
        let before = is_dark();
        ui.by_role(Role::Switch, "Dark colours").click();
        assert_ne!(is_dark(), before, "{kit:?}");
        ui.by_role(Role::Button, "Close").click();
        ui.advance(Duration::from_secs(1));
        assert!(!ui.has_role(Role::Dialog, "Settings"), "{kit:?}");
    }
}

#[test]
fn a_phones_bars_and_keyboard_lie_over_the_page() {
    use earkeep_framework::{
        scene::Point,
        tree::{Covered, Modifiers},
    };
    use earkeep_framework_native::{Kit, set_kit};
    set_kit(Kit::Material);
    let (ui, _) = open();
    ui.set_theme(Kit::Material.theme(false));
    ui.resize(400.0, 800.0);
    for i in 0..20 {
        ui.by_role(Role::TextBox, "New todo").fill(&format!("Todo {i}"));
        ui.press("Enter");
    }
    let bar = || ui.by_role(Role::Button, "Settings").semantics().bounds;
    let title = || ui.by_role(Role::Heading, "Everything").semantics().bounds;
    let before = title().y;
    let bars = Covered { top: 50.0, bottom: 24.0, ..Default::default() };
    ui.set_covered(bars);
    assert_eq!(title().y, before + 50.0);
    assert!(bar().bottom() <= 776.0, "{:?}", bar());

    let at_rest = bar();
    ui.set_covered(Covered { keyboard: 330.0, ..bars });
    assert_eq!(bar(), at_rest, "the keyboard lies over it");
    ui.tree().wheel(Point::new(200.0, 300.0), Point::new(0.0, 5000.0), Modifiers::NONE);
    ui.settle();
    let last = ui.by_text("Todo 19").semantics().bounds;
    assert!(last.bottom() < 800.0 - 330.0, "the end of the list can be seen above it: {last:?}");

    ui.by_text("Todo 19").double_click();
    ui.advance(Duration::from_secs(1));
    let save = ui.by_role(Role::Button, "Save").semantics().bounds;
    assert!(save.bottom() < 800.0 - 330.0, "and so can a dialog: {save:?}");
}

#[test]
fn saves_once_after_a_burst_of_changes() {
    let (ui, storage) = open();
    assert_eq!(storage.saves.get(), 0, "loading is no change");
    for check in 0..3 {
        ui.all_by_role(Role::Checkbox)[check].click();
    }
    ui.advance(Duration::from_secs(5));
    assert!((1..=3).contains(&storage.saves.get()), "{}", storage.saves.get());
    assert_eq!(storage.todos.borrow().iter().map(|t| t.done).collect::<Vec<_>>(), [true, false, true]);
}

#[test]
fn nothing_is_left_when_it_closes() {
    let (ui, _) = open();
    ui.by_text("Buy milk").double_click();
    ui.close();
    assert_eq!(ui.tree().len(), 1);
    assert_eq!(earkeep_framework::lifecycle::executor::running_tasks(), 0);
    assert_eq!(earkeep_framework::lifecycle::clock::next_deadline(), None);
}

#[test]
fn a_file_is_written_and_read_back() {
    let path = std::env::temp_dir().join(format!("todos-test-{}.json", std::process::id()));
    let storage = FileStorage::new(&path);
    let run = |task: Task<Result<Vec<Saved>, String>>| {
        let result = Rc::new(std::cell::RefCell::new(None));
        let to = result.clone();
        earkeep_framework::lifecycle::executor::spawn(async move { *to.borrow_mut() = Some(task.await) });
        while result.borrow().is_none() {
            earkeep_framework::lifecycle::turn();
            std::thread::yield_now();
        }
        result.take().unwrap()
    };
    assert_eq!(run(storage.load()), Ok(vec![]), "no file is an empty list");
    let todos = vec![Saved { title: "Příliš žluťoučký".into(), notes: "\"quoted\"\n".into(), done: true }];
    let saved = storage.save(todos.clone());
    run(Box::pin(async { saved.await.map(|()| vec![]) })).unwrap();
    assert_eq!(run(storage.load()), Ok(todos));
    std::fs::write(&path, "[").unwrap();
    assert!(run(storage.load()).unwrap_err().contains("damaged"));
    std::fs::remove_file(&path).unwrap();
}

#[story_test(with_items)]
fn a_click_reaches_the_view_model(ui: Ui) {
    ui.by_role(Role::TextBox, "New todo").type_text("Bread");
    ui.by_role(Role::Button, "Add").click();
    assert_eq!(ui.stub::<TodoListStub>().add.calls(), 1);
}

/// What a screen reader finds. The text of the paint list would change with the fonts.
#[test]
fn outline() {
    // The same on every computer: each platform has its own kit.
    earkeep_framework_native::set_kit(earkeep_framework_native::Kit::Apple);
    let ui = mount_story(todos::app::whole_app().into());
    assert_text("outline", &ui.semantics().to_text());
}

#[test]
fn every_story_is_sound() {
    check_all_stories(token::light(), token::dark());
}

/// `SCREENSHOTS=folder cargo test -p todos --test app pictures`
#[test]
fn pictures() {
    let Some(folder) = std::env::var_os("SCREENSHOTS").map(std::path::PathBuf::from) else { return };
    let save = |name: &str, ui: &Ui| std::fs::write(folder.join(name), ui.screenshot().to_png()).unwrap();
    let ui = mount_story(todos::app::whole_app().into());
    ui.set_theme(token::light());
    ui.advance(Duration::from_secs(1));
    save("light.png", &ui);
    ui.set_theme(token::dark());
    ui.by_text("Buy milk").double_click();
    ui.advance(Duration::from_secs(1));
    save("dialog.png", &ui);
    ui.press("Escape");
    ui.set_theme(token::light());
    ui.resize(400.0, 480.0);
    save("narrow.png", &ui);
    for kit in earkeep_framework_native::Kit::ALL {
        earkeep_framework_native::set_kit(kit);
        let ui = mount_story(todos::app::whole_app().into());
        ui.set_theme(kit.theme(false));
        for (name, width) in [("phone", 320.0), ("desktop", 760.0)] {
            ui.resize(width, 480.0);
            ui.advance(Duration::from_secs(1));
            save(&format!("{name}-{}.png", kit.name()), &ui);
        }
        ui.resize(320.0, 480.0);
        ui.by_role(Role::Button, "Settings").click();
        ui.advance(Duration::from_secs(1));
        save(&format!("settings-{}.png", kit.name()), &ui);
    }
}

//! A window with a folder, the welcome, and which windows there are.

use std::{
    fs,
    path::{Path, PathBuf},
};

use earkeep_framework::{prelude::*, testing::mount};
use markdown::{
    app::{MarkdownApp, MarkdownProps, TestOutside},
    folders::{FakeFolders, Folders, ThisComputer},
    model::LOOK_EVERY,
    workbench::{Place, Workbench},
};

fn folder(path: &str) -> Place {
    Place::Folder { path: path.into(), file: None }
}
fn window(place: Place) -> Ui {
    let ui = mount::<MarkdownApp, TestOutside>(MarkdownProps { place });
    ui.resize(1080.0, 760.0);
    ui
}
fn names(ui: &Ui) -> Vec<String> {
    ui.all_by_role(Role::TreeItem).iter().map(|r| r.name().to_owned()).collect()
}
fn now(ui: &Ui, path: &str) -> String {
    ui.get::<FakeFolders>().files.borrow()[Path::new(path)].text.borrow().clone()
}

#[test]
fn a_file_is_opened_from_the_tree() {
    let ui = window(folder("/work/notes"));
    assert_eq!(names(&ui), ["meetings", "Ideas.md", "Launch.md"]);
    assert!(ui.has_text("Choose a file"));
    ui.by_role(Role::TreeItem, "meetings").click();
    assert_eq!(names(&ui), ["meetings", "2026", "Monday.md", "Ideas.md", "Launch.md"]);
    ui.by_role(Role::TreeItem, "Monday.md").click();
    assert!(ui.has_text("The launch moves up a week.") && !ui.has_text("Choose a file"));
    assert!(ui.by_role(Role::TreeItem, "Monday.md").is_selected());
    ui.by_role(Role::TreeItem, "Ideas.md").click();
    assert!(ui.has_text("A quieter first page.") && !ui.has_text("moves up a week"));
    ui.by_role(Role::TreeItem, "meetings").click();
    ui.advance(Duration::from_secs(1));
    assert_eq!(names(&ui), ["meetings", "Ideas.md", "Launch.md"]);
}

#[test]
fn what_was_typed_goes_into_its_own_file_when_another_is_opened() {
    let ui = window(folder("/work/notes"));
    ui.by_role(Role::TreeItem, "Ideas.md").click();
    let (ideas, launch) = (now(&ui, "/work/notes/Ideas.md"), now(&ui, "/work/notes/Launch.md"));
    ui.by_text("A quieter first page.").click();
    ui.press("x");
    assert_eq!(now(&ui, "/work/notes/Ideas.md"), ideas, "it is not written yet");
    ui.by_role(Role::TreeItem, "Launch.md").click();
    assert!(now(&ui, "/work/notes/Ideas.md").contains("{++x++}"));
    ui.advance(Duration::from_secs(5));
    assert_eq!(now(&ui, "/work/notes/Launch.md"), launch);
}

#[test]
fn the_tree_is_used_with_keys() {
    let ui = window(folder("/work/notes"));
    let at = |name: &str| ui.by_role(Role::TreeItem, name).is_focused();
    ui.by_role(Role::TreeItem, "meetings").click();
    assert!(at("meetings"));
    ui.press("ArrowRight");
    assert!(at("2026"));
    ui.press("ArrowRight");
    ui.press("ArrowRight");
    assert!(at("December.md"));
    ui.press("ArrowLeft");
    assert!(at("2026"));
    ui.press("ArrowLeft");
    assert!(!ui.by_role(Role::TreeItem, "2026").is_expanded() && at("2026"));
    ui.press("End");
    ui.press("Enter");
    assert!(at("Launch.md") && ui.by_role(Role::TreeItem, "Launch.md").is_selected());
    ui.press("Home");
    assert!(at("meetings"));
}

#[test]
fn the_tree_follows_the_folder() {
    let ui = window(folder("/work/notes"));
    ui.get::<FakeFolders>().add("/work/notes/New.md", "New.\n");
    ui.advance(LOOK_EVERY);
    assert_eq!(names(&ui), ["meetings", "Ideas.md", "Launch.md", "New.md"]);
    ui.get::<FakeFolders>().fails.set(true);
    ui.advance(LOOK_EVERY);
    assert!(ui.has_text("/work/notes cannot be read") && names(&ui).is_empty());
}

#[test]
fn the_sidebar_goes_and_comes_back() {
    let ui = window(folder("/work/notes"));
    ui.set_titlebar(46.0, 84.0, 0.0);
    ui.by_role(Role::TreeItem, "Ideas.md").click();
    let left = |name: &str| ui.by_role(Role::Button, name).semantics().bounds.x;
    assert!(left("Undo") > 248.0);
    ui.by_role(Role::Button, "Hide the sidebar").click();
    assert!(names(&ui).is_empty() && ui.has_text("A quieter first page."));
    let toggle = ui.by_role(Role::Button, "Show the sidebar").semantics().bounds;
    assert!(toggle.x >= 84.0 && left("Undo") >= toggle.right(), "beside the buttons of the window, and not under it");
    ui.press("cmd+alt+s");
    assert_eq!(names(&ui).len(), 3);
    ui.resize(600.0, 700.0);
    ui.by_role(Role::TreeItem, "Launch.md").click();
    assert!(names(&ui).is_empty() && ui.has_text("Launch notes"), "it does not stay over the file");
}

#[test]
fn a_window_for_each_folder_and_the_welcome_after_the_last() {
    let ui = window(folder("/work/notes"));
    let bench = ui.get::<Workbench>();
    let (notes, letters) = (folder("/work/notes"), folder("/work/letters"));
    bench.open("/work/notes".into(), None);
    ui.get::<FakeFolders>().picks.replace(Some("/work/letters".into()));
    ui.by_role(Role::Button, "Open folder…").click();
    assert_eq!(bench.windows.all(), [notes.clone(), letters.clone()]);
    bench.open("/work/notes".into(), None);
    assert_eq!(bench.windows.all().len(), 2, "it has a window");

    bench.windows.close(&letters);
    ui.settle();
    assert_eq!(bench.windows.all(), std::slice::from_ref(&notes));
    bench.windows.close(&notes);
    ui.settle();
    assert_eq!(bench.windows.all(), [Place::Welcome]);
    bench.open("/work/letters".into(), None);
    ui.settle();
    assert_eq!(bench.windows.all(), [letters], "the welcome is no longer needed");
    bench.welcome();
    bench.windows.close(&folder("/work/letters"));
    bench.windows.close(&Place::Welcome);
    ui.settle();
    assert_eq!(bench.windows.all(), [Place::Welcome], "both at once are still the last folder");
    bench.windows.close(&Place::Welcome);
    ui.settle();
    assert!(bench.windows.all().is_empty(), "closing the welcome ends the app");
}

#[test]
fn the_welcome_has_the_folders_opened_last() {
    let ui = window(Place::Welcome);
    let bench = ui.get::<Workbench>();
    bench.welcome();
    ui.by_role(Role::Button, "letters /work").click();
    assert_eq!(bench.windows.all(), [folder("/work/letters")]);
    let wanted: [PathBuf; 2] = ["/work/letters".into(), "/work/notes".into()];
    assert_eq!(bench.recent.get(), wanted);
    assert_eq!(*ui.get::<FakeFolders>().recent.borrow(), wanted, "also after the app has ended");
}

#[test]
fn folders_on_disk() {
    let root = std::env::temp_dir().join(format!("markdown-folders-{}", std::process::id()));
    fs::create_dir_all(root.join("b")).unwrap();
    fs::create_dir_all(root.join(".git")).unwrap();
    for name in ["z.md", "A.MARKDOWN", "photo.png", ".hidden.md"] {
        fs::write(root.join(name), "").unwrap();
    }
    let computer = ThisComputer::new(root.join("recent"));
    assert!(computer.recent().is_empty());
    computer.remember(&[root.clone(), root.join("b")]);
    assert_eq!(computer.recent(), [root.clone(), root.join("b")]);
    let ui = mount::<MarkdownApp, TestOutside>(MarkdownProps { place: Place::Welcome });
    let found = Value::new(vec![]);
    let (to, list) = (found.clone(), computer.list(&root));
    let life = Life::new();
    life.spawn(async move { to.set(list.await.unwrap()) });
    ui.settle();
    let names: Vec<_> = found.get().iter().map(|i| i.name()).collect();
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(names, ["b", "A.MARKDOWN", "z.md"]);
}

/// `SCREENSHOTS=folder cargo test -p markdown --test folders pictures`
#[test]
fn pictures() {
    use markdown::theme::token;
    let Some(to) = std::env::var_os("SCREENSHOTS").map(PathBuf::from) else { return };
    let save = |name: &str, ui: &Ui| {
        ui.advance(Duration::from_millis(400));
        fs::write(to.join(name), ui.screenshot().to_png()).unwrap();
    };
    let ui = window(folder("/work/notes"));
    ui.set_titlebar(62.0, 98.0, 0.0);
    save("folder-nothing-open.png", &ui);
    ui.by_role(Role::TreeItem, "meetings").click();
    ui.by_role(Role::TreeItem, "Launch.md").click();
    save("folder.png", &ui);
    ui.set_theme(token::dark());
    save("folder-dark.png", &ui);
    ui.set_theme(token::light());
    ui.resize(600.0, 700.0);
    save("folder-narrow.png", &ui);
    ui.resize(1080.0, 760.0);
    ui.by_role(Role::Button, "Hide the sidebar").click();
    save("folder-alone.png", &ui);
    let ui = window(Place::Welcome);
    ui.set_theme(token::light());
    ui.resize(620.0, 560.0);
    save("welcome.png", &ui);
}

//! The whole app: its stories, the file it writes, and pictures to look at.

mod desk;

use earkeep_framework::{
    prelude::*,
    scene::Point,
    testing::{check_all_stories, mount},
};
use earkeep_framework_gallery::{
    Gallery, Themes,
    comments::{CommentStore, InMemory},
    memory::{Forgetful, Memory},
    reload::Reload,
};
use markdown::{
    editor::Mode,
    files::{Disk, Files},
    md::source::{line_at, line_starts, normalize},
    theme::token,
};

container! { Outside { provides: [Themes, InMemory => dyn CommentStore, Forgetful => dyn Memory, Reload] } }

#[test]
fn every_story_is_sound() {
    check_all_stories(token::light(), token::dark());
}

#[test]
fn every_story_is_in_the_gallery() {
    let ui = mount::<Gallery, Outside>(());
    ui.resize(1300.0, 860.0);
    ui.advance(Duration::from_secs(1));
    for name in ["Editor", "All"] {
        ui.by_role(Role::Button, name).click();
        ui.advance(Duration::from_secs(1));
        assert!(ui.has_role(Role::Heading, name) && !ui.has_text("panicked"));
        if let Some(folder) = std::env::var_os("SCREENSHOTS") {
            let file = std::path::Path::new(&folder).join(format!("canvas-{}.png", name.to_lowercase()));
            std::fs::write(file, ui.screenshot().to_png()).unwrap();
        }
        ui.by_role(Role::Button, "All canvases").click();
    }
    ui.close();
}

#[test]
fn a_file_that_cannot_be_written_is_told_and_tried_again() {
    let d = desk::edit("One.\n");
    d.files.fails.set(true);
    d.caret_after("One.");
    d.keys(" Two.");
    d.settle();
    assert!(d.ui.tree().text_of(d.ui.tree().root()).contains("the disk is full"));
    assert_eq!((d.writes().len(), d.lines()), (0, vec!["One. Two.".to_owned()]), "nothing is lost");
    d.files.fails.set(false);
    d.ui.advance(Duration::from_secs(2));
    assert_eq!(d.last(), "One. Two.\n");
    assert!(!d.ui.tree().text_of(d.ui.tree().root()).contains("the disk is full"));
}

#[test]
fn what_waits_is_written_when_the_app_closes() {
    let d = desk::edit("One.\n");
    d.caret_after("One.");
    d.keys("!");
    let files = d.files.clone();
    d.ui.close();
    assert_eq!(*files.text.borrow(), "One.!\n");
}

/// After `doc_editor_view.browser.test.ts`.
#[test]
fn a_file_that_someone_else_changes() {
    const NOTE: &str = "# Rollout\n\nShip the beta on Friday.\n";
    let theirs = NOTE.replace("Rollout", "The rollout");
    let d = desk::suggest(NOTE);
    d.files.text.replace(theirs.clone());
    d.ui.advance(Duration::from_secs(3));
    assert_eq!(d.lines()[0], "The rollout");

    let d = desk::suggest(NOTE);
    d.caret_after("Ship the ");
    d.keys("quiet ");
    d.files.text.replace(theirs);
    d.settle();
    assert_eq!(d.ins(), ["quiet "]);
    let both = "# The rollout\n\nShip the {++quiet ++}{#s1}beta on Friday.\n";
    assert!(d.last().starts_with(both), "both changes are in the file: {}", d.last());
    d.keys("very ");
    assert_eq!(d.ins(), ["quiet very "], "the caret is where it was");

    // Lines added at the end stay before the metadata, and a new paragraph where it was put.
    let d = desk::suggest(NOTE);
    d.caret_after("Rollout");
    d.keys("\nNew");
    d.files.text.replace(NOTE.replace("Friday.\n", "Friday.\n\nTheirs.\n"));
    d.settle();
    let both = "# Rollout\n\n{++New++}{#s1}\n\nShip the beta on Friday.\n\nTheirs.\n\n---\nsuggestions:";
    assert!(d.last().starts_with(both), "{}", d.last());

    let d = desk::suggest("Ship the beta.\n\n---\nsuggestions:\n  s1:\n    by: AI\n");
    d.caret_after("Ship the ");
    d.keys("x");
    d.settle();
    assert!(d.last().starts_with("Ship the {++x++}{#s2}"), "{}", d.last());
    assert!(d.last().contains("---\nsuggestions:\n  s1:\n    by: AI\n"));
}

#[test]
fn a_file_on_disk() {
    let folder = std::env::temp_dir().join(format!("markdown-test-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("note.md");
    let disk = Disk::new(&path);
    assert_eq!(disk.name(), "note.md");
    use markdown::{files::Read, md::flush::Answer};
    let empty = Read::of("");
    let Ok(Answer::Written { hash }) = disk.write("One.\n", &empty.hash) else { panic!("it can be made") };
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "One.\n");
    std::fs::write(&path, "Theirs.\n").unwrap();
    let answer = disk.write("Two.\n", &hash).unwrap();
    assert!(matches!(answer, Answer::Conflict { text, .. } if text == "Theirs.\n"));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "Theirs.\n", "what someone else wrote is not lost");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// After `source.test.ts`.
#[test]
fn lines_of_a_source() {
    for (from, to) in
        [("a\r\nb", "a\nb"), ("a\rb", "a\nb"), ("a\r\n\r\nb", "a\n\nb"), ("a\r\rb", "a\n\nb"), ("a\nb", "a\nb")]
    {
        assert_eq!(normalize(from), to);
    }
    assert_eq!(line_starts("a\nbb\n"), [0, 2, 5]);
    assert_eq!(line_starts(""), [0]);
    let text = "one\ntwo\n\nfour";
    let starts = line_starts(text);
    let lines: Vec<usize> = (0..=text.len()).map(|at| line_at(&starts, at)).collect();
    assert_eq!(lines, [1, 1, 1, 1, 2, 2, 2, 2, 3, 4, 4, 4, 4, 4]);
}

/// `SCREENSHOTS=folder cargo test -p markdown --test app pictures`
#[test]
fn pictures() {
    let Some(folder) = std::env::var_os("SCREENSHOTS").map(std::path::PathBuf::from) else { return };
    let save = |name: &str, d: &desk::Desk| {
        d.ui.advance(Duration::from_millis(400));
        std::fs::write(folder.join(name), d.ui.screenshot().to_png()).unwrap();
    };
    let sample = include_str!("../sample.md");
    let open = |mode, dark| {
        let d = desk::open(sample, mode);
        d.ui.set_theme(if dark { token::dark() } else { token::light() });
        d.ui.resize(1100.0, 900.0);
        d
    };
    save("view.png", &open(Mode::View, false));
    save("edit.png", &open(Mode::Edit, false));
    save("dark.png", &open(Mode::Suggest, true));
    let d = open(Mode::Suggest, false);
    save("suggest.png", &d);
    let words = d.lines().into_iter().find(|l| l.len() > 60).unwrap();
    let first: String = words.split_inclusive(' ').take(3).collect();
    d.caret_after(&first);
    d.keys("really ");
    d.press("Enter");
    d.keys("/");
    save("slash.png", &d);
    d.press("Escape");
    d.press("Backspace");
    d.press("Backspace");
    d.select(first.trim());
    save("selected.png", &d);
    d.ui.by_role(Role::Button, "Mode: Suggesting").click();
    d.ui.by_role(Role::MenuItem, "Viewing").hover();
    save("modes.png", &d);
    d.press("Escape");
    d.ui.resize(620.0, 900.0);
    save("narrow.png", &d);
}

#[test]
fn the_toolbar_leaves_room_for_the_buttons_of_the_window() {
    let d = desk::edit("One.\n");
    for (left, right) in [(84.0, 0.0), (0.0, 138.0)] {
        for width in [1080.0, 660.0, 420.0] {
            d.ui.resize(width, 600.0);
            d.ui.set_titlebar(46.0, left, right);
            assert!(d.ui.tree().drags_window(Point::new(4.0, 4.0)));
            for tool in
                d.ui.all_by_role(Role::Button).iter().map(|b| b.semantics().bounds).filter(|b| b.bottom() < 100.0)
            {
                assert!(tool.x >= 0.0 && tool.right() <= width, "{width}: {tool:?} is cut off");
                let clear = tool.y >= 46.0 || (tool.x >= left && tool.right() <= width - right);
                assert!(clear, "{width}: {tool:?} is under the buttons");
            }
        }
    }
}

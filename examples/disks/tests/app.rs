// The tests with real files are for Unix.
#![cfg_attr(not(unix), allow(unused_imports, dead_code))]
use std::{fs, path::Path, rc::Rc, time::Instant};

use disks::{
    app::{DiskApp, TestOutside},
    disk::{Disk, FakeDisk, Place, PlaceKind, Scan, ThisComputer, Volume},
    removal::{How, Removal},
    theme::token,
    tree::{LARGE, ROOT, Taken},
};
use earkeep_framework::{
    prelude::*,
    testing::{check_all_stories, mount},
};

/// With nothing chosen yet.
fn start() -> (Ui, Rc<FakeDisk>) {
    let ui = mount::<DiskApp, TestOutside>(());
    ui.set_theme(token::light());
    ui.resize(980.0, 640.0);
    ui.advance(Duration::from_millis(600));
    let disk = ui.get::<FakeDisk>();
    (ui, disk)
}
/// The home folder, scanned.
fn open() -> (Ui, Rc<FakeDisk>) {
    let (ui, disk) = start();
    click(&ui, "Scan Home");
    ui.advance(Duration::from_millis(600));
    (ui, disk)
}
fn rows(ui: &Ui) -> Vec<String> {
    ui.all_by_role(Role::ListItem).iter().map(|r| r.name().to_owned()).filter(|name| name != "Up").collect()
}
fn says(ui: &Ui, text: &str) -> bool {
    ui.tree().text_of(ui.tree().root()).contains(text)
}
fn shot(ui: &Ui, name: &str) {
    if let Some(folder) = std::env::var_os("SCREENSHOTS") {
        fs::write(Path::new(&folder).join(name), ui.screenshot().to_png()).unwrap();
    }
}

#[test]
fn the_gallery_has_one_canvas_for_the_screen_and_one_for_all_components() {
    let all = earkeep_framework::stories::all();
    let titles: Vec<_> = all.iter().map(|t| &*t.title).collect();
    assert_eq!(titles, ["Components/All", "Screens/Disk"]);
    // The gallery finds a story by its name on the canvas, and a row that names none is a mistake.
    for canvas in &all {
        let mut names: Vec<_> = canvas.stories.iter().map(|s| s.name).collect();
        assert!(canvas.rows.iter().flat_map(|r| r.1).all(|name| names.contains(name)));
        names.sort_unstable();
        assert!(names.windows(2).all(|two| two[0] != two[1]), "{names:?}");
    }
}

#[test]
fn every_story_is_sound() {
    check_all_stories(token::light(), token::dark());
}

#[test]
fn scans_nothing_until_one_has_chosen() {
    let (ui, disk) = start();
    shot(&ui, "disks-start.png");
    ui.advance(Duration::from_secs(5));
    assert!(disk.scans.borrow().is_empty() && ui.has_text("What do you want to scan?"));
    assert_eq!(rows(&ui), ["Home", "Main disk", "Backup"]);
    // One is taken out, and another one plugged in.
    disk.drives.borrow_mut().truncate(1);
    disk.drives.borrow_mut().push(Place::new(PlaceKind::Drive, "Camera", "/media/camera"));
    ui.advance(Duration::from_secs(3));
    assert_eq!(rows(&ui), ["Home", "Main disk", "Camera"]);
    ui.set_theme(token::dark());
    ui.resize(440.0, 480.0);
    ui.advance(Duration::from_millis(600));
    shot(&ui, "disks-start-narrow.png");
    click(&ui, "Scan Camera");
    assert_eq!(disk.scans.borrow().len(), 1);
    click(&ui, "Show Movies in its folder");
    assert_eq!(*disk.revealed.borrow(), [Path::new("/media/camera/Movies")]);
    // What was selected there means nothing elsewhere.
    ui.by_role(Role::Checkbox, "Select Movies").click();
    click(&ui, "Choose another");
    assert_eq!(rows(&ui), ["Home", "Main disk", "Camera"]);
    click(&ui, "Scan Home");
    assert!(!says(&ui, "selected") && rows(&ui)[0] == "Library");
}

#[test]
fn scans_a_folder_that_one_picks() {
    let (ui, disk) = start();
    click(&ui, "Choose a folder");
    assert!(disk.scans.borrow().is_empty() && ui.has_text("What do you want to scan?"), "cancelled");
    *disk.picks.borrow_mut() = Some("/home/sam/Projects".into());
    click(&ui, "Choose a folder");
    assert_eq!(disk.scans.borrow().len(), 1);
    assert_eq!(disk.scans.borrow()[0].path(ROOT), Path::new("/home/sam/Projects"));
}

#[test]
fn goes_into_folders_and_back() {
    let (ui, disk) = open();
    shot(&ui, "disks.png");
    let top = rows(&ui);
    assert_eq!(top[..2], ["Library", "Movies"]);
    assert_eq!(top.last().unwrap(), "Smaller files");
    assert!(says(&ui, "180 GB available") && says(&ui, "320 GB of 500 GB used"));
    enter(&ui, "Library");
    assert_eq!(rows(&ui)[0], "Containers");
    enter(&ui, "Containers");
    assert_eq!(rows(&ui), ["machine.img", "Smaller files"]);
    ui.by_role(Role::Button, "Show machine.img in its folder").click();
    assert_eq!(*disk.revealed.borrow(), [Path::new("/home/sam/Library/Containers/machine.img")]);
    ui.press("Backspace");
    assert_eq!(rows(&ui)[0], "Containers");
    ui.press("cmd+ArrowUp");
    assert_eq!(rows(&ui), top);
    assert!(!ui.has_role(Role::ListItem, "Up"), "the scan started here");
    enter(&ui, "Library");
    click(&ui, "Up to Home");
    assert_eq!(rows(&ui), top);
    ui.set_theme(token::dark());
    disk.volume.set(Volume { total: 500_000_000_000, available: 20_000_000_000 });
    ui.by_role(Role::Button, "Scan again").click();
    assert!(says(&ui, "20 GB available"));
    ui.advance(Duration::from_millis(600));
    shot(&ui, "disks-dark.png");
    ui.resize(440.0, 680.0);
    ui.advance(Duration::from_millis(300));
    shot(&ui, "disks-narrow.png");
}

#[test]
fn the_whole_path_is_shown_as_far_as_there_is_room() {
    let (ui, _) = open();
    enter(&ui, "Library");
    enter(&ui, "Containers");
    ui.advance(Duration::from_millis(300));
    let way = || ui.tree().text_of(ui.by_role(Role::Navigation, "Folder").id());
    for name in ["home", "sam", "Library", "Containers"] {
        assert!(ui.has_text(name), "{name}: {}", way());
    }
    assert!(!way().contains('…'));
    ui.resize(210.0, 640.0);
    ui.advance(Duration::from_millis(300));
    shot(&ui, "disks-short-path.png");
    // How much has to go depends on the kit's type. The root and where one is stay, and "…" is in the middle.
    let short = way();
    let slash = std::path::MAIN_SEPARATOR;
    let has_middle = short.contains(&format!("… {slash} "));
    assert!(short.starts_with(&format!("{slash} ")) && has_middle && short.contains("Containers"), "{short}");
    ui.resize(980.0, 640.0);
    ui.advance(Duration::from_millis(300));
    assert!(!way().contains('…'));
    ui.by_role(Role::Button, "sam").click();
    assert_eq!(rows(&ui)[0], "Library");
}

#[test]
fn the_map_shows_and_opens_what_is_under_the_pointer() {
    let (ui, _) = open();
    let map = ui.by_role(Role::Image, "Map of the folder").semantics().bounds;
    let (x, y) = (map.x + 40.0, map.y + 60.0);
    ui.move_pointer(x, y);
    ui.advance(Duration::from_millis(300));
    assert!(says(&ui, "of this folder"), "the largest is top left");
    shot(&ui, "disks-pointed.png");
    let p = earkeep_framework::scene::Point::new(x, y);
    use earkeep_framework::tree::{Button, Modifiers};
    ui.tree().pointer_pressed(p, Button::Left, Modifiers::NONE);
    ui.tree().pointer_released(p, Button::Left, Modifiers::NONE);
    ui.advance(Duration::from_millis(300));
    assert_eq!(rows(&ui)[0], "Containers", "it was Library");
}

#[test]
fn a_scan_is_shown_while_it_goes_on() {
    let (ui, disk) = open();
    disk.is_slow.set(true);
    click(&ui, "Choose another");
    click(&ui, "Scan Main disk");
    let scan = disk.scans.borrow().last().unwrap().clone();
    assert!(says(&ui, "Scanning:") && rows(&ui)[0] == "Library");
    let id = scan.tree().fill(ROOT, disks::tree::Found { folders: vec!["New".into()], ..Default::default() })[0];
    let huge = vec![("huge.img".into(), Taken { size: 900_000 * LARGE, own: 0, files: 1 })];
    scan.tree().fill(id, disks::tree::Found { large: huge, ..Default::default() });
    ui.advance(Duration::from_millis(300));
    assert_eq!(rows(&ui)[0], "New", "found meanwhile");
    ui.by_role(Role::Button, "Stop").click();
    assert!(scan.is_stopped() && says(&ui, "Stopped:"));
    ui.by_role(Role::Button, "Scan again").click();
    let next = disk.scans.borrow().last().unwrap().clone();
    next.finish();
    ui.advance(Duration::from_millis(300));
    assert!(!says(&ui, "Scanning:") && !says(&ui, "Stopped:"));
    click(&ui, "Scan again");
    assert!(next.is_stopped(), "one at a time");
    let next = disk.scans.borrow().last().unwrap().clone();
    click(&ui, "Choose another");
    assert!(next.is_stopped() && ui.has_text("What do you want to scan?"));
    click(&ui, "Scan Home");
    let last = disk.scans.borrow().last().unwrap().clone();
    ui.close();
    assert!(last.is_stopped(), "nothing goes on after the window closed");
}

/// Goes into a folder of the list, by its name: the button for the Finder may be in the middle of the line.
fn enter(ui: &Ui, folder: &str) {
    use earkeep_framework::tree::{Button, Modifiers};
    let all = ui.all_by_role(Role::Button);
    let line = all.iter().find(|b| b.name().starts_with(&format!("{folder},"))).unwrap().semantics().bounds;
    let p = earkeep_framework::scene::Point::new(line.x + 45.0, line.center().y);
    ui.tree().pointer_pressed(p, Button::Left, Modifiers::NONE);
    ui.tree().pointer_released(p, Button::Left, Modifiers::NONE);
    ui.settle();
}

#[test]
fn a_line_has_its_name_then_the_way_to_the_finder_and_the_box_to_tick_last() {
    let (ui, _) = open();
    enter(&ui, "Library");
    let list = ui.by_role(Role::List, "Contents").semantics().bounds;
    let line = |starts: &str| {
        let all = ui.all_by_role(Role::Button);
        all.iter().find(|b| b.name().starts_with(starts)).unwrap().semantics().bounds
    };
    let rows = ui.all_by_role(Role::ListItem);
    let heights: Vec<_> = rows.iter().map(|r| r.semantics().bounds.h).collect();
    assert!(heights.len() > 4 && heights.iter().all(|h| *h == heights[0]), "{heights:?}");
    // Both put the same picture and the same gap before their words.
    assert_eq!(line("Up to Home").x, line("Caches,").x);
    let mut name = None;
    // The map has the name too.
    ui.semantics().walk(&mut |s| {
        if s.role == Role::Text && s.name == "Caches" && s.bounds.x < list.right() {
            name = Some(s.bounds);
        }
    });
    let (name, end) = (name.unwrap(), line("Caches,").right());
    let show = ui.by_role(Role::Button, "Show Caches in its folder").semantics().bounds;
    let tick = ui.by_role(Role::Checkbox, "Select Caches").semantics().bounds;
    assert!((0.0..12.0).contains(&(show.x - name.right())), "{name:?} {show:?}");
    assert!(tick.center().x > end && tick.center().x < list.right(), "{tick:?}");
}

fn click(ui: &Ui, starts: &str) {
    ui.all_by_role(Role::Button).iter().find(|b| b.name().starts_with(starts)).unwrap().click();
}

#[test]
fn removes_all_that_is_selected_after_a_question() {
    let (ui, disk) = open();
    ui.by_role(Role::Checkbox, "Select Movies").click();
    enter(&ui, "Library");
    ui.by_role(Role::Checkbox, "Select Caches").click();
    ui.by_role(Role::Checkbox, "Select Mail").click();
    assert!(says(&ui, "3 selected"));
    // The folder they are in takes their place, and is not to be had in parts.
    ui.press("Backspace");
    assert!(says(&ui, "31 GB of 89 GB"), "seen from above");
    let height = |name: &str| ui.by_role(Role::ListItem, name).semantics().bounds.h;
    assert_eq!(height("Library"), height("Pictures"));
    shot(&ui, "disks-partly.png");
    ui.by_role(Role::Checkbox, "Select Library").click();
    assert!(!says(&ui, "31 GB of 89 GB"));
    assert!(says(&ui, "2 selected"));
    enter(&ui, "Library");
    assert!(ui.by_role(Role::Checkbox, "Select Caches").is_disabled());
    shot(&ui, "disks-selected.png");
    click(&ui, "Remove…");
    ui.advance(Duration::from_millis(300));
    shot(&ui, "disks-question.png");
    assert!(says(&ui, "Remove 2 things?") && disk.removed.borrow().is_empty());
    // One can look into what goes.
    ui.by_role(Role::Button, "Show what is in Library").click();
    ui.by_role(Role::Button, "Show what is in Containers").click();
    assert!(says(&ui, "machine.img"));
    ui.advance(Duration::from_millis(300));
    shot(&ui, "disks-question-open.png");
    ui.by_role(Role::Button, "Hide what is in Library").click();
    assert!(!says(&ui, "machine.img"));
    ui.press("Escape");
    assert!(!says(&ui, "Remove 2 things?") && disk.removed.borrow().is_empty());

    *disk.locked.borrow_mut() = Some("/home/sam/Movies".into());
    click(&ui, "Remove…");
    ui.advance(Duration::from_millis(300));
    ui.by_role(Role::Button, "Move to Trash").click();
    assert_eq!(*disk.removed.borrow(), [("/home/sam/Library".into(), How::Trash)]);
    assert!(says(&ui, "Moved 1 thing to the Trash") && says(&ui, "Movies is still there: it may not be removed"));
    let top = rows(&ui);
    assert!(top[0] == "Movies" && !top.contains(&"Library".into()), "out of the folder that is gone: {top:?}");
    shot(&ui, "disks-removed.png");

    // What failed is still selected. One of two is taken out of the question.
    *disk.locked.borrow_mut() = None;
    ui.by_role(Role::Checkbox, "Select Projects").click();
    click(&ui, "Remove…");
    ui.advance(Duration::from_millis(300));
    assert!(says(&ui, "is theirs alone"), "what was built is shared with copies");
    ui.by_role(Role::Button, "Keep Movies").click();
    ui.by_role(Role::Button, "Delete now").click();
    assert_eq!(disk.removed.borrow()[1..], [("/home/sam/Projects".into(), How::ForGood)]);
    assert!(says(&ui, "Deleted 1 thing") && rows(&ui).contains(&"Movies".into()));
}

#[test]
fn removes_nothing_while_it_scans() {
    let (ui, disk) = open();
    disk.is_slow.set(true);
    click(&ui, "Scan again");
    ui.by_role(Role::Checkbox, "Select Movies").click();
    assert!(ui.by_role(Role::Button, "Remove after the scan").is_disabled());
    click(&ui, "Stop");
    assert!(!ui.by_role(Role::Button, "Remove…").is_disabled());
}

fn finished(scan: &Scan) {
    let start = Instant::now();
    while !scan.is_done() {
        assert!(start.elapsed().as_secs() < 20, "the scan hangs");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// With real files, in a folder of its own.
#[cfg(unix)]
#[test]
fn reads_a_real_folder() {
    let folder = std::env::temp_dir().join(format!("disks-test-{}", std::process::id()));
    fs::create_dir_all(folder.join("a/b/c")).unwrap();
    fs::create_dir_all(folder.join("empty")).unwrap();
    fs::write(folder.join("a/b/c/large"), vec![1; 3_000_000]).unwrap();
    for i in 0..300 {
        fs::write(folder.join(format!("a/b/{i}")), vec![1; 5000]).unwrap();
    }
    fs::hard_link(folder.join("a/b/c/large"), folder.join("a/again")).unwrap();
    std::os::unix::fs::symlink(&folder, folder.join("a/round")).unwrap();
    let computer = ThisComputer::new(Some(folder.clone()));
    let scan = computer.scan(&computer.named().unwrap());
    finished(&scan);
    // Locked once: a second lock in the same statement would wait for the first one.
    let counts = |scan: &Scan| {
        let tree = scan.tree();
        (tree.size(ROOT), tree.files(ROOT), tree.closed)
    };
    let (size, files, closed) = counts(&scan);
    let missing = Place::folder(folder.join("nowhere"));
    let nothing = computer.scan(&missing);
    finished(&nothing);
    let volume = computer.volume(&folder).unwrap();
    fs::remove_dir_all(&folder).unwrap();
    // The file with two names once, and the link that leads around in a circle as itself.
    assert_eq!((files, closed), (302, 0));
    assert!((4_500_000..5_500_000).contains(&size), "{size}");
    assert_eq!(counts(&nothing), (0, 0, 1));
    assert!(volume.total > volume.available && volume.available > 0, "{volume:?}");
}

/// A folder for a test with real files. It goes with the value.
#[cfg(unix)]
struct Folder(std::path::PathBuf);
#[cfg(unix)]
impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("disks-{name}-{}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path.canonicalize().unwrap())
    }
    #[cfg(target_os = "macos")]
    fn scan(&self) -> Taken {
        let computer = ThisComputer::new(Some(self.0.clone()));
        let scan = computer.scan(&computer.named().unwrap());
        finished(&scan);
        scan.tree().taken(ROOT)
    }
}
#[cfg(unix)]
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(target_os = "macos")]
#[test]
fn copies_that_share_their_space_count_once() {
    use std::os::unix::fs::FileExt;

    const MB: u64 = 1_000_000;
    let folder = Folder::new("copies");
    let (a, b, c) = (folder.0.join("a"), folder.0.join("b"), folder.0.join("c"));
    // No two blocks alike, and none empty.
    let bytes: Vec<u8> = (0..1_000_000u64).flat_map(|n| (n * 2_654_435_761).to_le_bytes()).collect();
    fs::write(&a, bytes).unwrap();
    fs::File::open(&a).unwrap().sync_all().unwrap();
    let one = folder.scan();
    assert_eq!(one.size, one.own);
    // On APFS this is a copy that takes nothing.
    fs::copy(&a, &b).unwrap();
    fs::copy(&a, &c).unwrap();
    let copies = folder.scan();
    assert_eq!((copies.size, copies.own, copies.files), (one.size, 0, 3));
    // Changed for a megabyte, it takes that much more.
    let changed = fs::File::options().write(true).open(&c).unwrap();
    changed.write_all_at(&vec![7; MB as usize], 4 * MB).unwrap();
    changed.sync_all().unwrap();
    let after = folder.scan();
    let more = after.size - one.size;
    assert!((MB..MB + 100_000).contains(&more) && (MB..MB + 100_000).contains(&after.own), "{one:?} {after:?}");
}

#[cfg(unix)]
fn remove(paths: Vec<std::path::PathBuf>, how: How) -> Vec<Result<(), String>> {
    let count = paths.len();
    let removal: std::sync::Arc<Removal> = ThisComputer::new(None).remove(paths, how);
    let start = Instant::now();
    while removal.results().len() < count {
        assert!(start.elapsed().as_secs() < 20, "the removal hangs");
        std::thread::sleep(Duration::from_millis(5));
    }
    removal.results()
}

#[cfg(unix)]
#[test]
fn deletes_what_it_is_given_and_nothing_else() {
    let folder = Folder::new("removal");
    let at = |name: &str| folder.0.join(name);
    fs::create_dir_all(at("goes/deep")).unwrap();
    fs::create_dir_all(at("stays")).unwrap();
    for file in ["goes/deep/x", "stays/y", "file"] {
        fs::write(at(file), "text").unwrap();
    }
    // A link goes, and not what it leads to.
    std::os::unix::fs::symlink(at("stays"), at("goes/link")).unwrap();
    std::os::unix::fs::symlink(at("stays"), at("link")).unwrap();
    let results = remove(vec![at("goes"), at("nowhere"), at("link"), at("file")], How::ForGood);
    assert_eq!(results, [Ok(()), Err("it is not there any more".into()), Ok(()), Ok(())]);
    let left: Vec<_> = fs::read_dir(&folder.0).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(left, ["stays"]);
    assert!(at("stays/y").is_file());
}

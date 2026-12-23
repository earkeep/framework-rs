use std::{fs, path::Path, rc::Rc, time::Instant};

use disks::{
    app::{DiskApp, TestOutside},
    disk::{Disk, FakeDisk, Place, Scan, ThisComputer, Volume},
    theme::token,
    tree::{LARGE, ROOT},
};
use earkeep_framework::{
    prelude::*,
    testing::{check_all_stories, mount},
};

fn open() -> (Ui, Rc<FakeDisk>) {
    let ui = mount::<DiskApp, TestOutside>(());
    ui.set_theme(token::light());
    ui.resize(980.0, 640.0);
    ui.advance(Duration::from_millis(600));
    let disk = ui.get::<FakeDisk>();
    (ui, disk)
}
fn rows(ui: &Ui) -> Vec<String> {
    ui.all_by_role(Role::ListItem).iter().map(|r| r.name().to_owned()).collect()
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
fn every_story_is_sound() {
    check_all_stories(token::light(), token::dark());
}

#[test]
fn goes_into_folders_and_back() {
    let (ui, disk) = open();
    shot(&ui, "disks.png");
    let top = rows(&ui);
    assert_eq!(top[..2], ["Library", "Movies"]);
    assert_eq!(top.last().unwrap(), "Smaller files");
    assert!(says(&ui, "180 GB available") && says(&ui, "320 GB of 500 GB used") && !says(&ui, "Almost full"));
    ui.all_by_role(Role::Button).iter().find(|b| b.name().starts_with("Library,")).unwrap().click();
    assert_eq!(rows(&ui)[0], "Containers");
    ui.all_by_role(Role::Button).iter().find(|b| b.name().starts_with("Containers,")).unwrap().click();
    assert_eq!(rows(&ui), ["machine.img", "Smaller files"]);
    ui.by_role(Role::Button, "Show machine.img in its folder").click();
    assert_eq!(*disk.revealed.borrow(), [Path::new("/home/sam/Library/Containers/machine.img")]);
    ui.press("Backspace");
    assert_eq!(rows(&ui)[0], "Containers");
    ui.press("cmd+ArrowUp");
    assert_eq!(rows(&ui), top);
    assert!(ui.by_role(Role::Button, "Up").is_disabled());
    ui.set_theme(token::dark());
    disk.volume.set(Volume { total: 500_000_000_000, available: 20_000_000_000 });
    ui.by_role(Role::Button, "Scan again").click();
    assert!(says(&ui, "Almost full"));
    ui.advance(Duration::from_millis(600));
    shot(&ui, "disks-dark.png");
    ui.resize(440.0, 680.0);
    ui.advance(Duration::from_millis(300));
    shot(&ui, "disks-narrow.png");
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
    ui.by_role(Role::Button, "Whole disk").click();
    let scan = disk.scans.borrow().last().unwrap().clone();
    assert!(says(&ui, "Scanning:") && rows(&ui)[0] == "Library");
    let id = scan.tree().fill(ROOT, disks::tree::Found { folders: vec!["New".into()], ..Default::default() })[0];
    let huge = vec![("huge.img".into(), 900_000 * LARGE)];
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
    ui.by_role(Role::Button, "Home").click();
    assert!(next.is_stopped(), "one at a time");
    let last = disk.scans.borrow().last().unwrap().clone();
    ui.close();
    assert!(last.is_stopped(), "nothing goes on after the window closed");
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
    let scan = computer.scan(&computer.places()[0]);
    finished(&scan);
    // Locked once: a second lock in the same statement would wait for the first one.
    let counts = |scan: &Scan| {
        let tree = scan.tree();
        (tree.size(ROOT), tree.files(ROOT), tree.closed)
    };
    let (size, files, closed) = counts(&scan);
    let missing = Place { label: "?".into(), path: folder.join("nowhere") };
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

use std::{
    cell::{Cell, RefCell},
    ffi::OsString,
    fs::{self, Metadata},
    path::{Path, PathBuf},
    sync::{
        Arc, Condvar, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

use earkeep_framework::{lifecycle::background, prelude::*};

use crate::{
    places,
    removal::{How, Removal, remove},
    shared::{Seen, taken},
    tree::{Found, Id, ROOT, Taken, Tree},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceKind {
    Home,
    Drive,
    Folder,
}

/// A place where a scan can start.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub kind: PlaceKind,
    pub label: String,
    pub path: PathBuf,
    /// Of a drive, if the system tells.
    pub volume: Option<Volume>,
}
impl Place {
    pub fn new(kind: PlaceKind, label: impl Into<String>, path: impl Into<PathBuf>) -> Self {
        Self { kind, label: label.into(), path: path.into(), volume: None }
    }
    pub fn folder(path: PathBuf) -> Self {
        let label = path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned();
        Self::new(PlaceKind::Folder, label, path)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Volume {
    pub total: u64,
    pub available: u64,
}
impl Volume {
    pub fn used(&self) -> u64 {
        self.total.saturating_sub(self.available)
    }
    pub fn part(&self) -> f32 {
        if self.total == 0 { 0.0 } else { (self.used() as f64 / self.total as f64) as f32 }
    }
}

/// The disk of the computer.
pub trait Disk {
    /// The home folder and each drive that is there now. Asked again and again, so it must not wait for a drive.
    fn places(&self) -> Vec<Place>;
    /// What the person named when they started the app. It needs no other question.
    fn named(&self) -> Option<Place>;
    /// Asks the person for a folder.
    fn pick(&self) -> Task<Option<Place>>;
    fn volume(&self, path: &Path) -> Option<Volume>;
    /// Starts to look, and returns at once.
    fn scan(&self, place: &Place) -> Arc<Scan>;
    /// Shows it in the Finder, or what the system has instead.
    fn reveal(&self, path: &Path);
    /// Whether what is removed can be brought back.
    fn has_trash(&self) -> bool;
    /// Starts to remove them one after the other, and returns at once.
    fn remove(&self, paths: Vec<PathBuf>, how: How) -> Arc<Removal>;
}

/// A scan that goes on in other threads.
pub struct Scan {
    root: PathBuf,
    tree: Mutex<Tree>,
    is_stopped: AtomicBool,
    is_done: AtomicBool,
}
impl Scan {
    pub fn new(place: &Place) -> Self {
        let tree = Mutex::new(Tree::new(&place.label));
        Self { root: place.path.clone(), tree, is_stopped: false.into(), is_done: false.into() }
    }
    /// Before anything was chosen.
    pub fn nothing() -> Self {
        Self::new(&Place::new(PlaceKind::Folder, "", ""))
    }
    /// Locked, so keep it for a moment only.
    pub fn tree(&self) -> MutexGuard<'_, Tree> {
        self.tree.lock().unwrap_or_else(PoisonError::into_inner)
    }
    pub fn path(&self, id: Id) -> PathBuf {
        self.root.join(self.tree().path(id))
    }
    pub fn stop(&self) {
        self.is_stopped.store(true, Ordering::Relaxed);
    }
    pub fn is_stopped(&self) -> bool {
        self.is_stopped.load(Ordering::Relaxed)
    }
    pub fn is_done(&self) -> bool {
        self.is_done.load(Ordering::Acquire)
    }
    pub fn finish(&self) {
        self.is_done.store(true, Ordering::Release);
    }

    fn run(self: Arc<Self>) {
        let device = fs::symlink_metadata(&self.root).map(|m| facts::device(&m)).unwrap_or_default();
        let work = Work { waiting: Mutex::new((vec![(ROOT, self.root.clone())], 0)), more: Condvar::new() };
        let seen = Mutex::new(Seen::default());
        // Half of the processors: the computer stays usable meanwhile.
        let threads = thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(1, 6);
        thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(|| {
                    while let Some((id, path)) = work.take(self.as_ref()) {
                        let mut found = look(&path, device, &seen);
                        let names = std::mem::take(&mut found.folders);
                        let paths: Vec<_> = names.iter().map(|name| path.join(name)).collect();
                        found.folders = names;
                        let ids = self.tree().fill(id, found);
                        work.give(ids.into_iter().zip(paths));
                    }
                });
            }
        });
        self.finish();
    }
}

/// Folders to look into, and how many threads may still find more.
struct Work {
    waiting: Mutex<(Vec<(Id, PathBuf)>, usize)>,
    more: Condvar,
}
impl Work {
    fn take(&self, scan: &Scan) -> Option<(Id, PathBuf)> {
        let mut waiting = self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            if scan.is_stopped() {
                self.more.notify_all();
                return None;
            }
            if let Some(next) = waiting.0.pop() {
                waiting.1 += 1;
                return Some(next);
            }
            if waiting.1 == 0 {
                return None;
            }
            waiting = self.more.wait(waiting).unwrap_or_else(PoisonError::into_inner);
        }
    }
    fn give(&self, folders: impl Iterator<Item = (Id, PathBuf)>) {
        let mut waiting = self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
        waiting.0.extend(folders);
        waiting.1 -= 1;
        self.more.notify_all();
    }
}

fn look(path: &Path, device: u64, seen: &Mutex<Seen>) -> Found {
    let mut found = Found::default();
    let Ok(entries) = fs::read_dir(path) else {
        return Found { is_closed: true, ..found };
    };
    for entry in entries.flatten() {
        // Of a link itself, and not of what it leads to.
        let Ok(about) = entry.metadata() else { continue };
        if about.is_dir() {
            // Another disk has its own space, and what is only in the cloud would be downloaded.
            if facts::device(&about) == device && !facts::is_elsewhere(&about) {
                found.folders.push(entry.file_name());
            }
            continue;
        }
        // One file with several names takes its space once.
        let link = facts::shared(&about);
        if let Some(link) = link
            && !seen.lock().unwrap_or_else(PoisonError::into_inner).is_new_link(link)
        {
            continue;
        }
        let mut taken = taken(&entry.path(), &about, facts::size(&about), seen);
        if link.is_some() {
            // Its other names keep it.
            taken.own = 0;
        }
        found.file(entry.file_name(), taken);
    }
    found
}

#[cfg(unix)]
pub(crate) mod facts {
    use std::os::unix::fs::MetadataExt;

    use super::*;

    /// What it takes on the disk. A file may be longer, if parts of it are empty or in the cloud.
    pub fn size(about: &Metadata) -> u64 {
        about.blocks() * 512
    }
    pub fn device(about: &Metadata) -> u64 {
        about.dev()
    }
    pub fn shared(about: &Metadata) -> Option<(u64, u64)> {
        (about.nlink() > 1).then(|| (about.dev(), about.ino()))
    }
    pub fn same(a: &Metadata, b: &Metadata) -> bool {
        (a.dev(), a.ino()) == (b.dev(), b.ino())
    }
    #[cfg(target_os = "macos")]
    pub fn is_elsewhere(about: &Metadata) -> bool {
        const SF_DATALESS: u32 = 0x4000_0000;
        std::os::macos::fs::MetadataExt::st_flags(about) & SF_DATALESS != 0
    }
    #[cfg(not(target_os = "macos"))]
    pub fn is_elsewhere(_: &Metadata) -> bool {
        false
    }
    pub fn volume(path: &Path) -> Option<Volume> {
        let about = rustix::fs::statvfs(path).ok()?;
        Some(Volume { total: about.f_blocks * about.f_frsize, available: about.f_bavail * about.f_frsize })
    }
}
#[cfg(not(unix))]
pub(crate) mod facts {
    use super::*;

    pub fn size(about: &Metadata) -> u64 {
        about.len()
    }
    pub fn device(_: &Metadata) -> u64 {
        0
    }
    pub fn shared(_: &Metadata) -> Option<(u64, u64)> {
        None
    }
    /// Asked of a folder and of those the home folder is in.
    pub fn same(a: &Metadata, b: &Metadata) -> bool {
        a.is_dir() && b.is_dir() && a.created().ok() == b.created().ok() && a.modified().ok() == b.modified().ok()
    }
    pub fn is_elsewhere(_: &Metadata) -> bool {
        false
    }
    pub fn volume(_: &Path) -> Option<Volume> {
        None
    }
}

/// The real one.
pub struct ThisComputer {
    named: Option<Place>,
}
impl ThisComputer {
    /// With a folder, that one is scanned at once.
    pub fn new(folder: Option<PathBuf>) -> Self {
        Self { named: folder.map(places::at) }
    }
}
impl Disk for ThisComputer {
    fn places(&self) -> Vec<Place> {
        let home = std::env::home_dir().map(|path| Place::new(PlaceKind::Home, "Home", path));
        home.into_iter().chain(places::drives()).collect()
    }
    fn named(&self) -> Option<Place> {
        self.named.clone()
    }
    fn pick(&self) -> Task<Option<Place>> {
        Box::pin(background(|| places::ask_for_folder().map(places::at)))
    }
    fn volume(&self, path: &Path) -> Option<Volume> {
        facts::volume(path)
    }
    fn scan(&self, place: &Place) -> Arc<Scan> {
        let scan = Arc::new(Scan::new(place));
        let run = scan.clone();
        thread::spawn(move || run.run());
        scan
    }
    fn reveal(&self, path: &Path) {
        let path = path.to_owned();
        // It is waited for, or it would stay as a zombie.
        thread::spawn(move || {
            let mut command = if cfg!(target_os = "macos") {
                let mut open = std::process::Command::new("open");
                open.arg("-R").arg(&path);
                open
            } else {
                let mut open = std::process::Command::new(if cfg!(windows) { "explorer" } else { "xdg-open" });
                open.arg(path.parent().unwrap_or(&path));
                open
            };
            let _ = command.status();
        });
    }
    fn has_trash(&self) -> bool {
        cfg!(unix)
    }
    fn remove(&self, paths: Vec<PathBuf>, how: How) -> Arc<Removal> {
        let removal = Arc::new(Removal::default());
        let to = removal.clone();
        thread::spawn(move || paths.iter().for_each(|path| to.add(remove(path, how))));
        removal
    }
}

/// A made-up disk, for stories and tests.
pub struct FakeDisk {
    pub volume: Cell<Volume>,
    pub revealed: RefCell<Vec<PathBuf>>,
    /// Scans do not end by themselves.
    pub is_slow: Cell<bool>,
    pub scans: RefCell<Vec<Arc<Scan>>>,
    pub removed: RefCell<Vec<(PathBuf, How)>>,
    /// This one cannot be removed.
    pub locked: RefCell<Option<PathBuf>>,
    /// Beside the home folder.
    pub drives: RefCell<Vec<Place>>,
    pub named: RefCell<Option<Place>>,
    /// What the person chooses when asked for a folder.
    pub picks: RefCell<Option<PathBuf>>,
}
impl Default for FakeDisk {
    fn default() -> Self {
        Self::new()
    }
}
#[service]
impl FakeDisk {
    pub fn new() -> Self {
        let volume = Cell::new(Volume { total: 500 * GB, available: 180 * GB });
        Self {
            volume,
            revealed: RefCell::default(),
            is_slow: Cell::default(),
            scans: RefCell::default(),
            removed: RefCell::default(),
            locked: RefCell::default(),
            drives: RefCell::new(made_up_places().split_off(1)),
            named: RefCell::default(),
            picks: RefCell::default(),
        }
    }
}
const GB: u64 = 1_000_000_000;

impl Disk for FakeDisk {
    fn places(&self) -> Vec<Place> {
        let mut places = made_up_places();
        places.truncate(1);
        places.extend(self.drives.borrow().iter().cloned());
        places
    }
    fn named(&self) -> Option<Place> {
        self.named.borrow().clone()
    }
    fn pick(&self) -> Task<Option<Place>> {
        let picked = self.picks.borrow().clone().map(Place::folder);
        Box::pin(async { picked })
    }
    fn volume(&self, _: &Path) -> Option<Volume> {
        Some(self.volume.get())
    }
    fn scan(&self, place: &Place) -> Arc<Scan> {
        let scan = Arc::new(Scan::new(place));
        made_up(&mut scan.tree());
        if !self.is_slow.get() {
            scan.finish();
        }
        self.scans.borrow_mut().push(scan.clone());
        scan
    }
    fn reveal(&self, path: &Path) {
        self.revealed.borrow_mut().push(path.to_owned());
    }
    fn has_trash(&self) -> bool {
        true
    }
    fn remove(&self, paths: Vec<PathBuf>, how: How) -> Arc<Removal> {
        let removal = Arc::new(Removal::default());
        for path in paths {
            if self.locked.borrow().as_ref() == Some(&path) {
                removal.add(Err("it may not be removed".into()));
            } else {
                removal.add(Ok(()));
                self.removed.borrow_mut().push((path, how));
            }
        }
        removal
    }
}

/// The home folder, and two drives of which one is almost full.
pub fn made_up_places() -> Vec<Place> {
    let drive = |label: &str, path: &str, total, available| Place {
        volume: Some(Volume { total: total * GB, available: available * GB }),
        ..Place::new(PlaceKind::Drive, label, path)
    };
    vec![
        Place::new(PlaceKind::Home, "Home", "/home/sam"),
        drive("Main disk", "/", 500, 180),
        drive("Backup", "/media/backup", 2000, 90),
    ]
}

/// In tenths of a gigabyte. A third of what was built or installed is shared with copies.
pub fn made_up(tree: &mut Tree) {
    let mut fill = |id: Id, folders: &[&str], files: &[(&str, u64)], small: (u64, u64)| {
        let is_shared = matches!(&*tree.name(id), "target" | "node_modules");
        let taken = |tenths: u64, files| {
            let size = tenths * GB / 10;
            Taken { size, own: if is_shared { size * 2 / 3 } else { size }, files }
        };
        let large = files.iter().map(|(name, size)| (OsString::from(name), taken(*size, 1))).collect();
        let folders = folders.iter().map(OsString::from).collect();
        tree.fill(id, Found { folders, large, small: taken(small.1, small.0), is_closed: false })
    };
    let top = fill(ROOT, &["Library", "Movies", "Projects", "Pictures", "Downloads", "Documents"], &[], (12, 1));
    let library = fill(top[0], &["Caches", "Application Support", "Containers", "Mail"], &[], (820, 6));
    fill(library[0], &[], &[("browser.cache", 92), ("packages.db", 61)], (41_200, 88));
    fill(library[1], &[], &[("backup.sqlite", 174)], (22_300, 65));
    fill(library[2], &[], &[("machine.img", 310)], (9_100, 22));
    fill(library[3], &[], &[], (64_000, 71));
    fill(top[1], &[], &[("holiday.mov", 285), ("concert.mov", 164), ("birthday.mp4", 73), ("garden.mp4", 38)], (3, 0));
    let projects = fill(top[2], &["engine", "website", "notes"], &[], (4, 0));
    let target = fill(projects[0], &["target"], &[], (4_210, 3));
    fill(target[0], &[], &[("libengine.a", 48)], (31_000, 172));
    let modules = fill(projects[1], &["node_modules"], &[], (1_980, 5));
    fill(modules[0], &[], &[], (88_400, 61));
    fill(top[3], &[], &[("library.photos", 240)], (8_300, 96));
    fill(top[4], &[], &[("installer.dmg", 58), ("dataset.zip", 121), ("recording.wav", 22)], (210, 9));
    fill(top[5], &[], &[("archive.zip", 14)], (2_900, 17));
}

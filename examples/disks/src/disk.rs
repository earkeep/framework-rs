use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    ffi::OsString,
    fs::{self, Metadata},
    path::{Path, PathBuf},
    sync::{
        Arc, Condvar, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

use earkeep_framework::prelude::*;

use crate::tree::{Found, Id, ROOT, Tree};

/// A place where a scan can start.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub label: String,
    pub path: PathBuf,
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

/// The disk of the computer, which is only read.
pub trait Disk {
    fn places(&self) -> Vec<Place>;
    fn volume(&self, path: &Path) -> Option<Volume>;
    /// Starts to look, and returns at once.
    fn scan(&self, place: &Place) -> Arc<Scan>;
    /// Shows it in the Finder, or what the system has instead.
    fn reveal(&self, path: &Path);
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
        let links = Mutex::new(HashSet::new());
        // Half of the processors: the computer stays usable meanwhile.
        let threads = thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(1, 6);
        thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(|| {
                    while let Some((id, path)) = work.take(self.as_ref()) {
                        let mut found = look(&path, device, &links);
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

fn look(path: &Path, device: u64, links: &Mutex<HashSet<(u64, u64)>>) -> Found {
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
        if let Some(link) = facts::shared(&about)
            && !links.lock().unwrap_or_else(PoisonError::into_inner).insert(link)
        {
            continue;
        }
        found.file(entry.file_name(), facts::size(&about));
    }
    found
}

#[cfg(unix)]
mod facts {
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
mod facts {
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
    pub fn is_elsewhere(_: &Metadata) -> bool {
        false
    }
    pub fn volume(_: &Path) -> Option<Volume> {
        None
    }
}

/// The real one.
pub struct ThisComputer {
    places: Vec<Place>,
}
impl ThisComputer {
    /// The home folder and the whole disk, or `first` before them.
    pub fn new(first: Option<PathBuf>) -> Self {
        // A Mac keeps the system on a volume of its own that cannot be changed. All else is here.
        let whole = Path::new("/System/Volumes/Data");
        let whole = if whole.is_dir() { whole } else { Path::new(if cfg!(windows) { "C:\\" } else { "/" }) };
        let place = |label: String, path: PathBuf| Place { label, path };
        let first = first.map(|path| {
            let path = path.canonicalize().unwrap_or(path);
            place(path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned(), path)
        });
        let home = std::env::home_dir().map(|path| place("Home".into(), path));
        let whole = place("Whole disk".into(), whole.to_owned());
        Self { places: first.into_iter().chain(home).chain([whole]).collect() }
    }
}
impl Disk for ThisComputer {
    fn places(&self) -> Vec<Place> {
        self.places.clone()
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
}

/// A made-up disk, for stories and tests.
pub struct FakeDisk {
    pub volume: Cell<Volume>,
    pub revealed: RefCell<Vec<PathBuf>>,
    /// Scans do not end by themselves.
    pub is_slow: Cell<bool>,
    pub scans: RefCell<Vec<Arc<Scan>>>,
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
        Self { volume, revealed: RefCell::default(), is_slow: Cell::default(), scans: RefCell::default() }
    }
}
const GB: u64 = 1_000_000_000;

impl Disk for FakeDisk {
    fn places(&self) -> Vec<Place> {
        let place = |label: &str, path: &str| Place { label: label.into(), path: path.into() };
        vec![place("Home", "/home/sam"), place("Whole disk", "/")]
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
}

/// In tenths of a gigabyte.
pub fn made_up(tree: &mut Tree) {
    let mut fill = |id: Id, folders: &[&str], files: &[(&str, u64)], small: (u64, u64)| {
        let large = files.iter().map(|(name, size)| (OsString::from(name), size * GB / 10)).collect();
        let folders = folders.iter().map(OsString::from).collect();
        let (small_files, small_size) = (small.0, small.1 * GB / 10);
        tree.fill(id, Found { folders, large, small_files, small_size, is_closed: false })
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

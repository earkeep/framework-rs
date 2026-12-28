//! What is on the disk around the open file.

use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use earkeep_framework::{lifecycle::background, prelude::*};

use crate::files::{Disk, FakeFiles, Files};

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub path: PathBuf,
    pub is_folder: bool,
}
impl Item {
    pub fn name(&self) -> String {
        name(&self.path)
    }
}
/// The last part of a path, or all of it if it has none, as `/`.
pub fn name(path: &Path) -> String {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned()
}

/// Folders, and what the app remembers of them.
pub trait Folders {
    /// The folders and markdown files in a folder, folders first. Hidden ones are left out.
    fn list(&self, folder: &Path) -> Task<Result<Vec<Item>, String>>;
    /// Asks the person for a folder.
    fn pick(&self) -> Task<Option<PathBuf>>;
    fn file(&self, path: &Path) -> Rc<dyn Files>;
    /// The folders opened last, newest first.
    fn recent(&self) -> Vec<PathBuf>;
    fn remember(&self, recent: &[PathBuf]);
}

pub fn is_markdown(path: &Path) -> bool {
    let is = |e: &std::ffi::OsStr| ["md", "markdown", "mdown", "mkd"].iter().any(|m| e.eq_ignore_ascii_case(m));
    path.extension().is_some_and(is)
}

fn sort(items: &mut [Item]) {
    items.sort_by_cached_key(|i| (!i.is_folder, i.name().to_lowercase(), i.path.clone()));
}

fn list(folder: &Path) -> Result<Vec<Item>, String> {
    let entries = fs::read_dir(folder).map_err(|e| format!("{} cannot be read: {e}", folder.display()))?;
    let mut items: Vec<_> = entries
        .flatten()
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
        .map(|e| {
            // Through links, which are what they lead to.
            let path = e.path();
            Item { is_folder: path.is_dir(), path }
        })
        .filter(|i| i.is_folder || is_markdown(&i.path))
        .collect();
    sort(&mut items);
    Ok(items)
}

/// The system's window to choose a folder. `None` if it was cancelled, or if there is none.
fn ask_for_folder() -> Option<PathBuf> {
    let mut command = if cfg!(target_os = "macos") {
        let mut command = Command::new("osascript");
        command.args(["-e", "activate", "-e", "POSIX path of (choose folder)"]);
        command
    } else if cfg!(windows) {
        let mut command = Command::new("powershell");
        let ask = "Add-Type -AssemblyName System.Windows.Forms; \
            [Console]::OutputEncoding = [Text.Encoding]::UTF8; \
            $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
            if ($d.ShowDialog() -eq 'OK') { $d.SelectedPath } else { exit 1 }";
        command.args(["-NoProfile", "-STA", "-Command", ask]);
        command
    } else {
        let mut command = Command::new("zenity");
        command.args(["--file-selection", "--directory"]);
        command
    };
    let answer = match command.output() {
        Ok(answer) => answer,
        Err(e) => {
            eprintln!("no folder can be chosen: {e}");
            return None;
        }
    };
    let path = String::from_utf8(answer.stdout).ok()?;
    let path = path.trim_end_matches(['\r', '\n']);
    (answer.status.success() && !path.is_empty()).then(|| PathBuf::from(path))
}

pub struct ThisComputer {
    /// Where the recent folders are kept, one in each line.
    memory: PathBuf,
}
impl ThisComputer {
    pub fn new(memory: impl Into<PathBuf>) -> Self {
        Self { memory: memory.into() }
    }
    /// `~/.earkeep-markdown-recent`, or the file that `MARKDOWN_RECENT` names.
    pub fn in_home() -> Self {
        let named = std::env::var_os("MARKDOWN_RECENT").map(PathBuf::from);
        Self::new(named.unwrap_or_else(|| std::env::home_dir().unwrap_or_default().join(".earkeep-markdown-recent")))
    }
}
impl Folders for ThisComputer {
    fn list(&self, folder: &Path) -> Task<Result<Vec<Item>, String>> {
        let folder = folder.to_owned();
        Box::pin(background(move || list(&folder)))
    }
    fn pick(&self) -> Task<Option<PathBuf>> {
        Box::pin(background(|| ask_for_folder().map(|path| fs::canonicalize(&path).unwrap_or(path))))
    }
    fn file(&self, path: &Path) -> Rc<dyn Files> {
        Rc::new(Disk::new(path))
    }
    fn recent(&self) -> Vec<PathBuf> {
        let text = fs::read_to_string(&self.memory).unwrap_or_default();
        text.lines().filter(|l| !l.is_empty()).map(PathBuf::from).collect()
    }
    fn remember(&self, recent: &[PathBuf]) {
        // A name with a line break or without letters cannot be a line. It is only not remembered.
        let lines = recent.iter().filter_map(|p| p.to_str()).filter(|p| !p.contains(['\r', '\n']));
        let text: String = lines.flat_map(|line| [line, "\n"]).collect();
        if let Err(e) = fs::write(&self.memory, text) {
            eprintln!("{} cannot be written: {e}", self.memory.display());
        }
    }
}

/// Folders in memory, for stories and tests.
pub struct FakeFolders {
    pub files: RefCell<BTreeMap<PathBuf, Rc<FakeFiles>>>,
    pub picks: RefCell<Option<PathBuf>>,
    pub recent: RefCell<Vec<PathBuf>>,
    pub fails: Cell<bool>,
}
#[service]
impl FakeFolders {
    #[allow(clippy::new_without_default, reason = "the container makes it")]
    pub fn new() -> Self {
        let folders = Self {
            files: RefCell::default(),
            picks: RefCell::default(),
            recent: RefCell::new(vec!["/work/notes".into(), "/work/letters".into()]),
            fails: Cell::default(),
        };
        folders.add("/work/notes/Launch.md", include_str!("../sample.md"));
        folders.add("/work/notes/Ideas.md", "# Ideas\n\nA quieter first page.\n");
        folders.add("/work/notes/meetings/Monday.md", "# Monday\n\nThe launch moves up a week.\n");
        folders.add("/work/notes/meetings/2026/December.md", "# December\n");
        folders.add("/work/letters/To Alex.md", "Dear Alex,\n");
        folders
    }
}
impl FakeFolders {
    pub fn add(&self, path: &str, text: &str) {
        let path = PathBuf::from(path);
        let file = Rc::new(FakeFiles::holding(&name(&path), text));
        self.files.borrow_mut().insert(path, file);
    }
}
impl Folders for FakeFolders {
    fn list(&self, folder: &Path) -> Task<Result<Vec<Item>, String>> {
        let mut items: Vec<Item> = Vec::new();
        for path in self.files.borrow().keys() {
            let Some(first) = path.strip_prefix(folder).ok().and_then(|rest| rest.components().next()) else {
                continue;
            };
            let item = Item { path: folder.join(first), is_folder: folder.join(first) != *path };
            if !items.contains(&item) {
                items.push(item);
            }
        }
        sort(&mut items);
        let gone = self.fails.get() || items.is_empty();
        let answer = if gone { Err(format!("{} cannot be read", folder.display())) } else { Ok(items) };
        Box::pin(async { answer })
    }
    fn pick(&self) -> Task<Option<PathBuf>> {
        let picked = self.picks.borrow().clone();
        Box::pin(async { picked })
    }
    fn file(&self, path: &Path) -> Rc<dyn Files> {
        self.files.borrow().get(path).cloned().unwrap_or_else(|| Rc::new(FakeFiles::holding(&name(path), "")))
    }
    fn recent(&self) -> Vec<PathBuf> {
        self.recent.borrow().clone()
    }
    fn remember(&self, recent: &[PathBuf]) {
        self.recent.replace(recent.to_vec());
    }
}

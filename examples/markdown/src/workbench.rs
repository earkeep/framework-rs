//! The windows, and the folders that were open before.

use std::path::{Path, PathBuf};

use earkeep_framework::{prelude::*, shell::Windows};

use crate::folders::{Folders, name};

/// What a window shows.
#[derive(Clone, Debug)]
pub enum Place {
    /// The recent folders, and a button for another one.
    Welcome,
    /// A folder, and the file in it that is open first.
    Folder { path: PathBuf, file: Option<PathBuf> },
}
/// There is one window for a folder, whatever file is open in it.
impl PartialEq for Place {
    fn eq(&self, other: &Self) -> bool {
        self.folder() == other.folder()
    }
}
impl Place {
    fn folder(&self) -> Option<&Path> {
        match self {
            Place::Welcome => None,
            Place::Folder { path, .. } => Some(path),
        }
    }
    pub fn title(&self) -> String {
        self.folder().map_or_else(|| "Markdown".to_owned(), name)
    }
}

const REMEMBERED: usize = 10;

/// All windows share it.
pub struct Workbench {
    pub windows: Windows<Place>,
    pub recent: Value<Vec<PathBuf>>,
    folders: Rc<dyn Folders>,
    life: Life,
}
#[service]
impl Workbench {
    pub fn new(folders: Rc<dyn Folders>) -> Self {
        let (windows, life) = (Windows::<Place>::new([]), Life::new());
        let (now, then) = (windows.clone(), windows.clone());
        // The app would end with its last window. After a folder there is the welcome first.
        life.watch(
            move || now.all(),
            move |now, before| {
                if now.is_empty() && before.iter().any(|p| p.folder().is_some()) {
                    then.open(Place::Welcome);
                }
            },
        );
        Self { windows, recent: Value::new(folders.recent()), folders, life }
    }
}
impl Workbench {
    pub fn welcome(&self) {
        self.windows.open(Place::Welcome);
    }
    /// Opens a window for the folder, or shows the one it has.
    pub fn open(&self, path: PathBuf, file: Option<PathBuf>) {
        self.recent.update(|all| {
            all.retain(|p| *p != path);
            all.insert(0, path.clone());
            all.truncate(REMEMBERED);
        });
        self.folders.remember(&self.recent.get());
        self.windows.open(Place::Folder { path, file });
        self.windows.close(&Place::Welcome);
    }
    /// Asks for a folder and opens it.
    pub fn pick(self: &Rc<Self>) {
        let this = self.clone();
        self.life.spawn(async move {
            if let Some(path) = this.folders.pick().await {
                this.open(path, None);
            }
        });
    }
}

//! What the gallery remembers from one run to the next, so that it opens where it was left after
//! every rebuild.
use std::{cell::RefCell, collections::BTreeMap, fs, path::PathBuf};

use earkeep_framework::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    camera::Camera,
    comments::Folder,
    vm::{Look, Platform, Target, TextSize},
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Picks {
    /// The canvas on show, if it is not the index.
    pub canvas: Option<String>,
    pub look: Look,
    pub kit: Option<String>,
    pub target: Option<Target>,
    /// Whose controls there are on each target, if any.
    pub desktop: Option<Platform>,
    pub phone: Option<Platform>,
    pub text: TextSize,
    pub cameras: BTreeMap<String, Camera>,
}
impl Default for Picks {
    fn default() -> Self {
        Self {
            canvas: None,
            look: Look::default(),
            kit: None,
            target: None,
            desktop: Some(Platform::first_of(Target::Desktop)),
            phone: Some(Platform::first_of(Target::Phone)),
            text: TextSize::default(),
            cameras: BTreeMap::new(),
        }
    }
}

pub trait Memory {
    fn read(&self) -> Picks;
    fn write(&self, picks: &Picks);
}

pub fn remember(memory: &dyn Memory, change: impl FnOnce(&mut Picks)) {
    let old = memory.read();
    let mut new = old.clone();
    change(&mut new);
    if new != old {
        memory.write(&new);
    }
}

/// A file beside the comments, one for each program.
pub struct PicksFile {
    path: PathBuf,
    picks: RefCell<Picks>,
}
impl PicksFile {
    pub fn of_project() -> Self {
        let program = std::env::current_exe().ok().and_then(|p| Some(p.file_stem()?.to_string_lossy().into_owned()));
        let name = format!("{}.json", program.as_deref().unwrap_or("gallery"));
        Self::at(Folder::of_project().path().with_file_name("picks").join(name))
    }
    pub fn at(path: PathBuf) -> Self {
        let text = fs::read_to_string(&path).unwrap_or_default();
        Self { picks: RefCell::new(serde_json::from_str(&text).unwrap_or_default()), path }
    }
}
impl Memory for PicksFile {
    fn read(&self) -> Picks {
        self.picks.borrow().clone()
    }
    /// If it cannot be written, what was picked holds until the gallery closes.
    fn write(&self, picks: &Picks) {
        self.picks.replace(picks.clone());
        let write = || {
            fs::create_dir_all(self.path.parent()?).ok()?;
            fs::write(&self.path, serde_json::to_string_pretty(picks).ok()?).ok()
        };
        let _ = write();
    }
}

/// Forgets it all when the program ends, for tests.
#[derive(Default)]
pub struct Forgetful(RefCell<Picks>);
#[service]
impl Forgetful {
    pub fn new() -> Self {
        Self::default()
    }
}
impl Memory for Forgetful {
    fn read(&self) -> Picks {
        self.0.borrow().clone()
    }
    fn write(&self, picks: &Picks) {
        self.0.replace(picks.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_gives_back_what_was_picked() {
        let folder = std::env::temp_dir().join(format!("gallery-picks-{}", crate::comments::stamp().0));
        let path = folder.join("app.json");
        let file = PicksFile::at(path.clone());
        assert_eq!(file.read(), Picks::default());
        remember(&file, |p| {
            p.canvas = Some("App".into());
            p.cameras.insert("App".into(), Camera { x: 1.5, y: -2.0, scale: 0.4 });
        });
        assert_eq!(PicksFile::at(path.clone()).read(), file.read());
        fs::write(&path, "not json").unwrap();
        assert_eq!(PicksFile::at(path).read(), Picks::default());
        fs::remove_dir_all(folder).unwrap();
    }
}

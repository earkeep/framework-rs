use std::{cell::RefCell, fs, path::PathBuf};

use earkeep_framework::{lifecycle::background, prelude::*};
use serde::{Deserialize, Serialize};

/// A todo as it is saved.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    pub title: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub done: bool,
}

/// Where the todos are kept.
pub trait Storage {
    fn load(&self) -> Task<Result<Vec<Saved>, String>>;
    fn save(&self, todos: Vec<Saved>) -> Task<Result<(), String>>;
}

/// A JSON file.
pub struct FileStorage {
    path: PathBuf,
}
impl FileStorage {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
    /// `~/.earkeep-todos.json`, or the file that `TODOS_FILE` names.
    pub fn in_home() -> Self {
        let named = std::env::var_os("TODOS_FILE").map(PathBuf::from);
        Self::new(named.unwrap_or_else(|| std::env::home_dir().unwrap_or_default().join(".earkeep-todos.json")))
    }
}
impl Storage for FileStorage {
    fn load(&self) -> Task<Result<Vec<Saved>, String>> {
        let path = self.path.clone();
        Box::pin(background(move || match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| format!("{} is damaged: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
            Err(e) => Err(format!("{} cannot be read: {e}", path.display())),
        }))
    }
    fn save(&self, todos: Vec<Saved>) -> Task<Result<(), String>> {
        let path = self.path.clone();
        Box::pin(background(move || {
            // Written beside it and then moved, so that a crash leaves the old file whole.
            let new = path.with_extension("json.new");
            let text = serde_json::to_vec_pretty(&todos).map_err(|e| e.to_string())?;
            fs::write(&new, text)
                .and_then(|()| fs::rename(&new, &path))
                .map_err(|e| format!("{} cannot be written: {e}", path.display()))
        }))
    }
}

/// Keeps them in memory, for stories and tests.
#[derive(Default)]
pub struct FakeStorage {
    pub todos: RefCell<Vec<Saved>>,
    pub saves: std::cell::Cell<u32>,
    pub fails: std::cell::Cell<bool>,
}
#[service]
impl FakeStorage {
    pub fn new() -> Self {
        let todo = |title: &str, done| Saved { title: title.into(), done, notes: String::new() };
        let todos = vec![todo("Buy milk", false), todo("Water the plants", true), todo("Write to Alex", false)];
        Self { todos: RefCell::new(todos), ..Self::default() }
    }
}
impl Storage for FakeStorage {
    fn load(&self) -> Task<Result<Vec<Saved>, String>> {
        let result = if self.fails.get() { Err("the disk is gone".into()) } else { Ok(self.todos.borrow().clone()) };
        Box::pin(async { result })
    }
    fn save(&self, todos: Vec<Saved>) -> Task<Result<(), String>> {
        self.saves.set(self.saves.get() + 1);
        *self.todos.borrow_mut() = todos;
        Box::pin(async { Ok(()) })
    }
}

//! Takes files and folders away, on a thread of its own.
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

use crate::disk::facts;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// Where one can take it out again. It takes its space until the Trash is emptied.
    Trash,
    ForGood,
}

/// Goes on in another thread, one after the other.
#[derive(Default)]
pub struct Removal {
    /// Of those that are done, in the order they were given: why it is still there, if it is.
    results: Mutex<Vec<Result<(), String>>>,
}
impl Removal {
    pub fn results(&self) -> Vec<Result<(), String>> {
        self.results.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
    pub fn add(&self, result: Result<(), String>) {
        self.results.lock().unwrap_or_else(PoisonError::into_inner).push(result);
    }
}

/// Removes nothing if it finds a reason not to.
pub fn remove(path: &Path, how: How) -> Result<(), String> {
    let words = |error: io::Error| match error.kind() {
        io::ErrorKind::NotFound => "it is not there any more".into(),
        io::ErrorKind::PermissionDenied => "it may not be removed".into(),
        _ => error.to_string(),
    };
    let about = fs::symlink_metadata(path).map_err(words)?;
    // Without knowing where it is, nobody can say that it is safe.
    let home = std::env::home_dir().and_then(|home| home.canonicalize().ok());
    if home.ok_or("your home folder was not found").map(|home| is_in(&home, &about))? {
        return Err("your home folder is in it".into());
    }
    may_go(path, facts::device(&about))?;
    match how {
        How::Trash => to_trash(path),
        How::ForGood if about.is_dir() => fs::remove_dir_all(path).map_err(words),
        How::ForGood => fs::remove_file(path).map_err(words),
    }
}

/// By what the folders are and not by their names: the home folder has another one when the whole disk of a Mac is looked at.
fn is_in(home: &Path, folder: &fs::Metadata) -> bool {
    home.ancestors().any(|above| fs::metadata(above).is_ok_and(|above| facts::same(&above, folder)))
}

/// Looks for what the scan leaves out, and would be gone too: other disks, and what is only in the cloud.
fn may_go(path: &Path, device: u64) -> Result<(), String> {
    let mut waiting: Vec<PathBuf> = vec![path.to_owned()];
    while let Some(path) = waiting.pop() {
        let unread = |_| format!("{} could not be read", path.display());
        let about = fs::symlink_metadata(&path).map_err(unread)?;
        if facts::is_elsewhere(&about) {
            return Err(format!("{} is only in the cloud", path.display()));
        }
        if about.is_dir() {
            if facts::device(&about) != device {
                return Err(format!("{} is another disk", path.display()));
            }
            for entry in fs::read_dir(&path).map_err(unread)? {
                waiting.push(entry.map_err(unread)?.path());
            }
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn to_trash(path: &Path) -> Result<(), String> {
    use objc2_foundation::{NSFileManager, NSString, NSURL};

    let text = path.to_str().ok_or("its name cannot be read")?;
    objc2::rc::autoreleasepool(|_| {
        let url = NSURL::fileURLWithPath(&NSString::from_str(text));
        let files = NSFileManager::defaultManager();
        files.trashItemAtURL_resultingItemURL_error(&url, None).map_err(|e| e.localizedDescription().to_string())
    })
}
#[cfg(all(unix, not(target_os = "macos")))]
fn to_trash(path: &Path) -> Result<(), String> {
    let done = std::process::Command::new("gio").arg("trash").arg("--").arg(path).output();
    match done.map_err(|_| "there is no gio, which knows the Trash")? {
        done if done.status.success() => Ok(()),
        done => Err(String::from_utf8_lossy(&done.stderr).trim().to_owned()),
    }
}
#[cfg(not(unix))]
fn to_trash(_: &Path) -> Result<(), String> {
    Err("this app does not know the Trash of this system".into())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn knows_what_the_home_folder_is_in() {
        let folder = std::env::temp_dir().join(format!("disks-home-{}", std::process::id()));
        let home = folder.join("users/sam");
        fs::create_dir_all(home.join("films")).unwrap();
        fs::create_dir_all(folder.join("users/kim")).unwrap();
        std::os::unix::fs::symlink(folder.join("users"), folder.join("other")).unwrap();
        let is = |path: &str| is_in(&home, &fs::metadata(folder.join(path)).unwrap());
        let found = ["", "users", "users/sam", "other", "other/sam", "users/kim", "users/sam/films"].map(is);
        fs::remove_dir_all(&folder).unwrap();
        assert_eq!(found, [true, true, true, true, true, false, false]);
        assert!(is_in(&home, &fs::metadata("/").unwrap()));
    }
}

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
    process::Command,
};

use earkeep_framework::{lifecycle::background, prelude::*, scene::Picture};

use crate::md::{flush::Answer, source::normalize};

/// A file as it was read. The hash says later whether it is still the same.
#[derive(Clone, Debug, PartialEq)]
pub struct Read {
    pub text: String,
    pub hash: String,
}
impl Read {
    pub fn of(text: &str) -> Self {
        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        Self { text: normalize(text), hash: format!("{:016x}", hasher.finish()) }
    }
}

/// The file being edited, and what else the editor needs from the system.
pub trait Files {
    fn name(&self) -> String;
    fn read(&self) -> Task<Result<Read, String>>;
    /// Writes if the file still has this hash. At once: a note is small, and the caret must not
    /// move on while it is written.
    fn write(&self, text: &str, hash: &str) -> Result<Answer, String>;
    /// A picture that a path in the text means.
    fn image(&self, path: &str) -> Option<Picture>;
    /// Asks for a picture and returns its path as the text should have it.
    fn pick_image(&self) -> Task<Option<String>>;
    fn open(&self, url: &str);
}

/// Whether a picture is on this computer. Anything else is never fetched: whoever writes the text
/// could put what they have read into the address. Windows would ask a server even for `//` and `\\`.
pub fn is_local(path: &str) -> bool {
    let is_slash = |c: char| c == '/' || c == '\\';
    let scheme = path.split_once(':').is_some_and(|(s, _)| {
        s.starts_with(|c: char| c.is_ascii_alphabetic())
            && s.chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
    });
    !scheme && path.chars().take_while(|c| is_slash(*c)).count() < 2
}
/// Where a link leads. One with no scheme is opened over https.
pub fn address(url: &str) -> String {
    if url.starts_with("//") { format!("https:{url}") } else { url.to_owned() }
}

pub struct Disk {
    path: PathBuf,
}
impl Disk {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

fn read(path: &Path) -> Result<Read, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Read::of(&text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Read::of("")),
        Err(e) => Err(format!("{} cannot be read: {e}", path.display())),
    }
}

impl Files for Disk {
    fn name(&self) -> String {
        self.path.file_name().unwrap_or(self.path.as_os_str()).to_string_lossy().into_owned()
    }
    fn read(&self) -> Task<Result<Read, String>> {
        let path = self.path.clone();
        Box::pin(background(move || read(&path)))
    }
    fn write(&self, text: &str, hash: &str) -> Result<Answer, String> {
        let now = read(&self.path)?;
        if now.hash != hash {
            return Ok(Answer::Conflict { text: now.text, hash: now.hash });
        }
        // Through a link to the file itself, which moving another file there would replace.
        let path = fs::canonicalize(&self.path).unwrap_or_else(|_| self.path.clone());
        let mut new = path.clone().into_os_string();
        new.push(".new");
        // Written beside it and then moved, so that a crash leaves the old file whole.
        let write = || {
            fs::write(&new, text)?;
            if let Ok(old) = fs::metadata(&path) {
                fs::set_permissions(&new, old.permissions())?;
            }
            fs::rename(&new, &path)
        };
        write().map_err(|e| format!("{} cannot be written: {e}", path.display()))?;
        Ok(Answer::Written { hash: Read::of(text).hash })
    }
    fn image(&self, path: &str) -> Option<Picture> {
        if !is_local(path) {
            return None;
        }
        Picture::from_bytes(&fs::read(self.path.parent()?.join(path)).ok()?).ok()
    }
    fn pick_image(&self) -> Task<Option<String>> {
        let folder = fs::canonicalize(&self.path).ok().and_then(|p| p.parent().map(Path::to_owned));
        Box::pin(background(move || {
            let ask = "POSIX path of (choose file of type {\"public.png\"})";
            let answer = Command::new("osascript").args(["-e", ask]).output().ok().filter(|o| o.status.success())?;
            let path = PathBuf::from(String::from_utf8(answer.stdout).ok()?.trim_end());
            let inside = folder.and_then(|f| path.strip_prefix(f).ok().map(Path::to_owned));
            Some(inside.unwrap_or(path).to_string_lossy().into_owned())
        }))
    }
    fn open(&self, url: &str) {
        // Only what leads to a page or a letter. A file could be a program.
        if ["https://", "http://", "mailto:"].iter().any(|s| url.starts_with(s)) {
            let opener = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
            if let Err(e) = Command::new(opener).arg(url).spawn() {
                eprintln!("{url} cannot be opened: {e}");
            }
        }
    }
}

/// A file in memory, for stories and tests.
pub struct FakeFiles {
    pub name: String,
    pub text: RefCell<String>,
    pub writes: RefCell<Vec<String>>,
    pub fails: Cell<bool>,
    pub images: RefCell<HashMap<String, Picture>>,
    /// The pictures that were read.
    pub asked: RefCell<Vec<String>>,
    pub picks: RefCell<Option<String>>,
    pub opened: RefCell<Vec<String>>,
}

thread_local! {
    /// What the next one holds.
    static NEXT: RefCell<Option<String>> = const { RefCell::new(None) };
}

#[service]
impl FakeFiles {
    #[allow(clippy::new_without_default, reason = "the container makes it")]
    pub fn new() -> Self {
        Self::holding("note.md", &NEXT.take().unwrap_or_else(|| include_str!("../sample.md").to_owned()))
    }
}
impl FakeFiles {
    pub fn holding(name: &str, text: &str) -> Self {
        Self {
            name: name.to_owned(),
            text: RefCell::new(text.to_owned()),
            writes: RefCell::default(),
            fails: Cell::default(),
            images: RefCell::default(),
            picks: RefCell::default(),
            asked: RefCell::default(),
            opened: RefCell::default(),
        }
    }
    /// Call it before the app is made.
    pub fn next_holds(text: &str) {
        NEXT.set(Some(text.to_owned()));
    }
}
impl Files for FakeFiles {
    fn name(&self) -> String {
        self.name.clone()
    }
    fn read(&self) -> Task<Result<Read, String>> {
        let read = Read::of(&self.text.borrow());
        Box::pin(async { Ok(read) })
    }
    fn write(&self, text: &str, hash: &str) -> Result<Answer, String> {
        if self.fails.get() {
            return Err("the disk is full".to_owned());
        }
        let now = Read::of(&self.text.borrow());
        if now.hash != hash {
            return Ok(Answer::Conflict { text: now.text, hash: now.hash });
        }
        self.text.replace(text.to_owned());
        self.writes.borrow_mut().push(text.to_owned());
        Ok(Answer::Written { hash: Read::of(text).hash })
    }
    fn image(&self, path: &str) -> Option<Picture> {
        self.asked.borrow_mut().push(path.to_owned());
        self.images.borrow().get(path).cloned()
    }
    fn pick_image(&self) -> Task<Option<String>> {
        let picked = self.picks.borrow().clone();
        Box::pin(async { picked })
    }
    fn open(&self, url: &str) {
        self.opened.borrow_mut().push(url.to_owned());
    }
}

//! Comments on elements of stories, for whoever changes the code next: a person or an agent.
//!
//! Each is a markdown file in `.gallery/annotations`, as in Earkeep's gallery. A file is an open
//! comment, and deleting it resolves the comment. What the gallery needs to show it again is in
//! an HTML comment at the top of the file, as JSON.

use std::{
    cell::RefCell,
    fmt::Write as _,
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use earkeep_framework::{
    prelude::*,
    scene::{Point, Rect},
    stories,
    tree::{NodeId, Tag, Tree},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    pub id: String,
    /// The comments of a group are numbered in this order.
    pub created_at: String,
    /// May be empty if `proposed_text` says it all.
    pub comment: String,
    /// What the element should say instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposed_text: Option<String>,
    /// The title of the group of stories.
    pub canvas: String,
    /// The name of the story's function.
    pub story: String,
    /// The file the story is in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Where it was left in the story, for when the element is gone.
    pub point: Spot,
    pub target: Target,
    /// `dark`, `narrow`, and `macOS` or `Windows` in a whole window.
    pub shown_as: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Target {
    /// Which child to take, from the story's root down to the element.
    pub locator: Vec<usize>,
    /// The place in the element, as parts of its size.
    pub offset: Spot,
    /// `button "Save"`
    pub element: String,
    /// The views around it, the innermost first.
    pub components: Vec<String>,
    /// The elements around it, the outermost first.
    pub path: String,
    /// Where it is written: `src/page.rs:120`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// `text` is one piece of text that can be replaced, and not that of many elements.
    #[serde(default)]
    pub copy: bool,
}

const MAX_PATH: usize = 8;
const MAX_TEXT: usize = 2000;

impl Target {
    /// Describes an element of a story. `p` is in the story's window.
    pub fn of(tree: &Tree, id: NodeId, p: Point) -> Self {
        let mut around: Vec<NodeId> = std::iter::successors(Some(id), |id| tree.parent(*id)).collect();
        // The root is the window.
        around.pop();
        let mut components: Vec<String> = vec![];
        for view in around.iter().map(|id| short(tree.origin(*id).view)) {
            if !view.is_empty() && components.last() != Some(&view) {
                components.push(view);
            }
        }
        let steps = around.iter().rev().map(|id| {
            let siblings = tree.parent(*id).map(|p| tree.children(p)).unwrap_or_default();
            siblings.iter().position(|c| c == id).unwrap_or(0)
        });
        let path: Vec<String> = around.iter().take(MAX_PATH).rev().map(|id| describe(tree, *id)).collect();
        let bounds = tree.bounds(id).unwrap_or_default();
        let part = |at: f32, size: f32| if size > 0.0 { at / size } else { 0.0 };
        let text = tree.text_of(id).split_whitespace().collect::<Vec<_>>().join(" ");
        let children = tree.children(id);
        let is_one = match &children[..] {
            [only] => matches!(tree.tag(*only), Tag::Chars | Tag::Text | Tag::Span) && tree.children(*only).len() <= 1,
            all => all.iter().all(|c| tree.tag(*c) == Tag::Chars),
        };
        let is_long = text.chars().count() > MAX_TEXT;
        Self {
            locator: steps.collect(),
            offset: Spot { x: part(p.x - bounds.x, bounds.w), y: part(p.y - bounds.y, bounds.h) },
            element: describe(tree, id),
            components,
            path: path.join(" > "),
            source: tree.origin(id).place.map(|(file, line)| format!("{file}:{line}")),
            copy: !text.is_empty() && !is_long && is_one,
            text: (!text.is_empty()).then(|| text.chars().take(MAX_TEXT).collect()),
        }
    }

    /// The element as it is now, if it is still there.
    pub fn find(&self, tree: &Tree) -> Option<NodeId> {
        self.locator.iter().try_fold(tree.root(), |id, i| tree.children(id).get(*i).copied())
    }

    /// `Toolbar › button "Bold"`
    pub fn name(&self) -> String {
        match self.components.first() {
            Some(view) => format!("{view} › {}", self.element),
            None => self.element.clone(),
        }
    }
}

/// `app::page::Row<u32>` is `Row`.
fn short(path: &str) -> String {
    let path = path.split('<').next().unwrap_or_default();
    path.rsplit("::").next().unwrap_or_default().to_owned()
}
fn describe(tree: &Tree, id: NodeId) -> String {
    let tag = format!("{:?}", tree.tag(id)).to_lowercase();
    match tree.label_of(id) {
        Some(label) => format!("{tag} \"{}\"", &*label),
        None => tag,
    }
}

impl Comment {
    /// Where it is in the story's window now.
    pub fn spot(&self, tree: &Tree) -> Point {
        let drawn = |r: &Rect| r.w > 0.0 || r.h > 0.0;
        match self.target.find(tree).and_then(|id| tree.bounds(id)).filter(drawn) {
            Some(r) => Point::new(r.x + self.target.offset.x * r.w, r.y + self.target.offset.y * r.h),
            None => Point::new(self.point.x, self.point.y),
        }
    }

    pub fn to_file(&self) -> String {
        // `>` is only ever in the strings of JSON. Without it, a comment cannot end the header.
        let header = serde_json::to_string(self).unwrap_or_else(|e| unreachable!("{e}")).replace('>', "\\u003e");
        let (target, mut out) = (&self.target, format!("{OPEN}{header}{CLOSE}\n\n"));
        let _ = writeln!(out, "## `{}`\n", target.name());
        let _ = writeln!(out, "**Group:** {}", self.canvas);
        let place = self.file.as_ref().map(|f| format!(" in `{f}`")).unwrap_or_default();
        let _ = writeln!(out, "**Story:** `{}`{place}", self.story);
        if !self.shown_as.is_empty() {
            let _ = writeln!(out, "**Shown as:** {}", self.shown_as.join(", "));
        }
        if !target.components.is_empty() {
            let _ = writeln!(out, "**View:** `{}`", target.components.join("` in `"));
        }
        if let Some(source) = &target.source {
            let _ = writeln!(out, "**Source:** `{source}`");
        }
        let _ = writeln!(out, "**Path:** `{}`", target.path);
        if let Some(text) = &target.text {
            let _ = writeln!(out, "**Text:** \"{text}\"");
        }
        if let Some(text) = &self.proposed_text {
            let _ = writeln!(out, "**Proposed text:** \"{text}\"");
        }
        let only_text = self.comment.is_empty() && self.proposed_text.is_some();
        let says = if only_text { "Replace the text with the proposed text." } else { &self.comment };
        let _ = writeln!(out, "\n**Feedback:**\n\n{says}\n\nDelete this file once it is done.");
        out
    }
    pub fn from_file(text: &str) -> Option<Self> {
        let header = text.strip_prefix(OPEN)?.split_once(CLOSE)?.0;
        serde_json::from_str(header).ok()
    }
}
const OPEN: &str = "<!-- gallery:annotation\n";
const CLOSE: &str = "\n-->";

/// Where the comments are kept.
pub trait CommentStore {
    fn list(&self) -> Vec<Comment>;
    fn save(&self, comment: &Comment) -> Result<(), String>;
    fn remove(&self, id: &str) -> Result<(), String>;
}

/// A folder with a file for each.
pub struct Folder(PathBuf);

impl Folder {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }
    /// `GALLERY_COMMENTS`, or `.gallery/annotations` in the workspace that the stories are from.
    pub fn of_project() -> Self {
        if let Some(path) = std::env::var_os("GALLERY_COMMENTS") {
            return Self::new(path);
        }
        let here = std::env::current_dir().unwrap_or_default();
        let story = stories::all().first().and_then(|g| g.stories.first().map(|s| s.file));
        let holds = |dir: &&Path| story.is_some_and(|file| dir.join(file).is_file());
        let root = here.ancestors().find(holds).unwrap_or(&here);
        Self::new(root.join(".gallery/annotations"))
    }
    pub fn path(&self) -> &Path {
        &self.0
    }
    fn file(&self, id: &str) -> PathBuf {
        let safe = |c: char| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' };
        self.0.join(format!("{}.md", id.chars().map(safe).collect::<String>()))
    }
}

impl CommentStore for Folder {
    fn list(&self) -> Vec<Comment> {
        let Ok(files) = fs::read_dir(&self.0) else { return vec![] };
        let files = files.flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "md"));
        files.filter_map(|p| Comment::from_file(&fs::read_to_string(p).ok()?)).collect()
    }
    fn save(&self, comment: &Comment) -> Result<(), String> {
        let path = self.file(&comment.id);
        let write = || {
            fs::create_dir_all(&self.0)?;
            // Nobody may find half a file.
            let new = path.with_extension("new");
            fs::write(&new, comment.to_file())?;
            fs::rename(new, &path)
        };
        write().map_err(|e: io::Error| format!("Not saved: {} cannot be written: {e}", path.display()))
    }
    fn remove(&self, id: &str) -> Result<(), String> {
        let path = self.file(id);
        match fs::remove_file(&path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(format!("{} cannot be deleted: {e}", path.display())),
            _ => Ok(()),
        }
    }
}

/// Comments that are gone with the program, for tests.
#[derive(Default)]
pub struct InMemory(pub RefCell<Vec<Comment>>);

#[service]
impl InMemory {
    pub fn new() -> Self {
        Self::default()
    }
}
impl CommentStore for InMemory {
    fn list(&self) -> Vec<Comment> {
        self.0.borrow().clone()
    }
    fn save(&self, comment: &Comment) -> Result<(), String> {
        self.remove(&comment.id)?;
        self.0.borrow_mut().push(comment.clone());
        Ok(())
    }
    fn remove(&self, id: &str) -> Result<(), String> {
        self.0.borrow_mut().retain(|c| c.id != id);
        Ok(())
    }
}

/// An id, and now as `2026-12-01T09:30:00.123Z`.
pub fn stamp() -> (String, String) {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let (seconds, rest) = (now.as_secs(), now.as_secs() % 86_400);
    // Days since March of the year 0, so that a leap day is the last of its year.
    let z = seconds / 86_400 + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (month, day) = (if mp < 10 { mp + 3 } else { mp - 9 }, doy - (153 * mp + 2) / 5 + 1);
    let year = yoe + era * 400 + u64::from(month <= 2);
    let (h, m, s) = (rest / 3600, rest / 60 % 60, rest % 60);
    let at = format!("{year:04}-{month:02}-{day:02}T{h:02}:{m:02}:{s:02}.{:03}Z", now.subsec_millis());
    (format!("{:x}", now.as_nanos()), at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_read_as_it_was_written() {
        let folder = std::env::temp_dir().join(format!("gallery-{}", stamp().0));
        let store = Folder::new(&folder);
        assert!(store.list().is_empty());
        let comment = Comment {
            id: "../a".into(),
            comment: "Not --> an end.\n\nTwo lines.".into(),
            canvas: "Components/Todo".into(),
            target: Target { element: "button \"Save\"".into(), ..Target::default() },
            ..Comment::default()
        };
        store.save(&comment).unwrap();
        assert!(folder.join("___a.md").is_file(), "it stays in the folder");
        assert_eq!(store.list(), std::slice::from_ref(&comment));
        assert!(comment.to_file().contains("**Feedback:**\n\nNot --> an end.\n\nTwo lines.\n"));
        store.remove(&comment.id).unwrap();
        store.remove(&comment.id).unwrap();
        assert!(store.list().is_empty());
        fs::remove_dir(folder).unwrap();
    }
}

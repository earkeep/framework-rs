//! The editor without its window: a document, a caret, and what the keys do to them.
//!
//! What is typed changes the tree in place. Everything that changes the structure (formats, kinds
//! of blocks, joining and splitting) is a rewrite of the source, which is then read again; the
//! selection survives that as marks in the text. A second after the last change the file is
//! written: suggestions get their ids then, and the document is read anew from what was written.

mod caret;
mod draw;
mod ghosts;
mod notes;
mod place;
pub mod rail;
mod rewrite;
mod slash;
mod typing;

use std::collections::HashSet;

pub use caret::{Geometry, Vertical};
pub use draw::{Cell, Marker, Nest, Piece, Row, RowKind, TextKind, TextRow};
pub use notes::{Composer, Note, Reply, WhyNot};
pub use place::{Look, Pos, Selection, Step as Stride, index_of, lines};
pub use slash::Slash;

use crate::md::{
    Doc, Id, Kind,
    commit::{commit_provisional, has_provisional, inline_ids, prune},
    edit,
    endmatter::{self, Endmatter, Found},
    flush::{Answer, Outcome, flush},
    format::{Inline, takes_no_caret},
    frontmatter::{self, Field, Frontmatter},
    history::{History, Made, Step},
    node::ROOT,
    opened::{self, is_blank, is_opened, keep_final_spaces},
    parse,
    print::collect_edits,
    splice::{self, Edit, diff},
};
use place::{at_index, follow, line_of, ordered};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Mode {
    /// Reading. Only the boxes of tasks can be ticked.
    View,
    /// What is typed and deleted becomes a suggestion.
    #[default]
    Suggest,
    /// What is typed goes straight into the text.
    Edit,
}

/// Who writes, and when.
#[derive(Clone)]
pub struct Author {
    pub name: String,
    pub now: fn() -> String,
}

#[derive(Clone)]
pub struct Editor {
    doc: Doc,
    mode: Mode,
    author: Author,
    selection: Option<Selection>,
    /// A rule, table or picture that is held as a whole. There is no caret then.
    whole: Option<Id>,

    /// The text that the document was read from, and what the file holds. They differ after undo.
    base: String,
    disk: String,
    hash: String,
    front: Option<Frontmatter>,
    /// Properties changed and not written yet.
    fields: Vec<(String, String)>,
    metadata: Endmatter,
    metadata_ok: bool,
    entries_changed: bool,
    /// The ids in the text when it was read.
    seen: HashSet<String>,
    history: History,
    /// Someone else changed the words that a change was about.
    conflict: bool,
    waits: bool,

    slash: Option<Slash>,
    slash_dismissed: bool,
    typed_slash: Option<Pos>,
    /// A format picked for the words typed next, at this place.
    pending: Option<(Option<Inline>, usize)>,
    /// The marker that just became a list, which Backspace makes a marker again.
    listed: Option<(String, usize)>,

    composer: Option<Composer>,
    editing: Option<usize>,
    replying: Option<usize>,
}

impl Editor {
    pub fn new(text: &str, hash: &str, mode: Mode, author: Author) -> Self {
        let step = Step { text: text.into(), caret: None, line: None, block: None };
        let mut editor = Self {
            doc: Doc::new(""),
            mode,
            author,
            selection: None,
            whole: None,
            base: String::new(),
            disk: String::new(),
            hash: String::new(),
            front: None,
            fields: vec![],
            metadata: Endmatter::default(),
            metadata_ok: true,
            entries_changed: false,
            seen: HashSet::new(),
            history: History::new(step),
            conflict: false,
            waits: false,
            slash: None,
            slash_dismissed: false,
            typed_slash: None,
            pending: None,
            listed: None,
            composer: None,
            editing: None,
            replying: None,
        };
        editor.adopt_file(text.to_owned(), hash.to_owned());
        editor.doc = editor.read();
        editor
    }

    pub fn doc(&self) -> &Doc {
        &self.doc
    }
    pub fn mode(&self) -> Mode {
        self.mode
    }
    /// Write what waits first, so that a suggestion is not taken for an edit.
    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        if mode == Mode::View {
            self.close_notes();
            self.whole = None;
        }
        self.update_slash();
    }
    pub fn selection(&self) -> Option<Selection> {
        self.selection
    }
    /// What the file holds, as far as is known.
    pub fn on_disk(&self) -> (&str, &str) {
        (&self.disk, &self.hash)
    }
    /// Whether there is something that [`Editor::commit`] has to write.
    pub fn waits(&self) -> bool {
        self.waits
    }
    /// The menu of `/` is open. Writing now would end it.
    pub fn is_picking(&self) -> bool {
        self.slash.is_some()
    }
    /// Whether what the file ends with could be read, without which nothing may be changed.
    pub fn can_change(&self) -> bool {
        self.metadata_ok
    }
    /// What to tell above the text.
    pub fn problem(&self) -> Option<&'static str> {
        if !self.metadata_ok {
            Some("The comments and suggestions at the end of this file can't be read, so nothing can be changed here.")
        } else if self.conflict {
            Some(
                "The file changed while you were writing, and the words you changed are gone. Your change was left out.",
            )
        } else {
            None
        }
    }

    // Reading.

    fn adopt_file(&mut self, text: String, hash: String) {
        self.disk = text.clone();
        self.hash = hash;
        self.take(text);
    }
    fn take(&mut self, text: String) {
        self.front = frontmatter::find(&text);
        self.fields.clear();
        let found = endmatter::find(&text, self.front_end());
        self.metadata_ok = !matches!(found, Found::Unreadable { .. });
        self.metadata = if let Found::Ok(metadata) = found { metadata } else { Endmatter::default() };
        self.entries_changed = false;
        self.base = text;
    }
    fn front_end(&self) -> usize {
        self.front.as_ref().map_or(0, |f| f.end)
    }
    fn read(&mut self) -> Doc {
        let mut doc = parse(&prose_of(&self.base));
        keep_final_spaces(&mut doc);
        self.seen = inline_ids(&doc);
        doc
    }

    /// The file as someone else left it. Ignored while something is being written here, which
    /// is put into their text when it is saved.
    pub fn refresh(&mut self, text: &str, hash: &str) -> bool {
        if text == self.disk {
            self.hash = hash.to_owned();
            return false;
        }
        let busy = self.is_changed() || self.composer.is_some() || self.editing.is_some() || self.replying.is_some();
        if busy || self.waits || !self.fields.is_empty() || self.base != self.disk {
            return false;
        }
        self.adopt_file(text.to_owned(), hash.to_owned());
        let doc = self.read();
        self.adopt(doc);
        self.conflict = false;
        let step = self.snapshot();
        self.history.reset(step);
        true
    }

    fn is_changed(&self) -> bool {
        has_provisional(&self.doc)
            || self.doc.walk(ROOT).into_iter().any(|id| {
                (is_opened(&self.doc, id) && !is_blank(&self.doc, id))
                    || matches!(self.doc.kind(id), Kind::Text { original: Some(_), .. })
            })
    }

    /// Goes on with a document that was read again, with the caret and the empty blocks where
    /// they were.
    fn adopt(&mut self, doc: Doc) {
        let at = self.selection.map(|s| (follow(&self.doc, &doc, s.anchor), follow(&self.doc, &doc, s.focus)));
        let near = self.follow_caret_block(&doc);
        let is_empty_code = |doc: &Doc, id: Id| matches!(doc.kind(id), Kind::CodeBlock { .. }) && is_blank(doc, id);
        let home = self.selection.and_then(|s| line_of(&self.doc, s.focus.node));
        let line = self.empty_line().filter(|_| home.is_some_and(|home| is_empty_code(&self.doc, home)));
        self.adopt_near(doc, at, near);
        // In a list or a quote as well.
        let line = line.and_then(|at| self.lines_in_file().nth(at)).filter(|id| is_empty_code(&self.doc, *id));
        if let Some(line) = line {
            self.caret_into(line);
        }
    }
    /// `at` is where the selection goes, as [`index_of`] counts.
    fn adopt_at(&mut self, doc: Doc, at: Option<(usize, usize)>) {
        self.adopt_near(doc, at, None);
    }
    /// `near` is where the empty block with the caret belongs among the blocks of `doc`, if it is another one.
    fn adopt_near(&mut self, doc: Doc, at: Option<(usize, usize)>, near: Option<usize>) {
        let mut ghosts = self.ghosts();
        if let (Some(near), Some(ghost)) = (near, ghosts.iter_mut().find(|g| g.caret)) {
            ghost.move_to(near);
        }
        let forward = self.at_line_start();
        let whole = self.whole.take().and_then(|w| self.wholes().iter().position(|id| *id == w));
        let real = self.real_blocks();
        self.doc = doc;
        self.typed_slash = None;
        self.selection = None;
        let exact = self.doc.children(ROOT).len() == real;
        let mut caret_in = None;
        for ghost in ghosts {
            if !exact && !ghost.caret {
                continue;
            }
            let block = self.reopen(&ghost, exact);
            if ghost.caret {
                caret_in = Some(block);
            }
        }
        if let Some(again) = whole.and_then(|i| self.wholes().get(i).copied()) {
            self.whole = Some(again);
        } else if let Some(block) = caret_in {
            if let Some(block) = block {
                self.caret_into(block);
            }
        } else if let Some((anchor, focus)) = at {
            let place = |index, forward| at_index(&self.doc, index, forward);
            self.selection = if anchor == focus {
                place(focus, forward).map(Selection::at)
            } else {
                let backwards = focus < anchor;
                let ends = place(anchor, !backwards).zip(place(focus, backwards));
                ends.map(|(anchor, focus)| Selection { anchor, focus })
            };
        }
    }

    fn wholes(&self) -> Vec<Id> {
        self.doc.children(ROOT).iter().copied().filter(|id| takes_no_caret(&self.doc, *id)).collect()
    }

    // Writing.

    /// The file as it would be written now.
    pub fn text(&self) -> String {
        self.text_of(&self.doc)
    }
    fn text_of(&self, doc: &Doc) -> String {
        let mut edits = collect_edits(doc);
        if self.metadata_ok && self.entries_changed {
            edits.push(self.metadata.edit_after(&self.base, &edits));
        }
        edits.extend(self.front_edit());
        splice::apply(&self.base, &edits).unwrap_or_else(|e| unreachable!("the printer's edits never overlap: {e}"))
    }
    /// The line with the caret among those in the file, if it is empty. No other needs to be named.
    fn empty_line(&self) -> Option<usize> {
        let line = line_of(&self.doc, self.selection.filter(|s| s.is_caret())?.focus.node)?;
        if !is_blank(&self.doc, line) {
            return None;
        }
        self.lines_in_file().position(|id| id == line)
    }
    fn lines_in_file(&self) -> impl Iterator<Item = Id> {
        lines(&self.doc).into_iter().filter(|id| !self.is_gone(*id) && !is_opened(&self.doc, *id))
    }
    fn snapshot(&self) -> Step {
        let caret = self.selection.map(|s| index_of(&self.doc, s.focus));
        let block = self.empty_line();
        Step { text: self.text().into(), caret, line: None, block }
    }
    fn record(&mut self, made: Made, before: Option<usize>) {
        let step = self.snapshot();
        self.history.record(made, before, step);
        self.waits = true;
    }
    fn caret_index(&self) -> Option<usize> {
        self.selection.map(|s| index_of(&self.doc, s.focus))
    }

    fn name_suggestions(&mut self) {
        if has_provisional(&self.doc) {
            let now = (self.author.now)();
            commit_provisional(&mut self.doc, &mut self.metadata, &self.author.name, &now);
            self.entries_changed = true;
        }
    }

    /// Writes what changed. `write` gets the text and the hash of what we think the file holds.
    /// Returns whether it wrote anything.
    pub fn commit(&mut self, write: &mut dyn FnMut(&str, &str) -> Answer) -> bool {
        self.waits = false;
        if !self.metadata_ok {
            return false;
        }
        self.name_suggestions();
        if prune(&self.doc, &mut self.metadata, &self.seen) {
            self.entries_changed = true;
        }
        let mut extra = vec![];
        if self.entries_changed {
            extra.push(self.metadata.edit_after(&self.base, &collect_edits(&self.doc)));
        }
        extra.extend(self.front_edit());
        let done = flush(&self.doc, &self.base, &self.hash, write, &extra, &self.disk)
            .unwrap_or_else(|e| unreachable!("the printer's edits never overlap: {e}"));
        if done.outcome == Outcome::Unchanged {
            self.fields.clear();
            return false;
        }
        self.conflict = done.outcome == Outcome::Conflict;
        self.adopt_file(done.text, done.hash);
        let doc = self.read();
        self.adopt(doc);
        let step = self.snapshot();
        self.history.settle(step);
        self.update_slash();
        done.outcome == Outcome::Written
    }

    pub fn undo(&mut self) {
        if !self.history.can_undo() {
            return;
        }
        self.settle_caret();
        self.drop_opened_line();
        let step = self.history.undo();
        self.restore(step);
    }
    pub fn redo(&mut self) {
        if !self.history.can_redo() {
            return;
        }
        self.settle_caret();
        self.drop_opened_line();
        let step = self.history.redo();
        self.restore(step);
    }
    pub fn can_undo(&self) -> bool {
        self.mode != Mode::View && self.history.can_undo()
    }
    pub fn can_redo(&self) -> bool {
        self.mode != Mode::View && self.history.can_redo()
    }
    /// The line that a step opened goes with it, or it would stay beside those of the next one.
    fn drop_opened_line(&mut self) {
        let line = self.selection.map(|s| self.doc.block_of(s.focus.node)).filter(|_| self.history.opened_line());
        if let Some(line) = line.filter(|line| self.is_gone(*line)) {
            opened::remove(&mut self.doc, line);
            self.selection = None;
        }
    }
    /// What was typed since the last save shows its `#` and `*`, and no longer does when it is read again. So the caret
    /// is at another place there.
    fn settle_caret(&mut self) {
        self.hold_fence();
        if self.is_changed() {
            let mut doc = parse(&prose_of(&self.text()));
            keep_final_spaces(&mut doc);
            self.history.place_caret(self.selection.map(|s| follow(&self.doc, &doc, s.focus)));
        }
    }
    fn restore(&mut self, step: Option<Step>) {
        let Some(step) = step else { return };
        self.close_notes();
        self.take(step.text.to_string());
        let doc = self.read();
        let shown: usize = doc.walk(ROOT).into_iter().map(|id| place::drawn(&doc, id).len()).sum();
        self.adopt_at(doc, step.caret.map(|at| at.min(shown)).map(|at| (at, at)));
        if let Some(block) = step.block.and_then(|at| self.lines_in_file().nth(at)) {
            self.caret_into(block);
        }
        if let Some((at, words)) = step.line {
            let line = match at.in_quote {
                None => Some(opened::paragraph_at(&mut self.doc, at.top)),
                Some(child) => self.doc.children(ROOT).get(at.top).copied().and_then(|quote| {
                    let after = *self.doc.children(quote).get(child.checked_sub(1)?)?;
                    opened::paragraph_in(&mut self.doc, quote, after)
                }),
            };
            if let Some(run) = line.and_then(|line| place::first_text(&self.doc, line)) {
                let _ = edit::insert_text(&mut self.doc, run, 0, &words);
            }
            if let Some(line) = line {
                self.caret_into(line);
            }
        }
        self.waits = true;
        self.update_slash();
    }

    // The properties at the top of the file.

    pub fn fields(&self) -> Vec<(String, Field)> {
        let Some(front) = &self.front else { return vec![] };
        let yaml = self.yaml(front);
        frontmatter::fields(&self.fields.iter().fold(yaml, |yaml, (key, to)| frontmatter::set(&yaml, key, to)))
    }
    fn yaml(&self, front: &Frontmatter) -> String {
        self.base[front.yaml_start..front.yaml_end].to_owned()
    }
    /// Only while editing: a property cannot hold a suggestion.
    pub fn set_field(&mut self, key: &str, to: &str) {
        if self.front.is_none() || self.mode != Mode::Edit || !self.metadata_ok {
            return;
        }
        self.fields.retain(|(k, _)| k != key);
        self.fields.push((key.to_owned(), to.to_owned()));
        self.record(Made::Field, None);
    }
    fn front_edit(&self) -> Option<Edit> {
        let front = self.front.as_ref()?;
        let yaml = self.yaml(front);
        let next = self.fields.iter().fold(yaml.clone(), |yaml, (key, to)| frontmatter::set(&yaml, key, to));
        let edit = (next != yaml).then(|| diff(&yaml, &next, "properties"))?;
        Some(Edit { start: edit.start + front.yaml_start, end: edit.end + front.yaml_start, ..edit })
    }

    /// The words selected, as they are shown.
    pub fn selected_text(&self) -> Option<String> {
        let selection = self.selection.filter(|s| !s.is_caret())?;
        let (from, to) = ordered(&self.doc, selection);
        let mut out = String::new();
        let mut last = None;
        for row in lines(&self.doc) {
            let text = place::text_of(&self.doc, row);
            let at =
                |pos: Pos| (line_of(&self.doc, pos.node) == Some(row)).then(|| place::offset_in_line(&self.doc, pos));
            let start = at(from).flatten().map(|(_, o)| o);
            let end = at(to).flatten().map(|(_, o)| o);
            if start.is_none() && last.is_none() {
                continue;
            }
            if last.is_some() {
                out.push('\n');
            }
            out.push_str(&text[start.unwrap_or(0).min(text.len())..end.unwrap_or(text.len()).min(text.len())]);
            last = Some(row);
            if end.is_some() {
                break;
            }
        }
        (!out.is_empty()).then_some(out)
    }
}

/// The words of a file: up to its metadata, with spaces for its properties, so that every place in
/// them is the same as in the file.
fn prose_of(text: &str) -> String {
    let front = frontmatter::find(text).map_or(0, |f| f.end);
    let end = match endmatter::find(text, front) {
        Found::None => text.len(),
        // The blank line before it stays, or it would underline what is typed there.
        Found::Ok(metadata) if text[..metadata.start].ends_with("\n\n") => metadata.start - 1,
        Found::Ok(metadata) => metadata.start,
        Found::Unreadable { start, .. } => start,
    };
    frontmatter::blanked(&text[..end])
}

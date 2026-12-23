//! The menu of `/`.

use super::{Editor, Mode, Pos, place::to_text, rewrite::Marks};
use crate::md::{
    Id, Kind, Mark, Span,
    format::{insert_after, set_block},
    keys::{self, Reach},
    slash::{Action, Command, matching},
};

#[derive(Clone, Debug, PartialEq)]
pub struct Slash {
    pub query: String,
    pub items: Vec<Command>,
    pub active: usize,
    /// Where the `/` is.
    pub line: Id,
    pub offset: usize,
}

struct Typed {
    query: String,
    line: Id,
    reach: Reach,
}

impl Editor {
    pub fn slash(&self) -> Option<&Slash> {
        self.slash.as_ref()
    }

    /// The `/` before the caret, if the reader has just typed it: one in the file is only a slash.
    fn slash_run(&self) -> Option<Typed> {
        let selection = self.selection.filter(|s| s.is_caret() && self.mode != Mode::View)?;
        let at = to_text(&self.doc, selection.focus)?;
        let line = self.doc.block_of(at.node);
        if matches!(self.doc.kind(line), Kind::CodeBlock { .. }) {
            return None;
        }
        let before = &self.doc.text(at.node)[..at.offset];
        let start = before.rfind('/')?;
        let query = &before[start + 1..];
        if query.contains(char::is_whitespace) {
            return None;
        }
        let typed = self.typed_slash == Some(Pos { node: at.node, offset: start });
        let new = match self.mode {
            Mode::Suggest => {
                let parent = self.doc.parent(at.node).map(|p| self.doc.kind(p));
                parent.is_some_and(|k| k.is_mark(Mark::Ins) && k.tag().is_some_and(|t| t.provisional))
            }
            _ => {
                let untouched = matches!(self.doc.kind(at.node), Kind::Text { original: None, .. });
                self.doc[at.node].span.is_none() || !untouched
            }
        };
        (typed || new).then(|| Typed {
            query: query.to_owned(),
            line,
            reach: Reach { node: at.node, start, end: at.offset },
        })
    }

    pub(super) fn update_slash(&mut self) {
        let Some(found) = self.slash_run() else {
            self.slash_dismissed = false;
            self.slash = None;
            return;
        };
        let items = if self.slash_dismissed { vec![] } else { matching(&found.query, self.mode == Mode::Suggest) };
        if items.is_empty() {
            self.slash = None;
            return;
        }
        let kept = self.slash.as_ref().filter(|s| s.query == found.query).map_or(0, |s| s.active);
        let at = Pos { node: found.reach.node, offset: found.reach.start };
        let offset = super::place::offset_in_line(&self.doc, at).map_or(0, |(_, o)| o);
        let active = kept.min(items.len() - 1);
        self.slash = Some(Slash { query: found.query, items, active, line: found.line, offset });
    }

    pub fn slash_step(&mut self, down: bool) {
        if let Some(slash) = &mut self.slash {
            let count = slash.items.len();
            slash.active = (slash.active + if down { 1 } else { count - 1 }) % count;
        }
    }
    /// Closes the menu and leaves what was typed.
    pub fn slash_dismiss(&mut self) {
        self.slash_dismissed = true;
        self.slash = None;
    }

    fn take_slash(&mut self) -> bool {
        let Some(found) = self.slash_run() else { return false };
        let press = match self.mode {
            Mode::Edit => keys::erase_direct(&mut self.doc, found.reach),
            _ => keys::erase(&mut self.doc, found.reach, false),
        };
        let Ok(at) = press else { return false };
        self.selection = Some(super::Selection::at(at));
        let inside = self.doc.is_attached(at.node) && self.doc.block_of(at.node) == found.line;
        if !inside || crate::md::opened::is_blank(&self.doc, found.line) {
            self.caret_into(found.line);
        }
        self.typed_slash = None;
        true
    }

    /// Does what was picked. Returns true for an image, which has to be chosen first: give it to
    /// [`Editor::insert_image`].
    pub fn slash_pick(&mut self, index: usize) -> bool {
        let Some(command) = self.slash.take().and_then(|s| s.items.get(index).copied()) else { return false };
        if !self.take_slash() {
            return false;
        }
        self.waits = true;
        let suggest = self.mode == Mode::Suggest;
        match command.action {
            Action::Format(format) => self.pending = self.caret_index().map(|at| (format, at)),
            Action::Block(kind) => {
                self.reformat(Marks::Selection, |doc, select| set_block(doc, select, kind));
            }
            Action::Divider => {
                self.reformat(Marks::Selection, |doc, select| insert_after(doc, select.start, "---", None, &[]));
            }
            Action::Table => {
                let cell = |n: u8| if suggest { format!("{{++Column {n}++}}") } else { format!("Column {n}") };
                let (one, two) = (cell(1), cell(2));
                let markdown = format!("| {one} | {two} |\n| --- | --- |\n|  |  |");
                let first = if suggest { 5 } else { 2 };
                let fresh = [
                    Span { start: 2, end: 2 + one.len() },
                    Span { start: 5 + one.len(), end: 5 + one.len() + two.len() },
                ];
                let fresh = if suggest { &fresh[..] } else { &[] };
                let select = Span { start: first, end: first + "Column 1".len() };
                self.reformat(Marks::Selection, |doc, at| insert_after(doc, at.start, &markdown, Some(select), fresh));
            }
            Action::Image => return true,
        }
        false
    }

    pub fn insert_image(&mut self, path: &str) {
        let name = path.rsplit('/').next().unwrap_or(path);
        let alt = name.rsplit_once('.').map_or(name, |(name, _)| name).replace(['[', ']', '\\'], "");
        let plain = !path.contains(|c: char| c.is_whitespace() || "()<>".contains(c));
        let image = if plain { format!("![{alt}]({path})") } else { format!("![{alt}](<{path}>)") };
        let suggest = self.mode == Mode::Suggest;
        let markdown = if suggest { format!("{{++{image}++}}") } else { image };
        let whole = [Span { start: 0, end: markdown.len() }];
        let fresh = if suggest { &whole[..] } else { &[] };
        self.reformat(Marks::Selection, |doc, select| insert_after(doc, select.start, &markdown, None, fresh));
    }
}

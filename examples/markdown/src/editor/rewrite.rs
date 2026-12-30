//! Changing the structure: the source is printed with the selection marked in it, rewritten, and
//! read again.

use super::{
    Editor, Mode, Pos, Selection,
    place::{at_index, drawn, first_text, last_text, line_of, look_of, text_of, to_text},
    prose_of,
    typing::run_in,
};
use crate::md::{
    Doc, Id, Kind, Mark, Span,
    commit::{inline_ids, prune},
    edit::{self, Caret, is_anchored, next_group},
    format::{
        Block, EMPTY, Inline, Rewrite, as_suggestion, block_at, copied_markdown, indent_items, is_inline_paste,
        paste_markdown, run_at, set_block, set_link, toggle_inline, toggle_task,
    },
    frontmatter,
    history::Made,
    node::ROOT,
    opened::{self, is_blank, is_opened, keep_final_spaces},
    parse,
};

const CARET: char = '\u{e001}';
const START: char = '\u{e002}';
const END: char = '\u{e003}';

/// What to mark in the source before it is printed.
#[derive(Clone, Copy)]
pub(super) enum Marks {
    Selection,
    /// From the caret to the start of a block.
    Join(Id),
    /// From the caret to the block after it, or from the one before.
    JoinAt(bool),
    Range(Pos, Pos),
    /// Only the empty blocks.
    Blanks,
}

struct Marked {
    text: String,
    select: Span,
}

/// Puts a character into a run that stands for something, which the printer then prints with it.
fn put(doc: &mut Doc, at: Caret, mark: &str) {
    let mut value = doc.text(at.node).to_owned();
    value.insert_str(value.floor_char_boundary(at.offset.min(value.len())), mark);
    edit::rewrite(doc, at.node, value);
}

fn resolve(doc: &mut Doc, at: Pos) -> Option<Caret> {
    to_text(doc, at).or_else(|| run_in(doc, at.node).map(|node| Caret { node, offset: 0 }))
}
/// Around a leaf that is no text the mark goes on its outside: into the run beside it.
fn outside(doc: &mut Doc, at: Pos, before: bool) -> Option<Caret> {
    if !doc.kind(at.node).is_text()
        && let (Some(parent), Some(i)) = (doc.parent(at.node), doc.index_in_parent(at.node))
    {
        let near = if before { i.checked_sub(1) } else { Some(i + 1) };
        let near = near.and_then(|i| doc.children(parent).get(i).copied()).filter(|n| doc.kind(*n).is_text());
        if let Some(node) = near {
            return Some(Caret { node, offset: if before { doc.text(node).len() } else { 0 } });
        }
    }
    resolve(doc, at)
}

/// The text without the marks, and where they were.
fn unmark(printed: &str) -> Marked {
    let (mut start, mut end) = (None, None);
    let mut text = String::with_capacity(printed.len());
    for c in printed.chars() {
        match c {
            CARET => (start, end) = (Some(text.len()), Some(text.len())),
            START => start = Some(text.len()),
            END => end = Some(text.len()),
            c => text.push(c),
        }
    }
    let start = start.unwrap_or_else(|| text.find(EMPTY).unwrap_or(0));
    Marked { select: Span { start, end: end.unwrap_or(start).max(start) }, text }
}

/// An empty block was held open by a character, which must not get into the file. Its run stays.
fn take_stand_ins(doc: &mut Doc) {
    for id in doc.walk(ROOT) {
        if doc.kind(id).is_text() && doc.text(id).contains(EMPTY) {
            let value = doc.text(id).replace(EMPTY, "");
            edit::rewrite(doc, id, value);
        }
    }
}

impl Editor {
    fn marked(&self, marks: Marks) -> Option<Marked> {
        let mut doc = self.doc.clone();
        let gone = |id: &Id| {
            let parent = doc.parent(*id).map(|p| doc.kind(p));
            self.is_gone(*id)
                && (matches!(parent, Some(Kind::Document | Kind::Blockquote { .. }))
                    || matches!(doc.kind(*id), Kind::ListItem { .. }))
        };
        let blanks: Vec<Id> = doc.walk(ROOT).into_iter().filter(gone).collect();
        let focus = self.selection.map(|s| s.focus);
        let ends = match marks {
            Marks::Blanks => None,
            Marks::Selection => {
                let (from, to) = self.range()?;
                let head = resolve(&mut doc, from)?;
                Some((head, if from == to { head } else { resolve(&mut doc, to)? }, from == to))
            }
            Marks::Join(tail) => {
                let head = resolve(&mut doc, focus?)?;
                let node = first_text(&doc, tail).or_else(|| run_in(&mut doc, tail))?;
                Some((head, Caret { node, offset: 0 }, false))
            }
            Marks::JoinAt(forward) => {
                let caret = resolve(&mut doc, focus?)?;
                let other = self.beside(doc.block_of(caret.node), forward)?;
                let run = if forward { first_text(&doc, other) } else { last_text(&doc, other) };
                let node = run.or_else(|| run_in(&mut doc, other))?;
                let edge = Caret { node, offset: if forward { 0 } else { doc.text(node).len() } };
                Some(if forward { (caret, edge, false) } else { (edge, caret, false) })
            }
            Marks::Range(from, to) => Some((outside(&mut doc, from, true)?, outside(&mut doc, to, false)?, false)),
        };
        if let Some((head, tail, caret)) = ends {
            if caret {
                let block = doc.block_of(head.node);
                let item =
                    doc.parent(block).filter(|p| matches!(doc.kind(*p), Kind::ListItem { .. }) && is_opened(&doc, *p));
                let blank = is_blank(&doc, item.unwrap_or(block));
                put(&mut doc, head, CARET.encode_utf8(&mut [0; 4]));
                if blank {
                    let end = doc.text(head.node).len();
                    put(&mut doc, Caret { node: head.node, offset: end }, EMPTY);
                }
            } else {
                put(&mut doc, tail, END.encode_utf8(&mut [0; 4]));
                put(&mut doc, head, START.encode_utf8(&mut [0; 4]));
            }
        }
        for block in blanks {
            let home = if matches!(doc.kind(block), Kind::ListItem { .. }) {
                doc.children(block).first().copied()
            } else {
                Some(block)
            };
            let run = first_text(&doc, block).or_else(|| run_in(&mut doc, home?));
            if let Some(node) = run.filter(|r| !doc.text(*r).contains(EMPTY)) {
                let end = doc.text(node).len();
                put(&mut doc, Caret { node, offset: end }, EMPTY);
            }
        }
        Some(unmark(&self.text_of(&doc)))
    }

    /// Runs `op` on the source. False if it had nothing to do there.
    pub(super) fn reformat(&mut self, marks: Marks, op: impl FnOnce(&Doc, Span) -> Option<Rewrite>) -> bool {
        // The marks would be taken for characters of the file, or the other way around.
        let taken = |c: char| (EMPTY.contains(c)) || (CARET..=END).contains(&c);
        if !self.metadata_ok || self.disk.contains(taken) {
            return false;
        }
        self.name_suggestions();
        let before = self.caret_index();
        let Some(Marked { text, select }) = self.marked(marks) else { return false };
        let prose = prose_of(&text);
        let Some(out) = op(&parse(&prose), select) else { return false };
        let front = frontmatter::find(&text).map_or(0, |f| f.end);
        let next = format!("{}{}{}", &text[..front], &out.text[front..], &text[prose.len()..]);
        let mut watched = self.seen.clone();
        watched.extend(inline_ids(&self.doc));
        self.close_notes();
        self.take(next);
        let mut doc = parse(&prose_of(&self.base));
        keep_final_spaces(&mut doc);
        self.seen = inline_ids(&doc);
        if prune(&doc, &mut self.metadata, &watched) {
            self.entries_changed = true;
        }
        let new_notes = tag_fresh(&mut doc, &out.fresh);
        take_stand_ins(&mut doc);
        self.doc = doc;
        self.selection = None;
        self.whole = None;
        self.typed_slash = None;
        self.select_source(out.select);
        if let Some(offset) = out.after {
            let top = self.doc.children(ROOT).iter().copied();
            let top = top.into_iter().find(|b| self.doc[*b].span.is_some_and(|s| s.start <= offset && offset <= s.end));
            if let Some(line) = top.and_then(|top| opened::paragraph_after(&mut self.doc, top)) {
                self.caret_into(line);
            }
        }
        if self.selection.is_none() && !new_notes {
            self.selection = before.and_then(|at| at_index(&self.doc, at, false)).map(Selection::at);
        }
        if self.selection.is_none() && self.doc.children(ROOT).is_empty() {
            // Nothing is left to have the caret, and what is typed next needs a place.
            let line = opened::paragraph_at(&mut self.doc, 0);
            self.caret_into(line);
        }
        self.history.end_step();
        self.record(Made::Break, before);
        self.update_slash();
        true
    }

    /// Selects a range of the source.
    fn select_source(&mut self, range: Span) {
        let caret = range.start == range.end;
        let head = run_at(&self.doc, range.start, true);
        let tail = if caret { head } else { run_at(&self.doc, range.end, false) };
        let pos = |(node, offset): (Id, usize)| Pos { node, offset };
        if let (Some(head), Some(tail)) = (head, tail) {
            let block = self.doc.block_of(head.0);
            if caret && self.doc.text(head.0).is_empty() && text_of(&self.doc, block).is_empty() {
                let holder = self
                    .doc
                    .parent(block)
                    .filter(|p| matches!(self.doc.kind(*p), Kind::ListItem { .. } | Kind::Blockquote { .. }));
                return self.caret_into(holder.unwrap_or(block));
            }
            self.selection = Some(Selection { anchor: pos(head), focus: pos(tail) });
        } else if caret && let Some(block) = block_at(&self.doc, range.start) {
            self.caret_into(block);
        }
    }

    // What the toolbar and its keys do.

    pub fn toggle(&mut self, kind: Inline) {
        if self.mode != Mode::View && self.selection.is_some_and(|s| !s.is_caret()) {
            self.reformat(Marks::Selection, |doc, select| toggle_inline(doc, select, kind));
        }
    }
    pub fn make_block(&mut self, kind: Block) {
        if self.mode != Mode::View {
            self.reformat(Marks::Selection, |doc, select| set_block(doc, select, kind));
        }
    }
    /// An empty address takes the link off.
    pub fn link(&mut self, url: &str) {
        let url = Some(url.trim()).filter(|u| !u.is_empty());
        if self.mode != Mode::View {
            self.reformat(Marks::Selection, |doc, select| set_link(doc, select, url));
        }
    }
    /// Tab and Shift-Tab in a list. False anywhere else, where Tab leaves the text.
    pub fn indent(&mut self, out: bool) -> bool {
        let is_item = |id: Id| matches!(self.doc.kind(id), Kind::ListItem { .. });
        let node = self.selection.map(|s| s.anchor.node);
        let in_item = node.is_some_and(|n| is_item(n) || self.doc.ancestors(n).any(is_item));
        if self.mode == Mode::View || !in_item {
            return false;
        }
        self.reformat(Marks::Selection, |doc, select| indent_items(doc, select, out));
        true
    }
    /// Ticks the box of an item. That is what a list to tick is for, so it works while reading too.
    pub fn tick(&mut self, item: Id) {
        let boxes = |doc: &Doc| -> Vec<Id> {
            doc.walk(ROOT).into_iter().filter(|n| matches!(doc.kind(*n), Kind::TaskMarker { .. })).collect()
        };
        let own = boxes(&self.doc).into_iter().position(|b| self.doc.is_in(b, item));
        let Some(index) = own else { return };
        // An empty item has a box that is not in the file yet. It counts, as it is printed.
        let marks = if self.selection.is_some() { Marks::Selection } else { Marks::Blanks };
        self.reformat(marks, |doc, select| {
            let at = doc[*boxes(doc).get(index)?].span?.start;
            Some(Rewrite { select, ..toggle_task(doc, at)? })
        });
    }

    /// The kind of the block that the selection starts in.
    pub fn block_kind(&self) -> Option<Block> {
        let (from, _) = self.range()?;
        let line = line_of(&self.doc, from.node)?;
        let around = |wanted: fn(&Kind) -> bool| {
            std::iter::once(line).chain(self.doc.ancestors(line)).find(|id| wanted(self.doc.kind(*id)))
        };
        if matches!(self.doc.kind(line), Kind::CodeBlock { .. }) {
            return Some(Block::Code);
        }
        if let Some(item) = around(|k| matches!(k, Kind::ListItem { .. })) {
            let ordered = |l| matches!(self.doc.kind(l), Kind::List { ordered: true, .. });
            return Some(match self.doc.kind(item) {
                Kind::ListItem { task: Some(_), .. } => Block::Task,
                _ if self.doc.parent(item).is_some_and(ordered) => Block::Numbered,
                _ => Block::Bullet,
            });
        }
        if let Some(quote) = around(|k| matches!(k, Kind::Blockquote { .. })) {
            return Some(match self.doc.kind(quote) {
                Kind::Blockquote { alert: Some(alert) } => Block::Alert(*alert),
                _ => Block::Quote,
            });
        }
        match self.doc.kind(line) {
            Kind::Heading { level, .. } => Some(Block::Heading(*level)),
            Kind::Paragraph => Some(Block::Paragraph),
            _ => None,
        }
    }
    /// The formats that both ends of the selection are in.
    pub fn formats(&self) -> Vec<Inline> {
        let Some((from, to)) = self.range() else { return vec![] };
        let (a, b) = (look_of(&self.doc, from.node), look_of(&self.doc, to.node));
        let both = [
            (a.strong && b.strong, Inline::Strong),
            (a.emphasis && b.emphasis, Inline::Emphasis),
            (a.strike && b.strike, Inline::Strike),
            (a.code && b.code, Inline::Code),
            (a.link && b.link, Inline::Link),
        ];
        both.into_iter().filter(|(on, _)| *on).map(|(_, kind)| kind).collect()
    }
    /// The address of the link that the selection starts in.
    pub fn link_here(&self) -> Option<String> {
        self.link_of(self.range()?.0.node)
    }
    pub fn link_of(&self, node: Id) -> Option<String> {
        std::iter::once(node).chain(self.doc.ancestors(node)).find_map(|id| match self.doc.kind(id) {
            Kind::Link(link) => Some(link.url.clone()),
            _ => None,
        })
    }
    /// The address of a picture that is only words here, unless those are in a link already.
    pub fn picture_of(&self, node: Id) -> Option<String> {
        match self.doc.kind(node) {
            Kind::Image { link, .. } if self.link_of(node).is_none() => Some(link.url.clone()),
            _ => None,
        }
    }

    // The clipboard.

    /// Blocks are copied as markdown, and words as they are shown.
    pub fn copy(&self) -> Option<String> {
        let (_, to) = self.selection.filter(|s| !s.is_caret()).and(self.range())?;
        let markdown = || {
            let Marked { text, select } = self.marked(Marks::Selection)?;
            let prose = prose_of(&text);
            if select.end > prose.len() {
                return None;
            }
            let (line, end) = super::place::offset_in_line(&self.doc, to)?;
            let whole = text_of(&self.doc, line).get(end..).is_none_or(|rest| rest.trim().is_empty());
            copied_markdown(&prose, select, whole)
        };
        markdown().or_else(|| self.selected_text())
    }
    pub fn cut(&mut self) -> Option<String> {
        let text = self.copy()?;
        self.erase(super::Stride::Letter, false);
        Some(text)
    }
    /// Several lines go in as the blocks they are, and words into the line.
    pub fn paste(&mut self, text: &str) {
        if self.mode == Mode::View {
            return;
        }
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let is_code = |id| matches!(self.doc.kind(self.doc.block_of(id)), Kind::CodeBlock { .. });
        if text.contains('\n') && self.range().is_some_and(|(from, to)| is_code(from.node) && is_code(to.node)) {
            // Lines stay lines there, with what they begin with.
            return self.put(&text);
        }
        let markdown = text.trim();
        if markdown.contains('\n') && !is_inline_paste(markdown) {
            let fresh = match self.mode {
                Mode::Suggest => as_suggestion(markdown),
                _ => Some((markdown.to_owned(), vec![])),
            };
            if let Some((markdown, fresh)) = fresh {
                let paste = |doc: &Doc, select| paste_markdown(doc, select, &markdown, &fresh);
                if self.reformat(Marks::Selection, paste) || self.paste_over(paste) {
                    return;
                }
            }
        }
        let line: Vec<&str> = text.split('\n').map(|l| l.trim_matches([' ', '\t'])).filter(|l| !l.is_empty()).collect();
        let line = if text.contains('\n') { line.join(" ") } else { text };
        self.insert(&line);
    }
    /// In place of what is selected in several blocks, which goes first. To undo it is one step.
    fn paste_over(&mut self, paste: impl Fn(&Doc, Span) -> Option<Rewrite>) -> bool {
        let Some((from, to)) = self.range().filter(|(from, to)| from != to) else { return false };
        let is_code = |id| matches!(self.doc.kind(self.doc.block_of(id)), Kind::CodeBlock { .. });
        if is_code(from.node) || is_code(to.node) {
            return false;
        }
        self.history.end_step();
        let depth = self.history.depth();
        self.erase_selection(false);
        // The blocks bring their own headings.
        let home = self.home();
        if matches!(self.doc.kind(home), Kind::Heading { .. }) && is_blank(&self.doc, home) {
            self.reformat(Marks::Selection, |doc, select| set_block(doc, select, Block::Paragraph));
        }
        let is_done = self.reformat(Marks::Selection, paste);
        self.history.join(depth);
        is_done
    }
    /// Whether the whole document shows nothing.
    pub fn is_empty(&self) -> bool {
        self.doc.walk(ROOT).into_iter().all(|id| drawn(&self.doc, id).is_empty()) && self.wholes().is_empty()
    }
}

/// Says of the markers that a rewrite made that they are new, and belong together. Returns whether
/// a note is among them.
fn tag_fresh(doc: &mut Doc, fresh: &[Span]) -> bool {
    let group = (fresh.len() > 1).then(|| next_group(doc));
    let mut notes = false;
    for id in doc.walk(ROOT) {
        let kind = doc.kind(id);
        let Some(tag) = kind.tag().filter(|t| t.id.is_none()) else { continue };
        let starts = |span: Option<Span>| span.is_some_and(|s| fresh.iter().any(|f| f.start == s.start));
        let own = doc[id].span;
        let (is_new, anchor) = match kind {
            Kind::Critic { mark: Mark::Highlight, .. } => {
                (group.is_some() && !is_anchored(doc, id) && starts(own), None)
            }
            Kind::Comment { anchor, .. } => (anchor.is_some_and(|a| starts(doc[a].span)), *anchor),
            Kind::Critic { mark: Mark::Ins, .. } => (own.is_some_and(|s| fresh.contains(&s)), None),
            _ => (false, None),
        };
        if !is_new {
            continue;
        }
        let note = matches!(kind, Kind::Comment { .. });
        notes |= note;
        let tag = crate::md::Tag { provisional: true, group: group.clone(), ..tag.clone() };
        if let Some(own) = doc[id].kind.tag_mut() {
            *own = tag;
        }
        if let Some(tag) = anchor.and_then(|a| doc[a].kind.tag_mut()) {
            tag.provisional = true;
        }
    }
    notes
}

//! Typing, deleting and Enter.

use super::{
    Editor, Mode, Pos, Selection,
    place::{Step, edge_of, first_text, is_hidden, pieces, shown_children, step, text_of, to_text},
    prose_of,
    rewrite::Marks,
};
use crate::md::{
    Doc, Id, Kind, Mark,
    block::opening_fence,
    edit::{self, Caret, marker_around, next_group},
    endmatter::SUGGESTIONS,
    format::{self, Closing, erase_empty, list_from, rule_from, split_block, type_formatted, unlist},
    history::Made,
    keys::{self, Press, Reach},
    node::{Fence, ROOT},
    opened::{self, is_blank, is_opened},
    parse,
    print::{before_code, closing_fence, is_before_fence, is_on_fence, print_node},
};

/// What a word processor would make a rule of.
fn is_rule(text: &str) -> bool {
    text.len() >= 3 && ["-", "*", "_"].iter().any(|c| text.replace(c, "").is_empty())
}
/// `-`, `*`, `1.` or `2)`.
fn is_marker(text: &str) -> bool {
    let number = text.strip_suffix(['.', ')']);
    matches!(text, "-" | "*")
        || number.is_some_and(|n| (1..=9).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit()))
}

/// A run to type in, in a block that has none.
pub(super) fn run_in(doc: &mut Doc, block: Id) -> Option<Id> {
    match doc.kind(block) {
        Kind::ListItem { .. } | Kind::Blockquote { .. } => {
            if !shown_children(doc, block).is_empty() {
                return None;
            }
            let run = doc.create(Kind::text(""), vec![]);
            let paragraph = doc.create(Kind::Paragraph, vec![run]);
            let at = doc.children(block).len();
            doc.splice(block, at, 0, &[paragraph]);
            Some(run)
        }
        Kind::Paragraph | Kind::Heading { .. } | Kind::TableCell { .. } => {
            let run = doc.create(Kind::text(""), vec![]);
            let at = doc.children(block).len();
            doc.splice(block, at, 0, &[run]);
            Some(run)
        }
        Kind::Document if doc.children(ROOT).is_empty() => {
            let paragraph = opened::paragraph_at(doc, 0);
            first_text(doc, paragraph)
        }
        kind if !kind.is_parent() => {
            let parent = doc.parent(block).filter(|p| *doc.kind(*p) == Kind::Paragraph)?;
            run_in(doc, parent)
        }
        _ => None,
    }
}

impl Editor {
    fn can_write(&self) -> bool {
        self.mode != Mode::View && self.metadata_ok
    }

    /// What was typed on the keyboard.
    pub fn type_text(&mut self, text: &str) {
        // AppKit names its function keys by characters of a private range.
        if !self.can_write() || text.is_empty() || text.chars().all(|c| ('\u{f700}'..='\u{f8ff}').contains(&c)) {
            return;
        }
        // macOS turns two spaces into this.
        let text = if text == ". " { " " } else { text };
        self.listed = None;
        if let Some((format, at)) = self.pending.take()
            && self.selection.is_some_and(|s| s.is_caret())
            && self.caret_index() == Some(at)
        {
            if format.is_some() && text.trim().is_empty() {
                self.insert(text);
                self.pending = Some((format, at + text.len()));
                return;
            }
            if format.is_none() && self.type_after_formats(text) {
                return;
            }
            let suggest = self.mode == Mode::Suggest;
            if self.reformat(Marks::Selection, |doc, select| type_formatted(doc, select.start, format, text, suggest)) {
                return;
            }
        }
        self.insert(text);
    }

    /// Words from elsewhere, which go in as they are.
    pub(super) fn insert(&mut self, text: &str) {
        if !self.can_write() || text.is_empty() {
            return;
        }
        let caret = self.selection.is_some_and(|s| s.is_caret());
        if caret && text == " " && self.make_list() {
            return;
        }
        self.put(text);
    }
    pub(super) fn put(&mut self, text: &str) {
        let Some((from, to)) = self.range() else { return };
        let began = self.caret_index();
        let reach = self.reach(from, to);
        if self.mode == Mode::Suggest && self.touches_code(&reach, from) {
            return;
        }
        let edit = self.mode == Mode::Edit;
        let joining = self.joined_by(&reach).map(|tail| (tail, self.gives_back(&reach)));
        let press = match &reach[..] {
            [] => {
                let at = to_text(&self.doc, from)
                    .or_else(|| run_in(&mut self.doc, from.node).map(|node| Caret { node, offset: 0 }));
                match at {
                    Some(at) if edit => keys::insert_direct(&mut self.doc, at, text),
                    Some(at) => keys::insert(&mut self.doc, at, text),
                    None => return,
                }
            }
            [one] if edit => keys::overwrite_direct(&mut self.doc, *one, text),
            [one] => keys::overwrite(&mut self.doc, *one, text),
            many if edit => keys::erase_direct_across(&mut self.doc, many, text),
            many => keys::overwrite_across(&mut self.doc, many, text),
        };
        let Ok(at) = press else { return };
        if !edit {
            self.join_group(at.node);
        }
        self.selection = Some(Selection::at(at));
        if let Some(slash) = text.rfind('/') {
            self.typed_slash = (at.offset + slash).checked_sub(text.len()).map(|offset| Pos { node: at.node, offset });
        }
        self.changed(Made::Type, began, joining);
    }

    /// Deletes the selection, or as far as a key goes.
    pub fn erase(&mut self, how: Step, forward: bool) {
        if !self.can_write() {
            return;
        }
        self.pending = None;
        let listed = self.listed.take();
        if let Some(whole) = self.whole {
            return self.erase_whole(whole, forward);
        }
        let Some(selection) = self.selection else { return };
        if !selection.is_caret() {
            return self.erase_selection(forward);
        }
        if let Some((marker, at)) = listed
            && !forward
            && how == Step::Letter
            && Some(at) == self.caret_index()
        {
            let suggest = self.mode == Mode::Suggest;
            if self.reformat(Marks::Selection, |doc, select| unlist(doc, select.start, &marker, suggest)) && !suggest {
                self.put(" ");
            }
            return;
        }
        if self.toward_whole(forward) {
            return;
        }
        let Some((line, before, after)) = self.split_line() else { return };
        let code = matches!(self.doc.kind(line), Kind::CodeBlock { .. });
        let at = before.len();
        // The newline that ends the code is not the reader's.
        let last = forward && code && after == "\n";
        let to = step(&(before + &after), at, how, forward).filter(|_| !last);
        let home = self.home();
        let reach = to.map(|to| self.reach_in(line, at.min(to), at.max(to))).unwrap_or_default();
        if reach.is_empty() {
            if self.close_blank(home, forward) {
                return;
            }
            if to.is_none() && self.is_joinable(home, forward) {
                self.reformat(Marks::JoinAt(forward), format::join_blocks);
            }
            return;
        }
        self.erase_reach(&reach, forward);
    }
    pub(super) fn erase_selection(&mut self, forward: bool) {
        let Some((from, to)) = self.range() else { return };
        let reach = self.reach(from, to);
        if !reach.is_empty() {
            self.erase_reach(&reach, forward);
        }
    }

    fn erase_reach(&mut self, reach: &[Reach], forward: bool) {
        if self.mode == Mode::Suggest && self.touches_code(reach, Pos { node: reach[0].node, offset: 0 }) {
            return;
        }
        let began = self.caret_index();
        let edit = self.mode == Mode::Edit;
        let joining = self.joined_by(reach).map(|tail| (tail, self.gives_back(reach)));
        let press: Press = match reach {
            [one] if edit => keys::erase_direct(&mut self.doc, *one),
            [one] => keys::erase(&mut self.doc, *one, forward),
            many if edit => keys::erase_direct_across(&mut self.doc, many, ""),
            many => keys::erase_across(&mut self.doc, many, forward),
        };
        let Ok(at) = press else { return };
        self.selection = Some(Selection::at(at));
        let emptied = self.line_or_self(at.node);
        if is_blank(&self.doc, emptied) {
            self.caret_into(emptied);
        }
        self.changed(Made::Erase, began, joining);
    }

    fn changed(&mut self, made: Made, began: Option<usize>, joining: Option<(Id, bool)>) {
        self.whole = None;
        self.record(made, began);
        if let Some((tail, given_back)) = joining {
            let closing = match self.mode {
                Mode::Edit => Closing::Join,
                // Words that were struck and are back are two blocks as they were.
                _ if given_back || self.has_struck() => Closing::Keep,
                _ => Closing::JoinIfEmpty,
            };
            let depth = self.history.depth();
            if self.reformat(Marks::Join(tail), |doc, select| format::close_across(doc, select, closing)) {
                // To the reader it is one: the blocks were only empty in between.
                self.history.join(depth.saturating_sub(1));
            }
        }
        self.update_slash();
    }
    /// The block to join to the first one, when what goes began in one and ends in another.
    fn joined_by(&self, reach: &[Reach]) -> Option<Id> {
        let (first, last) = (reach.first()?, reach.last()?);
        let (a, b) = (self.doc.block_of(first.node), self.doc.block_of(last.node));
        (a != b).then_some(b)
    }
    fn gives_back(&self, reach: &[Reach]) -> bool {
        let struck = |r: &Reach| {
            let around = marker_around(&self.doc, r.node).map(|m| self.doc.kind(m));
            around.is_some_and(|k| k.is_mark(Mark::Del) || matches!(k, Kind::SubOld))
        };
        reach.iter().all(struck)
    }
    fn has_struck(&self) -> bool {
        self.doc.walk(ROOT).into_iter().any(|id| {
            let kind = self.doc.kind(id);
            (kind.is_mark(Mark::Del) || matches!(kind, Kind::Substitution { .. }))
                && kind.tag().is_some_and(|t| t.provisional)
        })
    }
    fn touches_code(&self, reach: &[Reach], from: Pos) -> bool {
        let code = |id: Id| matches!(self.doc.kind(self.doc.block_of(id)), Kind::CodeBlock { .. });
        code(from.node) || reach.iter().any(|r| code(r.node))
    }

    /// The parts of runs between two places.
    fn reach(&self, from: Pos, to: Pos) -> Vec<Reach> {
        if from == to {
            return vec![];
        }
        let (Some(head), Some(tail)) = (to_text(&self.doc, from), to_text(&self.doc, to)) else { return vec![] };
        let runs: Vec<Id> = self.doc.walk(ROOT).into_iter().filter(|n| self.doc.kind(*n).is_text()).collect();
        let find = |node: Id| runs.iter().position(|r| *r == node);
        let (Some(first), Some(last)) = (find(head.node), find(tail.node)) else { return vec![] };
        let part = |(i, node): (usize, &Id)| {
            let start = if first + i == first { head.offset } else { 0 };
            let end = if first + i == last { tail.offset } else { self.doc.text(*node).len() };
            (start < end).then_some(Reach { node: *node, start, end })
        };
        runs.get(first..=last).unwrap_or_default().iter().enumerate().filter_map(part).collect()
    }
    /// The same for a range of a line, where only text counts.
    fn reach_in(&self, line: Id, start: usize, end: usize) -> Vec<Reach> {
        let mut seen = 0;
        let mut out = vec![];
        for (node, text) in pieces(&self.doc, line) {
            let (from, to) = (start.max(seen) - seen, end.clamp(seen, seen + text.len()) - seen);
            if from < to && self.doc.kind(node).is_text() {
                out.push(Reach { node, start: from, end: to });
            }
            seen += text.len();
        }
        out
    }

    /// What is typed at the start of a block goes on with one's own suggestion that ends the block
    /// before: they are accepted or refused together.
    fn join_group(&mut self, run: Id) {
        let doc = &self.doc;
        let Some(ins) = marker_around(doc, run).filter(|m| doc.kind(*m).is_mark(Mark::Ins)) else { return };
        let is_new = |t: &crate::md::Tag| t.provisional && t.group.is_none() && t.id.is_none();
        if !doc.kind(ins).tag().is_some_and(is_new) {
            return;
        }
        let words = |block: Id| -> Vec<Id> {
            let children = doc.children(block).iter().copied();
            children.filter(|c| !is_hidden(doc, *c) && *doc.kind(*c) != Kind::SoftBreak).collect()
        };
        let block = doc.block_of(ins);
        if words(block).first() != Some(&ins) {
            return;
        }
        let blocks: Vec<Id> = doc
            .walk(ROOT)
            .into_iter()
            .filter(|n| matches!(doc.kind(*n), Kind::Paragraph | Kind::Heading { .. }))
            .collect();
        let Some(i) = blocks.iter().position(|b| *b == block).filter(|i| *i > 0) else { return };
        let Some(prior) = words(blocks[i - 1]).last().copied().filter(|m| doc.kind(*m).is_mark(Mark::Ins)) else {
            return;
        };
        let Some(tag) = doc.kind(prior).tag().cloned() else { return };
        if tag.provisional {
            let group = tag.group.unwrap_or_else(|| next_group(doc));
            for marker in [prior, ins] {
                if let Some(tag) = self.doc[marker].kind.tag_mut() {
                    tag.group = Some(group.clone());
                }
            }
        } else if let Some(id) = tag.id.filter(|id| self.is_own(id)) {
            if let Some(tag) = self.doc[ins].kind.tag_mut() {
                tag.id = Some(id);
                tag.provisional = false;
            }
            self.doc.mark_dirty(ins);
        }
    }
    fn is_own(&self, id: &str) -> bool {
        self.metadata.get(SUGGESTIONS, id).is_some_and(|e| e.get("by") == Some(&self.author.name))
    }

    /// `- ` at the start of a paragraph begins a list.
    fn make_list(&mut self) -> bool {
        let Some((line, before, after)) = self.split_line() else { return false };
        let plain = *self.doc.kind(line) == Kind::Paragraph && self.doc.parent(line) == Some(ROOT);
        if !plain || !after.trim().is_empty() || !is_marker(&before) {
            return false;
        }
        if !self.reformat(Marks::Selection, |doc, select| list_from(doc, select.start, &before)) {
            return false;
        }
        self.listed = self.caret_index().map(|at| (before, at));
        true
    }

    /// Words after every format that ends at the caret, and after the space that ends it.
    fn type_after_formats(&mut self, text: &str) -> bool {
        let Some(at) = self.caret_run().filter(|at| at.offset == self.doc.text(at.node).len()) else { return false };
        let mut outside = None;
        let mut node = at.node;
        while let Some(parent) = self.doc.parent(node).filter(|p| self.doc.children(*p).last() == Some(&node)) {
            let kind = self.doc.kind(parent);
            if kind.is_format() || matches!(kind, Kind::Link(_)) {
                outside = Some(parent);
            } else if !kind.is_mark(Mark::Ins) {
                break;
            }
            node = parent;
        }
        let Some((outside, holder)) = outside.and_then(|o| Some((o, self.doc.parent(o)?))) else { return false };
        let inner = self.doc.text(at.node).to_owned();
        let kept = inner.trim_end().len();
        let own = marker_around(&self.doc, at.node).is_some_and(|m| self.doc.kind(m).is_mark(Mark::Ins));
        let moves = kept > 0
            && kept < inner.len()
            && (self.mode == Mode::Edit || own)
            && edit::delete_text(&mut self.doc, at.node, kept, inner.len()).is_ok();
        let text = format!("{}{text}", if moves { &inner[kept..] } else { "" });
        let run = self.doc.create(Kind::text(""), vec![]);
        let index = self.doc.index_in_parent(outside).map_or(0, |i| i + 1);
        self.doc.splice(holder, index, 0, &[run]);
        let began = self.caret_index();
        let start = Caret { node: run, offset: 0 };
        let press = if self.mode == Mode::Edit {
            keys::insert_direct(&mut self.doc, start, &text)
        } else {
            keys::insert(&mut self.doc, start, &text)
        };
        match press {
            Ok(at) => {
                self.selection = Some(Selection::at(at));
                self.changed(Made::Type, began, None);
                true
            }
            Err(_) => {
                opened::remove(&mut self.doc, run);
                if moves {
                    let _ = edit::insert_text(&mut self.doc, at.node, kept, &inner[kept..]);
                }
                false
            }
        }
    }

    // Enter.

    pub fn enter(&mut self) {
        if !self.can_write() {
            return;
        }
        self.pending = None;
        self.listed = None;
        if let Some(whole) = self.whole {
            let rule = *self.doc.kind(whole) == Kind::ThematicBreak;
            let at = self.doc.index_in_parent(whole).unwrap_or(0) + usize::from(rule);
            let line = opened::paragraph_at(&mut self.doc, at);
            return self.show(line, None);
        }
        if self.selection.is_some_and(|s| !s.is_caret()) {
            self.erase_selection(false);
        }
        let Some(at) = self.caret_run() else { return };
        self.selection = Some(Selection::at(at));
        let before = self.caret_index();
        let block = self.doc.block_of(at.node);
        if matches!(self.doc.kind(block), Kind::CodeBlock { .. }) {
            if !self.leave_code(block) {
                self.line_in_code();
            }
            return;
        }
        if self.code_from(block) {
            return;
        }
        let parent = self.doc.parent(block);
        let is_item = |p: &Id| {
            matches!(self.doc.kind(*p), Kind::ListItem { .. }) && self.doc.children(*p).first() == Some(&block)
        };
        let item = parent.filter(is_item);
        let at_end = self.split_block_text(item.unwrap_or(block)).1.is_empty();
        let paragraph = *self.doc.kind(block) == Kind::Paragraph;
        if at_end && paragraph && parent == Some(ROOT) && is_rule(text_of(&self.doc, block).trim()) {
            self.reformat(Marks::Selection, |doc, select| rule_from(doc, select.start));
            return;
        }
        if let Some(item) = item {
            if is_opened(&self.doc, item) && is_blank(&self.doc, item) {
                return self.leave_list(item, before);
            }
            if at_end {
                if let Some(next) = opened::item_after(&mut self.doc, item) {
                    self.show(next, before);
                }
            } else {
                self.split();
            }
            return;
        }
        let top = self.top_of(block);
        let quote = matches!(self.doc.kind(top), Kind::Blockquote { .. });
        if at_end && quote && parent == Some(top) {
            let next = if is_opened(&self.doc, block) && is_blank(&self.doc, block) {
                opened::remove(&mut self.doc, block);
                opened::paragraph_after(&mut self.doc, top)
            } else {
                opened::paragraph_in(&mut self.doc, top, block)
            };
            if let Some(next) = next {
                self.show(next, before);
            }
            return;
        }
        if at_end && (top == block || quote) && self.split_block_text(top).1.is_empty() {
            if let Some(next) = opened::paragraph_after(&mut self.doc, top) {
                self.show(next, before);
            }
            return;
        }
        if matches!(self.doc.kind(block), Kind::Paragraph | Kind::Heading { .. }) {
            self.split();
        }
    }
    fn split(&mut self) {
        self.reformat(Marks::Selection, |doc, select| split_block(doc, select.start));
    }
    /// Goes on in a line that was just opened, which is a step of its own though the text is the same.
    fn show(&mut self, block: Id, before: Option<usize>) {
        self.caret_into(block);
        self.history.end_step();
        self.record(Made::Break, before);
        self.history.end_step();
        self.update_slash();
    }
    /// Enter in an empty item goes one list out.
    fn leave_list(&mut self, item: Id, before: Option<usize>) {
        let Some(list) = self.doc.parent(item) else { return };
        opened::remove(&mut self.doc, item);
        let holder = self.doc.parent(list).filter(|h| matches!(self.doc.kind(*h), Kind::ListItem { .. }));
        let next = match holder {
            Some(holder) => opened::item_after(&mut self.doc, holder),
            None => opened::paragraph_after(&mut self.doc, list),
        };
        if let Some(next) = next {
            self.show(next, before);
        }
    }
    /// The fence that a paragraph with the caret at its end is, and nothing else, with the only run it has.
    fn typed_fence(&self, block: Id) -> Option<(Id, String)> {
        let doc = &self.doc;
        let is_paragraph = *doc.kind(block) == Kind::Paragraph && doc.parent(block) == Some(ROOT);
        let &[run] = doc.children(block) else { return None };
        if self.mode != Mode::Edit || !self.metadata_ok || !is_paragraph || !doc.kind(run).is_text() {
            return None;
        }
        let words = print_node(doc, block).trim_end().to_owned();
        let is_fence = !words.contains('\n') && opening_fence(&words).is_some();
        (is_fence && self.split_block_text(block).1.is_empty()).then_some((run, words))
    }
    /// The file as it would be with other words in a run, and where those end.
    fn text_with(&self, run: Id, words: &str) -> (String, usize) {
        let text = |words: String| {
            let mut doc = self.doc.clone();
            edit::rewrite(&mut doc, run, words);
            self.text_of(&doc)
        };
        let (own, longer) = (text(words.to_owned()), text(format!("{words}x")));
        let end = own.bytes().zip(longer.bytes()).take_while(|(a, b)| a == b).count();
        (own, end)
    }
    /// Goes on with a file whose block that ends at `end` was just made.
    fn read_with(&mut self, text: String, end: usize) -> Option<Id> {
        self.close_notes();
        self.take(text);
        let doc = self.read();
        self.adopt_at(doc, None);
        let mut tops = self.doc.children(ROOT).iter().copied();
        tops.find(|top| self.doc[*top].span.is_some_and(|s| s.start < end && end <= s.end))
    }
    /// Undo is to bring back the line with a fence, and not all that is below it as code.
    pub(super) fn hold_fence(&mut self) {
        let Some(at) = self.selection.filter(|s| s.is_caret()).map(|s| s.focus) else { return };
        let Some((run, words)) = self.typed_fence(self.doc.block_of(at.node)) else { return };
        let mut without = self.doc.clone();
        edit::rewrite(&mut without, run, String::new());
        let text = self.text_of(&without);
        let read = parse(&prose_of(&text));
        let with = std::mem::replace(&mut self.doc, without);
        let place = self.place(self.follow_caret_block(&read));
        self.doc = with;
        self.history.hold_words(text.into(), place, words.into());
    }
    /// Enter after an opening fence: a block of code.
    fn code_from(&mut self, block: Id) -> bool {
        let Some((run, words)) = self.typed_fence(block) else { return false };
        let Some((char, length)) = opening_fence(&words) else { return false };
        self.hold_fence();
        self.name_suggestions();
        let before = self.caret_index();
        let (text, end) = self.text_with(run, &format!("{words}\n{}", char.to_string().repeat(length)));
        if let Some(code) = self.read_with(text, end) {
            self.caret_into(code);
        }
        self.record(Made::Break, before);
        self.update_slash();
        true
    }
    /// What stays of code that Enter at its end leaves: all but a closing fence there, or but the empty lines that three
    /// presses before have made.
    fn code_to_leave(&self, code: Id, run: Id, fence: &Fence) -> Option<String> {
        let (before, after) = self.split_block_text(code);
        if !matches!(&*after, "" | "\n") {
            return None;
        }
        let start = before.rfind('\n').map_or(0, |i| i + 1);
        if closing_fence(&before[start..], fence.char) >= fence.length {
            return Some(before[..start].to_owned());
        }
        let words = before.trim_end_matches([' ', '\t', '\n']);
        let ends = before[words.len()..].matches('\n').count();
        // The first press below a fence alone has made the line that the caret is in.
        let made = usize::from(words.is_empty() && !is_before_fence(&self.doc, run) && !is_on_fence(&self.doc, run));
        // The last line with words keeps the spaces at its end.
        let end = before[words.len()..].find('\n').map_or(before.len(), |i| words.len() + i + 1);
        (ends + made >= 3).then(|| if words.is_empty() { String::new() } else { before[..end].to_owned() })
    }
    /// Enter at the end of code that is done: a line after the block. In an item there is no place for one that stays
    /// when the file is read again.
    fn leave_code(&mut self, code: Id) -> bool {
        let Kind::CodeBlock { fence: Some(fence), .. } = *self.doc.kind(code) else { return false };
        let &[run] = self.doc.children(code) else { return false };
        let Some(parent) = self.doc.parent(code) else { return false };
        let is_quote =
            self.doc.parent(parent) == Some(ROOT) && matches!(self.doc.kind(parent), Kind::Blockquote { .. });
        if self.mode != Mode::Edit || !self.metadata_ok || parent != ROOT && !is_quote {
            return false;
        }
        let Some(mut kept) = self.code_to_leave(code, run, &fence) else { return false };
        let before = self.caret_index();
        let code = if is_before_fence(&self.doc, run) {
            edit::rewrite(&mut self.doc, run, kept);
            Some(code)
        } else {
            // It went on to the end of the file or of the quote until now.
            kept.truncate(kept.strip_suffix('\n').map_or(kept.len(), str::len));
            self.name_suggestions();
            let mark = format!("{}{}", before_code(&self.doc, code), fence.char.to_string().repeat(fence.length));
            let (mut text, end) = self.text_with(run, &kept);
            let is_below = kept.is_empty() && text[..end].ends_with('\n');
            let mark = if is_below { mark } else { format!("\n{mark}") };
            text.insert_str(end, &mark);
            if text.len() == end + mark.len() {
                text.push('\n');
            }
            let end = end + mark.len();
            self.read_with(text, end);
            self.code_before(end)
        };
        let holder = code.and_then(|code| self.doc.parent(code));
        let line = code.zip(holder).and_then(|(code, holder)| match holder {
            ROOT => opened::paragraph_after(&mut self.doc, code),
            quote => opened::paragraph_in(&mut self.doc, quote, code),
        });
        if let Some(line) = line {
            self.caret_into(line);
        }
        self.record(Made::Break, before);
        self.update_slash();
        true
    }
    /// The last block of code that begins before a place in the source.
    fn code_before(&self, at: usize) -> Option<Id> {
        self.doc.walk(ROOT).into_iter().rfind(|id| {
            matches!(self.doc.kind(*id), Kind::CodeBlock { .. }) && self.doc[*id].span.is_some_and(|s| s.start < at)
        })
    }
    /// Enter in code that has only its opening fence: the first line of it.
    fn line_below_fence(&mut self, run: Id) {
        let Some(code) = self.doc.parent(run) else { return };
        self.name_suggestions();
        let before = self.caret_index();
        let (mut text, end) = self.text_with(run, "");
        // What is below may begin as the line that was tried does.
        let start = text[..end].rfind('\n').map_or(0, |i| i + 1);
        let line = format!("{}\n", before_code(&self.doc, code).trim_end());
        let is_last = end == text.len() && start < end;
        let (at, line) = if is_last { (end, format!("\n{line}")) } else { (start, line) };
        text.insert_str(at, &line);
        self.read_with(text, at);
        if let Some(code) = self.code_before(at) {
            self.caret_into(code);
        }
        self.record(Made::Break, before);
        self.update_slash();
    }
    /// A new line of code. Nowhere else has the editor one that is not a block.
    pub fn line_in_code(&mut self) {
        if self.mode != Mode::Edit || !self.metadata_ok {
            return;
        }
        let Some(at) = self.caret_run() else { return };
        if is_on_fence(&self.doc, at.node) && self.doc.text(at.node).is_empty() {
            return self.line_below_fence(at.node);
        }
        // Markdown has no empty line at the end of code without a fence: it would be gone with the next save.
        let is_bare = matches!(self.doc.kind(self.doc.block_of(at.node)), Kind::CodeBlock { fence: None, .. });
        if is_bare && self.doc.text(at.node)[at.offset..].trim().is_empty() {
            return;
        }
        if matches!(self.doc.kind(self.doc.block_of(at.node)), Kind::CodeBlock { .. }) {
            let began = self.caret_index();
            if let Ok(at) = keys::insert_direct(&mut self.doc, at, "\n") {
                self.selection = Some(Selection::at(at));
                self.changed(Made::Type, began, None);
            }
        }
    }

    // Deleting over the edge of a block.

    /// The block the caret is in: a leaf, or a bare item or quote.
    pub(super) fn home(&self) -> Id {
        let Some(at) = self.selection.map(|s| s.focus) else { return ROOT };
        self.doc.block_of(to_text(&self.doc, at).map_or(at.node, |at| at.node))
    }

    /// Takes an empty block out. True if there was one.
    fn close_blank(&mut self, home: Id, forward: bool) -> bool {
        let doc = &self.doc;
        let parent = doc.parent(home);
        let is_item = |id: Id| matches!(doc.kind(id), Kind::ListItem { .. });
        let item = if is_item(home) {
            Some(home)
        } else {
            parent.filter(|p| is_item(*p) && doc.children(*p).first() == Some(&home))
        };
        let blank = |id: Id| is_blank(doc, id);
        if !forward && item.is_some_and(blank) {
            return self.remove_blank(forward);
        }
        let quote = parent.filter(|p| matches!(doc.kind(*p), Kind::Blockquote { .. }));
        let unit = item.or(quote).unwrap_or(home);
        // The last block stays, whatever it is.
        if doc.children(ROOT) == [unit] && blank(unit) {
            return true;
        }
        if self.close_opened(home, forward) {
            return true;
        }
        is_blank(&self.doc, home) && is_blank(&self.doc, unit) && self.remove_blank(forward)
    }
    fn remove_blank(&mut self, forward: bool) -> bool {
        self.reformat(Marks::Selection, |doc, select| erase_empty(doc, select.start, forward))
    }
    /// The same for one that is not in the file yet, which needs no change to that.
    fn close_opened(&mut self, home: Id, forward: bool) -> bool {
        let item = self
            .doc
            .parent(home)
            .filter(|p| matches!(self.doc.kind(*p), Kind::ListItem { .. }) && is_opened(&self.doc, *p));
        let block = item.unwrap_or(home);
        if !is_opened(&self.doc, block) || !is_blank(&self.doc, block) {
            return false;
        }
        let (Some(parent), Some(at)) = (self.doc.parent(block), self.doc.index_in_parent(block)) else { return false };
        let siblings = self.doc.children(parent);
        let (before, after) = (at.checked_sub(1).map(|i| siblings[i]), siblings.get(at + 1).copied());
        let began = self.caret_index();
        opened::remove(&mut self.doc, block);
        let target = if forward { after.or(before) } else { before.or(after) };
        self.selection = None;
        if let Some(target) = target {
            if self.wholes().contains(&target) {
                self.focus_whole(target);
            } else {
                let to = edge_of(&self.doc, target, !(forward && Some(target) == after));
                // Not through `set_selection`: the step before is still to have the line.
                self.selection = Some(Selection::at(to));
            }
        }
        self.history.end_step();
        self.record(Made::Erase, began);
        self.history.end_step();
        self.update_slash();
        true
    }

    /// The paragraph or heading before or after a block, if that is what is next to it.
    pub(super) fn beside(&self, block: Id, forward: bool) -> Option<Id> {
        let leaf = |n: &Id| {
            matches!(
                self.doc.kind(*n),
                Kind::Paragraph | Kind::Heading { .. } | Kind::CodeBlock { .. } | Kind::TableCell { .. }
            )
        };
        let leaves: Vec<Id> = self.doc.walk(ROOT).into_iter().filter(leaf).collect();
        let at = leaves.iter().position(|l| *l == block)?;
        let next = *leaves.get(if forward { at + 1 } else { at.checked_sub(1)? })?;
        matches!(self.doc.kind(next), Kind::Paragraph | Kind::Heading { .. }).then_some(next)
    }
    fn is_joinable(&self, home: Id, forward: bool) -> bool {
        matches!(self.doc.kind(home), Kind::Paragraph | Kind::Heading { .. }) && self.beside(home, forward).is_some()
    }

    /// Backspace after a rule, a table or a picture, and Delete before one, take hold of it first.
    fn toward_whole(&mut self, forward: bool) -> bool {
        let home = self.home();
        let top = self.top_of(home);
        let Some(whole) = self.beside_top(top, forward).filter(|b| self.wholes().contains(b)) else { return false };
        let (before, after) = self.split_block_text(top);
        if is_blank(&self.doc, home) || !(if forward { after } else { before }).is_empty() {
            return false;
        }
        self.focus_whole(whole);
        true
    }
    fn erase_whole(&mut self, whole: Id, forward: bool) {
        let Some(index) = self.wholes().iter().position(|w| *w == whole) else { return };
        self.whole = None;
        self.reformat(Marks::Blanks, |doc, _| {
            let wholes = doc.children(ROOT).iter().copied().filter(|b| format::takes_no_caret(doc, *b));
            format::remove_whole(doc, wholes.collect::<Vec<_>>().get(index).copied()?, forward)
        });
    }
}

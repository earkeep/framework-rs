//! Moving the caret and selecting.

use earkeep_framework::scene::{Point, Rect};

use super::{
    Editor, Mode, Pos, Selection,
    place::{self, Step, edge_of, in_line, line_of, lines, offset_in_line, ordered, step, text_of, to_text},
};
use crate::md::{Id, Kind, node::ROOT, opened::is_blank};

/// What only the window knows: where the text is.
pub trait Geometry {
    /// The caret at an offset of a line of text.
    fn caret(&self, line: Id, offset: usize) -> Option<Rect>;
    /// The offset nearest to a point.
    fn offset_at(&self, line: Id, p: Point) -> Option<usize>;
    fn bounds(&self, line: Id) -> Option<Rect>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vertical {
    Up,
    Down,
}

impl Editor {
    fn focus(&self) -> Option<Pos> {
        self.selection.map(|s| s.focus)
    }
    pub(super) fn go(&mut self, to: Pos, extend: bool) {
        let anchor = self.selection.filter(|_| extend).map_or(to, |s| s.anchor);
        self.set_selection(Some(Selection { anchor, focus: to }));
    }
    /// The one way the caret gets anywhere by itself, without anything being changed.
    pub fn set_selection(&mut self, to: Option<Selection>) {
        if to.is_some() {
            self.whole = None;
        }
        self.selection = to;
        let block = self.empty_line();
        self.history.place_block(block);
        if self.pending.is_some_and(|(_, at)| self.caret_index() != Some(at)) {
            self.pending = None;
        }
        self.listed = None;
        self.update_slash();
    }

    /// Where the caret goes when the focus comes from elsewhere: where it was, or to the start.
    /// An empty file gets a line to type in.
    pub fn take_focus(&mut self) {
        if self.selection.is_some() || self.whole.is_some() || self.mode == Mode::View {
            return;
        }
        match lines(&self.doc).first() {
            Some(first) => self.go(edge_of(&self.doc, *first, false), false),
            None => {
                let line = crate::md::opened::paragraph_at(&mut self.doc, 0);
                self.caret_into(line);
            }
        }
    }
    pub fn caret_to_end(&mut self) {
        if self.mode == Mode::View {
            return;
        }
        match self
            .doc
            .children(ROOT)
            .iter()
            .rev()
            .copied()
            .find(|b| self.wholes().contains(b) || !self.ends(*b).is_empty())
        {
            Some(last) if self.wholes().contains(&last) => self.focus_whole(last),
            Some(last) => self.go(edge_of(&self.doc, last, true), false),
            None => self.take_focus(),
        }
    }
    fn ends(&self, block: Id) -> Vec<Id> {
        lines(&self.doc).into_iter().filter(|l| *l == block || self.doc.is_in(*l, block)).collect()
    }
    pub fn select_all(&mut self) {
        let lines = lines(&self.doc);
        if let (Some(first), Some(last)) = (lines.first(), lines.last()) {
            let anchor = edge_of(&self.doc, *first, false);
            let focus = edge_of(&self.doc, *last, true);
            self.set_selection(Some(Selection { anchor, focus }));
        }
    }
    /// A place on screen as one in the document.
    pub fn place_in(&self, line: Id, offset: usize) -> Pos {
        in_line(&self.doc, line, offset)
    }
    pub fn select_word(&mut self, line: Id, offset: usize) {
        let text = text_of(&self.doc, line);
        let mut words = unicode_segmentation::UnicodeSegmentation::split_word_bound_indices(&*text);
        let (start, word) = words.find(|(i, w)| offset < i + w.len()).unwrap_or((offset.min(text.len()), ""));
        let (anchor, focus) = (self.place_in(line, start), self.place_in(line, start + word.len()));
        self.set_selection(Some(Selection { anchor, focus }));
    }
    pub fn select_line(&mut self, line: Id) {
        let (anchor, focus) = (edge_of(&self.doc, line, false), edge_of(&self.doc, line, true));
        self.set_selection(Some(Selection { anchor, focus }));
    }

    /// The line the caret is in, and how far into it.
    pub fn caret_line(&self) -> Option<(Id, usize)> {
        offset_in_line(&self.doc, self.focus()?)
    }
    pub fn is_in_code(&self) -> bool {
        self.caret_line().is_some_and(|(line, _)| matches!(self.doc.kind(line), Kind::CodeBlock { .. }))
    }
    /// The line's text before the caret, and after it.
    pub(super) fn split_line(&self) -> Option<(Id, String, String)> {
        let (line, at) = self.caret_line()?;
        let mut before = text_of(&self.doc, line);
        let after = before.split_off(before.floor_char_boundary(at.min(before.len())));
        Some((line, before, after))
    }
    /// The same for a block with more than one line in it.
    pub(super) fn split_block_text(&self, block: Id) -> (String, String) {
        let Some((line, before, after)) = self.split_line() else { return Default::default() };
        let all = self.ends(block);
        let Some(i) = all.iter().position(|l| *l == line) else { return Default::default() };
        let texts = |lines: &[Id]| lines.iter().map(|l| text_of(&self.doc, *l)).collect::<String>();
        (texts(&all[..i]) + &before, after + &texts(&all[i + 1..]))
    }
    pub(super) fn at_line_start(&self) -> bool {
        let caret = self.selection.is_some_and(|s| s.is_caret());
        caret && self.split_line().is_some_and(|(line, before, _)| before.is_empty() && !is_blank(&self.doc, line))
    }
    pub(super) fn top_of(&self, id: Id) -> Id {
        std::iter::once(id).chain(self.doc.ancestors(id)).find(|a| self.doc.parent(*a) == Some(ROOT)).unwrap_or(id)
    }

    /// Both ends of the selection in order, each in the run that the selection has a part of.
    pub(super) fn range(&self) -> Option<(Pos, Pos)> {
        let (mut from, mut to) = ordered(&self.doc, self.selection?);
        if from == to {
            return Some((from, to));
        }
        let (line, start) = offset_in_line(&self.doc, from)?;
        let (last, end) = offset_in_line(&self.doc, to)?;
        let mut seen = 0;
        for (node, text) in place::pieces(&self.doc, line) {
            if seen <= start && start < seen + text.len() {
                from = Pos { node, offset: start - seen };
                break;
            }
            seen += text.len();
        }
        if last != line || end > start {
            let mut seen = 0;
            for (node, text) in place::pieces(&self.doc, last) {
                if seen < end && end <= seen + text.len() {
                    to = Pos { node, offset: end - seen };
                    break;
                }
                seen += text.len();
            }
        }
        Some((from, to))
    }

    // Keys.

    /// Left and right, by letters, words or to the edge of the block.
    pub fn sideways(&mut self, how: Step, forward: bool, extend: bool) {
        if self.whole.is_some() {
            return self.off_whole(forward);
        }
        let Some(selection) = self.selection else { return };
        if !extend && !selection.is_caret() && how == Step::Letter {
            let (from, to) = ordered(&self.doc, selection);
            return self.go(if forward { to } else { from }, false);
        }
        let Some((line, at)) = self.caret_line() else { return };
        let mut text = text_of(&self.doc, line);
        if matches!(self.doc.kind(line), Kind::CodeBlock { .. }) {
            text.truncate(text.trim_end_matches('\n').len().max(at));
        }
        if let Some(to) = step(&text, at, how, forward) {
            return self.go(in_line(&self.doc, line, to), extend);
        }
        if how == Step::Block {
            return;
        }
        let all = lines(&self.doc);
        let Some(i) = all.iter().position(|l| *l == line) else { return };
        let next = if forward { all.get(i + 1) } else { i.checked_sub(1).map(|i| &all[i]) }.copied();
        if !extend && self.meets_whole(line, next, forward, false) {
            return;
        }
        if let Some(next) = next {
            self.go(edge_of(&self.doc, next, !forward), extend);
        }
    }
    /// The start or the end of everything.
    pub fn to_edge(&mut self, end: bool, extend: bool) {
        let all = lines(&self.doc);
        if let Some(line) = if end { all.last() } else { all.first() } {
            self.go(edge_of(&self.doc, *line, end), extend);
        }
    }

    /// Holds what is between two lines, if that takes no caret. A table can be walked through
    /// with the keys that go sideways.
    fn meets_whole(&mut self, line: Id, next: Option<Id>, forward: bool, tables: bool) -> bool {
        let top = self.top_of(line);
        if next.is_some_and(|n| self.top_of(n) == top) {
            return false;
        }
        let Some(beside) = self.beside_top(top, forward).filter(|b| self.wholes().contains(b)) else { return false };
        if !tables && matches!(self.doc.kind(beside), Kind::Table { .. }) {
            return false;
        }
        self.focus_whole(beside);
        true
    }
    pub(super) fn beside_top(&self, top: Id, forward: bool) -> Option<Id> {
        let at = self.doc.index_in_parent(top)?;
        let at = if forward { at + 1 } else { at.checked_sub(1)? };
        self.doc.children(ROOT).get(at).copied()
    }

    /// Up and down. `x` is where the caret wants to be, which it keeps on its way through
    /// shorter lines.
    pub fn vertically(&mut self, to: Vertical, extend: bool, x: f32, text: &dyn Geometry) {
        let down = to == Vertical::Down;
        if self.whole.is_some() {
            return self.off_whole(down);
        }
        let Some((line, at)) = self.caret_line() else { return };
        let (Some(caret), Some(bounds)) = (text.caret(line, at), text.bounds(line)) else { return };
        let y = if down { caret.bottom() + caret.h / 2.0 } else { caret.y - caret.h / 2.0 };
        if y > bounds.y && y < bounds.bottom() {
            let offset = text.offset_at(line, Point::new(x, y)).unwrap_or(at);
            return self.go(in_line(&self.doc, line, offset), extend);
        }
        // Cells side by side are neither above nor below each other.
        let all: Vec<(Id, Rect)> = lines(&self.doc).into_iter().filter_map(|l| Some((l, text.bounds(l)?))).collect();
        let Some(i) = all.iter().position(|(l, _)| *l == line) else { return };
        let beyond = |r: &Rect| if down { r.y >= bounds.bottom() - 1.0 } else { r.bottom() <= bounds.y + 1.0 };
        let first = if down {
            all[i + 1..].iter().find(|(_, r)| beyond(r))
        } else {
            all[..i].iter().rev().find(|(_, r)| beyond(r))
        };
        let next = first.map(|(first, near)| {
            let level = |r: &Rect| r.y < near.bottom() && near.y < r.bottom();
            let over = all.iter().find(|(_, r)| level(r) && r.x <= x && x < r.right());
            over.map_or((*first, *near), |(l, r)| (*l, *r))
        });
        if !extend && self.meets_whole(line, next.map(|(l, _)| l), down, true) {
            return;
        }
        match next {
            Some((next, r)) => {
                let y = if down { r.y + caret.h / 2.0 } else { r.bottom() - caret.h / 2.0 };
                let y =
                    text.caret(next, if down { 0 } else { text_of(&self.doc, next).len() }).map_or(y, |c| c.center().y);
                let offset = text.offset_at(next, Point::new(x, y)).unwrap_or(0);
                self.go(in_line(&self.doc, next, offset), extend);
            }
            None => self.go(edge_of(&self.doc, line, down), extend),
        }
    }

    // What is held as a whole.

    pub fn focus_whole(&mut self, block: Id) {
        if !self.wholes().contains(&block) {
            return;
        }
        self.set_selection(None);
        if self.mode != Mode::View {
            self.whole = Some(block);
        }
    }
    pub fn whole(&self) -> Option<Id> {
        self.whole
    }
    fn off_whole(&mut self, forward: bool) {
        let Some(next) = self.whole.and_then(|w| self.beside_top(w, forward)) else { return };
        if self.wholes().contains(&next) {
            self.focus_whole(next);
        } else {
            self.go(edge_of(&self.doc, next, !forward), false);
        }
    }

    /// The run of text the caret is in. One is made where there is none.
    pub(super) fn caret_run(&mut self) -> Option<crate::md::edit::Caret> {
        let at = self.focus()?;
        if let Some(found) = to_text(&self.doc, at) {
            return Some(found);
        }
        super::typing::run_in(&mut self.doc, at.node).map(|node| crate::md::edit::Caret { node, offset: 0 })
    }
    pub(super) fn line_or_self(&self, id: Id) -> Id {
        line_of(&self.doc, id).unwrap_or(id)
    }
}

//! Empty blocks across a save.
//!
//! Markdown has no empty paragraph, so a line the reader opened and left empty is not in the file,
//! and would be gone from the screen as soon as that is read again. They are found before and
//! opened again after.

use super::{
    Editor, Pos,
    place::{at_index, edge_of, follow},
};
use crate::md::{
    Doc, Id, Kind,
    node::ROOT,
    opened::{self, Like, cannot_be_empty, is_blank, is_opened},
};

pub(super) struct Ghost {
    /// Among all top blocks, and among those that the file has.
    at: usize,
    real: usize,
    /// From the top block down: an item, the list in it, an item of that.
    path: Vec<usize>,
    real_path: Vec<usize>,
    /// The file does have it. Only the caret needs help to get back into it.
    keep: bool,
    pub caret: bool,
    like: Option<Like>,
}

impl Ghost {
    pub fn move_to(&mut self, block: usize) {
        self.real = block;
    }
}

impl Editor {
    /// Where the block with the caret belongs in the same document read again, which someone else may have changed: an
    /// empty one is after the block that it was after.
    pub(super) fn follow_caret_block(&self, doc: &Doc) -> Option<usize> {
        let tops = self.doc.children(ROOT);
        let at = tops.iter().position(|id| self.holds_caret(*id))?;
        let is_there = |id: &&Id| !self.is_gone(**id);
        let (beside, is_end) = match tops[at] {
            own if !self.is_gone(own) => (own, false),
            _ => match tops[..at].iter().rfind(is_there) {
                Some(before) => (*before, true),
                None => (*tops[at..].iter().find(is_there)?, false),
            },
        };
        let index = follow(&self.doc, doc, edge_of(&self.doc, beside, is_end));
        let node = at_index(doc, index, !is_end)?.node;
        let top = doc.children(ROOT).iter().position(|id| *id == node || doc.is_in(node, *id))?;
        Some(top + usize::from(is_end))
    }

    /// Whether a block will not be in the file.
    pub(super) fn is_gone(&self, id: Id) -> bool {
        let top = *self.doc.kind(id) == Kind::Paragraph && self.doc.parent(id) == Some(ROOT);
        (top || is_opened(&self.doc, id)) && is_blank(&self.doc, id)
    }
    pub(super) fn real_blocks(&self) -> usize {
        self.doc.children(ROOT).iter().filter(|id| !self.is_gone(**id)).count()
    }

    fn holds_caret(&self, id: Id) -> bool {
        self.selection.is_some_and(|s| s.focus.node == id || self.doc.is_in(s.focus.node, id))
    }

    pub(super) fn ghosts(&self) -> Vec<Ghost> {
        let mut out = vec![];
        let mut real = 0;
        for (at, &top) in self.doc.children(ROOT).iter().enumerate() {
            let ghost = |path: Vec<usize>, real_path: Vec<usize>, keep, caret, like| Ghost {
                at,
                real,
                path,
                real_path,
                keep,
                caret,
                like,
            };
            let caret = self.holds_caret(top);
            if self.is_gone(top) {
                out.push(ghost(vec![], vec![], false, caret, None));
                continue;
            }
            let kind = self.doc.kind(top);
            let quote = matches!(kind, Kind::Blockquote { .. });
            if (quote || matches!(kind, Kind::Heading { .. } | Kind::CodeBlock { .. }))
                && caret
                && is_blank(&self.doc, top)
            {
                out.push(ghost(vec![], vec![], true, true, None));
            }
            if quote {
                let mut real_item = 0;
                for (item, &id) in self.doc.children(top).iter().enumerate() {
                    if is_opened(&self.doc, id) && is_blank(&self.doc, id) {
                        out.push(ghost(vec![item], vec![real_item], false, self.holds_caret(id), None));
                    } else {
                        real_item += 1;
                    }
                }
            }
            if matches!(kind, Kind::List { .. }) {
                self.items(top, &[], &[], &mut |path, real_path, keep, caret, like| {
                    out.push(ghost(path, real_path, keep, caret, Some(like)));
                });
            }
            real += 1;
        }
        out
    }

    fn items(
        &self,
        list: Id,
        path: &[usize],
        real_path: &[usize],
        found: &mut dyn FnMut(Vec<usize>, Vec<usize>, bool, bool, Like),
    ) {
        let doc = &self.doc;
        let Kind::List { ordered, .. } = *doc.kind(list) else { return };
        let (marker, task) = match doc.children(list).first().map(|i| doc.kind(*i)) {
            Some(Kind::ListItem { marker, task, .. }) => (*marker, task.is_some()),
            _ => ('-', false),
        };
        let like = Like { ordered, marker, task };
        let mut real_item = 0;
        for (item, &id) in doc.children(list).iter().enumerate() {
            let (here, real_here) = ([path, &[item]].concat(), [real_path, &[real_item]].concat());
            if self.is_gone(id) || cannot_be_empty(doc, id) {
                found(here, real_here, false, self.holds_caret(id), like);
                continue;
            }
            if is_blank(doc, id) && self.holds_caret(id) {
                found(here.clone(), real_here.clone(), true, true, like);
            }
            for (block, &child) in doc.children(id).iter().enumerate() {
                self.items(child, &[&here[..], &[block]].concat(), &[&real_here[..], &[block]].concat(), found);
            }
            real_item += 1;
        }
    }

    fn list_at(&self, top: Id, path: &[usize]) -> Option<Id> {
        let is_list = |id: &Id| matches!(self.doc.kind(*id), Kind::List { .. });
        let child = |of: Id, i: usize| self.doc.children(of).get(i).copied();
        path.chunks(2).try_fold(Some(top).filter(is_list)?, |list, step| {
            child(child(list, step[0])?, *step.get(1)?).filter(is_list)
        })
    }
    fn item_at(&self, top: Id, path: &[usize]) -> Option<Id> {
        let (last, before) = path.split_last()?;
        self.doc.children(self.list_at(top, before)?).get(*last).copied()
    }

    /// Opens one again, or finds it if the file has it after all.
    pub(super) fn reopen(&mut self, ghost: &Ghost, exact: bool) -> Option<Id> {
        let (at, path) = if exact { (ghost.at, &ghost.path) } else { (ghost.real, &ghost.real_path) };
        let top = self.doc.children(ROOT).get(at).copied();
        if ghost.keep {
            let list = top.filter(|t| matches!(self.doc.kind(*t), Kind::List { .. }));
            return if path.is_empty() || list.is_none() { top } else { self.item_at(list?, path) };
        }
        let Some((&item, before)) = path.split_last() else { return Some(opened::paragraph_at(&mut self.doc, at)) };
        let top = top?;
        if matches!(self.doc.kind(top), Kind::Blockquote { .. }) {
            let after = *self.doc.children(top).get(item.checked_sub(1)?)?;
            return opened::paragraph_in(&mut self.doc, top, after);
        }
        match self.list_at(top, before) {
            Some(list) if item > 0 => {
                let after = *self.doc.children(list).get(item - 1)?;
                opened::item_after(&mut self.doc, after)
            }
            Some(list) => {
                let first = *self.doc.children(list).first()?;
                opened::item_before(&mut self.doc, first)
            }
            // The whole list was only this item.
            None if item == 0 && path.len() >= 3 => {
                let owner = self.item_at(top, &path[..path.len() - 2])?;
                Some(opened::nested_list(&mut self.doc, owner, ghost.like?))
            }
            None => None,
        }
    }

    /// Puts the caret into a block that was just opened or emptied.
    pub(super) fn caret_into(&mut self, block: Id) {
        if self.wholes().contains(&block) {
            return self.focus_whole(block);
        }
        let shown = super::place::shown_children(&self.doc, block);
        let target = match self.doc.kind(block) {
            Kind::ListItem { .. } => shown.first().copied(),
            Kind::Blockquote { .. } => shown.last().copied(),
            _ => None,
        };
        let pos: Pos = super::place::edge_of(&self.doc, target.unwrap_or(block), true);
        self.whole = None;
        self.selection = Some(super::Selection::at(pos));
    }
}

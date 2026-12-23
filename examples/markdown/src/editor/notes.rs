//! Comments: what the margin shows, and writing them.

use super::{
    Editor, Mode, Pos,
    place::{at_index, id_of, index_of, line_of, note_on, offset_in_line, ordered},
    rewrite::Marks,
};
use crate::md::{
    Id, Kind, Mark,
    commit::{inline_ids, next_id},
    edit::{CommentRefusal, add_comment, edit_comment, is_wrappable, one_line, remove_comment},
    endmatter::COMMENTS,
    format::wrap_comment,
    history::Made,
    node::ROOT,
};

#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    pub by: String,
    pub at: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    /// `None` until it is written.
    pub id: Option<String>,
    pub text: String,
    pub by: String,
    pub at: String,
    pub replies: Vec<Reply>,
    /// Where its words start: the line and the offset in it.
    pub place: Option<(Id, usize)>,
    /// The caret is in its words.
    pub active: bool,
}

/// A comment being written about the words between two places, as [`index_of`] counts them.
#[derive(Clone, Debug, PartialEq)]
pub struct Composer {
    from: usize,
    to: usize,
    pub refused: Option<CommentRefusal>,
}

/// Why words cannot have a comment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhyNot {
    Metadata,
    Blocks,
    Code,
    Marker,
}
impl WhyNot {
    pub fn text(self) -> &'static str {
        match self {
            WhyNot::Metadata => "The comments in this file can't be read, so none can be added.",
            WhyNot::Blocks => "Select some words to comment on.",
            WhyNot::Code => "There can't be a comment in code.",
            WhyNot::Marker => "There is a suggestion or a comment in these words already.",
        }
    }
}

impl Editor {
    fn comments(&self) -> Vec<Id> {
        let is_note = |id: &Id| matches!(self.doc.kind(*id), Kind::Comment { .. });
        self.doc.walk(ROOT).into_iter().filter(is_note).collect()
    }

    pub fn notes(&self) -> Vec<Note> {
        let active = self.active_note();
        let entry = |id: &str| self.metadata.get(COMMENTS, id).filter(|_| self.metadata_ok);
        let of = |entry: &crate::md::endmatter::Entry, key: &str| entry.get(key).unwrap_or_default().to_owned();
        let note = |comment: Id| {
            let Kind::Comment { value, tag, .. } = self.doc.kind(comment) else { unreachable!("filtered") };
            let own = tag.id.as_deref().and_then(entry);
            let replies = tag.id.iter().flat_map(|id| self.metadata.replies(id)).filter_map(|id| {
                let reply = entry(&id)?;
                Some(Reply { by: of(&reply, "by"), at: of(&reply, "at"), text: reply.get("body")?.to_owned() })
            });
            Note {
                id: tag.id.clone(),
                text: value.clone(),
                by: match &own {
                    Some(entry) => of(entry, "by"),
                    None if tag.id.is_none() => self.author.name.clone(),
                    None => String::new(),
                },
                at: own.as_ref().map(|e| of(e, "at")).unwrap_or_default(),
                replies: replies.collect(),
                place: self.place_of(comment),
                active: active == Some(comment),
            }
        };
        self.comments().into_iter().map(note).collect()
    }

    /// The highlights that a note is about: one in each block.
    fn highlights(&self, comment: Id) -> Vec<Id> {
        let Kind::Comment { anchor, tag, .. } = self.doc.kind(comment) else { return vec![] };
        let same = |id: &Id| match self.doc.kind(*id) {
            Kind::Critic { mark: Mark::Highlight, tag: own } => {
                *anchor == Some(*id)
                    || (tag.id.is_some() && own.id == tag.id)
                    || (tag.group.is_some() && own.group == tag.group)
            }
            _ => false,
        };
        self.doc.walk(ROOT).into_iter().filter(same).collect()
    }
    fn place_of(&self, comment: Id) -> Option<(Id, usize)> {
        let start = self.highlights(comment).first().copied().unwrap_or(comment);
        offset_in_line(&self.doc, Pos { node: start, offset: 0 })
    }

    /// The note whose words the caret is in.
    fn active_note(&self) -> Option<Id> {
        let node = self.selection?.focus.node;
        let is_highlight = |id: &Id| self.doc.kind(*id).is_mark(Mark::Highlight);
        let inside = std::iter::once(node).chain(self.doc.ancestors(node)).find(is_highlight)?;
        note_on(&self.doc, inside)
            .or_else(|| self.comments().into_iter().find(|c| self.highlights(*c).contains(&inside)))
    }
    pub(super) fn active_highlights(&self) -> Vec<Id> {
        self.active_note().map(|note| self.highlights(note)).unwrap_or_default()
    }

    // Writing one.

    /// Whether the selection can have a comment. `None` without words selected.
    pub fn can_comment(&self) -> Option<Result<(), WhyNot>> {
        let (from, to) = self.selection.filter(|s| !s.is_caret()).and(self.range())?;
        if !self.metadata_ok {
            return Some(Err(WhyNot::Metadata));
        }
        let (Some(first), Some(last)) = (line_of(&self.doc, from.node), line_of(&self.doc, to.node)) else {
            return Some(Err(WhyNot::Blocks));
        };
        let nodes = self.doc.walk(ROOT);
        let at = |id: Id| nodes.iter().position(|n| *n == id).unwrap_or(0);
        let touched = &nodes[at(from.node)..=at(to.node).max(at(from.node))];
        let code = |id: Id| matches!(self.doc.kind(id), Kind::CodeBlock { .. });
        if code(first) || code(last) || touched.iter().any(|n| code(*n)) {
            return Some(Err(WhyNot::Code));
        }
        let critic =
            |id: Id| self.doc.kind(id).tag().is_some() || matches!(self.doc.kind(id), Kind::SubOld | Kind::SubNew);
        if touched.iter().any(|n| critic(*n) || self.doc.ancestors(*n).any(critic)) {
            return Some(Err(WhyNot::Marker));
        }
        self.selected_text().filter(|t| !t.trim().is_empty()).map(|_| Ok(()))
    }

    pub fn composer(&self) -> Option<&Composer> {
        self.composer.as_ref()
    }
    /// Where the words are that a comment is being written about.
    pub fn composer_place(&self) -> Option<(Id, usize)> {
        let at = at_index(&self.doc, self.composer.as_ref()?.from, true)?;
        offset_in_line(&self.doc, at)
    }
    pub(super) fn composer_range(&self) -> Option<(usize, usize)> {
        self.composer.as_ref().map(|c| (c.from, c.to))
    }
    pub fn start_comment(&mut self) {
        if self.mode == Mode::View || self.can_comment() != Some(Ok(())) {
            return;
        }
        let Some((from, to)) = self.range() else { return };
        self.close_notes();
        self.composer = Some(Composer { from: index_of(&self.doc, from), to: index_of(&self.doc, to), refused: None });
    }
    pub fn submit_comment(&mut self, text: &str) {
        let Some(Composer { from, to, .. }) = self.composer.clone() else { return };
        let ends = at_index(&self.doc, from, true).zip(at_index(&self.doc, to, false));
        let text = one_line(text);
        let refusal = if text.is_empty() {
            Some(CommentRefusal::EmptyBody)
        } else if !is_wrappable(&text) {
            Some(CommentRefusal::BodyUnwrappable)
        } else {
            match ends {
                None => Some(CommentRefusal::EmptyRange),
                // Words of one run need no rewrite.
                Some((a, b)) if a.node == b.node && self.doc.kind(a.node).is_text() => {
                    let done = add_comment(&mut self.doc, a.node, a.offset, b.offset, &text);
                    if done.is_ok() {
                        self.selection = None;
                        self.noted();
                    }
                    done.err()
                }
                Some((a, b)) => {
                    let done = self.reformat(Marks::Range(a, b), |doc, select| wrap_comment(doc, select, &text));
                    (!done).then_some(CommentRefusal::RangeUnwrappable)
                }
            }
        };
        match refusal {
            Some(refusal) => self.composer = Some(Composer { from, to, refused: Some(refusal) }),
            None => self.close_notes(),
        }
    }

    pub fn editing_note(&self) -> Option<usize> {
        self.editing
    }
    pub fn replying_to(&self) -> Option<usize> {
        self.replying
    }
    pub fn edit_note(&mut self, index: usize) {
        self.close_notes();
        self.editing = Some(index);
    }
    pub fn reply_to(&mut self, index: usize) {
        self.close_notes();
        self.replying = Some(index);
    }
    pub fn close_notes(&mut self) {
        self.composer = None;
        self.editing = None;
        self.replying = None;
    }

    pub fn save_note(&mut self, index: usize, text: &str) {
        let Some(comment) = self.comments().get(index).copied() else { return };
        if self.mode != Mode::View && self.metadata_ok && edit_comment(&mut self.doc, comment, text) {
            self.close_notes();
            self.noted();
        }
    }
    /// With its replies, which would answer nothing.
    pub fn delete_note(&mut self, index: usize) {
        let Some(comment) = self.comments().get(index).copied() else { return };
        if self.mode == Mode::View || !self.metadata_ok {
            return;
        }
        if let Some(id) = self.doc.kind(comment).tag().and_then(|t| t.id.clone()) {
            for id in self.metadata.replies(&id).into_iter().chain([id]) {
                self.metadata.remove(COMMENTS, &id);
            }
            self.entries_changed = true;
        }
        let at = self.selection.map(|s| (index_of(&self.doc, s.anchor), index_of(&self.doc, s.focus)));
        remove_comment(&mut self.doc, comment);
        self.selection = at.and_then(|(anchor, focus)| {
            let place = |at| at_index(&self.doc, at, false);
            Some(super::Selection { anchor: place(anchor)?, focus: place(focus)? })
        });
        self.close_notes();
        self.noted();
    }
    pub fn save_reply(&mut self, index: usize, text: &str) {
        let comment = self.comments().get(index).copied();
        let parent = comment.and_then(|c| self.doc.kind(c).tag()?.id.clone());
        let Some(parent) = parent.filter(|_| self.mode != Mode::View && self.metadata_ok && !text.trim().is_empty())
        else {
            return;
        };
        let mut used = inline_ids(&self.doc);
        used.extend(self.metadata.ids(None));
        let (by, at) = (self.author.name.clone(), (self.author.now)());
        let entry = [("by", &*by), ("at", &*at), ("re", &*parent), ("body", text.trim())];
        self.metadata.upsert(COMMENTS, &next_id('c', &used), &entry);
        self.entries_changed = true;
        self.close_notes();
        self.noted();
    }
    fn noted(&mut self) {
        self.record(Made::Note, None);
    }

    /// The id of the note or suggestion that the caret is in.
    pub fn marker_here(&self) -> Option<String> {
        let (from, _) = ordered(&self.doc, self.selection?);
        id_of(&self.doc, from.node)
    }
}

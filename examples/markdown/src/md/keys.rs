//! What a key does at a caret. It acts on the character beside it, by what that is:
//!
//! | the character is | Backspace and Delete | the caret ends |
//! |---|---|---|
//! | text | strike it: `{--x--}` | past it |
//! | in an addition | remove it | where it was |
//! | struck | give it back | past it |
//!
//! That is Suggest mode. In Edit mode (`*_direct`) keys change the file itself, whatever the
//! character is. Neither changes words that a note is about.

use super::{
    edit::*,
    node::{Doc, Id, Kind, Mark},
};

/// Where a press left the caret, or why it did nothing. `Err(None)`: there was nothing to do.
pub type Press = Result<Caret, Option<Refusal>>;

/// Characters of one run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reach {
    pub node: Id,
    pub start: usize,
    pub end: usize,
}

/// Backspace or Delete over characters of one run. `forward` says on which side of them the caret
/// ends.
pub fn erase(doc: &mut Doc, reach: Reach, forward: bool) -> Press {
    let press = erase_at(doc, reach, forward);
    settle(doc, press)
}

pub fn insert(doc: &mut Doc, at: Caret, text: &str) -> Press {
    let press = insert_at(doc, at, text);
    settle(doc, press)
}

/// Backspace or Delete over a selection in several runs. Each block strikes its own part, since no
/// marker goes over a blank line, but they are one group: one thing to accept or refuse.
///
/// Text goes, additions go, and what is struck stays so. Only when all of it is struck already is
/// it all given back.
pub fn erase_across(doc: &mut Doc, reach: &[Reach], forward: bool) -> Press {
    // Before anything changes.
    if reach.iter().any(|r| in_anchored(doc, r.node)) {
        return Err(Some(Refusal::Anchored));
    }
    let giving = reach.iter().all(|r| is_struck(doc, r.node));
    let group = next_group(doc);
    let (mut first, mut last) = (None, None);
    // From the back: splitting a run does not move what is before.
    for one in reach.iter().rev() {
        let ends = if giving {
            give_back(doc, one.node, one.start, one.end)
                .map(|given| (Caret { node: given, offset: 0 }, Caret { node: given, offset: doc.text(given).len() }))
        } else {
            strike_at(doc, *one, &group)
        };
        if let Some((start, end)) = ends {
            first = Some(start);
            last = last.or(Some(end));
        }
    }
    let caret = if forward { last } else { first };
    settle(doc, caret.ok_or(None))
}

/// Types over a selection in several runs. The words go after the last of them.
pub fn overwrite_across(doc: &mut Doc, reach: &[Reach], text: &str) -> Press {
    let struck = erase_across(doc, reach, true)?;
    let typed = insert_at(doc, struck, text).or(Ok(struck));
    settle(doc, typed)
}

/// What a selection does to its part of one run, and the caret at each end of that.
fn strike_at(doc: &mut Doc, Reach { node, start, end }: Reach, group: &str) -> Option<(Caret, Caret)> {
    if start >= end || is_struck(doc, node) {
        return None;
    }
    if marker_around(doc, node).is_some() {
        delete_text(doc, node, start, end).ok()?;
        let at = Caret { node, offset: start };
        return Some((at, at));
    }
    let marker = begin_deletion(doc, node, start, end, Some(group))?;
    Some((edge(doc, marker, false)?, edge(doc, marker, true)?))
}

/// Types over a selection in one run: strikes it, and types after it.
pub fn overwrite(doc: &mut Doc, reach: Reach, text: &str) -> Press {
    let struck = erase_at(doc, reach, true)?;
    let typed = insert_at(doc, struck, text).or(Ok(struck));
    settle(doc, typed)
}

fn settle(doc: &mut Doc, press: Press) -> Press {
    let caret = press?;
    Ok(normalize(doc, Some(caret)).unwrap_or(caret))
}

fn erase_at(doc: &mut Doc, Reach { node, start, end }: Reach, forward: bool) -> Press {
    if start >= end {
        return Err(None);
    }
    if in_anchored(doc, node) {
        return Err(Some(Refusal::Anchored));
    }
    if is_struck(doc, node) {
        let given = give_back(doc, node, start, end).ok_or(Some(Refusal::InDeletion))?;
        return Ok(Caret { node: given, offset: if forward { doc.text(given).len() } else { 0 } });
    }
    if marker_around(doc, node).is_some() {
        delete_text(doc, node, start, end).map_err(|_| None)?;
        return Ok(Caret { node, offset: start });
    }
    let marker = begin_deletion(doc, node, start, end, None).ok_or(None)?;
    edge(doc, marker, forward).ok_or(None)
}

fn insert_at(doc: &mut Doc, Caret { node, offset }: Caret, text: &str) -> Press {
    if text.is_empty() {
        return Err(None);
    }
    if in_anchored(doc, node) {
        return Err(Some(Refusal::Anchored));
    }
    let marker = if let Some((marker, before)) = insertion_escape(doc, node, offset) {
        begin_insertion_beside(doc, marker, before, text).ok_or(Some(Refusal::InDeletion))?
    } else if marker_around(doc, node).is_some() {
        insert_text(doc, node, offset, text).map_err(|_| None)?;
        return Ok(Caret { node, offset: offset + text.len() });
    } else {
        begin_insertion(doc, node, offset, text).ok_or(None)?
    };
    edge(doc, marker, true).ok_or(None)
}

/// An end of a marker's own words.
fn edge(doc: &Doc, marker: Id, last: bool) -> Option<Caret> {
    let mut runs = doc.children(marker).iter().copied().filter(|c| doc.kind(*c).is_text());
    let node = if last { runs.next_back() } else { runs.next() }?;
    Some(Caret { node, offset: if last { doc.text(node).len() } else { 0 } })
}

/// Takes out what an edit emptied, leaving an empty run with its bytes: `****` would be a rule.
fn tidy(doc: &mut Doc, at: Caret) -> Caret {
    fn says_nothing(doc: &Doc, id: Id) -> bool {
        match doc.kind(id) {
            Kind::Text { value, .. } => value.is_empty(),
            kind => kind.is_parent() && doc.children(id).iter().all(|c| says_nothing(doc, *c)),
        }
    }
    if !doc.text(at.node).is_empty() {
        return at;
    }
    // Not a half of a substitution: `{~~old~>~~}` still is one.
    let wraps = |kind: &Kind| kind.is_format() || matches!(kind, Kind::Link(_) | Kind::Critic { .. });
    let gone = doc.ancestors(at.node).take_while(|a| wraps(doc.kind(*a)) && says_nothing(doc, *a)).last();
    let place = gone.and_then(|gone| Some((gone, doc.parent(gone)?, doc.index_in_parent(gone)?)));
    let Some((gone, parent, index)) = place else { return Caret { node: at.node, offset: 0 } };
    let run = doc.create(Kind::text(""), vec![]);
    doc[run].span = doc[gone].span;
    let was = doc[parent].dirty;
    doc.splice(parent, index, 1, &[run]);
    doc[parent].dirty = was;
    Caret { node: run, offset: 0 }
}

fn replaced(doc: &Doc, Reach { node, start, end }: Reach, text: &str) -> String {
    let value = doc.text(node);
    format!("{}{text}{}", &value[..start], &value[end..])
}

/// Types into the file.
pub fn insert_direct(doc: &mut Doc, at: Caret, text: &str) -> Press {
    if text.is_empty() {
        return Err(None);
    }
    overwrite_direct(doc, Reach { node: at.node, start: at.offset, end: at.offset }, text)
}

pub fn erase_direct(doc: &mut Doc, reach: Reach) -> Press {
    if reach.start >= reach.end {
        return Err(None);
    }
    overwrite_direct(doc, reach, "")
}

pub fn overwrite_direct(doc: &mut Doc, reach: Reach, text: &str) -> Press {
    if in_anchored(doc, reach.node) {
        return Err(Some(Refusal::Anchored));
    }
    let value = replaced(doc, reach, text);
    rewrite(doc, reach.node, value);
    Ok(tidy(doc, Caret { node: reach.node, offset: reach.start + text.len() }))
}

/// Takes a selection in several runs out of the file, and puts `text` where it began. The blocks
/// stay apart: joining them is `format::close_across`.
pub fn erase_direct_across(doc: &mut Doc, reach: &[Reach], text: &str) -> Press {
    if reach.iter().any(|r| in_anchored(doc, r.node)) {
        return Err(Some(Refusal::Anchored));
    }
    let (first, rest) = reach.split_first().ok_or(None)?;
    for one in rest.iter().rev() {
        overwrite_direct(doc, *one, "")?;
    }
    overwrite_direct(doc, *first, text)
}

/// Whether a run is in words that were added.
pub fn is_added(doc: &Doc, id: Id) -> bool {
    marker_around(doc, id).is_some_and(|m| doc.kind(m).is_mark(Mark::Ins) || *doc.kind(m) == Kind::SubNew)
}

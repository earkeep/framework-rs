//! Writing the changes to a file that someone else may write to as well.
//!
//! The writer gets the hash of what we read, and answers with the file's text if that is no longer
//! it. The changes are then put where the words they replace stand now. If those are gone or stand
//! twice, nothing is written: a suggestion on the wrong sentence is worse than none.

use super::{
    endmatter::{self, Found, METADATA},
    frontmatter,
    node::Doc,
    print::collect_edits,
    splice::{Edit, apply, diff},
};

pub enum Answer {
    Written { hash: String },
    Conflict { text: String, hash: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Written,
    Conflict,
    Unchanged,
}

/// The file as it is now, whoever wrote it.
#[derive(Clone, Debug, PartialEq)]
pub struct Flushed {
    pub outcome: Outcome,
    pub text: String,
    pub hash: String,
}

/// Where the words a change replaces are in `text`: where they were, or the only other place.
pub fn rebase(text: &str, edit: &Edit, before: &str) -> Option<usize> {
    if text.get(edit.start..edit.end) == Some(before) {
        return Some(edit.start);
    }
    let first = text.find(before)?;
    let next = first + text[first..].chars().next().map_or(1, char::len_utf8);
    text.get(next..).is_none_or(|rest| !rest.contains(before)).then_some(first)
}

/// A change of `disk` as one of `theirs`. `None` if it is not certain where it goes.
fn moved(edit: Edit, disk: &str, theirs: &str) -> Option<Edit> {
    let before = &disk[edit.start..edit.end];
    if edit.label == METADATA {
        let front = frontmatter::find(theirs).map_or(0, |f| f.end);
        if before.trim().is_empty() {
            // A first block of metadata goes to their end, unless they have made one themselves.
            let none = endmatter::find(theirs, front) == Found::None;
            let start = theirs.trim_end_matches('\n').len();
            return none.then_some(Edit { start, end: theirs.len(), ..edit });
        }
        return theirs.ends_with(before).then(|| Edit {
            start: theirs.len() - before.len(),
            end: theirs.len(),
            ..edit
        });
    }
    if !before.is_empty() || edit.start == 0 {
        let start = rebase(theirs, &edit, before)?;
        return Some(Edit { start, end: start + before.len(), ..edit });
    }
    // Something new replaces no words that would say where it goes. Those before it do.
    let from = disk.floor_char_boundary(edit.start.saturating_sub(40));
    let near = Edit { start: from, end: edit.start, ..edit.clone() };
    let at = rebase(theirs, &near, &disk[from..edit.start])? + edit.start - from;
    Some(Edit { start: at, end: at, ..edit })
}

/// `base` is what the document was read from, `disk` what the file holds. After an undo they
/// differ. `extra` is what is not in the document: its metadata.
pub fn flush(
    doc: &Doc,
    base: &str,
    hash: &str,
    write: &mut dyn FnMut(&str, &str) -> Answer,
    extra: &[Edit],
    disk: &str,
) -> Result<Flushed, String> {
    let mut edits = collect_edits(doc);
    edits.extend_from_slice(extra);
    let text = apply(base, &edits)?;
    // Something typed and taken back leaves marks in the tree, and none in the text.
    if text == disk {
        return Ok(Flushed { outcome: Outcome::Unchanged, text, hash: hash.to_owned() });
    }
    let edits = if base == disk { edits } else { vec![diff(disk, &text, "restored")] };
    let (theirs, their_hash) = match write(&text, hash) {
        Answer::Written { hash } => return Ok(Flushed { outcome: Outcome::Written, text, hash }),
        Answer::Conflict { text, hash } => (text, hash),
    };
    let moved: Option<Vec<Edit>> = edits.into_iter().map(|edit| moved(edit, disk, &theirs)).collect();
    let lost = |text, hash| Ok(Flushed { outcome: Outcome::Conflict, text, hash });
    let Some(second) = moved.and_then(|edits| apply(&theirs, &edits).ok()) else { return lost(theirs, their_hash) };
    match write(&second, &their_hash) {
        Answer::Written { hash } => Ok(Flushed { outcome: Outcome::Written, text: second, hash }),
        Answer::Conflict { text, hash } => lost(text, hash),
    }
}

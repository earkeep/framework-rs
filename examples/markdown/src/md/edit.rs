//! Changing the tree: striking, adding, giving back, and folding what is left into the least
//! CriticMarkup that says it.
//!
//! CriticMarkup does not nest, and it cannot be escaped. Hence most of the rules here: what cannot
//! be typed into a marker is typed beside it, and words that hold a closing sequence are not wrapped.

use super::{
    node::{Doc, Id, Kind, Mark, ROOT, Span, Tag},
    print::places,
};

/// Between two characters of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caret {
    pub node: Id,
    pub offset: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A note is about these words.
    Anchored,
    InDeletion,
}

/// The marker a node is in, or is. The halves of a substitution count for themselves.
pub fn marker_around(doc: &Doc, id: Id) -> Option<Id> {
    std::iter::once(id)
        .chain(doc.ancestors(id))
        .find(|id| matches!(doc.kind(*id), Kind::Critic { .. } | Kind::SubOld | Kind::SubNew))
}

pub fn is_struck(doc: &Doc, id: Id) -> bool {
    marker_around(doc, id).is_some_and(|m| strikes(doc.kind(m)))
}
fn strikes(kind: &Kind) -> bool {
    kind.is_mark(Mark::Del) || *kind == Kind::SubOld
}

/// Whether a highlight has a note: the note directly follows it. The highlights of a note over
/// several blocks have its id themselves.
pub fn is_anchored(doc: &Doc, id: Id) -> bool {
    let Kind::Critic { mark: Mark::Highlight, tag } = doc.kind(id) else { return false };
    if tag.id.is_some() || tag.group.is_some() {
        return true;
    }
    let next = || doc.children(doc.parent(id)?).get(doc.index_in_parent(id)? + 1).copied();
    next().is_some_and(|n| matches!(doc.kind(n), Kind::Comment { .. }))
}
pub fn in_anchored(doc: &Doc, id: Id) -> bool {
    marker_around(doc, id).is_some_and(|m| is_anchored(doc, m))
}

/// Whether words may change where they stand.
pub fn editable(doc: &Doc, id: Id) -> Result<(), Refusal> {
    match marker_around(doc, id) {
        Some(m) if is_anchored(doc, m) => Err(Refusal::Anchored),
        Some(m) if strikes(doc.kind(m)) => Err(Refusal::InDeletion),
        _ => Ok(()),
    }
}

/// Changes a run in place. It remembers what it was read as, so that the escapes around the
/// change stay.
pub fn rewrite(doc: &mut Doc, id: Id, to: String) {
    if let Kind::Text { value, original } = &mut doc[id].kind {
        original.get_or_insert_with(|| value.clone());
        *value = to;
    }
    doc.mark_dirty(id);
}

/// `offset`, moved into the run and to the start of a character.
fn within(text: &str, offset: usize) -> usize {
    text.floor_char_boundary(offset.min(text.len()))
}

pub fn insert_text(doc: &mut Doc, id: Id, offset: usize, text: &str) -> Result<(), Refusal> {
    editable(doc, id)?;
    let mut value = doc.text(id).to_owned();
    value.insert_str(within(&value, offset), text);
    rewrite(doc, id, value);
    Ok(())
}

pub fn delete_text(doc: &mut Doc, id: Id, start: usize, end: usize) -> Result<(), Refusal> {
    editable(doc, id)?;
    let mut value = doc.text(id).to_owned();
    let (start, end) = (within(&value, start), within(&value, end));
    if start < end {
        value.replace_range(start..end, "");
        rewrite(doc, id, value);
    }
    Ok(())
}

/// Where words go that are typed in struck ones: beside the marker, and before it only from its
/// very start.
pub fn insertion_escape(doc: &Doc, id: Id, offset: usize) -> Option<(Id, bool)> {
    let marker = marker_around(doc, id).filter(|m| strikes(doc.kind(*m)))?;
    let first = doc.walk(marker).into_iter().find(|n| doc.kind(*n).is_text());
    Some((marker, offset == 0 && first == Some(id)))
}

/// Takes a marker off its words.
pub fn unwrap_marker(doc: &mut Doc, marker: Id) {
    let (Some(parent), Some(at)) = (doc.parent(marker), doc.index_in_parent(marker)) else { return };
    let mut words = doc.children(marker).to_vec();
    // The bytes of the marker's braces go to its outer runs, which are printed anew, or the printer would copy them
    // from between. Anything but a run, such as bold words, copies its own ends: there an empty run gets them.
    if let (Some(span), Some(&first), Some(&last)) = (doc[marker].span, words.first(), words.last()) {
        for word in &words {
            keep_spelling(doc, *word);
            doc.mark_dirty(*word);
        }
        let (from, to) = (doc[first].span.map(|s| s.start), doc[last].span.map(|s| s.end));
        if let Some(to) = to {
            if doc.kind(last).is_text() {
                doc[last].span.as_mut().expect("just read").end = span.end;
            } else {
                words.push(blank(doc, Span { start: to, end: span.end }));
            }
        }
        if let Some(from) = from {
            if doc.kind(first).is_text() {
                doc[first].span.as_mut().expect("just read").start = span.start;
            } else {
                words.insert(0, blank(doc, Span { start: span.start, end: from }));
            }
        }
    }
    doc.splice(parent, at, 1, &words);
}

/// Before a run's span stops being its own bytes: what those say that its value does not (an
/// escape, an entity) becomes a value that is printed as it is.
fn keep_spelling(doc: &mut Doc, id: Id) {
    let Kind::Text { value, original } = doc.kind(id) else { return };
    let read = original.as_ref().unwrap_or(value);
    if doc[id].span.is_none() || doc.slice(id) == read {
        return;
    }
    let spelled = super::print::respell(doc.slice(id), read, value);
    doc[id].kind = Kind::text(spelled);
}

/// The place in the source of `offset` in a run.
fn source_at(doc: &Doc, id: Id, offset: usize) -> Option<usize> {
    let span = doc[id].span?;
    let Kind::Text { value, original } = doc.kind(id) else { return None };
    let places = places(doc.slice(id), original.as_ref().unwrap_or(value));
    let found = places.and_then(|p| p.into_iter().find(|(v, _)| *v >= offset)).map(|(_, s)| s);
    Some(span.start + found.unwrap_or(offset.min(span.end - span.start)))
}

/// A piece of a run, with the bytes it stands for.
fn piece(doc: &mut Doc, id: Id, start: usize, end: usize, dirty: bool) -> Id {
    let value = doc.text(id)[start..end].to_owned();
    let span = source_at(doc, id, start).zip(source_at(doc, id, end)).map(|(start, end)| Span { start, end });
    // Where its bytes are not its characters, it says so for whoever changes it next.
    let spelled = span.is_some_and(|s| doc.source[s.start..s.end] != *value);
    let original = spelled.then(|| value.clone());
    let new = doc.create(Kind::Text { value, original }, vec![]);
    doc[new].span = span;
    doc[new].dirty = dirty;
    new
}

/// Cuts a run in two and returns the second.
fn split(doc: &mut Doc, id: Id, offset: usize) -> Option<Id> {
    let (parent, at) = (doc.parent(id)?, doc.index_in_parent(id)?);
    let offset = within(doc.text(id), offset);
    let (length, dirty) = (doc.text(id).len(), doc[id].dirty);
    if length == 0 {
        // All of its bytes are gone, and one of the two has to say so, or they would be copied.
        let tail = doc.create(Kind::text(""), vec![]);
        doc[tail].span = doc[id].span;
        doc[tail].dirty = dirty;
        doc[id].kind = Kind::text("");
        if let Some(own) = &mut doc[id].span {
            own.end = own.start;
        }
        let was = doc[parent].dirty;
        doc.splice(parent, at + 1, 0, &[tail]);
        doc[parent].dirty = was;
        return Some(tail);
    }
    let tail = piece(doc, id, offset, length, dirty);
    let head = piece(doc, id, 0, offset, dirty);
    // The run keeps its name, which a caret may hold.
    doc[id].kind = doc[head].kind.clone();
    doc[id].span = doc[head].span;
    let was = doc[parent].dirty;
    doc.splice(parent, at + 1, 0, &[tail]);
    doc[parent].dirty = was;
    Some(tail)
}

fn provisional(group: Option<&str>) -> Tag {
    Tag { id: None, provisional: true, group: group.map(str::to_owned) }
}

/// Starts adding words at a caret. The marker has no span: it is nowhere in the file.
pub fn begin_insertion(doc: &mut Doc, id: Id, offset: usize, text: &str) -> Option<Id> {
    editable(doc, id).ok()?;
    let parent = doc.parent(id)?;
    split(doc, id, offset)?;
    let typed = doc.create(Kind::text(text), vec![]);
    let marker = doc.create(Kind::critic(Mark::Ins, provisional(None)), vec![typed]);
    let at = doc.index_in_parent(id)? + 1;
    doc.splice(parent, at, 0, &[marker]);
    Some(marker)
}

/// Names one press, for the markers it makes in several blocks. Everything a press makes is a new
/// node, so their number does.
pub fn next_group(doc: &Doc) -> String {
    format!("press-{}", doc.nodes.len())
}

/// Wraps `start..end` of a run. The marker has their span: these words are in the file.
fn wrap(doc: &mut Doc, id: Id, start: usize, end: usize, kind: Kind) -> Option<Id> {
    editable(doc, id).ok()?;
    let parent = doc.parent(id)?;
    if start >= end {
        return None;
    }
    split(doc, id, end)?;
    let words = split(doc, id, start)?;
    doc.mark_dirty(words);
    let at = doc.index_in_parent(words)?;
    let marker = doc.create(kind, vec![words]);
    doc[marker].span = doc[words].span;
    doc.splice(parent, at, 1, &[marker]);
    Some(marker)
}

pub fn begin_deletion(doc: &mut Doc, id: Id, start: usize, end: usize, group: Option<&str>) -> Option<Id> {
    wrap(doc, id, start, end, Kind::critic(Mark::Del, provisional(group)))
}

/// Gives struck characters back to the text, and returns the run that holds them.
///
/// Out of the middle of a deletion, that leaves two. Both keep its id: whoever proposed it still
/// did, and only less of it is left.
pub fn give_back(doc: &mut Doc, id: Id, start: usize, end: usize) -> Option<Id> {
    let half = marker_around(doc, id).filter(|m| strikes(doc.kind(*m)))?;
    let outer = if *doc.kind(half) == Kind::SubOld { doc.parent(half)? } else { half };
    let (parent, place) = (doc.parent(outer)?, doc.index_in_parent(outer)?);
    let held = doc.children(half).to_vec();
    let at = held.iter().position(|h| *h == id)?;
    let (start, end) = (within(doc.text(id), start), within(doc.text(id), end));
    if start >= end || doc[id].span.is_none() {
        return None;
    }
    let length = doc.text(id).len();
    let mut before = held[..at].to_vec();
    if start > 0 {
        before.push(piece(doc, id, 0, start, true));
    }
    let given = piece(doc, id, start, end, true);
    let mut after = vec![];
    if end < length {
        after.push(piece(doc, id, end, length, true));
    }
    after.extend(&held[at + 1..]);

    // Old words stand before new ones, so the new ones stay with the second half.
    let added = match doc.kind(outer) {
        Kind::Substitution { .. } => doc.children(doc.children(outer)[1]).to_vec(),
        _ => vec![],
    };
    let tag = doc.kind(outer).tag()?.clone();
    let tag = Tag { group: None, ..tag };
    let kept = Parts { span: extent(doc, &before), struck: before, added: vec![], tag: tag.clone() };
    let rest = Parts { span: extent(doc, &after), struck: after, added, tag };
    let kept = build(doc, kept, &mut None);
    let rest = build(doc, rest, &mut None);
    let pieces = tile(doc, doc[outer].span, [kept, Some(given), rest].into_iter().flatten());
    doc.splice(parent, place, 1, &pieces);
    Some(given)
}

/// Lays pieces over what a marker was, so that each of its bytes belongs to one of them. The
/// printer copies whatever lies between two spans, and the braces would come back.
fn tile(doc: &mut Doc, extent: Option<Span>, pieces: impl Iterator<Item = Id>) -> Vec<Id> {
    let Some(extent) = extent else { return pieces.collect() };
    let mut out = vec![];
    let mut at = extent.start;
    for piece in pieces {
        let text = doc.kind(piece).is_text();
        if let Some(span) = doc[piece].span {
            // A marker can own the bytes beside it. A run cannot: offsets in it are offsets in its
            // span.
            if span.start > at {
                if text {
                    out.push(blank(doc, Span { start: at, end: span.start }));
                } else {
                    doc[piece].span = Some(Span { start: at, ..span });
                }
            }
            at = at.max(span.end);
        }
        out.push(piece);
    }
    if at < extent.end {
        match out.last().copied().filter(|l| !doc.kind(*l).is_text()) {
            Some(last) if doc[last].span.is_some() => doc[last].span.as_mut().expect("it has one").end = extent.end,
            _ => out.push(blank(doc, Span { start: at, end: extent.end })),
        }
    }
    out
}

/// An empty run that says its bytes are gone.
pub fn blank(doc: &mut Doc, span: Span) -> Id {
    let id = doc.create(Kind::text(""), vec![]);
    doc[id].span = Some(span);
    id
}

fn join_spans(a: Option<Span>, b: Option<Span>) -> Option<Span> {
    match (a, b) {
        (Some(a), Some(b)) => Some(Span { start: a.start.min(b.start), end: a.end.max(b.end) }),
        (a, b) => a.or(b),
    }
}
fn extent(doc: &Doc, nodes: &[Id]) -> Option<Span> {
    nodes.iter().fold(None, |all, n| join_spans(all, doc[*n].span))
}

/// Adds words next to a marker.
pub fn begin_insertion_beside(doc: &mut Doc, marker: Id, before: bool, text: &str) -> Option<Id> {
    let outer = if matches!(doc.kind(marker), Kind::SubOld | Kind::SubNew) { doc.parent(marker)? } else { marker };
    let (parent, at) = (doc.parent(outer)?, doc.index_in_parent(outer)?);
    let typed = doc.create(Kind::text(text), vec![]);
    let new = doc.create(Kind::critic(Mark::Ins, provisional(None)), vec![typed]);
    doc.splice(parent, if before { at } else { at + 1 }, 0, &[new]);
    Some(new)
}

fn is_empty_run(doc: &Doc, id: Id) -> bool {
    matches!(doc.kind(id), Kind::Text { value, .. } if value.is_empty())
}
fn all_empty(doc: &Doc, nodes: &[Id]) -> bool {
    nodes.iter().all(|n| is_empty_run(doc, *n))
}

/// A marker without a character proposes nothing.
fn is_spent(doc: &Doc, id: Id) -> bool {
    match doc.kind(id) {
        Kind::Critic { .. } => all_empty(doc, doc.children(id)),
        Kind::Substitution { .. } => doc.children(id).iter().all(|half| all_empty(doc, doc.children(*half))),
        _ => false,
    }
}

/// Bold, italic, a strike or a link that an edit emptied: `****` is a rule when it is read again.
/// One that was empty in the file is left alone.
fn is_emptied(doc: &Doc, id: Id) -> bool {
    let kind = doc.kind(id);
    let children = doc.children(id);
    (kind.is_format() || matches!(kind, Kind::Link(_)))
        && !children.is_empty()
        && all_empty(doc, children)
        && children.iter().any(|c| doc[*c].dirty)
}

/// Every marker is a case of this: what it strikes, what it adds and which bytes it stands for.
/// Two that touch are joined by joining these, and which marker that makes follows from what is
/// left in them.
struct Parts {
    struck: Vec<Id>,
    added: Vec<Id>,
    span: Option<Span>,
    tag: Tag,
}

#[derive(PartialEq)]
enum Spelling {
    Nothing,
    Ins,
    Del,
    Both,
}

impl Parts {
    fn of(doc: &Doc, id: Id) -> Option<Parts> {
        let children = doc.children(id).to_vec();
        let (struck, added) = match doc.kind(id) {
            Kind::Substitution { .. } => (doc.children(children[0]).to_vec(), doc.children(children[1]).to_vec()),
            Kind::Critic { mark: Mark::Del, .. } => (children, vec![]),
            Kind::Critic { mark: Mark::Ins, .. } => (vec![], children),
            _ => return None,
        };
        Some(Parts { struck, added, span: doc[id].span, tag: doc.kind(id).tag()?.clone() })
    }
    fn spelling(&self, doc: &Doc) -> Spelling {
        match (all_empty(doc, &self.struck), all_empty(doc, &self.added)) {
            (true, true) => Spelling::Nothing,
            (true, false) => Spelling::Ins,
            (false, true) => Spelling::Del,
            (false, false) => Spelling::Both,
        }
    }
    fn is_said_by(&self, doc: &Doc, id: Id) -> bool {
        self.spelling(doc)
            == match doc.kind(id) {
                Kind::Substitution { .. } => Spelling::Both,
                kind if kind.is_mark(Mark::Del) => Spelling::Del,
                _ => Spelling::Ins,
            }
    }
}

/// Joins runs that touch, and the caret with them.
fn coalesce(doc: &mut Doc, children: Vec<Id>, caret: &mut Option<Caret>) -> Vec<Id> {
    let mut out: Vec<Id> = vec![];
    for child in children {
        let touches = |last: Id| match (doc[last].span, doc[child].span) {
            (None, None) => true,
            (Some(a), Some(b)) => a.end == b.start,
            _ => false,
        };
        let last = out.last().copied().filter(|l| doc.kind(*l).is_text() && doc.kind(child).is_text() && touches(*l));
        let Some(last) = last else {
            out.push(child);
            continue;
        };
        if let Some(at) = caret.as_mut().filter(|c| c.node == child) {
            *at = Caret { node: last, offset: doc.text(last).len() + at.offset };
        }
        let Kind::Text { value: more, original: read } = doc.kind(child).clone() else { continue };
        if let Kind::Text { value, original } = &mut doc[last].kind {
            if original.is_some() || read.is_some() {
                let first = original.take().unwrap_or_else(|| value.clone());
                *original = Some(first + read.as_ref().unwrap_or(&more));
            }
            value.push_str(&more);
        }
        doc[last].span = join_spans(doc[last].span, doc[child].span);
        doc.mark_dirty(last);
    }
    out
}

fn holds(doc: &Doc, nodes: &[Id], caret: &Option<Caret>) -> bool {
    caret.is_some_and(|c| nodes.iter().any(|n| doc.is_in(c.node, *n)))
}
fn first_caret(doc: &Doc, nodes: &[Id]) -> Option<Caret> {
    nodes.iter().find(|n| doc.kind(**n).is_text()).map(|n| Caret { node: *n, offset: 0 })
}
fn last_caret(doc: &Doc, nodes: &[Id]) -> Option<Caret> {
    nodes.iter().rfind(|n| doc.kind(**n).is_text()).map(|n| Caret { node: *n, offset: doc.text(*n).len() })
}

/// The one marker that says `parts`, for the caller to place.
fn build(doc: &mut Doc, parts: Parts, caret: &mut Option<Caret>) -> Option<Id> {
    let spelling = parts.spelling(doc);
    let Parts { struck, added, span, tag } = parts;
    // A half without words goes with its runs. The caret is in it when this press emptied it.
    let gone = if matches!(spelling, Spelling::Ins | Spelling::Nothing) { struck.clone() } else { vec![] };
    let gone_added = if matches!(spelling, Spelling::Del | Spelling::Nothing) { added.clone() } else { vec![] };
    let struck = if gone.is_empty() { coalesce(doc, struck, caret) } else { vec![] };
    let added = if gone_added.is_empty() { coalesce(doc, added, caret) } else { vec![] };
    if spelling == Spelling::Nothing {
        return None;
    }
    if holds(doc, &gone, caret) {
        *caret = first_caret(doc, &added);
    }
    if holds(doc, &gone_added, caret) {
        *caret = last_caret(doc, &struck);
    }
    let id = match spelling {
        Spelling::Both => {
            let old = doc.create(Kind::SubOld, struck);
            doc[old].span = span;
            let new = doc.create(Kind::SubNew, added);
            doc.create(Kind::Substitution { tag }, vec![old, new])
        }
        Spelling::Del => doc.create(Kind::critic(Mark::Del, tag), struck),
        _ => doc.create(Kind::critic(Mark::Ins, tag), added),
    };
    // Usually none for an insertion, but one that joined others stands for the bytes between them.
    doc[id].span = span;
    Some(id)
}

/// Puts what `parts` say in place of `count` children.
fn rebuild(doc: &mut Doc, parent: Id, at: usize, count: usize, parts: Parts, caret: &mut Option<Caret>) {
    match build(doc, parts, caret) {
        Some(new) => doc.splice(parent, at, count, &[new]),
        None => {
            strand(doc, parent, at, count, caret);
            doc.splice(parent, at, count, &[]);
        }
    }
}

/// Moves the caret out of children that are about to go.
fn strand(doc: &Doc, parent: Id, at: usize, count: usize, caret: &mut Option<Caret>) {
    let children = doc.children(parent);
    if !holds(doc, &children[at..at + count], caret) {
        return;
    }
    let before = at.checked_sub(1).map(|i| &children[i..=i]);
    let after = children.get(at + count..=at + count);
    let before = before.and_then(|n| last_caret(doc, n));
    *caret = before.or_else(|| after.and_then(|n| first_caret(doc, n)));
}

fn is_mergeable(doc: &Doc, id: Id) -> bool {
    match doc.kind(id) {
        Kind::Substitution { tag } | Kind::Critic { mark: Mark::Ins | Mark::Del, tag } => tag.provisional,
        _ => false,
    }
}

/// Folds the markup into the least that says the same: insertions that touch are one, a deletion
/// that touches an insertion is a replacement, and a marker without words goes.
///
/// Only what is not in the file yet is joined. The rest has an id, and belongs to who proposed it.
/// Returns the caret, whose run may have been replaced.
pub fn normalize(doc: &mut Doc, caret: Option<Caret>) -> Option<Caret> {
    let mut caret = caret;
    while doc.walk(ROOT).into_iter().any(|parent| fold(doc, parent, &mut caret)) {}
    caret
}

/// One change to the children of `parent`, if they need one.
fn fold(doc: &mut Doc, parent: Id, caret: &mut Option<Caret>) -> bool {
    let children = doc.children(parent).to_vec();
    for (i, a) in children.iter().copied().enumerate() {
        if is_spent(doc, a) || is_emptied(doc, a) {
            strand(doc, parent, i, 1, caret);
            let gone: Vec<Id> = doc[a].span.map(|span| blank(doc, span)).into_iter().collect();
            doc.splice(parent, i, 1, &gone);
            return true;
        }
        let Some(own) = Parts::of(doc, a) else { continue };
        // A replacement that lost a half is a deletion or an insertion now, of whoever made it.
        if !own.is_said_by(doc, a) {
            rebuild(doc, parent, i, 1, own, caret);
            return true;
        }
        if !is_mergeable(doc, a) {
            continue;
        }
        // Splitting runs leaves empty ones between markers that touch.
        let Some(j) = (i + 1..children.len()).find(|j| !is_empty_run(doc, children[*j])) else { continue };
        let b = children[j];
        if !is_mergeable(doc, b) {
            continue;
        }
        let Some(second) = Parts::of(doc, b) else { continue };
        // A replacement puts the old words first. Joining an insertion with a deletion after it
        // would move what was typed past the words it stands before.
        if !all_empty(doc, &own.added) && !all_empty(doc, &second.struck) {
            continue;
        }
        let between = &children[i + 1..j];
        if holds(doc, between, caret) {
            let end = if own.added.is_empty() { &own.struck } else { &own.added };
            let start = if second.struck.is_empty() { &second.added } else { &second.struck };
            *caret = last_caret(doc, end).or_else(|| first_caret(doc, start)).or(*caret);
        }
        let span = join_spans(join_spans(own.span, extent(doc, between)), second.span);
        let group = own.tag.group.or(second.tag.group);
        let parts = Parts {
            struck: [own.struck, second.struck].concat(),
            added: [own.added, second.added].concat(),
            span,
            tag: provisional(group.as_deref()),
        };
        rebuild(doc, parent, i, j - i + 1, parts, caret);
        return true;
    }
    false
}

/// It goes into the file under this id.
pub fn commit_marker(doc: &mut Doc, marker: Id, id: &str) {
    if let Some(tag) = doc[marker].kind.tag_mut() {
        tag.provisional = false;
        tag.id = Some(id.to_owned());
    }
    doc.mark_dirty(marker);
    if let Some(parent) = doc.parent(marker) {
        doc.mark_dirty(parent);
    }
}

/// Whether text can be put in a marker. A closing sequence in it would end the marker.
pub fn is_wrappable(text: &str) -> bool {
    !["++}", "--}", "~~}", "==}", "<<}"].iter().any(|closer| text.contains(closer))
}

/// A note on one line, as a marker holds it.
pub fn one_line(note: &str) -> String {
    let mut lines = note.split('\n');
    let mut out = lines.next().unwrap_or_default().to_owned();
    for line in lines {
        out.truncate(out.trim_end().len());
        out.push(' ');
        out.push_str(line.trim_start());
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommentRefusal {
    EmptyRange,
    EmptyBody,
    RangeUnwrappable,
    BodyUnwrappable,
}

/// A note about words of one run: `{==words==}{>>note<<}`.
pub fn add_comment(doc: &mut Doc, id: Id, start: usize, end: usize, note: &str) -> Result<Id, CommentRefusal> {
    let words = doc.text(id).get(start..end).filter(|w| !w.is_empty()).ok_or(CommentRefusal::EmptyRange)?;
    if note.trim().is_empty() {
        return Err(CommentRefusal::EmptyBody);
    }
    if !is_wrappable(note) {
        return Err(CommentRefusal::BodyUnwrappable);
    }
    if !is_wrappable(words) {
        return Err(CommentRefusal::RangeUnwrappable);
    }
    let mark = wrap(doc, id, start, end, Kind::critic(Mark::Highlight, provisional(None)));
    let mark = mark.ok_or(CommentRefusal::EmptyRange)?;
    let tag = provisional(None);
    let comment = doc.create(Kind::Comment { value: one_line(note), anchor: Some(mark), tag }, vec![]);
    let (parent, at) = (doc.parent(mark).expect("just placed"), doc.index_in_parent(mark).expect("just placed"));
    doc.splice(parent, at + 1, 0, &[comment]);
    Ok(comment)
}

/// Changes what a note says.
pub fn edit_comment(doc: &mut Doc, comment: Id, note: &str) -> bool {
    if note.trim().is_empty() || !is_wrappable(note) {
        return false;
    }
    if let Kind::Comment { value, .. } = &mut doc[comment].kind {
        *value = one_line(note);
    }
    doc.mark_dirty(comment);
    if let Some(parent) = doc.parent(comment) {
        doc.mark_dirty(parent);
    }
    true
}

/// Takes a note out, and the highlights that only said there was one.
pub fn remove_comment(doc: &mut Doc, comment: Id) {
    let Kind::Comment { anchor, tag, .. } = doc.kind(comment).clone() else { return };
    let (Some(parent), Some(at)) = (doc.parent(comment), doc.index_in_parent(comment)) else { return };
    let gone: Vec<Id> = doc[comment].span.map(|span| blank(doc, span)).into_iter().collect();
    doc.splice(parent, at, 1, &gone);
    if let Some(anchor) = anchor {
        unwrap_marker(doc, anchor);
    }
    for mark in doc.walk(ROOT) {
        let Kind::Critic { mark: Mark::Highlight, tag: own } = doc.kind(mark) else { continue };
        if (tag.id.is_some() && own.id == tag.id) || (tag.group.is_some() && own.group == tag.group) {
            unwrap_marker(doc, mark);
        }
    }
}

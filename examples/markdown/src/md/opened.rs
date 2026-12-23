//! Blocks that Enter opens.
//!
//! Markdown has no empty paragraph, so a line just opened is nothing a file can hold. It is a node
//! without a span, with an empty run for the caret, and it is printed once something is typed in
//! it, with the blank line, bullet or number that its neighbours need.

use super::node::{Doc, Id, Kind, ROOT, Span};

fn paragraph(doc: &mut Doc, task: bool) -> Id {
    let mut children = vec![];
    if task {
        children.push(doc.create(Kind::TaskMarker { checked: false, raw: "[ ] ".into() }, vec![]));
    }
    children.push(doc.create(Kind::text(""), vec![]));
    doc.create(Kind::Paragraph, children)
}

/// After a block that stands directly in the document. A list or a quote is left by opening after
/// all of it.
pub fn paragraph_after(doc: &mut Doc, block: Id) -> Option<Id> {
    doc.parent(block).filter(|p| *p == ROOT)?;
    let at = doc.index_in_parent(block)? + 1;
    Some(paragraph_at(doc, at))
}

pub fn paragraph_at(doc: &mut Doc, index: usize) -> Id {
    let paragraph = paragraph(doc, false);
    let at = index.min(doc.children(ROOT).len());
    doc.splice(ROOT, at, 0, &[paragraph]);
    paragraph
}

/// In a quote, after `after`.
pub fn paragraph_in(doc: &mut Doc, quote: Id, after: Id) -> Option<Id> {
    if !matches!(doc.kind(quote), Kind::Blockquote { .. }) {
        return None;
    }
    let paragraph = paragraph(doc, false);
    let at = doc.index_in_parent(after).map_or(0, |i| i + 1);
    doc.splice(quote, at, 0, &[paragraph]);
    Some(paragraph)
}

/// An empty item, spelled like `item`, and a task if that is one.
pub fn item_after(doc: &mut Doc, item: Id) -> Option<Id> {
    item_beside(doc, item, 1)
}
pub fn item_before(doc: &mut Doc, item: Id) -> Option<Id> {
    item_beside(doc, item, 0)
}
fn item_beside(doc: &mut Doc, item: Id, after: usize) -> Option<Id> {
    let list = doc.parent(item).filter(|l| matches!(doc.kind(*l), Kind::List { .. }))?;
    let Kind::ListItem { marker, task, .. } = *doc.kind(item) else { return None };
    let words = paragraph(doc, task.is_some());
    let opened = doc.create(Kind::ListItem { marker, padding: 1, task: task.map(|_| false) }, vec![words]);
    let at = doc.index_in_parent(item)? + after;
    doc.splice(list, at, 0, &[opened]);
    Some(opened)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Like {
    pub ordered: bool,
    pub marker: char,
    pub task: bool,
}

/// A list in `owner`, after what that holds, with one empty item.
pub fn nested_list(doc: &mut Doc, owner: Id, like: Like) -> Id {
    let words = paragraph(doc, like.task);
    let task = like.task.then_some(false);
    let item = doc.create(Kind::ListItem { marker: like.marker, padding: 1, task }, vec![words]);
    let list = doc.create(Kind::List { ordered: like.ordered, start: 1, tight: true }, vec![item]);
    let at = doc.children(owner).len();
    doc.splice(owner, at, 0, &[list]);
    item
}

/// The first item of a list in an item, right under that one's words. Empty, `1.` would be their
/// last word and `-` would underline them as a heading, so a commit leaves it out of the file and
/// the editor opens it again.
pub fn cannot_be_empty(doc: &Doc, item: Id) -> bool {
    let is = |id: Option<Id>, wanted: fn(&Kind) -> bool| id.filter(|i| wanted(doc.kind(*i)));
    let found = || {
        let span = doc[item].span?;
        let list = is(doc.parent(item), |k| matches!(k, Kind::List { .. }))?;
        let owner = is(doc.parent(list), |k| matches!(k, Kind::ListItem { .. }))?;
        let at = doc.index_in_parent(list)?.checked_sub(1)?;
        let before = is(Some(doc.children(owner)[at]), |k| *k == Kind::Paragraph)?;
        let first = doc.children(list).first() == Some(&item);
        // After a blank line it does not follow the words, and stands.
        let between = &doc.source[doc[before].span?.end..span.start];
        let lines: Vec<&str> = between.split('\n').collect();
        let inner = lines.get(1..lines.len() - 1).unwrap_or_default();
        let blank = inner.iter().any(|l| l.trim_matches([' ', '\t', '>']).is_empty());
        Some(first && !blank)
    };
    matches!(doc.kind(item), Kind::ListItem { .. }) && is_blank(doc, item) && found().unwrap_or(false)
}

/// Opened by an edit, and not in the file yet.
pub fn is_opened(doc: &Doc, block: Id) -> bool {
    doc[block].span.is_none() && matches!(doc.kind(block), Kind::Paragraph | Kind::ListItem { .. })
}

/// Nothing is typed in it. A task's box, an alert's kind and the break after it do not count.
pub fn is_blank(doc: &Doc, block: Id) -> bool {
    doc.walk(block).into_iter().all(|id| match doc.kind(id) {
        Kind::Text { value, .. } => value.is_empty(),
        Kind::TaskMarker { .. } | Kind::AlertMarker { .. } | Kind::SoftBreak => true,
        kind => kind.is_parent(),
    })
}

/// Takes a block out again.
pub fn remove(doc: &mut Doc, block: Id) {
    if let (Some(parent), Some(at)) = (doc.parent(block), doc.index_in_parent(block)) {
        doc[parent].children.remove(at);
    }
}

/// Gives each paragraph and heading back the spaces that end it in the file. Markdown drops them,
/// which is right for reading; but a space typed before the next word would be gone as soon as
/// the document is read again.
pub fn keep_final_spaces(doc: &mut Doc) {
    for block in doc.walk(ROOT) {
        if !matches!(doc.kind(block), Kind::Paragraph | Kind::Heading { .. }) {
            continue;
        }
        let Some(last) = doc.children(block).last().copied() else { continue };
        let Some(span) = doc[last].span else { continue };
        let source = doc.source.clone();
        let rest = &source[span.end..];
        let spaces = rest.len() - rest.trim_start_matches([' ', '\t']).len();
        if spaces == 0 || !(rest.len() == spaces || rest[spaces..].starts_with('\n')) {
            continue;
        }
        if let Kind::Text { value, .. } = &mut doc[last].kind {
            value.push_str(&rest[..spaces]);
            doc[last].span = Some(Span { start: span.start, end: span.end + spaces });
        }
    }
}

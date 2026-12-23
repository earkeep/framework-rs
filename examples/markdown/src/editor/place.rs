//! Where the caret can be, and what of the document is on screen.

use std::borrow::Cow;

use unicode_segmentation::UnicodeSegmentation;

use crate::md::{Doc, Id, Kind, Mark, edit::Caret, node::ROOT};

/// A place of the caret: a run of text and an offset in it, or a block with nothing in it yet.
/// It can also be in a code span or another leaf, which takes no typing itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pos {
    pub node: Id,
    pub offset: usize,
}
impl From<Caret> for Pos {
    fn from(at: Caret) -> Self {
        Self { node: at.node, offset: at.offset }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {
    pub anchor: Pos,
    pub focus: Pos,
}
impl Selection {
    pub fn at(pos: impl Into<Pos>) -> Self {
        let pos = pos.into();
        Self { anchor: pos, focus: pos }
    }
    pub fn is_caret(&self) -> bool {
        self.anchor == self.focus
    }
}

/// What shows nothing in the text: notes are in the margin, a task's box is drawn by its item, and
/// the tint of an alert says what `[!NOTE]` does.
pub fn is_hidden(doc: &Doc, id: Id) -> bool {
    match doc.kind(id) {
        Kind::Comment { .. } | Kind::LinkDefinition { .. } | Kind::AlertMarker { .. } | Kind::TaskMarker { .. } => true,
        Kind::Text { value, .. } => value.is_empty(),
        Kind::SoftBreak => {
            let before = doc.index_in_parent(id).filter(|i| *i > 0).zip(doc.parent(id));
            before.is_some_and(|(i, p)| matches!(doc.kind(doc.children(p)[i - 1]), Kind::AlertMarker { .. }))
        }
        Kind::Paragraph => {
            matches!(doc.children(id), [only] if matches!(doc.kind(*only), Kind::AlertMarker { .. }))
        }
        _ => false,
    }
}

pub fn shown_children(doc: &Doc, id: Id) -> Vec<Id> {
    doc.children(id).iter().copied().filter(|c| !is_hidden(doc, *c)).collect()
}

/// The characters a leaf shows.
pub fn drawn(doc: &Doc, id: Id) -> Cow<'_, str> {
    if is_hidden(doc, id) {
        return "".into();
    }
    match doc.kind(id) {
        Kind::Text { value, .. } | Kind::CodeSpan { value, .. } => value.into(),
        Kind::CodeBlock { value, .. } if doc.children(id).is_empty() => value.into(),
        Kind::SoftBreak => " ".into(),
        Kind::HardBreak { .. } => "\n".into(),
        Kind::Image { link, alt } => if alt.is_empty() { &link.url } else { alt }.into(),
        _ => "".into(),
    }
}

/// The leaves of a block that show something, in order.
pub fn pieces(doc: &Doc, block: Id) -> Vec<(Id, String)> {
    let leaves = doc.walk(block).into_iter().map(|id| (id, drawn(doc, id).into_owned()));
    leaves.filter(|(_, text)| !text.is_empty()).collect()
}
pub fn text_of(doc: &Doc, block: Id) -> String {
    pieces(doc, block).into_iter().map(|(_, text)| text).collect()
}

/// An item or a quote with nothing in it at all, which stands for its own first line.
fn is_bare(doc: &Doc, id: Id) -> bool {
    matches!(doc.kind(id), Kind::ListItem { .. } | Kind::Blockquote { .. }) && shown_children(doc, id).is_empty()
}

/// The blocks that hold lines of text.
pub fn is_line(doc: &Doc, id: Id) -> bool {
    let holds = matches!(
        doc.kind(id),
        Kind::Paragraph | Kind::Heading { .. } | Kind::TableCell { .. } | Kind::CodeBlock { .. }
    );
    (holds && !is_hidden(doc, id)) || is_bare(doc, id)
}
/// Every block a caret can stand in, in reading order.
pub fn lines(doc: &Doc) -> Vec<Id> {
    doc.walk(ROOT).into_iter().filter(|id| is_line(doc, *id)).collect()
}
/// The one of them a node is in.
pub fn line_of(doc: &Doc, id: Id) -> Option<Id> {
    std::iter::once(id).chain(doc.ancestors(id)).find(|id| is_line(doc, *id))
}

pub fn first_text(doc: &Doc, id: Id) -> Option<Id> {
    doc.walk(id).into_iter().find(|n| doc.kind(*n).is_text())
}
pub fn last_text(doc: &Doc, id: Id) -> Option<Id> {
    doc.walk(id).into_iter().rfind(|n| doc.kind(*n).is_text())
}
fn start_of(doc: &Doc, id: Id) -> Option<Caret> {
    first_text(doc, id).map(|node| Caret { node, offset: 0 })
}
fn end_of(doc: &Doc, id: Id) -> Option<Caret> {
    last_text(doc, id).map(|node| Caret { node, offset: doc.text(node).len() })
}

/// The run of text that a place means: the one beside a leaf that is no text, the first in a
/// block. `None` if there is none.
pub fn to_text(doc: &Doc, at: Pos) -> Option<Caret> {
    let kind = doc.kind(at.node);
    if kind.is_text() {
        return Some(Caret { node: at.node, offset: at.offset.min(doc.text(at.node).len()) });
    }
    if !kind.is_parent()
        && let (Some(parent), Some(index)) = (doc.parent(at.node), doc.index_in_parent(at.node))
    {
        let siblings = doc.children(parent);
        if let Some(after) = siblings[index + 1..].iter().find(|s| doc.kind(**s).is_text()) {
            return Some(Caret { node: *after, offset: 0 });
        }
        if let Some(before) = siblings[..index].iter().rfind(|s| doc.kind(**s).is_text()) {
            return Some(Caret { node: *before, offset: doc.text(*before).len() });
        }
    }
    if at.offset == 0 { start_of(doc, at.node) } else { end_of(doc, at.node) }
}

/// The place in a line of text. On the edge of two runs it is the end of the first: words typed on
/// after a suggestion belong to it.
pub fn in_line(doc: &Doc, line: Id, offset: usize) -> Pos {
    let mut seen = 0;
    let pieces = pieces(doc, line);
    for (node, text) in &pieces {
        if offset <= seen + text.len() {
            return Pos { node: *node, offset: offset - seen };
        }
        seen += text.len();
    }
    match pieces.last() {
        Some((node, text)) => Pos { node: *node, offset: text.len() },
        None => first_text(doc, line).map_or(Pos { node: line, offset: 0 }, |node| Pos { node, offset: 0 }),
    }
}
/// The opposite: the line, and how far into what it shows.
pub fn offset_in_line(doc: &Doc, at: Pos) -> Option<(Id, usize)> {
    let line = line_of(doc, at.node)?;
    let mut seen = 0;
    for node in doc.walk(line) {
        if node == at.node {
            return Some((line, seen + at.offset));
        }
        seen += drawn(doc, node).len();
    }
    Some((line, seen))
}
/// The start or the end of a block's words.
pub fn edge_of(doc: &Doc, block: Id, end: bool) -> Pos {
    let shown = lines(doc).into_iter().filter(|l| *l == block || doc.is_in(*l, block)).collect::<Vec<_>>();
    let line = if end { shown.last() } else { shown.first() }.copied().unwrap_or(block);
    if !end {
        return in_line(doc, line, 0);
    }
    let text = text_of(doc, line);
    // The newline that ends the code is not another line of it.
    let code = matches!(doc.kind(line), Kind::CodeBlock { .. });
    in_line(doc, line, if code { text.trim_end_matches('\n').len() } else { text.len() })
}

/// How many bytes of the shown text are before a place. The only thing that a document and the
/// same one read again have in common.
pub fn index_of(doc: &Doc, at: Pos) -> usize {
    let mut seen = 0;
    for node in doc.walk(ROOT) {
        if node == at.node {
            return seen + at.offset;
        }
        seen += drawn(doc, node).len();
    }
    seen
}
/// Where a place counted in `old` is in `new`, which someone else may have changed as well.
pub fn follow(old: &Doc, new: &Doc, at: Pos) -> usize {
    let shown = |doc: &Doc, nodes: Vec<Id>| nodes.into_iter().map(|n| drawn(doc, n)).collect::<String>();
    let index = index_of(old, at);
    let (ours, theirs) = (shown(old, old.walk(ROOT)), shown(new, new.walk(ROOT)));
    let same = ours.bytes().zip(theirs.bytes()).take_while(|(a, b)| a == b).count();
    if index <= same {
        return index;
    }
    // Its own line, if there is only one like it.
    let line = old.block_of(at.node);
    let start = index_of(old, Pos { node: line, offset: 0 });
    let text = shown(old, old.walk(line));
    let mut places = theirs.match_indices(&text).map(|(i, _)| i);
    if let (false, Some(place), None) = (text.is_empty(), places.next(), places.next()) {
        return place + index - start;
    }
    let after = ours.len() - index;
    let same = ours.bytes().rev().zip(theirs.bytes().rev()).take_while(|(a, b)| a == b).count();
    if after <= same { theirs.len() - after } else { index }
}
/// The other way. `forward` takes the later of two places on an edge.
pub fn at_index(doc: &Doc, index: usize, forward: bool) -> Option<Pos> {
    let mut seen = 0;
    let mut last = None;
    for node in doc.walk(ROOT) {
        let len = drawn(doc, node).len();
        if len == 0 {
            continue;
        }
        let end = seen + len;
        if index < end || (!forward && index == end) {
            return Some(Pos { node, offset: index - seen });
        }
        last = Some(Pos { node, offset: len });
        seen = end;
    }
    last.filter(|_| index == seen)
}

/// Both ends in reading order.
pub fn ordered(doc: &Doc, selection: Selection) -> (Pos, Pos) {
    let (a, b) = (selection.anchor, selection.focus);
    if a.node == b.node {
        return if a.offset <= b.offset { (a, b) } else { (b, a) };
    }
    let first = doc.walk(ROOT).into_iter().find(|n| *n == a.node || *n == b.node);
    if first == Some(b.node) { (b, a) } else { (a, b) }
}

/// How far a key goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Letter,
    Word,
    /// To the edge of the block.
    Block,
}

/// The offset one step away in a line of text, or `None` at its edge.
pub fn step(text: &str, from: usize, step: Step, forward: bool) -> Option<usize> {
    let from = from.min(text.len());
    if (forward && from == text.len()) || (!forward && from == 0) {
        return None;
    }
    let is_word = |s: &str| s.chars().any(char::is_alphanumeric);
    Some(match (step, forward) {
        (Step::Block, true) => text.len(),
        (Step::Block, false) => 0,
        (Step::Letter, true) => from + text[from..].graphemes(true).next().map_or(0, str::len),
        (Step::Letter, false) => from - text[..from].graphemes(true).next_back().map_or(0, str::len),
        (Step::Word, true) => {
            let mut words = text[from..].split_word_bound_indices();
            words.find(|(_, w)| is_word(w)).map_or(text.len(), |(i, w)| from + i + w.len())
        }
        (Step::Word, false) => {
            let mut words = text[..from].split_word_bound_indices();
            words.rfind(|(_, w)| is_word(w)).map_or(0, |(i, _)| i)
        }
    })
}

/// What stands around a leaf, for its look.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub strong: bool,
    pub emphasis: bool,
    pub strike: bool,
    pub code: bool,
    pub image: bool,
    pub link: bool,
    pub mark: Option<Mark>,
    /// The marker is not in the file yet.
    pub pending: bool,
}
pub fn look_of(doc: &Doc, leaf: Id) -> Look {
    let mut look = Look {
        code: matches!(doc.kind(leaf), Kind::CodeSpan { .. }),
        image: matches!(doc.kind(leaf), Kind::Image { .. }),
        ..Look::default()
    };
    for id in doc.ancestors(leaf) {
        match doc.kind(id) {
            Kind::Strong { .. } => look.strong = true,
            Kind::Emphasis { .. } => look.emphasis = true,
            Kind::Strike => look.strike = true,
            Kind::Link(_) => look.link = true,
            Kind::SubOld => look.mark = Some(Mark::Del),
            Kind::SubNew => look.mark = Some(Mark::Ins),
            Kind::Critic { mark, .. } => look.mark = Some(*mark),
            kind if !kind.is_inline() => break,
            _ => {}
        }
        look.pending |= doc.kind(id).tag().is_some_and(|tag| tag.provisional);
    }
    look
}
/// The id of the suggestion or note a leaf belongs to.
pub fn id_of(doc: &Doc, leaf: Id) -> Option<String> {
    let marker = std::iter::once(leaf).chain(doc.ancestors(leaf)).find(|id| doc.kind(*id).tag().is_some())?;
    let own = doc.kind(marker).tag().and_then(|tag| tag.id.clone());
    // `{==phrase==}{>>note<<}{#c1}`: the id is the note's, and the phrase is what it is about.
    own.or_else(|| note_on(doc, marker).and_then(|note| doc.kind(note).tag()?.id.clone()))
}
/// The note that directly follows a highlight.
pub fn note_on(doc: &Doc, highlight: Id) -> Option<Id> {
    let (parent, index) = (doc.parent(highlight)?, doc.index_in_parent(highlight)?);
    let next = *doc.children(parent).get(index + 1)?;
    (doc.kind(highlight).is_mark(Mark::Highlight) && matches!(doc.kind(next), Kind::Comment { .. })).then_some(next)
}

//! Formats: what the toolbar, the slash menu, Enter, Tab and a paste do to the file.
//!
//! These rewrite the markdown and not the tree. A heading, an item or a quote is made of bytes
//! that the printer only copies, so changing one is changing those, and the parser then says what
//! they are now. Each function takes a document just read and a selection in its source, and
//! returns the new source, or `None` when there is nothing to do.
//!
//! A format is never a suggestion: CriticMarkup marks words, and cannot say that a paragraph became
//! a heading. In Suggest mode it applies at once, and only the words typed into it are suggested.

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{
    node::{Alert, Doc, Id, Kind, Link, LinkStyle, ROOT, Span},
    parse::parse,
};

/// Stands in an empty block while it is formatted: markdown has no empty paragraph, and this gives
/// it a place in the source. It never reaches the file.
pub const EMPTY: &str = "\u{e000}";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Inline {
    Strong,
    Emphasis,
    Strike,
    Code,
    Link,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    Paragraph,
    Heading(u8),
    Bullet,
    Numbered,
    Task,
    Quote,
    Alert(Alert),
    Code,
}
impl Block {
    pub fn is_list(self) -> bool {
        matches!(self, Block::Bullet | Block::Numbered | Block::Task)
    }
    fn is_quote(self) -> bool {
        matches!(self, Block::Quote | Block::Alert(_))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rewrite {
    pub text: String,
    /// The selection to put back; empty for a caret.
    pub select: Span,
    /// The `{++…++}` written here, which are new suggestions.
    pub fresh: Vec<Span>,
    /// A place in a block just made that takes no caret, such as a rule. A line is opened after it.
    pub after: Option<usize>,
}

impl Span {
    pub fn at(offset: usize) -> Span {
        Span { start: offset, end: offset }
    }
    pub fn is_empty(self) -> bool {
        self.start == self.end
    }
    fn holds(self, offset: usize) -> bool {
        self.start <= offset && offset <= self.end
    }
    fn length(self) -> usize {
        self.end - self.start
    }
    fn of(self, source: &str) -> &str {
        &source[self.start..self.end]
    }
}
fn caret(text: String, at: usize) -> Rewrite {
    Rewrite { text, select: Span::at(at), fresh: vec![], after: None }
}

/// The kinds of a CriticMarkup marker. Inside code its braces would be characters.
fn has_critic(text: &str) -> bool {
    ["{++", "{--", "{~~", "{==", "{>>"].iter().any(|open| text.contains(open))
}

// Finding.

fn is_leaf(doc: &Doc, id: Id) -> bool {
    matches!(doc.kind(id), Kind::Paragraph | Kind::Heading { .. } | Kind::CodeBlock { .. } | Kind::TableCell { .. })
}
fn has_leaf(doc: &Doc, id: Id) -> bool {
    doc.walk(id)[1..].iter().any(|n| is_leaf(doc, *n))
}
/// An item or a quote with nothing in it at all (`-`, `>`), which stands for its missing leaf.
fn is_bare(doc: &Doc, id: Id) -> bool {
    matches!(doc.kind(id), Kind::ListItem { .. } | Kind::Blockquote { .. }) && !has_leaf(doc, id)
}
fn span(doc: &Doc, id: Id) -> Span {
    doc[id].span.unwrap_or(Span::at(0))
}

/// The smallest that holds `offset`, both ends included.
fn innermost(doc: &Doc, offset: usize, wanted: impl Fn(Id) -> bool) -> Option<Id> {
    let all = doc.walk(ROOT).into_iter().filter(|n| wanted(*n) && doc[*n].span.is_some_and(|s| s.holds(offset)));
    all.fold(None, |found: Option<Id>, n| match found {
        Some(f) if span(doc, f).length() < span(doc, n).length() => found,
        _ => Some(n),
    })
}
fn leaf_at(doc: &Doc, offset: usize) -> Option<Id> {
    innermost(doc, offset, |n| is_leaf(doc, n))
}
/// A leaf, or a block that has none.
pub fn block_at(doc: &Doc, offset: usize) -> Option<Id> {
    innermost(doc, offset, |n| {
        is_leaf(doc, n) || matches!(doc.kind(n), Kind::ListItem { .. } | Kind::Blockquote { .. } | Kind::ThematicBreak)
    })
}

fn leaves_in(doc: &Doc, range: Span) -> Vec<Id> {
    if range.is_empty() {
        return leaf_at(doc, range.start).into_iter().collect();
    }
    let reached = |n: &Id| doc[*n].span.is_some_and(|s| s.start <= range.end && s.end >= range.start);
    doc.walk(ROOT).into_iter().filter(|n| is_leaf(doc, *n) && reached(n)).collect()
}

/// The words of a leaf line by line, without the `>` or the indent that its container puts
/// before them, and without a task's box or an alert's kind.
fn lines_of(doc: &Doc, leaf: Id) -> Option<Vec<Span>> {
    let source = &*doc.source;
    let children = doc.children(leaf);
    if let Kind::CodeBlock { .. } = doc.kind(leaf) {
        let run = *children.first()?;
        let mut at = doc[run].span?.start;
        let value = doc.text(run);
        let lines = value.strip_suffix('\n').unwrap_or(value).split('\n');
        return Some(
            lines
                .map(|line| {
                    let own = Span { start: at, end: at + line.len() };
                    at = own.end + 1;
                    own
                })
                .collect(),
        );
    }
    if !doc.kind(leaf).is_parent() {
        return None;
    }
    let is_alert = |id: Option<&Id>| id.is_some_and(|i| matches!(doc.kind(*i), Kind::AlertMarker { .. }));
    let shown: Vec<Id> = children
        .iter()
        .enumerate()
        .filter(|(i, child)| match doc.kind(**child) {
            Kind::TaskMarker { .. } | Kind::AlertMarker { .. } => false,
            Kind::SoftBreak => !is_alert(i.checked_sub(1).and_then(|i| children.get(i))),
            Kind::Text { value, .. } => !value.is_empty() || children.len() == 1,
            _ => true,
        })
        .map(|(_, child)| *child)
        .collect();
    let Some(first) = shown.first().and_then(|f| doc[*f].span) else {
        let own = span(doc, leaf);
        let at = if matches!(doc.kind(leaf), Kind::Heading { .. }) { own.end } else { own.start };
        return Some(vec![Span::at(at)]);
    };
    let mut out = vec![];
    let (mut start, mut end) = (first.start, first.start);
    for (i, child) in shown.iter().enumerate() {
        let Some(own) = doc[*child].span else { continue };
        if matches!(doc.kind(*child), Kind::SoftBreak | Kind::HardBreak { .. }) {
            let inside = source[own.start..].find('\n').map(|n| own.start + n).filter(|n| *n < own.end);
            let line_end = inside.or_else(|| source[..own.start].rfind('\n')).unwrap_or(own.start);
            out.push(Span { start, end: line_end.max(start) });
            start = shown.get(i + 1).and_then(|n| doc[*n].span).map_or(own.end, |s| s.start);
            end = start;
        } else {
            end = end.max(own.end);
        }
    }
    out.push(Span { start, end });
    Some(out)
}
fn is_empty(source: &str, lines: &[Span]) -> bool {
    lines.len() == 1 && matches!(lines[0].of(source), "" | EMPTY)
}
/// Where a leaf's words start and end.
fn words_of(doc: &Doc, leaf: Id) -> Span {
    match lines_of(doc, leaf).as_deref() {
        Some([first, .., last]) => Span { start: first.start, end: last.end },
        Some([only]) => *only,
        _ => span(doc, leaf),
    }
}

/// Where a block is, if a rewrite can spell it there.
#[derive(Clone, Copy)]
enum Place {
    Top,
    Item {
        item: Id,
        list: Id,
    },
    /// In a list in an item. The whole list changes its kind.
    Nested {
        item: Id,
        list: Id,
    },
    Quote(Id),
}

fn is_list(doc: &Doc, id: Id) -> bool {
    matches!(doc.kind(id), Kind::List { .. })
}
fn is_item(doc: &Doc, id: Id) -> bool {
    matches!(doc.kind(id), Kind::ListItem { .. })
}
/// The item whose words these are.
fn item_of(doc: &Doc, leaf: Id) -> Option<Id> {
    doc.parent(leaf).filter(|p| is_item(doc, *p) && doc.children(*p).first() == Some(&leaf))
}
/// The item a block is, or is directly in.
fn item_around(doc: &Doc, block: Id) -> Option<Id> {
    if is_item(doc, block) { Some(block) } else { doc.parent(block).filter(|p| is_item(doc, *p)) }
}
fn is_ordered(doc: &Doc, list: Id) -> bool {
    matches!(doc.kind(list), Kind::List { ordered: true, .. })
}
fn is_task(doc: &Doc, item: Id) -> bool {
    matches!(doc.kind(item), Kind::ListItem { task: Some(_), .. })
}
fn first_number(doc: &Doc, list: Id) -> usize {
    if let Kind::List { start, .. } = doc.kind(list) { *start as usize } else { 1 }
}

fn place_of(doc: &Doc, leaf: Id) -> Option<Place> {
    let parent = doc.parent(leaf)?;
    if parent == ROOT {
        return Some(Place::Top);
    }
    if let Some(item) = item_of(doc, leaf) {
        let list = doc.parent(item).filter(|l| is_list(doc, *l))?;
        let around = doc.parent(list)?;
        return match () {
            _ if around == ROOT => Some(Place::Item { item, list }),
            _ if is_item(doc, around) => Some(Place::Nested { item, list }),
            _ => None,
        };
    }
    let quote = matches!(doc.kind(parent), Kind::Blockquote { .. }) && doc.parent(parent) == Some(ROOT);
    quote.then_some(Place::Quote(parent))
}

fn block_of(doc: &Doc, leaf: Id) -> Option<Block> {
    Some(match (place_of(doc, leaf)?, doc.kind(leaf)) {
        (Place::Item { item, list } | Place::Nested { item, list }, _) => match () {
            _ if is_task(doc, item) => Block::Task,
            _ if is_ordered(doc, list) => Block::Numbered,
            _ => Block::Bullet,
        },
        (Place::Quote(quote), _) => match doc.kind(quote) {
            Kind::Blockquote { alert: Some(alert) } => Block::Alert(*alert),
            _ => Block::Quote,
        },
        (Place::Top, Kind::Paragraph) => Block::Paragraph,
        (Place::Top, Kind::CodeBlock { .. }) => Block::Code,
        (Place::Top, Kind::Heading { level, .. }) => Block::Heading(*level),
        _ => return None,
    })
}

/// What the caret is in.
pub fn block_kind_at(doc: &Doc, offset: usize) -> Option<Block> {
    block_of(doc, leaf_at(doc, offset)?)
}

// Changing.

/// Where a place in the replaced text goes.
enum Follow {
    /// To the start or the end of the new text.
    Edge,
    End,
    Start,
    /// As far into it as it was.
    Same,
    /// With the line it is on: from, how long, and to where.
    Lines(Vec<(usize, usize, usize)>),
}

struct Change {
    start: usize,
    end: usize,
    text: String,
    follow: Follow,
    /// The caret, where this wrote an empty block.
    select: Option<usize>,
}
impl Change {
    fn new(start: usize, end: usize, text: impl Into<String>, follow: Follow) -> Self {
        Self { start, end, text: text.into(), follow, select: None }
    }
    fn overlaps(&self, other: &Change) -> bool {
        self.start < other.end && other.start < self.end
    }
    fn place(&self, offset: usize) -> Option<usize> {
        match &self.follow {
            Follow::Edge => None,
            Follow::End => Some(self.text.len()),
            Follow::Start => Some(0),
            Follow::Same => Some(offset.saturating_sub(self.start).min(self.text.len())),
            Follow::Lines(lines) => {
                let line = lines.iter().rfind(|(from, ..)| offset >= *from);
                Some(line.map_or(lines[0].2, |(from, length, to)| to + (offset - from).min(*length)))
            }
        }
    }
}

/// Makes changes that do not overlap, and moves the selection with them.
fn compose(source: &str, mut changes: Vec<Change>, select: Span) -> Option<Rewrite> {
    if changes.is_empty() {
        return None;
    }
    changes.sort_by_key(|c| c.start);
    let mut text = String::new();
    let mut at = 0;
    let mut placed = vec![];
    for change in &changes {
        text.push_str(&source[at..change.start]);
        placed.push(text.len());
        text.push_str(&change.text);
        at = change.end;
    }
    text.push_str(&source[at..]);

    let moved = |offset: usize, first: bool| {
        let mut out = offset as isize;
        for (change, at) in changes.iter().zip(&placed) {
            let (start, end) = (change.start, change.end);
            let inside = if first { offset >= start && offset < end } else { offset > start && offset <= end };
            if inside || (start == end && offset == start) {
                return at + change.place(offset).unwrap_or(if first { 0 } else { change.text.len() });
            }
            if end <= offset {
                out += change.text.len() as isize - (end - start) as isize;
            }
        }
        out as usize
    };
    let chosen = changes.iter().zip(&placed).find_map(|(c, at)| Some(Span::at(at + c.select?)));
    let start = moved(select.start, true);
    let end = if select.is_empty() { start } else { moved(select.end, false).max(start) };
    Some(Rewrite { text, select: chosen.unwrap_or(Span { start, end }), fresh: vec![], after: None })
}

/// Words spelled as a block, and where each of their lines is in it.
fn spell(kind: Block, lines: &[&str]) -> (String, Vec<usize>) {
    let (head, first, rest, tail) = match kind {
        Block::Paragraph => (String::new(), "".to_owned(), "", ""),
        // A heading is one line.
        Block::Heading(level) => (String::new(), format!("{} ", "#".repeat(level.into())), " ", ""),
        Block::Bullet => (String::new(), "- ".into(), "  ", ""),
        Block::Numbered => (String::new(), "1. ".into(), "   ", ""),
        Block::Task => (String::new(), "- [ ] ".into(), "  ", ""),
        Block::Quote => (String::new(), "> ".into(), "> ", ""),
        Block::Alert(alert) => (format!("> [!{}]\n", alert.name().to_uppercase()), "> ".into(), "> ", ""),
        Block::Code => ("```\n".into(), String::new(), "", "\n```"),
    };
    let mut out = head;
    let mut starts = vec![];
    for (i, line) in lines.iter().enumerate() {
        if i > 0 && !matches!(kind, Block::Heading(_)) {
            out.push('\n');
        }
        out.push_str(if i == 0 { &first } else { rest });
        starts.push(out.len());
        out.push_str(line);
    }
    (out + tail, starts)
}

fn line_start(source: &str, at: usize) -> usize {
    source[..at].rfind('\n').map_or(0, |i| i + 1)
}
fn line_end(source: &str, at: usize) -> usize {
    source[at..].find('\n').map_or(source.len(), |i| at + i)
}
/// Without the newlines that a list's or a quote's range takes in.
fn trim_end(source: &str, span: Span) -> usize {
    span.start + span.of(source).trim_end_matches('\n').len()
}
fn count_start(text: &str, chars: &[char]) -> usize {
    text.len() - text.trim_start_matches(chars).len()
}

/// The change that turns a leaf into `kind`.
fn block_change(doc: &Doc, leaf: Id, kind: Block) -> Option<Change> {
    let source = &*doc.source;
    let place = place_of(doc, leaf)?;
    let lines = lines_of(doc, leaf)?;
    if block_of(doc, leaf) == Some(kind) || matches!(place, Place::Nested { .. }) {
        return None;
    }
    if kind == Block::Code && lines.iter().any(|l| has_critic(l.of(source))) {
        return None;
    }
    if let (Place::Quote(quote), true) = (place, kind.is_quote()) {
        return alert_change(doc, quote, kind);
    }
    let empty = is_empty(source, &lines);
    let words: Vec<&str> = if empty { vec![EMPTY] } else { lines.iter().map(|l| l.of(source)).collect() };
    let (text, starts) = spell(kind, &words);
    let change = |range: Span, lead: &str, tail: &str| {
        let to = |i: usize| lead.len() + starts[i];
        let follow = if empty {
            Follow::Edge
        } else {
            Follow::Lines(lines.iter().enumerate().map(|(i, l)| (l.start, l.length(), to(i))).collect())
        };
        let select = empty.then(|| to(0));
        Change { start: range.start, end: range.end, text: format!("{lead}{text}{tail}"), follow, select }
    };
    let own = span(doc, leaf);
    let (container, alone, line) = match place {
        Place::Item { item, .. } if kind.is_list() => {
            return Some(change(Span { start: span(doc, item).start, end: own.end }, "", ""));
        }
        // Out of its list or its quote. All of that goes if this is the only thing in it.
        Place::Item { item, list } => {
            let alone = doc.children(list).len() == 1;
            if !alone && doc.children(item).len() > 1 {
                return None;
            }
            let item = span(doc, item);
            (list, alone, Span { start: line_start(source, item.start), end: item.end })
        }
        Place::Quote(quote) => {
            let says_nothing = |c: &Id| {
                *doc.kind(*c) == Kind::Paragraph
                    && lines_of(doc, *c).is_some_and(|l| l.iter().all(|l| l.of(source).is_empty()))
            };
            let blocks = doc.children(quote).iter().filter(|c| !says_nothing(c)).count();
            (quote, blocks <= 1, Span { start: line_start(source, lines[0].start), end: own.end })
        }
        _ => return Some(change(own, "", "")),
    };
    // One blank line on each side, so that what it leaves ends before it and starts again after.
    let region = if alone { span(doc, container) } else { line };
    let start = source[..region.start].trim_end_matches('\n').len();
    let end = source.len() - source[region.end..].trim_start_matches('\n').len();
    let lead = if start > 0 { "\n\n" } else { "" };
    let tail = match () {
        _ if end < source.len() => "\n\n",
        _ if source.ends_with('\n') => "\n",
        _ => "",
    };
    Some(change(Span { start, end }, lead, tail))
}

/// Writes, changes or removes the `[!KIND]` that a quote begins with.
fn alert_change(doc: &Doc, quote: Id, kind: Block) -> Option<Change> {
    let own = doc[quote].span?;
    let paragraph = *doc.children(quote).first()?;
    let inner = doc.children(paragraph);
    let marker = inner.iter().copied().find(|c| matches!(doc.kind(*c), Kind::AlertMarker { .. }));
    let spelled =
        if let Block::Alert(alert) = kind { Some(format!("[!{}]", alert.name().to_uppercase())) } else { None };
    let marker = marker.and_then(|m| doc[m].span.map(|s| (m, s)));
    match (marker, spelled) {
        (None, None) => None,
        (None, Some(text)) => Some(Change::new(own.start, own.start, format!("> {text}\n"), Follow::Edge)),
        (Some((_, at)), Some(text)) => Some(Change::new(at.start, at.end, text, Follow::Edge)),
        (Some((marker, _)), None) => {
            let words =
                inner.iter().find(|c| **c != marker && *doc.kind(**c) != Kind::SoftBreak && doc[**c].span.is_some());
            let next = words.or_else(|| doc.children(quote).get(1)).and_then(|n| doc[*n].span)?;
            Some(Change::new(own.start, line_start(&doc.source, next.start), "", Follow::Edge))
        }
    }
}

/// An item's `-` or `3.`.
struct Marker {
    start: usize,
    end: usize,
    text: String,
    /// The column its words start at.
    content: usize,
}
impl Marker {
    fn number(&self) -> Option<usize> {
        self.text.trim_end_matches(['.', ')']).parse().ok()
    }
    fn close(&self) -> char {
        self.text.chars().last().filter(|c| matches!(c, '.' | ')')).unwrap_or('.')
    }
}
fn marker_of(doc: &Doc, item: Id) -> Marker {
    let source = &*doc.source;
    let start = span(doc, item).start;
    let rest = &source[start..];
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let length = if digits > 0 { digits + 1 } else { 1 };
    let gap = count_start(rest.get(length..).unwrap_or_default(), &[' ']);
    let gap = if (1..=4).contains(&gap) { gap } else { 1 };
    let text = rest.get(..length).unwrap_or(rest).to_owned();
    Marker { start, end: start + text.len(), text, content: start - line_start(source, start) + length + gap }
}
/// The `[ ] ` at `at`.
fn box_at(source: &str, at: usize) -> usize {
    let bytes = source.as_bytes().get(at..).unwrap_or_default();
    match bytes {
        [b'[', b' ' | b'x' | b'X', b']', b' ', ..] => 4,
        [b'[', b' ' | b'x' | b'X', b']', ..] => 3,
        _ => 0,
    }
}

/// Where each line of an item starts, with those of the items in it.
fn lines_of_item(doc: &Doc, item: Id) -> Vec<usize> {
    let source = &*doc.source;
    let own = span(doc, item);
    let end = trim_end(source, own);
    let mut out = vec![];
    let mut at = line_start(source, own.start);
    while at < end {
        out.push(at);
        at = line_end(source, at) + 1;
    }
    out
}

/// Moves the lines after an item's first one when its marker gets wider or narrower: they are
/// placed by the column that its words start at.
fn shift_lines(doc: &Doc, item: Id, shift: isize) -> Vec<Change> {
    let source = &*doc.source;
    let mut out = vec![];
    for at in lines_of_item(doc, item).into_iter().skip(1) {
        let line = &source[at..line_end(source, at)];
        if line.trim().is_empty() {
            continue;
        }
        if shift > 0 {
            out.push(Change::new(at, at, " ".repeat(shift as usize), Follow::End));
        } else {
            let take = count_start(line, &[' ']).min(shift.unsigned_abs());
            if take > 0 {
                out.push(Change::new(at, at + take, "", Follow::Start));
            }
        }
    }
    out
}
fn width(new: &str, old: &str) -> isize {
    new.len() as isize - old.len() as isize
}

/// Every item of a nested list turned into `kind`: one of another kind would end the list.
fn nested_changes(doc: &Doc, list: Id, kind: Block) -> Vec<Change> {
    let source = &*doc.source;
    let items = doc.children(list);
    let close = if is_ordered(doc, list) { marker_of(doc, items[0]).close() } else { '.' };
    let mut out = vec![];
    for (i, item) in items.iter().enumerate() {
        let old = marker_of(doc, *item);
        let line = line_start(source, old.start);
        let words = line + old.content;
        let gap = words - old.end;
        let own_box = if is_task(doc, *item) { box_at(source, words) } else { 0 };
        let marker = match kind {
            Block::Numbered => format!("{}{close}", i + 1),
            _ if is_ordered(doc, list) => "-".into(),
            _ => old.text.clone(),
        };
        let task = match own_box {
            _ if kind != Block::Task => "",
            0 => "[ ] ",
            length => &source[words..words + length],
        };
        let text = format!("{marker}{}{task}", " ".repeat(gap));
        out.push(Change::new(old.start, (words + own_box).min(source.len()), text, Follow::Edge));
        out.extend(shift_lines(doc, *item, width(&marker, &old.text)));
    }
    out
}

/// When the first item of a numbered list leaves it, those after it are numbered from its number.
fn renumber_after_first(doc: &Doc, item: Option<Id>) -> Vec<Change> {
    let changes = || {
        let item = item?;
        let list = doc.parent(item).filter(|l| is_ordered(doc, *l))?;
        let items = doc.children(list);
        if items[0] != item {
            return None;
        }
        let number = marker_of(doc, item).number().filter(|n| *n > 0).unwrap_or(first_number(doc, list));
        let mut out = vec![];
        for (i, item) in items[1..].iter().enumerate() {
            let old = marker_of(doc, *item);
            let text = format!("{}{}", number + i, old.close());
            if text != old.text {
                let shift = width(&text, &old.text);
                out.push(Change::new(old.start, old.end, text, Follow::Edge));
                out.extend(shift_lines(doc, *item, shift));
            }
        }
        Some(out)
    };
    changes().unwrap_or_default()
}

/// Turns every block that the selection reaches into `kind`.
pub fn set_block(doc: &Doc, select: Span, kind: Block) -> Option<Rewrite> {
    let mut changes: Vec<Change> = vec![];
    let mut seen = vec![];
    for leaf in leaves_in(doc, select) {
        let place = place_of(doc, leaf);
        let whole = match place {
            Some(Place::Nested { list, .. }) if kind.is_list() && block_of(doc, leaf) != Some(kind) => Some(list),
            Some(Place::Quote(quote)) if kind.is_quote() => Some(quote),
            _ => None,
        };
        if let Some(whole) = whole {
            if seen.contains(&whole) {
                continue;
            }
            seen.push(whole);
        }
        if let (Some(Place::Nested { list, .. }), Some(_)) = (place, whole) {
            let new = nested_changes(doc, list, kind);
            if !new.iter().any(|n| changes.iter().any(|c| n.overlaps(c))) {
                changes.extend(new);
            }
            continue;
        }
        let Some(change) = block_change(doc, leaf, kind).filter(|n| !changes.iter().any(|c| n.overlaps(c))) else {
            continue;
        };
        changes.push(change);
        if let (Some(Place::Item { item, .. }), false) = (place, kind.is_list()) {
            for more in renumber_after_first(doc, Some(item)) {
                if !changes.iter().any(|c| more.overlaps(c)) {
                    changes.push(more);
                }
            }
        }
    }
    compose(&doc.source, changes, select)
}

// Formats of words.

/// What in a leaf holds the whole range, outermost first.
fn holding(doc: &Doc, leaf: Id, range: Span) -> Vec<Id> {
    let holds = |kind: &Kind| {
        kind.is_format()
            || matches!(kind, Kind::Link(_) | Kind::CodeSpan { .. } | Kind::Critic { .. } | Kind::Substitution { .. })
            || matches!(kind, Kind::SubOld | Kind::SubNew)
    };
    let all = doc.walk(leaf).into_iter().skip(1).filter(|n| holds(doc.kind(*n)));
    all.filter(|n| doc[*n].span.is_some_and(|s| s.start <= range.start && range.end <= s.end)).collect()
}
/// What the caret is in, innermost first.
fn around(doc: &Doc, leaf: Id, at: usize) -> Vec<Id> {
    let mut all = holding(doc, leaf, Span::at(at));
    all.sort_by_key(|n| span(doc, *n).length());
    all
}

/// The leaf that has all of a selection, unless it is code.
fn inline_leaf(doc: &Doc, range: Span) -> Option<Id> {
    let leaf = leaf_at(doc, range.start).filter(|l| !matches!(doc.kind(*l), Kind::CodeBlock { .. }))?;
    (leaf_at(doc, range.end) == Some(leaf)).then_some(leaf)
}

fn inline_of(kind: &Kind) -> Option<Inline> {
    Some(match kind {
        Kind::Strong { .. } => Inline::Strong,
        Kind::Emphasis { .. } => Inline::Emphasis,
        Kind::Strike => Inline::Strike,
        Kind::CodeSpan { .. } => Inline::Code,
        Kind::Link(_) => Inline::Link,
        _ => return None,
    })
}

/// The formats that a selection is in.
pub fn active_inline(doc: &Doc, select: Span) -> Vec<Inline> {
    let Some(leaf) = inline_leaf(doc, select) else { return vec![] };
    let mut out: Vec<Inline> = holding(doc, leaf, select).into_iter().filter_map(|n| inline_of(doc.kind(n))).collect();
    out.sort();
    out.dedup();
    out
}

/// A selection without the spaces at its ends (a `**` beside a space opens nothing), and with all
/// of whatever it cuts through.
fn settle(doc: &Doc, leaf: Id, range: Span) -> Option<Span> {
    let text = range.of(&doc.source);
    let start = range.start + (text.len() - text.trim_start().len());
    let end = range.start + text.trim_end().len();
    if start >= end {
        return None;
    }
    let mut out = Span { start, end };
    let parent = holding(doc, leaf, out).last().copied().unwrap_or(leaf);
    for child in doc.children(parent).iter().filter(|c| !doc.kind(**c).is_text()) {
        let Some(own) = doc[*child].span else { continue };
        if own.start < out.start && out.start < own.end {
            out.start = own.start;
        }
        if own.start < out.end && out.end < own.end {
            out.end = own.end;
        }
    }
    Some(out)
}

fn delete_ranges(source: &str, ranges: [Span; 2], select: Span) -> Rewrite {
    let moved = |offset: usize| {
        let gone = ranges.iter().map(|r| offset.clamp(r.start, r.end) - r.start);
        offset - gone.sum::<usize>()
    };
    let [a, b] = ranges;
    let text = format!("{}{}{}", &source[..a.start], &source[a.end..b.start], &source[b.end..]);
    Rewrite { text, select: Span { start: moved(select.start), end: moved(select.end) }, fresh: vec![], after: None }
}

/// How a format is spelled around its words, and where those are.
struct Shape {
    open: String,
    close: String,
    words: Span,
}
fn shape_of(doc: &Doc, id: Id) -> Option<Shape> {
    let own = doc[id].span?;
    let words = if let Kind::CodeSpan { fence, .. } = doc.kind(id) {
        Span { start: own.start + fence, end: own.end - fence }
    } else {
        let mut inner = doc.children(id).iter().filter_map(|c| doc[*c].span);
        let first = inner.next()?;
        Span { start: first.start, end: inner.next_back().unwrap_or(first).end }
    };
    let source = &doc.source;
    Some(Shape { open: source[own.start..words.start].into(), close: source[words.end..own.end].into(), words })
}

fn delimiters(kind: Inline, content: &str) -> (String, String) {
    let mark = match kind {
        Inline::Strong => "**",
        Inline::Emphasis => "*",
        Inline::Strike => "~~",
        Inline::Link => "",
        Inline::Code => {
            let longest = content.split(|c| c != '`').map(str::len).max().unwrap_or(0);
            let fence = "`".repeat(longest + 1);
            let pad = if content.starts_with('`') || content.ends_with('`') { " " } else { "" };
            return (format!("{fence}{pad}"), format!("{pad}{fence}"));
        }
    };
    (mark.into(), mark.into())
}

fn wrap(source: &str, range: Span, open: &str, close: &str) -> Rewrite {
    let text = format!("{}{open}{}{close}{}", &source[..range.start], range.of(source), &source[range.end..]);
    let select = Span { start: range.start + open.len(), end: range.end + open.len() };
    Rewrite { text, select, fresh: vec![], after: None }
}
fn unwrap(doc: &Doc, id: Id, select: Span) -> Option<Rewrite> {
    let own = doc[id].span?;
    let words = shape_of(doc, id)?.words;
    let ranges = [Span { start: own.start, end: words.start }, Span { start: words.end, end: own.end }];
    Some(delete_ranges(&doc.source, ranges, select))
}

/// Puts a selection in a format, or takes it out if it is in it.
pub fn toggle_inline(doc: &Doc, select: Span, kind: Inline) -> Option<Rewrite> {
    let leaf = inline_leaf(doc, select).filter(|_| !select.is_empty())?;
    if let Some(inside) = holding(doc, leaf, select).into_iter().find(|n| inline_of(doc.kind(*n)) == Some(kind)) {
        return unwrap(doc, inside, select);
    }
    let range = settle(doc, leaf, select)?;
    let content = range.of(&doc.source);
    if kind == Inline::Code && has_critic(content) {
        return None;
    }
    let (open, close) = delimiters(kind, content);
    Some(wrap(&doc.source, range, &open, &close))
}

/// A note about a selection that one run does not hold. Each block gets a highlight of its own, and
/// the note follows the last. Not over code, a suggestion or another note.
pub fn wrap_comment(doc: &Doc, select: Span, note: &str) -> Option<Rewrite> {
    let source = &*doc.source;
    let leaves = leaves_in(doc, select);
    if select.is_empty() || leaves.iter().any(|l| matches!(doc.kind(*l), Kind::CodeBlock { .. })) {
        return None;
    }
    let mut pieces = vec![];
    for leaf in leaves {
        let words = words_of(doc, leaf);
        let part = Span { start: select.start.max(words.start), end: select.end.min(words.end) };
        let Some(range) = (part.start < part.end).then(|| settle(doc, leaf, part)).flatten() else { continue };
        let critic = |n: Id| doc.kind(n).tag().is_some() || matches!(doc.kind(n), Kind::SubOld | Kind::SubNew);
        if has_critic(range.of(source)) || holding(doc, leaf, range).into_iter().any(critic) {
            return None;
        }
        pieces.push(range);
    }
    let last = pieces.len().checked_sub(1)?;
    let mut text = String::new();
    let mut at = 0;
    let mut fresh = vec![];
    for (i, range) in pieces.iter().enumerate() {
        text.push_str(&source[at..range.start]);
        let start = text.len();
        text.push_str(&format!("{{=={}==}}", range.of(source)));
        if i == last {
            text.push_str(&format!("{{>>{}<<}}", super::edit::one_line(note)));
        }
        fresh.push(Span { start, end: text.len() });
        at = range.end;
    }
    let end = text.len();
    text.push_str(&source[at..]);
    Some(Rewrite { text, select: Span::at(end), fresh, after: None })
}

/// Links a selection, changes the address of the link it is in, or with `None` takes that off.
pub fn set_link(doc: &Doc, select: Span, url: Option<&str>) -> Option<Rewrite> {
    let leaf = inline_leaf(doc, select)?;
    let source = &*doc.source;
    let link = holding(doc, leaf, select).into_iter().find(|n| matches!(doc.kind(*n), Kind::Link(_)));
    if let Some(link) = link {
        if !matches!(doc.kind(link), Kind::Link(Link { style: LinkStyle::Inline, .. })) {
            return None;
        }
        let Some(url) = url else { return unwrap(doc, link, select) };
        let words = shape_of(doc, link)?.words;
        let rest = &source[doc[link].span?.end..];
        let text = format!("{}]({}){rest}", &source[..words.end], destination(url));
        return Some(Rewrite { text, select, fresh: vec![], after: None });
    }
    let url = url.filter(|_| !select.is_empty())?;
    Some(wrap(source, settle(doc, leaf, select)?, "[", &format!("]({})", destination(url))))
}
/// The address of the link that a selection is in.
pub fn link_at(doc: &Doc, select: Span) -> Option<String> {
    let leaf = inline_leaf(doc, select)?;
    holding(doc, leaf, select).into_iter().find_map(|n| match doc.kind(n) {
        Kind::Link(link) => Some(link.url.clone()),
        _ => None,
    })
}

/// In brackets if it has what would end it.
fn destination(url: &str) -> String {
    if url.contains(|c: char| c.is_whitespace() || "()<>".contains(c)) {
        format!("<{}>", url.replace('<', "%3C").replace('>', "%3E"))
    } else {
        url.to_owned()
    }
}

// Inserting.

/// Types words in a format chosen before they were typed, or with `None` in no format at all, which
/// leaves those that the caret is in: past one it is at the end of, and in the middle of one by
/// closing it and opening it again.
pub fn type_formatted(doc: &Doc, at: usize, format: Option<Inline>, typed: &str, suggest: bool) -> Option<Rewrite> {
    let leaf = leaf_at(doc, at).filter(|l| !typed.is_empty() && !matches!(doc.kind(*l), Kind::CodeBlock { .. }))?;
    let source = &*doc.source;
    let empty = lines_of(doc, leaf).map(|l| l[0]).filter(|l| l.of(source) == EMPTY);
    let mut pos = empty.map_or(at, |e| e.start);
    let (mut closes, mut opens) = (String::new(), String::new());
    let (mut inside, mut formatted) = (false, false);
    for node in if empty.is_some() { vec![] } else { around(doc, leaf, at) } {
        let (Some(shape), Some(own)) = (shape_of(doc, node), doc[node].span) else { break };
        let kind = doc.kind(node);
        let is_format = inline_of(kind).is_some();
        if !is_format && !kind.is_mark(super::node::Mark::Ins) {
            inside = true;
            break;
        }
        if is_format && format.is_some() {
            formatted |= inline_of(kind) == format;
        } else if (!is_format || closes.is_empty()) && pos == shape.words.end {
            pos = own.end;
        } else if (!is_format || closes.is_empty()) && pos == shape.words.start {
            pos = own.start;
        } else if is_format {
            closes.push_str(&shape.close);
            opens.insert_str(0, &shape.open);
        } else {
            inside = true;
            break;
        }
    }
    let suggest = suggest && !inside;
    let words = if suggest { format!("{{++{typed}++}}") } else { typed.to_owned() };
    let (open, close) = format.filter(|_| !formatted).map(|f| delimiters(f, typed)).unwrap_or_default();
    let base = pos + closes.len() + open.len();
    let rest = &source[empty.map_or(pos, |e| e.end)..];
    let text = format!("{}{closes}{open}{words}{close}{opens}{rest}", &source[..pos]);
    let mut out = caret(text, base + if suggest { 3 } else { 0 } + typed.len());
    if suggest {
        out.fresh.push(Span { start: base, end: base + words.len() });
    }
    Some(out)
}

/// Enter inside a block: what follows the caret goes to a new one of the same kind (after a heading,
/// to a paragraph). At its start, an empty one goes before it. Formats close and open again, and
/// both halves of a suggestion keep its id. `None` at the end of a block: nothing is split there.
pub fn split_block(doc: &Doc, at: usize) -> Option<Rewrite> {
    let leaf = leaf_at(doc, at)?;
    let heading = matches!(doc.kind(leaf), Kind::Heading { .. });
    if !heading && *doc.kind(leaf) != Kind::Paragraph {
        return None;
    }
    let source = &*doc.source;
    let own = span(doc, leaf);
    let parent = doc.parent(leaf)?;
    let item = item_of(doc, leaf);
    if item.is_none() && parent != ROOT && !matches!(doc.kind(parent), Kind::Blockquote { .. }) {
        return None;
    }
    let mut pos = at;
    let (mut closes, mut opens) = (String::new(), String::new());
    let mut fresh = vec![];
    for node in around(doc, leaf, at) {
        let (shape, whole) = (shape_of(doc, node)?, doc[node].span?);
        let kind = doc.kind(node);
        let ins = kind.is_mark(super::node::Mark::Ins);
        if inline_of(kind).is_none() && !ins {
            return None;
        }
        if closes.is_empty() && pos == shape.words.end {
            pos = whole.end;
        } else if closes.is_empty() && pos == shape.words.start {
            pos = whole.start;
        } else if ins {
            // One that is not in the file has no id, and its halves are two suggestions.
            let id = kind.tag().and_then(|t| t.id.as_ref());
            closes.push_str(&id.map_or("++}".into(), |id| format!("++}}{{#{id}}}")));
            opens.insert_str(0, "{++");
            if id.is_none() {
                fresh = vec![Span { start: whole.start, end: pos + closes.len() }];
            }
        } else {
            closes.push_str(&shape.close);
            opens.insert_str(0, &shape.open);
        }
    }
    let words = words_of(doc, leaf);
    if closes.is_empty() && pos >= words.end {
        return None;
    }
    let at_start = closes.is_empty() && pos <= words.start;
    if at_start && heading && item.is_none() {
        let lead = format!("{EMPTY}\n\n");
        return Some(caret(format!("{}{lead}{}", &source[..own.start], &source[own.start..]), pos + lead.len()));
    }
    let between = if let Some(item) = item {
        let list = doc.parent(item)?;
        let start = span(doc, item).start;
        let prefix = &source[line_start(source, start)..start];
        let Kind::ListItem { marker, .. } = doc.kind(item) else { return None };
        let marker = if is_ordered(doc, list) {
            format!("{}{marker}", first_number(doc, list) + doc.index_in_parent(item)? + 1)
        } else {
            marker.to_string()
        };
        let line = format!("{prefix}{marker} {}", if is_task(doc, item) { "[ ] " } else { "" });
        let tight = matches!(doc.kind(list), Kind::List { tight: true, .. });
        if tight { format!("\n{line}") } else { format!("\n{}\n{line}", prefix.trim_end()) }
    } else {
        let lines = lines_of(doc, leaf).unwrap_or_default();
        let line = lines.iter().rfind(|l| l.start <= pos).filter(|_| !heading).map_or(own.start, |l| l.start);
        let prefix = &source[line_start(source, line)..line];
        format!("\n{}\n{prefix}", prefix.trim_end())
    };
    // Markdown drops spaces that start a block, and a format opened before one is none.
    let spaces = count_start(&source[pos..], &[' ', '\t']);
    let head = if at_start { EMPTY } else { "" };
    let before = format!("{}{head}{closes}{between}{opens}", &source[..pos]);
    let mut out = caret(format!("{before}{}", &source[pos + spaces..]), before.len());
    out.fresh = fresh;
    Some(out)
}

/// Puts a block in place of the empty one that the caret is in, or after the one it is in.
/// `select` is what to select in it, for one that takes a caret, and `fresh` the suggestions in it.
pub fn insert_after(doc: &Doc, at: usize, markdown: &str, select: Option<Span>, fresh: &[Span]) -> Option<Rewrite> {
    let source = &*doc.source;
    let leaf = leaf_at(doc, at)?;
    let top = std::iter::once(leaf).chain(doc.ancestors(leaf)).find(|n| doc.parent(*n) == Some(ROOT))?;
    let vacant = top == leaf && lines_of(doc, leaf).is_some_and(|l| is_empty(source, &l));
    let end = trim_end(source, span(doc, top));
    let (region, lead) = if vacant { (span(doc, leaf), "") } else { (Span::at(end), "\n\n") };
    let base = region.start + lead.len();
    let text = format!("{}{lead}{markdown}{}", &source[..region.start], &source[region.end..]);
    let chosen = select.unwrap_or(Span::at(markdown.len()));
    Some(Rewrite {
        text,
        select: Span { start: base + chosen.start, end: base + chosen.end },
        fresh: fresh.iter().map(|f| Span { start: base + f.start, end: base + f.end }).collect(),
        after: select.is_none().then_some(base),
    })
}

/// Ticks the box at `at`, or clears it.
pub fn toggle_task(doc: &Doc, at: usize) -> Option<Rewrite> {
    doc.walk(ROOT).into_iter().find_map(|n| {
        let Kind::TaskMarker { checked, .. } = doc.kind(n) else { return None };
        let own = doc[n].span.filter(|s| s.start <= at && at < s.end)?;
        let (mut text, mark) = (doc.source.to_string(), own.start + 1);
        text.replace_range(mark..mark + 1, if *checked { " " } else { "x" });
        Some(caret(text, at))
    })
}

/// The run at a place in the source, and how far into it. Where two meet, the start of a selection
/// is in the later one and its end in the earlier.
pub fn run_at(doc: &Doc, offset: usize, start: bool) -> Option<(Id, usize)> {
    let mut best = None;
    for node in doc.walk(ROOT) {
        let Some(own) = doc[node].span.filter(|s| doc.kind(node).is_text() && s.holds(offset)) else { continue };
        let strict = if start { offset < own.end } else { offset > own.start };
        if best.is_none() || strict {
            let text = doc.text(node);
            let places = super::print::places(doc.slice(node), text);
            let local = places.and_then(|p| p.into_iter().rfind(|(_, s)| *s <= offset - own.start)).map(|(v, _)| v);
            best = Some((node, local.unwrap_or(text.floor_char_boundary((offset - own.start).min(text.len())))));
        }
    }
    best
}

// Taking blocks out.

/// Only what is not words is in it.
fn is_vacant(doc: &Doc, id: Id) -> bool {
    doc.walk(id).into_iter().all(|n| match doc.kind(n) {
        Kind::Text { value, .. } => {
            let value = value.replace(EMPTY, "");
            let code = doc.parent(n).is_some_and(|p| matches!(doc.kind(p), Kind::CodeBlock { .. }));
            value.is_empty() || (code && value.trim().is_empty())
        }
        Kind::TaskMarker { .. } | Kind::AlertMarker { .. } | Kind::SoftBreak | Kind::ThematicBreak => true,
        kind => kind.is_parent(),
    })
}

/// A rule, a table or a picture alone: the arrow keys step onto it as a whole, and Backspace and
/// Delete take it out.
pub fn takes_no_caret(doc: &Doc, id: Id) -> bool {
    let image = |c: &Id| matches!(doc.kind(*c), Kind::Image { .. });
    let blank = |c: &Id| *doc.kind(*c) == Kind::SoftBreak || (doc.kind(*c).is_text() && doc.text(*c).trim().is_empty());
    doc.parent(id) == Some(ROOT)
        && match doc.kind(id) {
            Kind::ThematicBreak | Kind::Table { .. } => true,
            Kind::Paragraph => {
                doc.children(id).iter().any(image) && doc.children(id).iter().all(|c| image(c) || blank(c))
            }
            _ => false,
        }
}

/// What to cut to take an empty block out: an item's line, or a block with a blank line beside it.
fn removal_of(doc: &Doc, block: Id) -> Option<Span> {
    let source = &*doc.source;
    let quote = doc.parent(block).filter(|p| matches!(doc.kind(*p), Kind::Blockquote { .. }));
    let mut unit = item_of(doc, block).or(quote).unwrap_or(block);
    if !is_vacant(doc, unit) {
        return None;
    }
    if is_item(doc, unit) {
        let list = doc.parent(unit)?;
        if doc.children(list).len() > 1 || doc.parent(list) != Some(ROOT) {
            let own = doc[unit].span?;
            let ended = own.of(source).ends_with('\n') || !source[own.end..].starts_with('\n');
            return Some(Span { start: line_start(source, own.start), end: own.end + usize::from(!ended) });
        }
        unit = list;
    }
    top_removal(doc, unit)
}

fn top_removal(doc: &Doc, top: Id) -> Option<Span> {
    let own = doc[top].span.filter(|_| doc.parent(top) == Some(ROOT))?;
    let siblings = doc.children(ROOT);
    let at = doc.index_in_parent(top)?;
    let before = siblings[..at].iter().rev().find_map(|n| doc[*n].span);
    let after = siblings[at + 1..].iter().find_map(|n| doc[*n].span);
    Some(match before {
        None => Span { start: own.start, end: after.map_or(own.end, |a| a.start) },
        // The newline at the end stays, for the block before.
        Some(before) => Span { start: trim_end(&doc.source, before), end: trim_end(&doc.source, own) },
    })
}

/// Backspace or Delete in an empty block. Backspace first makes an item a paragraph.
pub fn erase_empty(doc: &Doc, at: usize, forward: bool) -> Option<Rewrite> {
    let item = block_at(doc, at).and_then(|b| item_around(doc, b)).filter(|i| !forward && is_vacant(doc, *i));
    let unlisted = item.and_then(|_| set_block(doc, Span::at(at), Block::Paragraph));
    unlisted.or_else(|| remove_block(doc, at, forward))
}

/// What a paragraph says, if it has nothing but words and additions.
fn plain_words(doc: &Doc, paragraph: Id) -> Option<String> {
    let inner = doc.walk(paragraph);
    let plain = |n: &Id| doc.kind(*n).is_text() || doc.kind(*n).is_mark(super::node::Mark::Ins);
    let words: String = inner[1..].iter().map(|n| doc.text(*n)).collect();
    inner[1..].iter().all(plain).then(|| words.replace(EMPTY, "").trim().to_owned())
}

/// Enter after three or more `-`, `*` or `_` alone in a paragraph: a rule.
pub fn rule_from(doc: &Doc, at: usize) -> Option<Rewrite> {
    let block = block_at(doc, at).filter(|b| doc.parent(*b) == Some(ROOT))?;
    let own = doc[block].span?;
    let rule = |text| Some(Rewrite { after: Some(own.start), ..caret(text, own.start) });
    // In Edit mode it is one already.
    if *doc.kind(block) == Kind::ThematicBreak {
        return rule(doc.source.to_string());
    }
    let words = Some(block).filter(|b| *doc.kind(*b) == Kind::Paragraph).and_then(|b| plain_words(doc, b))?;
    let first = words.chars().next().filter(|c| "-*_".contains(*c))?;
    let is_rule = words.len() >= 3 && words.chars().all(|c| c == first);
    is_rule.then(|| rule(format!("{}{words}{}", &doc.source[..own.start], &doc.source[own.end..])))?
}

/// A space after a bullet or a number alone in a paragraph: an empty item.
pub fn list_from(doc: &Doc, at: usize, marker: &str) -> Option<Rewrite> {
    let block = block_at(doc, at)?;
    let top = std::iter::once(block).chain(doc.ancestors(block)).find(|n| doc.parent(*n) == Some(ROOT))?;
    let own = doc[top].span?;
    let is_marker = match doc.kind(top) {
        Kind::Paragraph => plain_words(doc, top)? == marker,
        // `-` alone is an item already.
        Kind::List { .. } => doc.children(top).len() == 1 && is_vacant(doc, top),
        _ => false,
    };
    let rest = &doc.source[trim_end(&doc.source, own)..];
    let text = format!("{}{marker} {EMPTY}{rest}", &doc.source[..own.start]);
    is_marker.then(|| caret(text, own.start + marker.len() + 1))
}

/// Backspace right after [`list_from`]: the marker as it was typed, escaped.
pub fn unlist(doc: &Doc, at: usize, marker: &str, suggest: bool) -> Option<Rewrite> {
    let out = set_block(doc, Span::at(at), Block::Paragraph)?;
    let place = out.select.start;
    let rest = out.text[place..].strip_prefix(EMPTY)?;
    let (digits, end) = marker.split_at(marker.len() - 1);
    let escaped = format!("{digits}\\{end}");
    let words = if suggest { format!("{{++{escaped} ++}}") } else { escaped };
    let end = place + words.len();
    let mut new = caret(format!("{}{words}{rest}", &out.text[..place]), end - if suggest { 3 } else { 0 });
    if suggest {
        new.fresh.push(Span { start: place, end });
    }
    Some(new)
}

/// Takes the empty block at `at` out. The caret goes to the end of the block before it, or for
/// Delete to the start of the one after.
pub fn remove_block(doc: &Doc, at: usize, forward: bool) -> Option<Rewrite> {
    let block = block_at(doc, at)?;
    let cut = removal_of(doc, block)?;
    let mut more = renumber_after_first(doc, item_around(doc, block));
    more.retain(|c| c.start >= cut.end || c.end <= cut.start);
    Some(cut_out(doc, cut, forward, more))
}
/// Takes a block out with all that is in it.
pub fn remove_whole(doc: &Doc, top: Id, forward: bool) -> Option<Rewrite> {
    Some(cut_out(doc, top_removal(doc, top)?, forward, vec![]))
}

fn cut_out(doc: &Doc, cut: Span, forward: bool, mut changes: Vec<Change>) -> Rewrite {
    let source = &*doc.source;
    let places = doc.walk(ROOT).into_iter().filter(|n| doc[*n].span.is_some());
    let places = places.filter(|n| is_leaf(doc, *n) || is_bare(doc, *n) || *doc.kind(*n) == Kind::ThematicBreak);
    let places: Vec<Id> = places.collect();
    let before = places.iter().rfind(|n| span(doc, **n).end <= cut.start).copied();
    let after = places.iter().find(|n| span(doc, **n).start >= cut.end).copied();
    let words = |n: Id| {
        let own = span(doc, n);
        if is_leaf(doc, n) { words_of(doc, n) } else { Span { start: own.start, end: trim_end(source, own) } }
    };
    let (before, after) = (before.map(|n| words(n).end), after.map(|n| words(n).start));
    let at = if forward { after.or(before) } else { before.or(after) }.unwrap_or(0);
    changes.push(Change::new(cut.start, cut.end, "", Follow::Start));
    changes.sort_by_key(|c| c.start);
    let gone: isize =
        changes.iter().filter(|c| c.end <= at).map(|c| (c.end - c.start) as isize - c.text.len() as isize).sum();
    let mut text = source.to_owned();
    for change in changes.iter().rev() {
        text.replace_range(change.start..change.end, &change.text);
    }
    caret(text, (at as isize - gone) as usize)
}

/// Joins the block a selection starts in with the one it ends in, whose words are gone. The first
/// keeps its kind, and what lies between them goes.
pub fn join_blocks(doc: &Doc, select: Span) -> Option<Rewrite> {
    let first = leaf_at(doc, select.start)?;
    let last = leaf_at(doc, select.end).filter(|l| *l != first)?;
    if [first, last].iter().any(|l| matches!(doc.kind(*l), Kind::CodeBlock { .. } | Kind::TableCell { .. })) {
        return None;
    }
    let source = &*doc.source;
    let (head, tail) = (words_of(doc, first), words_of(doc, last));
    let (mut start, mut end) = (head.end.max(select.start), tail.start.min(select.end));
    if end < start {
        return None;
    }
    // Bold that ends one and starts the other becomes one.
    let marks: &[char] = &['*', '_', '~'];
    let left = &source[head.start.min(start)..start];
    let close = &left[left.trim_end_matches(marks).len()..];
    let right = &source[end..tail.end.max(end)];
    let open = &right[..count_start(right, marks)];
    if !close.is_empty() && close == open {
        (start, end) = (start - close.len(), end + open.len());
    }
    Some(caret(format!("{}{}", &source[..start], &source[end..]), select.start))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closing {
    /// Edit mode.
    Join,
    /// Suggest mode, when the press struck nothing.
    JoinIfEmpty,
    /// Words were struck, and would come back joined if that is refused.
    Keep,
}

/// Closes up what a selection over several blocks left: joins its ends, or takes out the blocks
/// that are empty now.
pub fn close_across(doc: &Doc, select: Span, closing: Closing) -> Option<Rewrite> {
    let source = &*doc.source;
    let (first, last) = (leaf_at(doc, select.start), leaf_at(doc, select.end));
    let all = doc.walk(ROOT);
    let blocks: Vec<Id> =
        all.into_iter().filter(|n| doc[*n].span.is_some() && (is_leaf(doc, *n) || is_bare(doc, *n))).collect();
    let is_between = |n: Id| match (first, last) {
        (Some(f), Some(l)) if n != f && n != l => {
            span(doc, n).start >= span(doc, f).end && span(doc, n).end <= span(doc, l).start
        }
        _ => false,
    };
    let empty = || blocks.iter().filter(|n| is_between(**n)).all(|n| is_vacant(doc, *n));
    if (closing == Closing::Join || (closing == Closing::JoinIfEmpty && empty()))
        && let Some(joined) = join_blocks(doc, select)
    {
        return Some(joined);
    }
    let touched = |n: Id| doc[n].span.is_some_and(|s| s.start <= select.end && s.end >= select.start);
    let mut reached = leaves_in(doc, select);
    reached.extend(blocks.iter().copied().filter(|n| !is_leaf(doc, *n) && touched(*n)));
    // A list whose every item goes, goes as one, with the blank line before it.
    let mut units: Vec<Id> = reached
        .into_iter()
        .map(|block| {
            let list = item_around(doc, block).and_then(|i| doc.parent(i)).filter(|l| is_list(doc, *l));
            list.filter(|l| is_vacant(doc, *l) && doc.children(*l).iter().all(|i| touched(*i))).unwrap_or(block)
        })
        .collect();
    units.sort_by_key(|n| (span(doc, *n).start, *n));
    units.dedup();
    let mut cuts: Vec<Span> = vec![];
    for cut in units.into_iter().filter(|n| is_vacant(doc, *n)).filter_map(|n| removal_of(doc, n)) {
        match cuts.last_mut() {
            Some(last) if cut.start <= last.end => last.end = last.end.max(cut.end),
            _ => cuts.push(cut),
        }
    }
    if cuts.is_empty() {
        return None;
    }
    let mut text = source.to_owned();
    let mut at = select.start;
    for cut in cuts.iter().rev() {
        text.replace_range(cut.start..cut.end, "");
        at -= at.clamp(cut.start, cut.end) - cut.start;
    }
    Some(caret(text, at))
}

// Lists.

/// Tab: nests every item that the selection reaches under the one before it. Shift-Tab (`outdent`):
/// brings them out to the list around theirs.
pub fn indent_items(doc: &Doc, select: Span, outdent: bool) -> Option<Rewrite> {
    let mut groups: Vec<(Id, Vec<Id>)> = vec![];
    for item in items_in(doc, select) {
        let list = doc.parent(item)?;
        match groups.iter_mut().find(|(l, _)| *l == list) {
            Some((_, items)) => items.push(item),
            None => groups.push((list, vec![item])),
        }
    }
    let mut changes = vec![];
    for (list, items) in groups {
        changes.extend(if outdent { outdent_changes(doc, list, &items)? } else { indent_changes(doc, list, &items)? });
    }
    compose(&doc.source, changes, select)
}

/// The items whose first line is reached, or else the one the caret is in. Those inside another of
/// them move with it.
fn items_in(doc: &Doc, select: Span) -> Vec<Id> {
    let source = &*doc.source;
    let items = doc.walk(ROOT).into_iter().filter(|n| is_item(doc, *n) && doc[*n].span.is_some());
    let first_line = |n: &Id| {
        let at = span(doc, *n).start;
        line_start(source, at) <= select.end && line_end(source, at) >= select.start
    };
    let mut found: Vec<Id> = items.filter(first_line).collect();
    if found.is_empty() {
        found.extend(innermost(doc, select.start, |n| is_item(doc, n)));
    }
    let outer = |n: &Id| !doc.ancestors(*n).any(|a| found.contains(&a));
    found.iter().copied().filter(outer).collect()
}

fn indent_changes(doc: &Doc, list: Id, items: &[Id]) -> Option<Vec<Change>> {
    let source = &*doc.source;
    let before = doc.children(list)[doc.index_in_parent(items[0])?.checked_sub(1)?];
    let into = doc.children(before).last().copied().filter(|n| is_list(doc, *n));
    let content = marker_of(doc, before).content;
    let mut out = vec![];
    for (k, item) in items.iter().enumerate() {
        let own = marker_of(doc, *item);
        let column = own.start - line_start(source, own.start);
        let Some(shift) = content.checked_sub(column).filter(|s| *s > 0) else { continue };
        let marker = match into {
            Some(into) => {
                let head = marker_of(doc, doc.children(into)[0]);
                if is_ordered(doc, into) {
                    format!("{}{}", first_number(doc, into) + doc.children(into).len() + k, head.close())
                } else {
                    head.text
                }
            }
            None if is_ordered(doc, list) => format!("{}{}", k + 1, own.close()),
            None => own.text,
        };
        let spaces = " ".repeat(shift);
        out.push(Change::new(own.start, own.end, format!("{spaces}{marker}"), Follow::Same));
        for line in lines_of_item(doc, *item).into_iter().skip(1) {
            let text = &source[line..line_end(source, line)];
            let lead = count_start(text, &[' ', '>']);
            if lead < text.len() {
                let at = line + column.min(lead);
                out.push(Change::new(at, at, spaces.clone(), Follow::End));
            }
        }
    }
    Some(out)
}

fn outdent_changes(doc: &Doc, list: Id, items: &[Id]) -> Option<Vec<Change>> {
    let source = &*doc.source;
    let owner = doc.parent(list).filter(|p| is_item(doc, *p))?;
    let outer = doc.parent(owner)?;
    let theirs = marker_of(doc, owner);
    let to = theirs.start - line_start(source, theirs.start);
    let mut out = vec![];
    for (k, item) in items.iter().enumerate() {
        let own = marker_of(doc, *item);
        let line = line_start(source, own.start);
        let Some(shift) = (own.start - line).checked_sub(to).filter(|s| *s > 0) else { continue };
        let marker = if is_ordered(doc, outer) {
            format!("{}{}", theirs.number().unwrap_or(1) + 1 + k, theirs.close())
        } else {
            theirs.text.clone()
        };
        out.push(Change::new(line + to, own.end, marker, Follow::Same));
        // It becomes a task among tasks, and stops being one among other items.
        let words = line + own.content;
        match (is_task(doc, owner), is_task(doc, *item)) {
            (true, false) => out.push(Change::new(words, words, "[ ] ", Follow::End)),
            (false, true) => out.push(Change::new(words, words + box_at(source, words), "", Follow::Start)),
            _ => {}
        }
        for line in lines_of_item(doc, *item).into_iter().skip(1) {
            let at = line + to;
            let spaces = count_start(source.get(at..at + shift).unwrap_or_default(), &[' ']);
            if spaces > 0 {
                out.push(Change::new(at, at + spaces, "", Follow::Start));
            }
        }
    }
    Some(out)
}

// Copy and paste.

/// Lines with a prefix each, and where a place in them went.
struct Prefixed {
    text: String,
    lines: Vec<(usize, usize)>,
    lead: usize,
}
impl Prefixed {
    fn new(markdown: &str, first: &str, rest: &str) -> Self {
        let (mut text, mut lines, mut from) = (String::new(), vec![], 0);
        for (i, line) in markdown.split('\n').enumerate() {
            let prefix = if i == 0 { first } else { rest };
            if i > 0 {
                text.push('\n');
            }
            text.push_str(if i > 0 && line.is_empty() { prefix.trim_end() } else { prefix });
            lines.push((from, text.len()));
            text.push_str(line);
            from += line.len() + 1;
        }
        Self { text, lines, lead: 0 }
    }
    fn after(self, lead: &str) -> Self {
        Self { text: format!("{lead}{}", self.text), lines: self.lines, lead: lead.len() }
    }
    fn then(mut self, tail: &str) -> Self {
        self.text.push_str(tail);
        self
    }
    fn at(&self, offset: usize) -> usize {
        let (from, to) = self.lines.iter().rfind(|(from, _)| *from <= offset).expect("the first starts at 0");
        self.lead + to + offset - from
    }
}

/// What the lines of a block's container begin with: `> `, or an item's indent.
fn prefix_of(doc: &Doc, leaf: Id) -> String {
    let source = &*doc.source;
    if let Some(item) = item_of(doc, leaf) {
        let start = span(doc, item).start;
        let lead = &source[line_start(source, start)..start];
        return format!("{lead}{}", " ".repeat(marker_of(doc, item).content.saturating_sub(lead.len())));
    }
    let own = span(doc, leaf).start;
    let heading = matches!(doc.kind(leaf), Kind::Heading { .. });
    let first = lines_of(doc, leaf).filter(|_| !heading).map_or(own, |l| l[0].start);
    source[line_start(source, first)..first].to_owned()
}

/// Pasted markdown as a suggestion: each line of words in its own `{++…++}`, as none goes over a
/// blank line. `None` for what has no words to mark, such as code or a table.
pub fn as_suggestion(markdown: &str) -> Option<(String, Vec<Span>)> {
    let doc = parse(markdown);
    let nodes = doc.walk(ROOT);
    if nodes.iter().any(|n| matches!(doc.kind(*n), Kind::CodeBlock { .. } | Kind::Table { .. } | Kind::ThematicBreak)) {
        return None;
    }
    let words = nodes.into_iter().filter(|n| matches!(doc.kind(*n), Kind::Paragraph | Kind::Heading { .. }));
    let lines = words.filter_map(|n| lines_of(&doc, n)).flatten().filter(|l| !l.of(markdown).trim().is_empty());
    let (mut text, mut fresh, mut at) = (String::new(), vec![], 0);
    for line in lines {
        text.push_str(&markdown[at..line.start]);
        let start = text.len();
        text.push_str(&format!("{{++{}++}}", line.of(markdown)));
        fresh.push(Span { start, end: text.len() });
        at = line.end;
    }
    text.push_str(&markdown[at..]);
    (!fresh.is_empty()).then_some((text, fresh))
}

/// Whether it is one line of words, which goes in at the caret.
pub fn is_inline_paste(markdown: &str) -> bool {
    let doc = parse(markdown);
    !markdown.contains('\n') && matches!(doc.children(ROOT), [only] if *doc.kind(*only) == Kind::Paragraph)
}

/// Pastes markdown as blocks: in place of an empty one, or after, before or between the halves of
/// the one the caret is in, inside the same quote or list. `fresh` is what [`as_suggestion`] marked.
/// `None` where it has to be pasted as text.
pub fn paste_markdown(doc: &Doc, select: Span, markdown: &str, fresh: &[Span]) -> Option<Rewrite> {
    let mut doc = doc.clone();
    let pos = select.start;
    if !select.is_empty() {
        let leaf = inline_leaf(&doc, select).filter(|_| fresh.is_empty())?;
        let formats = |at: usize| holding(&doc, leaf, Span::at(at));
        if formats(select.start) != formats(select.end) {
            return None;
        }
        doc = parse(&format!("{}{}", &doc.source[..select.start], &doc.source[select.end..]));
    }
    let done = |doc: &Doc, range: Span, new: Prefixed| {
        let text = format!("{}{}{}", &doc.source[..range.start], new.text, &doc.source[range.end..]);
        let at = |offset: usize| range.start + new.at(offset);
        let fresh = fresh.iter().map(|r| Span { start: at(r.start), end: at(r.end) }).collect();
        Some(Rewrite { text, select: Span::at(at(markdown.len())), fresh, after: None })
    };
    let Some(mut leaf) = leaf_at(&doc, pos) else {
        let start = doc.source.trim_end().len();
        let lead = if start == 0 { "" } else { "\n\n" };
        let new = Prefixed::new(markdown, "", "").after(lead).then("\n");
        return done(&doc, Span { start, end: doc.source.len() }, new);
    };
    if matches!(doc.kind(leaf), Kind::CodeBlock { .. } | Kind::TableCell { .. }) {
        return None;
    }
    if is_inline_paste(markdown) {
        // In a format its markup would end that, so there it is typed as text.
        let inside = |n: Id| span(&doc, n).start < pos && pos < span(&doc, n).end;
        if holding(&doc, leaf, Span::at(pos)).into_iter().any(inside) {
            return None;
        }
        let empty = if doc.source[pos..].starts_with(EMPTY) { EMPTY.len() } else { 0 };
        return done(&doc, Span { start: pos, end: pos + empty }, Prefixed::new(markdown, "", ""));
    }
    let listed = {
        let pasted = parse(markdown);
        matches!(pasted.children(ROOT), [only] if is_list(&pasted, *only))
    };
    // The start of an item's line, and what is before its marker.
    let line_of = |doc: &Doc, at: usize| {
        let start = line_start(&doc.source, at);
        (start, doc.source[start..at].to_owned())
    };
    let vacant = lines_of(&doc, leaf).is_some_and(|l| is_empty(&doc.source, &l));
    if vacant {
        let own = span(&doc, leaf);
        if let (Some(item), true) = (item_of(&doc, leaf), listed) {
            let (start, indent) = line_of(&doc, span(&doc, item).start);
            return done(&doc, Span { start, end: own.end }, Prefixed::new(markdown, &indent, &indent));
        }
        // An empty heading is a title still to write, and what has none of its own goes under it.
        let titled = markdown.trim_start_matches('#').starts_with([' ', '\t', '\n']) && markdown.starts_with('#');
        if !matches!(doc.kind(leaf), Kind::Heading { .. }) || titled {
            return done(&doc, own, Prefixed::new(markdown, "", &prefix_of(&doc, leaf)));
        }
    }
    let words = words_of(&doc, leaf);
    let before = !vacant && pos <= words.start;
    if !vacant && !before && pos < words.end {
        doc = parse(&split_block(&doc, pos)?.text);
        leaf = leaf_at(&doc, pos)?;
    }
    let item = item_of(&doc, leaf);
    let (line, indent) = line_of(&doc, span(&doc, item.unwrap_or(leaf)).start);
    let into_list = item.filter(|_| listed);
    let (prefix, gap) = match into_list.and_then(|i| doc.parent(i)) {
        Some(list) => {
            let tight = matches!(doc.kind(list), Kind::List { tight: true, .. });
            let gap = if tight { "\n".into() } else { format!("\n{}\n", indent.trim_end()) };
            (indent, gap)
        }
        None => {
            let prefix = if item.is_some() && before { indent } else { prefix_of(&doc, leaf) };
            let gap = format!("\n{}\n", prefix.trim_end());
            (prefix, gap)
        }
    };
    let new = Prefixed::new(markdown, &prefix, &prefix);
    if before {
        return done(&doc, Span::at(line), new.then(&gap));
    }
    let end = into_list.map_or(span(&doc, leaf).end, |item| trim_end(&doc.source, span(&doc, item)));
    done(&doc, Span::at(end), new.after(&gap))
}

/// What a selection over several blocks copies: them as markdown, with every suggestion accepted
/// and without notes. `None` inside one block, where the words are enough.
pub fn copied_markdown(source: &str, select: Span, whole: bool) -> Option<String> {
    static ACCEPTED: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
        [
            (r"\{>>.*?<<\}", ""),
            (r"\{--.*?--\}", ""),
            (r"\{~~.*?~>(.*?)~~\}", "$1"),
            (r"\{\+\+(.*?)\+\+\}", "$1"),
            (r"\{==(.*?)==\}", "$1"),
        ]
        .map(|(r, to)| (Regex::new(&format!(r"(?s){r}(?:\{{#[^}}\s]*\}})?")).expect("it is valid"), to))
        .into()
    });
    let doc = parse(source);
    let first = leaf_at(&doc, select.start)?;
    let last = leaf_at(&doc, select.end).filter(|l| *l != first && !select.is_empty())?;
    let words = words_of(&doc, first);
    let line = line_start(source, words.start);
    let (head, from) =
        if select.start <= words.start { ("", line) } else { (&source[line..words.start], select.start) };
    let all = whole || select.end >= words_of(&doc, last).end;
    let to = if all { trim_end(source, span(&doc, last)) } else { select.end };
    let text = format!("{head}{}", &source[from..to]);
    let column = count_start(&text, &[' ']);
    let lines = text.split('\n').map(|l| &l[count_start(l, &[' ']).min(column)..]);
    let mut out = lines.collect::<Vec<_>>().join("\n");
    for (marker, to) in ACCEPTED.iter() {
        out = marker.replace_all(&out, *to).into_owned();
    }
    Some(out.replace(EMPTY, "").trim_end().to_owned())
}

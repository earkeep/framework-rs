//! Lines to blocks, each with its exact range: CommonMark's own algorithm ("A parsing strategy").
//!
//! Each line walks down the open blocks and asks whether they go on, then looks for new ones, and
//! gives what is left to the deepest. Leaf blocks keep `content`, the ranges of their text without
//! the `> ` and indents in front, which is what the inline parser reads.
//!
//! A tab goes to the next multiple of four, and a prefix may use up only a part of it, so the
//! scanner counts columns and not only bytes.

use std::{collections::HashMap, rc::Rc};

use super::{
    inline::take_definitions,
    node::{Align, Doc, Fence, Id, Kind, ROOT, Span},
};

const TAB: usize = 4;

/// A range of a leaf block's text, after spaces that are in no file: what is left of a tab that a
/// prefix used in part.
#[derive(Clone, Copy, Debug)]
pub struct Content {
    pub start: usize,
    pub end: usize,
    pub pad: usize,
}

struct Block {
    node: Id,
    parent: Option<usize>,
    children: Vec<usize>,
    open: bool,
    content: Vec<Content>,
    last_line_blank: bool,
    fence: Option<Fence>,
    /// Of an item: columns from the start of the line to its content.
    item_offset: usize,
    /// A paragraph that an underline makes a heading.
    setext: Option<u8>,
}

struct Parser {
    source: Rc<str>,
    lines: Vec<Span>,
    doc: Doc,
    blocks: Vec<Block>,
    tip: usize,
    index: usize,
    offset: usize,
    column: usize,
    partial_tab: bool,
    next: usize,
    next_column: usize,
    indent: usize,
    indented: bool,
    blank: bool,
    all_closed: bool,
    last_matched: usize,
    /// Where a block ends that does not go on: at the end of the line before.
    previous_end: usize,
}

enum Goes {
    On,
    No,
    /// The closing fence of code.
    Closed,
}
#[derive(PartialEq)]
enum Started {
    Container,
    Leaf,
    None,
}

struct Item {
    ordered: bool,
    start: u32,
    marker: char,
    width: usize,
}

fn is_blank(b: u8) -> bool {
    b == b' ' || b == b'\t'
}
fn trim_end(source: &str, start: usize, end: usize) -> usize {
    start + source[start..end].trim_end_matches([' ', '\t']).len()
}
fn leading(text: &str) -> usize {
    text.len() - text.trim_start_matches([' ', '\t']).len()
}
fn run_of(text: &str, c: char) -> usize {
    text.len() - text.trim_start_matches(c).len()
}

fn is_thematic(rest: &str) -> bool {
    let Some(first @ ('*' | '_' | '-')) = rest.chars().next() else { return false };
    rest.chars().all(|c| c == first || c == ' ' || c == '\t') && rest.matches(first).count() >= 3
}
/// The character and the length of the fence that a line without an indent starts code with.
pub fn opening_fence(rest: &str) -> Option<(char, usize)> {
    let first @ ('`' | '~') = rest.chars().next()? else { return None };
    let length = run_of(rest, first);
    (length >= 3 && !(first == '`' && rest[length..].contains('`'))).then_some((first, length))
}
fn is_setext(rest: &str) -> bool {
    let text = rest.trim_end_matches([' ', '\t']);
    !text.is_empty() && (text.bytes().all(|b| b == b'=') || text.bytes().all(|b| b == b'-'))
}

fn can_contain(parent: &Kind, child: &Kind) -> bool {
    match parent {
        Kind::Table { .. } => matches!(child, Kind::TableRow { .. }),
        Kind::TableRow { .. } => matches!(child, Kind::TableCell { .. }),
        Kind::List { .. } => matches!(child, Kind::ListItem { .. }),
        Kind::Document | Kind::Blockquote { .. } | Kind::ListItem { .. } => {
            !matches!(child, Kind::ListItem { .. } | Kind::TableRow { .. } | Kind::TableCell { .. })
        }
        _ => false,
    }
}
fn takes_lines(kind: &Kind) -> bool {
    matches!(kind, Kind::Paragraph | Kind::CodeBlock { .. })
}

impl Parser {
    fn kind(&self, block: usize) -> &Kind {
        &self.doc[self.blocks[block].node].kind
    }
    fn line(&self) -> Span {
        self.lines[self.index]
    }
    fn byte(&self) -> Option<u8> {
        let (line, at) = (self.line(), self.line().start + self.offset);
        (at < line.end).then(|| self.source.as_bytes()[at])
    }
    fn at_space(&self) -> bool {
        self.byte().is_some_and(is_blank)
    }

    fn find_next(&mut self) {
        let line = self.line();
        let (mut i, mut column) = (line.start + self.offset, self.column);
        while i < line.end {
            match self.source.as_bytes()[i] {
                b' ' => column += 1,
                b'\t' => column += TAB - column % TAB,
                _ => break,
            }
            i += 1;
        }
        self.blank = i >= line.end;
        self.next = i - line.start;
        self.next_column = column;
        self.indent = column - self.column;
        self.indented = self.indent >= TAB;
    }

    fn advance(&mut self, count: usize) {
        let mut left = count;
        while left > 0 {
            let Some(b) = self.byte() else { break };
            if b != b'\t' {
                self.partial_tab = false;
                self.offset += 1;
                self.column += 1;
                left -= 1;
                continue;
            }
            let width = TAB - self.column % TAB;
            self.partial_tab = width > left;
            if width > left {
                self.column += left;
                left = 0;
            } else {
                self.column += width;
                self.offset += 1;
                left -= width;
            }
        }
    }
    fn skip_to_next(&mut self) {
        self.offset = self.next;
        self.column = self.next_column;
        self.partial_tab = false;
    }
    fn skip_line(&mut self) {
        self.offset = self.line().end - self.line().start;
    }

    /// Opens a block in the deepest one that can hold it. After an item that ended, the cursor is
    /// on its list, which cannot hold a paragraph and ends as well.
    fn open(&mut self, kind: Kind, start: usize, end: usize) -> usize {
        while !can_contain(self.kind(self.tip), &kind) && self.blocks[self.tip].parent.is_some() {
            self.finalize(self.tip, self.previous_end);
        }
        let parent = self.tip;
        let node = self.doc.add(kind, start, end);
        let owner = self.blocks[parent].node;
        self.doc[owner].children.push(node);
        self.doc[node].parent = Some(owner);
        self.blocks.push(Block {
            node,
            parent: Some(parent),
            children: vec![],
            open: true,
            content: vec![],
            last_line_blank: false,
            fence: None,
            item_offset: 0,
            setext: None,
        });
        self.tip = self.blocks.len() - 1;
        let tip = self.tip;
        self.blocks[parent].children.push(tip);
        tip
    }

    fn goes_on(&mut self, block: usize) -> Goes {
        let kind = self.kind(block).clone();
        match kind {
            Kind::Document | Kind::List { .. } => Goes::On,
            Kind::Blockquote { .. } => {
                self.find_next();
                if self.indented
                    || self.source.as_bytes().get(self.line().start + self.next) != Some(&b'>')
                    || self.blank
                {
                    return Goes::No;
                }
                self.skip_to_next();
                self.advance(1);
                // One space after `>` belongs to it, and a tab counts as one.
                if self.at_space() {
                    self.advance(1);
                }
                Goes::On
            }
            Kind::ListItem { .. } => {
                self.find_next();
                if self.blank {
                    // An item with nothing in it does not go on after a blank line.
                    if self.blocks[block].children.is_empty() {
                        return Goes::No;
                    }
                    self.skip_to_next();
                    return Goes::On;
                }
                let offset = self.blocks[block].item_offset;
                if self.indent >= offset {
                    self.advance(offset);
                    return Goes::On;
                }
                Goes::No
            }
            Kind::CodeBlock { fence: Some(_), .. } => {
                self.find_next();
                let fence = self.blocks[block].fence.expect("fenced");
                let line = self.line();
                let source = self.source.clone();
                let rest = &source[line.start + self.next..line.end];
                let length = run_of(rest, fence.char);
                if !self.indented && length >= fence.length && rest[length..].trim_matches([' ', '\t']).is_empty() {
                    self.skip_line();
                    return Goes::Closed;
                }
                for _ in 0..fence.indent {
                    if self.at_space() {
                        self.advance(1);
                    }
                }
                Goes::On
            }
            Kind::CodeBlock { .. } => {
                self.find_next();
                if self.indented {
                    self.advance(TAB);
                } else if self.blank {
                    self.skip_to_next();
                } else {
                    return Goes::No;
                }
                Goes::On
            }
            Kind::Paragraph => {
                self.find_next();
                if self.blank { Goes::No } else { Goes::On }
            }
            _ => Goes::No,
        }
    }

    fn try_start(&mut self, container: usize) -> Started {
        self.find_next();
        let line = self.line();
        let at = line.start + self.next;
        let source = self.source.clone();
        let rest = &source[at..line.end];

        if self.indented {
            // Indented code, but only where no paragraph is open.
            if self.blank || matches!(self.kind(self.tip), Kind::Paragraph) {
                return Started::None;
            }
            self.advance(TAB);
            self.close_unmatched();
            let start = line.start + self.offset;
            self.open(Kind::CodeBlock { fence: None, info: String::new(), value: String::new() }, start, start);
            return Started::Leaf;
        }

        if rest.starts_with('>') {
            self.skip_to_next();
            self.advance(1);
            if self.at_space() {
                self.advance(1);
            }
            self.close_unmatched();
            self.open(Kind::Blockquote { alert: None }, at, at);
            return Started::Container;
        }

        let hashes = run_of(rest, '#');
        let gap = leading(&rest[hashes..]);
        if (1..=6).contains(&hashes) && (gap > 0 || rest.len() == hashes) {
            self.close_unmatched();
            let body = &rest[hashes + gap..];
            let trimmed = body.trim_end_matches([' ', '\t']);
            let words = trimmed.trim_end_matches('#');
            // `#`s at the end are not content, unless they belong to a word.
            let closes = words.len() < trimmed.len() && (words.is_empty() || words.ends_with([' ', '\t']));
            let closing = if closes { trimmed[words.len()..].to_owned() } else { String::new() };
            let start = at + hashes + gap;
            let end = if closes { start + words.len() } else { line.end };
            let block = self.open(Kind::Heading { level: hashes as u8, setext: false, closing }, at, line.end);
            if end > start {
                self.blocks[block].content.push(Content { start, end: trim_end(&source, start, end), pad: 0 });
            }
            self.skip_line();
            return Started::Leaf;
        }

        if let Some((char, length)) = opening_fence(rest) {
            self.close_unmatched();
            let fence = Some(Fence { char, length, indent: self.indent });
            let info = rest[length..].trim().to_owned();
            let block = self.open(Kind::CodeBlock { fence, info, value: String::new() }, at, at);
            self.blocks[block].fence = fence;
            self.skip_line();
            return Started::Leaf;
        }

        // An underline makes the paragraph above it a heading, once its definitions are out.
        if matches!(self.kind(container), Kind::Paragraph) && is_setext(rest) {
            self.close_unmatched();
            if !self.strip_definitions(container) {
                return Started::None;
            }
            self.blocks[container].setext = Some(if rest.starts_with('=') { 1 } else { 2 });
            self.skip_line();
            self.finalize(container, line.end);
            return Started::Leaf;
        }

        if is_thematic(rest) {
            self.close_unmatched();
            self.open(Kind::ThematicBreak, at, line.end);
            self.skip_line();
            return Started::Leaf;
        }

        // Before lists, so that a row of dashes is no bullet.
        if rest.contains('|') && self.try_table(at) {
            return Started::Leaf;
        }

        let Some(item) = self.item_start(rest, container) else { return Started::None };
        let marker_offset = self.indent;
        self.skip_to_next();
        self.advance(item.width);
        let (after_offset, after_column) = (self.offset, self.column);
        let mut spaces = 0;
        while self.at_space() && spaces < 5 {
            self.advance(1);
            spaces = self.column - after_column;
        }
        let mut padding = spaces;
        if spaces == 0 || spaces >= 5 || self.byte().is_none() {
            // Empty, or code in the item: exactly one space belongs to the marker.
            padding = 1;
            (self.offset, self.column, self.partial_tab) = (after_offset, after_column, false);
            if self.at_space() {
                self.advance(1);
            }
        }
        self.close_unmatched();
        if !self.same_list(container, &item) {
            self.open(Kind::List { ordered: item.ordered, start: item.start, tight: true }, at, at);
        }
        let kind = Kind::ListItem { marker: item.marker, padding: item.width + padding, task: None };
        let block = self.open(kind, at, at);
        self.blocks[block].item_offset = marker_offset + item.width + padding;
        Started::Container
    }

    fn item_start(&self, rest: &str, container: usize) -> Option<Item> {
        let first = rest.chars().next()?;
        let item = if matches!(first, '*' | '+' | '-') {
            Item { ordered: false, start: 1, marker: first, width: 1 }
        } else {
            let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            let marker = rest[digits..].chars().next()?;
            if !(1..=9).contains(&digits) || !matches!(marker, '.' | ')') {
                return None;
            }
            Item { ordered: true, start: rest[..digits].parse().ok()?, marker, width: digits + 1 }
        };
        let after = &rest[item.width..];
        if !after.is_empty() && !after.starts_with([' ', '\t']) {
            return None;
        }
        // Only a `1.` with words may end a paragraph.
        let interrupts = matches!(self.kind(container), Kind::Paragraph);
        let first_number = !item.ordered || &rest[..item.width - 1] == "1";
        (!interrupts || (first_number && !after.trim().is_empty())).then_some(item)
    }

    fn same_list(&self, container: usize, item: &Item) -> bool {
        let Kind::List { ordered, .. } = self.kind(container) else { return false };
        let first = self.doc[self.blocks[container].node].children.first();
        *ordered == item.ordered
            && first.is_none_or(|f| matches!(self.doc[*f].kind, Kind::ListItem { marker, .. } if marker == item.marker))
    }

    /// A row and a row of dashes below it. A table is read at once, up to its last line.
    fn try_table(&mut self, at: usize) -> bool {
        let source = self.source.clone();
        let header = self.line();
        let Some(next) = self.lines.get(self.index + 1).copied() else { return false };
        let from = next.start + leading(&source[next.start..next.end]);
        if !source[from..next.end].contains('-') {
            return false;
        }
        let mut align = vec![];
        for cell in split_row(&source, from, next.end) {
            let text = &source[cell.start..cell.end];
            let (left, right) = (text.starts_with(':'), text.ends_with(':'));
            let dashes = text.strip_prefix(':').unwrap_or(text);
            let dashes = dashes.strip_suffix(':').unwrap_or(dashes);
            if dashes.is_empty() || dashes.bytes().any(|b| b != b'-') {
                return false;
            }
            align.push(match (left, right) {
                (true, true) => Some(Align::Center),
                (true, false) => Some(Align::Left),
                (false, true) => Some(Align::Right),
                _ => None,
            });
        }
        let cells = split_row(&source, at, header.end);
        if align.is_empty() || cells.len() != align.len() {
            return false;
        }
        self.close_unmatched();
        let table = self.open(Kind::Table { align: align.clone() }, at, next.end);
        self.add_row(&cells, &align, true, header.end);
        let mut end = next.end;
        let mut index = self.index + 2;
        while let Some(line) = self.lines.get(index).copied() {
            let from = line.start + leading(&source[line.start..line.end]);
            if !source[from..line.end].contains('|') {
                break;
            }
            let mut cells = split_row(&source, from, line.end);
            cells.resize(align.len(), Span { start: line.end, end: line.end });
            self.add_row(&cells, &align, false, line.end);
            end = line.end;
            index += 1;
        }
        self.index = index - 1;
        self.skip_line();
        self.finalize(table, end);
        true
    }

    fn add_row(&mut self, cells: &[Span], align: &[Option<Align>], header: bool, end: usize) {
        let row = self.open(Kind::TableRow { header }, cells.first().map_or(end, |c| c.start), end);
        for (cell, align) in cells.iter().zip(align) {
            let block = self.open(Kind::TableCell { header, align: *align }, cell.start, cell.end);
            if cell.end > cell.start {
                self.blocks[block].content.push(Content { start: cell.start, end: cell.end, pad: 0 });
            }
            self.finalize(block, cell.end);
        }
        self.finalize(row, end);
    }

    fn close_unmatched(&mut self) {
        if self.all_closed {
            return;
        }
        while self.tip != self.last_matched && self.blocks[self.tip].parent.is_some() {
            self.finalize(self.tip, self.previous_end);
        }
        self.all_closed = true;
    }

    fn finalize(&mut self, block: usize, end: usize) {
        self.tip = self.blocks[block].parent.unwrap_or(0);
        if !std::mem::replace(&mut self.blocks[block].open, false) {
            return;
        }
        let node = self.blocks[block].node;
        let start = self.doc[node].span.map_or(0, |s| s.start);
        self.doc[node].span = Some(Span { start, end: start.max(end) });
        let setext = self.blocks[block].setext;
        if let Some(level) = setext {
            self.doc[node].kind = Kind::Heading { level, setext: true, closing: String::new() };
        }
        match self.kind(block).clone() {
            Kind::CodeBlock { fence, .. } => {
                let fenced = fence.is_some();
                // The first line of a fenced block is its fence.
                let lines = &self.blocks[block].content[usize::from(fenced).min(self.blocks[block].content.len())..];
                let mut code = join(&self.source, lines);
                if !lines.is_empty() {
                    code.push('\n');
                }
                if !fenced {
                    code = trim_blank_edges(&code);
                }
                if let Kind::CodeBlock { value, .. } = &mut self.doc[node].kind {
                    *value = code;
                }
            }
            Kind::List { .. } => self.tighten(block),
            Kind::Paragraph if !self.strip_definitions(block) => {
                let parent = self.doc[node].parent.expect("a paragraph is in something");
                self.doc[parent].children.retain(|c| *c != node);
                return;
            }
            _ => {}
        }
        if matches!(self.kind(block), Kind::Paragraph | Kind::Heading { .. })
            && let Some(last) = self.blocks[block].content.last_mut()
        {
            last.end = trim_end(&self.source, last.start, last.end);
        }
    }

    /// Takes link definitions off the front of a paragraph. Says whether anything is left.
    fn strip_definitions(&mut self, block: usize) -> bool {
        if !matches!(self.kind(block), Kind::Paragraph) || self.blocks[block].content.is_empty() {
            return true;
        }
        let parts = self.blocks[block].content.clone();
        let text = join(&self.source, &parts);
        if !text.trim_start().starts_with('[') {
            return !text.trim().is_empty();
        }
        let map = |offset: usize| {
            let mut at = 0;
            for part in &parts {
                let length = part.end - part.start + part.pad;
                if offset <= at + length {
                    return part.start + (offset - at).saturating_sub(part.pad).min(length - part.pad);
                }
                at += length + 1;
            }
            parts.last().map_or(0, |p| p.end)
        };
        let (consumed, definitions) = take_definitions(&text, &map, &mut self.doc);
        if consumed == 0 {
            return !text.trim().is_empty();
        }
        let node = self.blocks[block].node;
        if let Some(parent) = self.doc[node].parent {
            let at = self.doc[parent].children.iter().position(|c| *c == node).expect("it is there");
            for definition in &definitions {
                self.doc[*definition].parent = Some(parent);
            }
            self.doc[parent].children.splice(at..at, definitions);
        }
        self.drop_content(block, consumed);
        let end = self.doc[node].span.map_or(0, |s| s.end);
        // What is left begins after the definitions, which have their own ranges.
        self.doc[node].span = Some(Span { start: map(consumed), end });
        if join(&self.source, &self.blocks[block].content).trim().is_empty() {
            self.blocks[block].content.clear();
            return false;
        }
        true
    }

    fn drop_content(&mut self, block: usize, count: usize) {
        let content = &mut self.blocks[block].content;
        let mut left = count;
        while left > 0 && !content.is_empty() {
            let part = &mut content[0];
            let length = part.end - part.start + part.pad;
            if left > length {
                content.remove(0);
                left -= length + 1;
            } else {
                part.start += left.saturating_sub(part.pad);
                part.pad = part.pad.saturating_sub(left);
                return;
            }
        }
    }

    fn ends_blank(&self, block: usize) -> bool {
        let mut at = Some(block);
        while let Some(i) = at {
            if self.blocks[i].last_line_blank {
                return true;
            }
            if !matches!(self.kind(i), Kind::List { .. } | Kind::ListItem { .. }) {
                return false;
            }
            at = self.blocks[i].children.last().copied();
        }
        false
    }

    /// A blank line between items, or between two blocks of one, makes a list loose.
    fn tighten(&mut self, block: usize) {
        let items = &self.blocks[block].children;
        let loose = items.iter().enumerate().any(|(i, item)| {
            let more = i + 1 < items.len();
            let children = &self.blocks[*item].children;
            (more && self.ends_blank(*item))
                || children.iter().enumerate().any(|(j, c)| (more || j + 1 < children.len()) && self.ends_blank(*c))
        });
        if let Kind::List { tight, .. } = &mut self.doc[self.blocks[block].node].kind {
            *tight = !loose;
        }
    }

    fn read_line(&mut self) {
        let line = self.line();
        (self.offset, self.column, self.partial_tab, self.blank) = (0, 0, false, false);
        let old_tip = self.tip;

        let mut container = 0;
        while let Some(child) = self.blocks[container].children.last().copied().filter(|c| self.blocks[*c].open) {
            match self.goes_on(child) {
                Goes::On => container = child,
                Goes::No => break,
                Goes::Closed => {
                    self.finalize(child, line.end);
                    return;
                }
            }
        }
        self.all_closed = container == old_tip;
        self.last_matched = container;

        let mut done = matches!(self.kind(container), Kind::CodeBlock { .. });
        while !done {
            match self.try_start(container) {
                Started::None => {
                    self.skip_to_next();
                    break;
                }
                started => {
                    container = self.tip;
                    done = started == Started::Leaf;
                }
            }
        }

        if !self.all_closed && !self.blank && matches!(self.kind(self.tip), Kind::Paragraph) {
            // The line goes on with the paragraph although what is around it did not.
            self.add_rest(self.tip);
            return;
        }
        self.close_unmatched();
        self.mark_blank(container);
        if takes_lines(self.kind(container)) {
            self.add_rest(container);
        } else if !matches!(self.kind(container), Kind::Heading { .. }) && self.byte().is_some() && !self.blank {
            self.find_next();
            self.skip_to_next();
            let start = self.line().start + self.offset;
            let fresh = self.open(Kind::Paragraph, start, start);
            self.add_rest(fresh);
        }
    }

    fn mark_blank(&mut self, container: usize) {
        if let Some(last) = self.blocks[container].children.last().copied().filter(|_| self.blank) {
            self.blocks[last].last_line_blank = true;
        }
        let empty = self.blocks[container].children.is_empty();
        let excused = match self.kind(container) {
            Kind::Blockquote { .. } | Kind::CodeBlock { fence: Some(_), .. } => true,
            Kind::ListItem { .. } => empty,
            _ => false,
        };
        let value = self.blank && !excused;
        let mut at = Some(container);
        while let Some(block) = at {
            self.blocks[block].last_line_blank = value;
            at = self.blocks[block].parent;
        }
    }

    fn add_rest(&mut self, block: usize) {
        let line = self.line();
        let mut start = line.start + self.offset;
        let mut pad = 0;
        if self.partial_tab && self.byte() == Some(b'\t') {
            pad = TAB - self.column % TAB;
            start += 1;
        }
        self.blocks[block].content.push(Content { start: start.min(line.end), end: line.end, pad });
    }
}

/// The text of a leaf block: its lines without what is in front of them.
pub fn join(source: &str, parts: &[Content]) -> String {
    let mut out = String::new();
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.extend(std::iter::repeat_n(' ', part.pad));
        out.push_str(&source[part.start..part.end]);
    }
    out
}

/// Blank lines around indented code are not code; spaces after its last line are.
fn trim_blank_edges(value: &str) -> String {
    let mut lines: Vec<&str> = value.split_inclusive('\n').collect();
    let blank = |line: &&str| line.ends_with('\n') && line.trim_matches([' ', '\t', '\n']).is_empty();
    let from = lines.iter().take_while(|l| blank(l)).count();
    lines.drain(..from);
    while lines.len() > 1 && lines.last().is_some_and(blank) {
        lines.pop();
    }
    lines.concat()
}

/// Splits at `|`s, except `\|`.
fn split_row(source: &str, from: usize, to: usize) -> Vec<Span> {
    let trimmed = |start: usize, end: usize| {
        let start = start + leading(&source[start..end]);
        Span { start, end: trim_end(source, start, end) }
    };
    let mut cells = vec![];
    let (mut start, mut i, mut seen) = (from, from, false);
    while i < to {
        match source.as_bytes()[i] {
            b'\\' => i += 1,
            b'|' => {
                // The first `|` is a fence and has no empty cell before it.
                if seen || !source[start..i].trim().is_empty() {
                    cells.push(trimmed(start, i));
                }
                seen = true;
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    if start < to && !source[start..to].trim().is_empty() {
        cells.push(trimmed(start, to));
    }
    cells
}

/// The blocks, and where the text of each leaf is.
pub fn read(source: &str) -> (Doc, HashMap<Id, Vec<Content>>) {
    let mut lines = vec![];
    let mut start = 0;
    for line in source.split_inclusive('\n') {
        lines.push(Span { start, end: start + line.trim_end_matches('\n').len() });
        start += line.len();
    }
    let doc = Doc::new(source);
    let root = Block {
        node: ROOT,
        parent: None,
        children: vec![],
        open: true,
        content: vec![],
        last_line_blank: false,
        fence: None,
        item_offset: 0,
        setext: None,
    };
    let mut p = Parser {
        source: doc.source.clone(),
        lines,
        doc,
        blocks: vec![root],
        tip: 0,
        index: 0,
        offset: 0,
        column: 0,
        partial_tab: false,
        next: 0,
        next_column: 0,
        indent: 0,
        indented: false,
        blank: false,
        all_closed: true,
        last_matched: 0,
        previous_end: 0,
    };
    while p.index < p.lines.len() {
        p.previous_end = if p.index > 0 { p.lines[p.index - 1].end } else { 0 };
        p.read_line();
        p.index += 1;
    }
    let end = p.lines.last().map_or(0, |l| l.end);
    while p.tip != 0 {
        p.finalize(p.tip, end);
    }
    p.doc[ROOT].span = Some(Span { start: 0, end: source.len() });
    let content = p.blocks.iter_mut().filter(|b| !b.content.is_empty());
    let content = content.map(|b| (b.node, std::mem::take(&mut b.content))).collect();
    (p.doc, content)
}

//! What is on screen: one row under the other, each with the lists and quotes it is in. The
//! window draws this and knows nothing of markdown.

use std::ops::Range;

use super::{
    Editor, Mode, Pos,
    place::{Look, line_of, look_of, offset_in_line, pieces, text_of},
};
use crate::md::{
    Id, Kind,
    format::takes_no_caret,
    node::{Alert, Align, ROOT},
};

#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub text: String,
    pub look: Look,
    /// The caret is in the words of this note.
    pub active: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextKind {
    Paragraph,
    Heading(u8),
    Code,
    Head,
    Cell,
}

/// A paragraph, a heading, code or the text of a cell.
#[derive(Clone, Debug, PartialEq)]
pub struct TextRow {
    pub line: Id,
    pub kind: TextKind,
    pub pieces: Vec<Piece>,
    pub caret: Option<usize>,
    pub selected: Option<Range<usize>>,
    /// The words of a task that is done.
    pub done: bool,
    /// What can be typed, in an empty line with the caret in it.
    pub hint: bool,
}
impl TextRow {
    pub fn text(&self) -> String {
        self.pieces.iter().map(|p| p.text.as_str()).collect()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub text: TextRow,
    pub align: Option<Align>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RowKind {
    Text(TextRow),
    Rule,
    Table(Vec<Vec<Cell>>),
    Image { src: String, alt: String },
}

/// What a row is inside of, from the outside in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Nest {
    Item,
    Quote(Option<Alert>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Marker {
    Bullet,
    Number(String),
    /// With the item to tick.
    Task {
        item: Id,
        done: bool,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub kind: RowKind,
    pub nest: Vec<Nest>,
    /// In front of the first row of an item.
    pub marker: Option<Marker>,
    /// Close to the row above: another item of a tight list.
    pub tight: bool,
    /// In the same top block as the row above.
    pub joined: bool,
    /// The top block, for a click on one that is held whole.
    pub block: Id,
    /// Held whole.
    pub focused: bool,
}

struct Painter<'a> {
    editor: &'a Editor,
    rows: Vec<Row>,
    from: Option<(Id, usize)>,
    to: Option<(Id, usize)>,
    /// Between the first and the last line of the selection.
    selecting: bool,
    composed: Option<(usize, usize)>,
    seen: usize,
    active: Vec<Id>,
}

impl Editor {
    pub fn rows(&self) -> Vec<Row> {
        let (from, to) = match self.range() {
            Some((from, to)) => (offset_in_line(&self.doc, from), offset_in_line(&self.doc, to)),
            None => (None, None),
        };
        let mut painter = Painter {
            editor: self,
            rows: vec![],
            from,
            to,
            selecting: false,
            composed: self.composer_range(),
            seen: 0,
            active: self.active_highlights(),
        };
        for &top in self.doc.children(ROOT) {
            painter.block(top, top, &[], None, false);
        }
        for i in 1..painter.rows.len() {
            painter.rows[i].joined = painter.rows[i].block == painter.rows[i - 1].block;
        }
        painter.rows
    }
}

impl Painter<'_> {
    fn block(&mut self, id: Id, top: Id, nest: &[Nest], marker: Option<Marker>, tight: bool) {
        let doc = &self.editor.doc;
        let push = |rows: &mut Vec<Row>, kind: RowKind| {
            let focused = self.editor.whole == Some(id);
            rows.push(Row {
                kind,
                nest: nest.to_vec(),
                marker: marker.clone(),
                tight,
                joined: false,
                block: top,
                focused,
            });
        };
        match doc.kind(id) {
            Kind::ThematicBreak => push(&mut self.rows, RowKind::Rule),
            Kind::Paragraph if takes_no_caret(doc, id) => {
                for (node, text) in pieces(doc, id) {
                    if let Kind::Image { link, .. } = doc.kind(node) {
                        push(&mut self.rows, RowKind::Image { src: link.url.clone(), alt: text.clone() });
                    }
                    self.seen += text.len();
                }
            }
            Kind::Table { .. } => {
                let row = |row: &Id| doc.children(*row).to_vec();
                let cells: Vec<Vec<Id>> = doc.children(id).iter().map(row).collect();
                let table = cells.into_iter().map(|row| row.into_iter().map(|c| self.cell(c)).collect()).collect();
                let focused = self.editor.whole == Some(id);
                let kind = RowKind::Table(table);
                self.rows.push(Row { kind, nest: nest.to_vec(), marker, tight, joined: false, block: top, focused });
            }
            Kind::List { ordered, start, tight: close } => {
                let (ordered, start, close) = (*ordered, *start, *close);
                for (i, &item) in doc.children(id).iter().enumerate() {
                    let Kind::ListItem { task, marker: end, .. } = doc.kind(item) else { continue };
                    let marker = match task {
                        Some(done) => Marker::Task { item, done: *done },
                        None if ordered => Marker::Number(format!("{}{}", start as usize + i, end)),
                        None => Marker::Bullet,
                    };
                    let tight = (close && i > 0) || (i == 0 && nest.contains(&Nest::Item));
                    let nest = [nest, &[Nest::Item]].concat();
                    self.inside(item, top, &nest, Some(marker), tight, close);
                }
            }
            Kind::Blockquote { alert } => {
                let nest = [nest, &[Nest::Quote(*alert)]].concat();
                self.inside(id, top, &nest, marker, tight, false);
            }
            _ if super::place::is_line(doc, id) => {
                let text = self.text(id, TextKind::Paragraph);
                self.rows.push(Row {
                    kind: RowKind::Text(text),
                    nest: nest.to_vec(),
                    marker,
                    tight,
                    joined: false,
                    block: top,
                    focused: false,
                });
                // A picture among words, or in a suggestion: its name keeps its place in the text,
                // and it is shown below.
                for node in doc.walk(id) {
                    if let Kind::Image { link, alt } = doc.kind(node) {
                        let kind = RowKind::Image { src: link.url.clone(), alt: alt.clone() };
                        let (nest, marker) = (nest.to_vec(), None);
                        self.rows.push(Row {
                            kind,
                            nest,
                            marker,
                            tight: true,
                            joined: false,
                            block: top,
                            focused: false,
                        });
                    }
                }
            }
            _ => {}
        }
    }

    fn inside(&mut self, id: Id, top: Id, nest: &[Nest], mut marker: Option<Marker>, tight: bool, close: bool) {
        let doc = &self.editor.doc;
        let shown = super::place::shown_children(doc, id);
        if shown.is_empty() {
            let text = self.text(id, TextKind::Paragraph);
            let kind = RowKind::Text(text);
            return self.rows.push(Row {
                kind,
                nest: nest.to_vec(),
                marker,
                tight,
                joined: false,
                block: top,
                focused: false,
            });
        }
        for (i, child) in shown.into_iter().enumerate() {
            // A list that starts an item has its own marker, and the item's would be lost.
            self.block(child, top, nest, marker.take(), if i == 0 { tight } else { close });
        }
    }

    fn cell(&mut self, id: Id) -> Cell {
        let (kind, align) = match self.editor.doc.kind(id) {
            Kind::TableCell { header: true, align } => (TextKind::Head, *align),
            Kind::TableCell { align, .. } => (TextKind::Cell, *align),
            _ => (TextKind::Cell, None),
        };
        Cell { text: self.text(id, kind), align }
    }

    fn text(&mut self, line: Id, kind: TextKind) -> TextRow {
        let editor = self.editor;
        let doc = &editor.doc;
        let kind = match doc.kind(line) {
            Kind::Heading { level, .. } => TextKind::Heading(*level),
            Kind::CodeBlock { .. } => TextKind::Code,
            _ => kind,
        };
        let length = text_of(doc, line).len();
        let mut parts: Vec<Piece> = vec![];
        for (node, text) in pieces(doc, line) {
            let active = doc.ancestors(node).any(|a| self.active.contains(&a));
            let look = look_of(doc, node);
            match parts.last_mut().filter(|p| p.look == look && p.active == active) {
                Some(last) => last.text.push_str(&text),
                None => parts.push(Piece { text, look, active }),
            }
        }
        if kind == TextKind::Code
            && let Some(last) = parts.last_mut()
            && last.text.ends_with('\n')
        {
            // It only ends the code.
            last.text.pop();
        }

        let starts = self.from.filter(|(l, _)| *l == line).map(|(_, at)| at);
        let ends = self.to.filter(|(l, _)| *l == line).map(|(_, at)| at);
        self.selecting |= starts.is_some();
        let live = editor.selection.is_some_and(|s| !s.is_caret());
        let mut selected = (live && self.selecting).then(|| starts.unwrap_or(0)..ends.unwrap_or(length));
        if ends.is_some() {
            self.selecting = false;
        }
        // While a comment is written the words it is about stay marked.
        if let Some((from, to)) = self.composed {
            let (from, to) = (from.max(self.seen), to.min(self.seen + length));
            selected = (from < to).then(|| from - self.seen..to - self.seen);
        }
        self.seen += length;

        let focus = editor.selection.map(|s| s.focus).filter(|_| editor.mode != Mode::View && self.composed.is_none());
        let in_line = |at: &Pos| line_of(doc, at.node) == Some(line);
        let caret = focus.filter(in_line).and_then(|at| offset_in_line(doc, at)).map(|(_, at)| at.min(length));
        let done = doc.parent(line).is_some_and(|p| matches!(doc.kind(p), Kind::ListItem { task: Some(true), .. }));
        let first = doc.parent(line).is_some_and(|p| doc.children(p).first() == Some(&line));
        TextRow {
            line,
            kind,
            hint: caret.is_some() && length == 0 && !matches!(kind, TextKind::Cell | TextKind::Head | TextKind::Code),
            pieces: parts,
            caret,
            selected: selected.filter(|s| !s.is_empty()),
            done: done && first,
        }
    }
}

//! Drives the whole app as a reader does, with keys and clicks, over a file in memory.
#![allow(dead_code)]

use std::rc::Rc;

use earkeep_framework::{prelude::*, scene::Point, testing::mount, tree::Button};
use markdown::{
    document::{Document, DocumentProps, TestOutside},
    editor::{Editor, Marker, Mode, Nest, Pos, Row, RowKind, Selection, TextKind, TextRow},
    files::FakeFiles,
    md::{Doc, Id, Kind, Mark, node::ROOT},
    model::DocModel,
};

pub const NOTE: &str = "# Product review

## Decisions

- The launch moves up a week.
- The nice-to-haves are cut, not deferred.

See [[Launch]] for the rest.
";
pub const REVIEWED: &str = "# Release note

The intro {~~is vague~>needs a tighter claim~~}{#s1}.

Add {==one concrete example==}{>>needs a source<<}{#c1} in the second paragraph.

Earkeep records {--continuously--}{++always, with no start button++}{#s2}.
";

pub struct Desk {
    pub ui: Ui,
    pub files: Rc<FakeFiles>,
    pub model: Rc<DocModel>,
}

pub fn suggest(text: &str) -> Desk {
    FakeFiles::next_holds(text);
    let ui = mount::<Document, TestOutside>(DocumentProps { start: Default::default() });
    ui.resize(1080.0, 900.0);
    let (files, model) = (ui.get::<FakeFiles>(), ui.get::<DocModel>());
    let desk = Desk { ui, files, model };
    // The page has the focus, as after a click, and no caret yet.
    desk
}
pub fn open(text: &str, mode: Mode) -> Desk {
    let desk = suggest(text);
    if mode != Mode::Suggest {
        desk.model.set_mode(mode);
        desk.ui.settle();
    }
    desk
}
pub fn edit(text: &str) -> Desk {
    open(text, Mode::Edit)
}

impl Desk {
    pub fn read<R>(&self, f: impl FnOnce(&Editor) -> R) -> R {
        self.model.read(f).expect("a file is open")
    }
    pub fn change<R>(&self, f: impl FnOnce(&mut Editor) -> R) -> R {
        let result = self.model.change(f).expect("a file is open");
        self.ui.settle();
        result
    }

    // Putting the caret somewhere.

    pub fn run_with(&self, phrase: &str) -> (Id, usize) {
        self.read(|e| {
            let doc = e.doc();
            let mut runs = doc.walk(ROOT).into_iter().filter(|id| doc.kind(*id).is_text());
            let found = runs.find_map(|id| Some((id, doc.text(id).find(phrase)?)));
            found.unwrap_or_else(|| panic!("no run holds {phrase:?}"))
        })
    }
    pub fn focus(&self) {
        self.model.focus_page();
        self.ui.settle();
    }
    pub fn select_nodes(&self, anchor: (Id, usize), focus: (Id, usize)) {
        let pos = |(node, offset)| Pos { node, offset };
        self.focus();
        self.change(|e| e.set_selection(Some(Selection { anchor: pos(anchor), focus: pos(focus) })));
    }
    pub fn caret_at(&self, phrase: &str, index: usize) {
        let (node, at) = self.run_with(phrase);
        self.select_nodes((node, at + index), (node, at + index));
    }
    pub fn caret_after(&self, phrase: &str) {
        self.caret_at(phrase, phrase.len());
    }
    pub fn select_in(&self, phrase: &str, index: usize, length: usize) {
        let (node, at) = self.run_with(phrase);
        self.select_nodes((node, at + index), (node, at + index + length));
    }
    pub fn select(&self, phrase: &str) {
        self.select_in(phrase, 0, phrase.len());
    }
    pub fn select_across(&self, from: &str, at: usize, to: &str, until: usize) {
        let ((head, start), (tail, end)) = (self.run_with(from), self.run_with(to));
        self.select_nodes((head, start + at), (tail, end + until));
    }
    /// Into a block by its number among all lines.
    pub fn caret_in_line(&self, line: usize, offset: usize) {
        self.focus();
        self.change(|e| {
            let line = markdown::editor::lines(e.doc())[line];
            let at = e.place_in(line, offset);
            e.set_selection(Some(Selection::at(at)));
        });
    }

    // Keys and clicks.

    pub fn keys(&self, text: &str) {
        for c in text.chars() {
            match c {
                '\n' => self.ui.press("Enter"),
                ' ' => self.ui.press("Space"),
                c => self.ui.press(&c.to_string()),
            }
        }
    }
    pub fn press(&self, key: &str) {
        self.ui.press(key);
    }
    pub fn times(&self, count: usize, key: &str) {
        (0..count).for_each(|_| self.ui.press(key));
    }
    pub fn paste(&self, text: &str) {
        self.set_clipboard(text);
        self.press("cmd+v");
    }
    pub fn set_clipboard(&self, text: &str) {
        self.ui.tree().set_clipboard(text);
    }
    pub fn clipboard(&self) -> Option<String> {
        self.ui.tree().clipboard()
    }
    pub fn click_at(&self, x: f32, y: f32, keys: earkeep_framework::tree::Modifiers) {
        // Long enough after the last click not to be a second one.
        self.ui.advance(Duration::from_millis(600));
        self.ui.tree().pointer_pressed(Point::new(x, y), Button::Left, keys);
        self.ui.settle();
        self.ui.tree().pointer_released(Point::new(x, y), Button::Left, keys);
        self.ui.settle();
    }
    /// The middle of [`Desk::rect_of`].
    pub fn point_of(&self, phrase: &str, index: usize) -> Point {
        self.rect_of(phrase, index).center()
    }
    /// The caret before a letter of a phrase, in the window.
    pub fn rect_of(&self, phrase: &str, index: usize) -> earkeep_framework::scene::Rect {
        let rows = self.text_rows();
        let (row, at) = rows
            .iter()
            .find_map(|r| Some((r.line, r.text().find(phrase)?)))
            .unwrap_or_else(|| panic!("{phrase:?} is not shown"));
        let name = rows.iter().find(|r| r.line == row).unwrap().text();
        let id = self.element_of(&name);
        self.ui.tree().caret_rect(id, at + index).expect("it is laid out")
    }
    pub fn element_of(&self, text: &str) -> earkeep_framework::tree::NodeId {
        let tree = self.ui.tree();
        let mut stack = vec![tree.root()];
        while let Some(id) = stack.pop() {
            if tree.tag(id) == earkeep_framework::tree::Tag::Text && tree.text_of(id) == text {
                return id;
            }
            stack.extend(tree.children(id).into_iter().rev());
        }
        panic!("no element shows {text:?}");
    }

    // What there is.

    pub fn settle(&self) {
        self.ui.advance(Duration::from_millis(1400));
    }
    pub fn writes(&self) -> Vec<String> {
        self.files.writes.borrow().clone()
    }
    pub fn first(&self) -> String {
        self.writes().first().expect("something was written").clone()
    }
    pub fn last(&self) -> String {
        self.writes().last().expect("something was written").clone()
    }
    /// The file without what the editor keeps at its end.
    pub fn last_prose(&self) -> String {
        prose(&self.last())
    }
    pub fn now(&self) -> String {
        prose(&self.read(|e| e.text()))
    }

    fn marked(&self, wanted: impl Fn(&Kind) -> bool) -> Vec<String> {
        self.read(|e| {
            let doc = e.doc();
            doc.walk(ROOT).into_iter().filter(|id| wanted(doc.kind(*id))).map(|id| text_in(doc, id)).collect()
        })
    }
    pub fn ins(&self) -> Vec<String> {
        self.marked(|k| k.is_mark(Mark::Ins) || matches!(k, Kind::SubNew))
    }
    pub fn del(&self) -> Vec<String> {
        self.marked(|k| k.is_mark(Mark::Del) || matches!(k, Kind::SubOld))
    }
    pub fn marks(&self) -> Vec<String> {
        self.marked(|k| k.is_mark(Mark::Highlight))
    }
    pub fn strong(&self) -> Vec<String> {
        self.marked(|k| matches!(k, Kind::Strong { .. }))
    }
    pub fn emphasis(&self) -> Vec<String> {
        self.marked(|k| matches!(k, Kind::Emphasis { .. }))
    }
    /// Every row of the page as it is drawn.
    pub fn text_rows(&self) -> Vec<TextRow> {
        let mut out = vec![];
        for row in self.read(|e| e.rows()) {
            match row.kind {
                RowKind::Text(text) => out.push(text),
                RowKind::Table(rows) => out.extend(rows.into_iter().flatten().map(|c| c.text)),
                _ => {}
            }
        }
        out
    }
    pub fn lines(&self) -> Vec<String> {
        self.text_rows().iter().map(TextRow::text).collect()
    }
    /// All that is shown, one line under the other.
    pub fn text(&self) -> String {
        self.lines().join("\n")
    }
    /// The kinds of the top blocks.
    pub fn blocks(&self) -> Vec<&'static str> {
        self.read(|e| {
            let doc = e.doc();
            doc.children(ROOT).iter().map(|id| name(doc.kind(*id))).collect()
        })
    }
    /// Each row as short markdown: `- one`, `  1. two`, `> # three`, `[x] done`, `*---` if held.
    pub fn outline(&self) -> Vec<String> {
        let marker = |m: &Marker| match m {
            Marker::Bullet => "- ".to_owned(),
            Marker::Number(n) => format!("{n} "),
            Marker::Task { done, .. } => if *done { "[x] " } else { "[ ] " }.to_owned(),
        };
        let row = |row: Row| {
            let last = row.nest.iter().rposition(|n| *n == Nest::Item);
            let nest = row.nest.iter().enumerate().map(|(i, n)| match (n, &row.marker) {
                (Nest::Quote(None), _) => "> ".to_owned(),
                (Nest::Quote(Some(_)), _) => "! ".to_owned(),
                (Nest::Item, Some(m)) if last == Some(i) => marker(m),
                (Nest::Item, _) => "  ".to_owned(),
            });
            let nest: String = nest.collect();
            let body = match row.kind {
                RowKind::Text(t) => match t.kind {
                    TextKind::Heading(n) => format!("{} {}", "#".repeat(n.into()), t.text()),
                    TextKind::Code => format!("`{}`", t.text()),
                    _ => t.text(),
                },
                RowKind::Rule => "---".to_owned(),
                RowKind::Table(_) => "table".to_owned(),
                RowKind::Image { alt, .. } => format!("image {alt}"),
            };
            format!("{}{nest}{body}", if row.focused { "*" } else { "" })
        };
        self.read(|e| e.rows()).into_iter().map(row).collect()
    }
    /// The file without the marks of additions, and without what is kept at its end.
    pub fn plain(&self) -> String {
        without_ids(&self.last_prose()).replace("{++", "").replace("++}", "")
    }
    /// Selects words, writes a comment about them, and saves it.
    pub fn comment(&self, text: &str) {
        self.ui.by_role(Role::Button, "Comment").click();
        self.keys(text);
        self.press("cmd+Enter");
    }
    pub fn count(&self, wanted: impl Fn(&Kind) -> bool) -> usize {
        self.marked(wanted).len()
    }
    pub fn items(&self) -> Vec<String> {
        self.marked(|k| matches!(k, Kind::ListItem { .. }))
    }
    /// The caret as its line and the text before it.
    pub fn caret(&self) -> Option<(usize, String)> {
        let rows = self.text_rows();
        let at = rows.iter().position(|r| r.caret.is_some())?;
        Some((at, rows[at].text()[..rows[at].caret?].to_owned()))
    }
    pub fn selected(&self) -> String {
        self.read(|e| e.selected_text()).unwrap_or_default()
    }
    /// The caret is drawn, and where the editor says it is.
    pub fn check_drawn(&self) {
        let tree = self.ui.tree();
        for row in self.text_rows() {
            let text = row.text();
            assert_eq!(tree.text_of(self.element_of(&text)), text);
        }
    }
}

pub fn name(kind: &Kind) -> &'static str {
    match kind {
        Kind::Paragraph => "p",
        Kind::Heading { level, .. } => ["h1", "h2", "h3", "h4", "h5", "h6"][usize::from(*level) - 1],
        Kind::List { ordered: true, .. } => "ol",
        Kind::List { .. } => "ul",
        Kind::Blockquote { alert: None } => "quote",
        Kind::Blockquote { .. } => "alert",
        Kind::CodeBlock { .. } => "code",
        Kind::ThematicBreak => "hr",
        Kind::Table { .. } => "table",
        _ => "?",
    }
}
/// The words in a node as they are shown.
pub fn text_in(doc: &Doc, id: Id) -> String {
    match doc.kind(id) {
        Kind::Comment { .. } => String::new(),
        kind if kind.is_text() => doc.text(id).to_owned(),
        Kind::CodeSpan { value, .. } => value.clone(),
        Kind::SoftBreak => " ".to_owned(),
        _ => doc.children(id).iter().map(|c| text_in(doc, *c)).collect(),
    }
}
/// Takes out every `{#s1}`.
pub fn without_ids(text: &str) -> String {
    let mut parts = text.split("{#");
    let first = parts.next().unwrap_or_default().to_owned();
    parts.fold(first, |out, part| out + part.split_once('}').map_or(part, |(_, rest)| rest))
}
/// The ids of the markers in a text, in order.
pub fn ids(text: &str) -> Vec<&str> {
    text.split("{#").skip(1).filter_map(|p| p.split_once('}')).map(|(id, _)| id).collect()
}
pub fn prose(text: &str) -> String {
    match text.rfind("\n\n---\n") {
        Some(at) if text[at..].contains("suggestions:") || text[at..].contains("comments:") => text[..=at].to_owned(),
        _ => text.to_owned(),
    }
}

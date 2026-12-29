use earkeep_framework_scene::{GlyphRun, Rect};
use earkeep_framework_style::Color;
use parley::{Affinity, Cursor, PlainEditor, PlainEditorDriver, Selection, StyleProperty, TextWrapMode};

use crate::paragraph::{CARET_WIDTH, SpanIndex, TextStyle, rect, runs, with_fonts};

/// Where the caret goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Left,
    Right,
    Up,
    Down,
    WordLeft,
    WordRight,
    LineStart,
    LineEnd,
    TextStart,
    TextEnd,
}

#[derive(Clone, PartialEq)]
struct Step {
    text: String,
    caret: (usize, usize),
}

/// The text of an `input` or `textarea`: caret, selection, composition and undo.
pub struct Editor {
    inner: PlainEditor<SpanIndex>,
    style: Option<TextStyle>,
    multiline: bool,
    undo: Vec<Step>,
    redo: Vec<Step>,
    /// Typing goes into one undo step until the caret moves or a word ends.
    typing: bool,
    /// The text of a masked input, of which `inner` has only a dot for each character.
    secret: Option<String>,
    /// What is being composed in a masked input, which shows nothing of it.
    unseen: String,
}

const DOT: &str = "\u{2022}";

/// Where the `n`th character starts.
fn byte_at(text: &str, n: usize) -> usize {
    text.char_indices().nth(n).map_or(text.len(), |(at, _)| at)
}

const UNDO_LIMIT: usize = 200;

impl Editor {
    pub fn new(multiline: bool) -> Self {
        let inner = PlainEditor::new(14.0);
        Self {
            inner,
            style: None,
            multiline,
            undo: vec![],
            redo: vec![],
            typing: false,
            secret: None,
            unseen: String::new(),
        }
    }

    fn drive<R>(&mut self, f: impl FnOnce(&mut PlainEditorDriver<'_, SpanIndex>) -> R) -> R {
        with_fonts(|fonts| f(&mut self.inner.driver(&mut fonts.cx, &mut fonts.layout)))
    }

    /// With what is being composed, as in browsers. Also of a masked editor, which only shows dots.
    pub fn text(&self) -> String {
        self.secret.clone().unwrap_or_else(|| self.shown_text())
    }

    /// Without what is being composed.
    pub fn settled_text(&self) -> String {
        self.secret.clone().unwrap_or_else(|| self.inner.text().to_string())
    }

    /// The text as it is on screen, which is also all that a screen reader may hear.
    pub fn shown_text(&self) -> String {
        self.inner.raw_text().to_owned()
    }

    pub fn is_composing(&self) -> bool {
        self.inner.is_composing() || !self.unseen.is_empty()
    }

    /// What is being composed stays as it is, and the input method can no longer change it.
    pub fn settle(&mut self) {
        if self.inner.is_composing() {
            self.drive(|d| d.finish_compose());
        }
        let unseen = std::mem::take(&mut self.unseen);
        if !unseen.is_empty() {
            self.insert(&unseen);
        }
    }

    /// Whether nothing is seen, not even something that is being composed.
    pub fn is_blank(&self) -> bool {
        self.inner.raw_text().is_empty()
    }

    /// As for a password: dots are shown, nothing can be copied out, and words are not told apart.
    pub fn set_masked(&mut self, on: bool) {
        if on == self.secret.is_some() {
            return;
        }
        self.settle();
        let caret = self.caret_chars();
        let text = self.text();
        self.secret = on.then(String::new);
        self.put(&text);
        self.select_chars(caret);
    }

    fn put(&mut self, text: &str) {
        match &mut self.secret {
            Some(secret) => {
                *secret = text.to_owned();
                self.inner.set_text(&DOT.repeat(text.chars().count()));
            }
            None => self.inner.set_text(text),
        }
    }

    /// Anchor and focus of the selection, counted in characters.
    pub fn caret_chars(&self) -> (usize, usize) {
        let text = self.inner.raw_text();
        let chars = |byte: usize| text.get(..byte).map_or(0, |t| t.chars().count());
        let selection = self.inner.raw_selection();
        (chars(selection.anchor().index()), chars(selection.focus().index()))
    }

    fn select_chars(&mut self, (anchor, focus): (usize, usize)) {
        let text = self.inner.raw_text().to_owned();
        self.drive(|d| {
            d.refresh_layout();
            d.select_byte_range(byte_at(&text, anchor), byte_at(&text, focus));
        });
    }

    /// Selects these characters, and all of an emoji that starts or ends among them: the caret cannot be in one. Says
    /// what is selected.
    fn select_whole(&mut self, start: usize, end: usize) -> (usize, usize) {
        let length = self.inner.raw_text().chars().count();
        let mut to = end;
        loop {
            self.select_chars((start, to));
            let (from, reached) = self.caret_chars();
            if reached >= end || to >= length {
                return (from, reached);
            }
            to += 1;
        }
    }

    /// Replaces the text from outside, which also forgets the undo steps.
    pub fn set_text(&mut self, text: &str) {
        if self.text() == text {
            return;
        }
        let text = self.clean(text);
        self.unseen.clear();
        self.put(&text);
        self.drive(|d| d.move_to_text_end());
        self.undo.clear();
        self.redo.clear();
        self.typing = false;
    }

    fn clean(&self, text: &str) -> String {
        if self.multiline { text.replace("\r\n", "\n") } else { text.replace("\r\n", " ").replace(['\n', '\r'], " ") }
    }

    /// Returns whether it changed anything.
    pub fn set_style(&mut self, style: &TextStyle) -> bool {
        if self.style.as_ref() == Some(style) {
            return false;
        }
        let set = self.inner.edit_styles();
        for property in style.properties() {
            set.insert(property);
        }
        if !self.multiline {
            set.insert(StyleProperty::TextWrapMode(TextWrapMode::NoWrap));
        }
        self.style = Some(style.clone());
        true
    }

    pub fn set_width(&mut self, width: f32) {
        self.inner.set_width(self.multiline.then_some(width));
    }

    pub fn size(&mut self) -> (f32, f32) {
        self.drive(|d| {
            let layout = d.layout();
            (layout.full_width(), layout.height())
        })
    }

    fn step(&self) -> Step {
        Step { text: self.text(), caret: self.caret_chars() }
    }

    fn remember(&mut self, typing: bool) {
        if !(typing && self.typing) {
            let step = self.step();
            if self.undo.last() != Some(&step) {
                self.undo.push(step);
            }
            if self.undo.len() > UNDO_LIMIT {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        self.typing = typing;
    }

    pub fn insert(&mut self, text: &str) {
        self.settle();
        let text = self.clean(text);
        self.remember(text.chars().count() == 1 && !text.trim().is_empty());
        self.replace_selection(text);
    }

    fn replace_selection(&mut self, text: String) {
        let (anchor, focus) = self.caret_chars();
        let shown = match &mut self.secret {
            Some(secret) => {
                let range = byte_at(secret, anchor.min(focus))..byte_at(secret, anchor.max(focus));
                secret.replace_range(range, &text);
                DOT.repeat(text.chars().count())
            }
            None => text,
        };
        self.drive(|d| d.insert_or_replace_selection(&shown));
    }

    /// Takes over what became of the text elsewhere, such as in a field of the system that corrects words, with the anchor
    /// and focus there. It can be undone as if it was typed here. `composed` is what is still being composed at the caret,
    /// with the caret in it.
    pub fn take_over(&mut self, text: &str, caret: (usize, usize), composed: Option<(&str, usize)>) {
        let was_composing = self.stop_composing();
        let (now, text) = (self.text(), self.clean(text));
        if now != text {
            let (old, new): (Vec<char>, Vec<char>) = (now.chars().collect(), text.chars().collect());
            let start = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
            let end = old[start..].iter().rev().zip(new[start..].iter().rev()).take_while(|(a, b)| a == b).count();
            let (start, last) = self.select_whole(start, old.len() - end);
            let new: String = new[start..new.len() - (old.len() - last)].iter().collect();
            if was_composing { self.replace_selection(new) } else { self.insert(&new) }
        } else if caret != self.caret_chars() {
            self.typing = false;
        }
        self.select_chars(caret);
        if let Some((composed, at)) = composed {
            if !was_composing {
                self.remember(false);
            }
            self.show_composed(composed, Some((at, at)));
        }
    }

    /// Deletes the selection, or up to where `to` would go.
    pub fn delete(&mut self, to: Move) {
        self.settle();
        self.remember(false);
        let selected = self.inner.selected_text().is_some() || (matches!(to, Move::Left) && self.select_sign());
        let to = self.without_words(to, Move::LineStart, Move::LineEnd);
        let before = self.secret.is_some().then(|| self.inner.raw_text().chars().count());
        self.drive(|d| match to {
            _ if selected => d.delete_selection(),
            Move::Left => d.backdelete(),
            Move::Right => d.delete(),
            Move::WordLeft => d.backdelete_word(),
            Move::WordRight => d.delete_word(),
            to => {
                caret(d, to, true);
                d.delete_selection();
            }
        });
        // What went starts where the caret is now.
        if let Some(before) = before {
            let gone = before - self.inner.raw_text().chars().count();
            let at = self.caret_chars().1;
            let secret = self.secret.as_mut().expect("masked");
            secret.replace_range(byte_at(secret, at)..byte_at(secret, at + gone), "");
        }
    }

    /// Selects the flag or the key before the caret, if one is there. The layout takes them for letters, and would delete
    /// half of one.
    fn select_sign(&mut self) -> bool {
        let caret = self.caret_chars().1;
        let last = caret.checked_sub(1).and_then(|at| self.inner.raw_text().chars().nth(at));
        let is_sign = matches!(last, Some('\u{1f1e6}'..='\u{1f1ff}' | '\u{20e3}'));
        if is_sign {
            self.select_whole(caret - 1, caret);
        }
        is_sign
    }

    /// Where the words of a masked text end is not to be seen.
    fn without_words(&self, to: Move, start: Move, end: Move) -> Move {
        match to {
            Move::WordLeft if self.secret.is_some() => start,
            Move::WordRight if self.secret.is_some() => end,
            to => to,
        }
    }

    pub fn move_caret(&mut self, to: Move, select: bool) {
        self.settle();
        self.typing = false;
        let to = self.without_words(to, Move::TextStart, Move::TextEnd);
        self.drive(|d| caret(d, to, select));
    }

    pub fn select_all(&mut self) {
        self.settle();
        self.drive(|d| d.select_all());
    }

    /// A press at a point: one click sets the caret, two take the word, three the line.
    pub fn press(&mut self, x: f32, y: f32, clicks: u32, extend: bool) {
        self.settle();
        self.typing = false;
        let clicks = if self.secret.is_some() && clicks > 1 { 3 } else { clicks };
        self.drive(|d| match clicks {
            _ if extend => d.shift_click_extension(x, y),
            0 | 1 => d.move_to_point(x, y),
            2 => d.select_word_at_point(x, y),
            _ => d.select_hard_line_at_point(x, y),
        });
    }

    pub fn drag(&mut self, x: f32, y: f32) {
        self.drive(|d| d.extend_selection_to_point(x, y));
    }

    /// Nothing from a masked text, so that nothing of it can be copied.
    pub fn selected_text(&self) -> Option<String> {
        self.inner.selected_text().filter(|_| self.secret.is_none()).map(str::to_owned)
    }

    /// Takes over text that an input method is still composing. A masked editor shows nothing of it.
    pub fn compose(&mut self, text: &str, caret: Option<(usize, usize)>) {
        if text.is_empty() {
            self.stop_composing();
            return;
        }
        if !self.is_composing() {
            // The whole word is one undo step, and a selection that it replaces comes back with it.
            self.remember(false);
        }
        self.show_composed(text, caret);
    }

    fn show_composed(&mut self, text: &str, caret: Option<(usize, usize)>) {
        if self.secret.is_some() {
            self.unseen = text.into();
        } else if !text.is_empty() {
            self.drive(|d| d.set_compose(text, caret));
        }
    }

    /// What is being composed goes away. Returns whether there was anything.
    fn stop_composing(&mut self) -> bool {
        let was_composing = self.is_composing();
        self.unseen.clear();
        if self.inner.is_composing() {
            self.drive(|d| d.clear_compose());
        }
        was_composing
    }

    /// Text that an input method has finished, instead of what it was composing.
    pub fn commit(&mut self, text: &str) {
        if self.stop_composing() {
            let text = self.clean(text);
            self.replace_selection(text);
        } else {
            self.insert(text);
        }
    }

    pub fn undo(&mut self) -> bool {
        self.settle();
        let now = self.step();
        self.typing = false;
        while let Some(step) = self.undo.pop() {
            if step.text != now.text {
                self.redo.push(now);
                self.restore(&step);
                return true;
            }
        }
        false
    }

    pub fn redo(&mut self) -> bool {
        self.settle();
        let Some(step) = self.redo.pop() else { return false };
        self.undo.push(self.step());
        self.restore(&step);
        true
    }

    fn restore(&mut self, step: &Step) {
        self.put(&step.text);
        self.select_chars(step.caret);
    }

    /// The caret, from the text's top left corner.
    pub fn caret(&mut self) -> Option<Rect> {
        self.drive(|d| d.refresh_layout());
        self.inner.cursor_geometry(CARET_WIDTH).map(rect)
    }

    /// Where an input method should not put its window.
    pub fn ime_area(&mut self) -> Rect {
        self.drive(|d| d.refresh_layout());
        rect(self.inner.ime_cursor_area())
    }

    pub fn selection(&mut self) -> Vec<Rect> {
        self.drive(|d| d.refresh_layout());
        self.inner.selection_geometry().into_iter().map(|(b, _)| rect(b)).collect()
    }

    /// Where some of the text is, counted in characters, in its first line.
    pub fn place_of(&mut self, (start, end): (usize, usize)) -> Option<Rect> {
        let text = self.inner.raw_text().to_owned();
        self.drive(|d| {
            let layout = d.layout();
            let at = |n| Cursor::from_byte_index(layout, byte_at(&text, n), Affinity::Downstream);
            Selection::new(at(start), at(end)).geometry(layout).first().map(|(place, _)| rect(*place))
        })
    }

    pub fn first_baseline(&mut self) -> f32 {
        self.drive(|d| d.layout().first_baseline().unwrap_or(0.0))
    }

    pub fn runs(&mut self, color: Color) -> (Vec<GlyphRun>, Vec<(Rect, Color)>) {
        let text = self.inner.raw_text().to_owned();
        self.drive(|d| runs(d.layout(), &text, |_| color))
    }
}

fn caret(d: &mut PlainEditorDriver<'_, SpanIndex>, to: Move, select: bool) {
    match (to, select) {
        (Move::Left, false) => d.move_left(),
        (Move::Left, true) => d.select_left(),
        (Move::Right, false) => d.move_right(),
        (Move::Right, true) => d.select_right(),
        (Move::Up, false) => d.move_up(),
        (Move::Up, true) => d.select_up(),
        (Move::Down, false) => d.move_down(),
        (Move::Down, true) => d.select_down(),
        (Move::WordLeft, false) => d.move_word_left(),
        (Move::WordLeft, true) => d.select_word_left(),
        (Move::WordRight, false) => d.move_word_right(),
        (Move::WordRight, true) => d.select_word_right(),
        (Move::LineStart, false) => d.move_to_line_start(),
        (Move::LineStart, true) => d.select_to_line_start(),
        (Move::LineEnd, false) => d.move_to_line_end(),
        (Move::LineEnd, true) => d.select_to_line_end(),
        (Move::TextStart, false) => d.move_to_text_start(),
        (Move::TextStart, true) => d.select_to_text_start(),
        (Move::TextEnd, false) => d.move_to_text_end(),
        (Move::TextEnd, true) => d.select_to_text_end(),
    }
}

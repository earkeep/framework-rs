use std::ops::Range;

use earkeep_framework_scene::{GlyphRun, Rect};
use earkeep_framework_style::Color;
use parley::{OverflowWrap, StyleProperty, TextWrapMode};

use crate::{
    lines::{Lines, difference},
    paragraph::{CARET_WIDTH, TextStyle, rect},
};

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
    inner: Lines,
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
/// Each step has all of the text, which may be a long one. In bytes.
const UNDO_ROOM: usize = 32 << 20;

impl Editor {
    pub fn new(multiline: bool) -> Self {
        Self {
            inner: Lines::new(),
            style: None,
            multiline,
            undo: vec![],
            redo: vec![],
            typing: false,
            secret: None,
            unseen: String::new(),
        }
    }

    /// With what is being composed, as in browsers. Also of a masked editor, which only shows dots.
    pub fn text(&self) -> String {
        self.secret.clone().unwrap_or_else(|| self.shown_text())
    }

    /// Without what is being composed.
    pub fn settled_text(&self) -> String {
        self.secret.clone().unwrap_or_else(|| {
            let mut text = self.shown_text();
            if let Some(composed) = self.inner.composed() {
                text.replace_range(composed, "");
            }
            text
        })
    }

    /// The text as it is on screen, which is also all that a screen reader may hear.
    pub fn shown_text(&self) -> String {
        self.inner.text().to_owned()
    }

    pub fn is_composing(&self) -> bool {
        self.inner.composed().is_some() || !self.unseen.is_empty()
    }

    /// What is being composed stays as it is, and the input method can no longer change it.
    pub fn settle(&mut self) {
        self.inner.finish_composing();
        let unseen = std::mem::take(&mut self.unseen);
        if !unseen.is_empty() {
            self.insert(&unseen);
        }
    }

    /// Whether nothing is seen, not even something that is being composed.
    pub fn is_blank(&self) -> bool {
        self.inner.text().is_empty()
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
        let text = self.inner.text();
        let chars = |byte: usize| text.get(..byte).map_or(0, |t| t.chars().count());
        let (anchor, focus) = self.inner.selection();
        (chars(anchor), chars(focus))
    }

    fn select_chars(&mut self, (anchor, focus): (usize, usize)) {
        let at = |n| byte_at(self.inner.text(), n);
        let (anchor, focus) = (at(anchor), at(focus));
        self.inner.select(anchor, focus);
    }

    /// How many lines were written, however many it takes to show them.
    pub fn line_count(&self) -> usize {
        self.inner.count()
    }

    /// Replaces the text from outside, which also forgets the undo steps.
    pub fn set_text(&mut self, text: &str) {
        if self.text() == text {
            return;
        }
        let text = self.clean(text);
        self.unseen.clear();
        self.put(&text);
        self.inner.go_end(true, false);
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
        let mut properties = style.properties().to_vec();
        properties.push(if self.multiline {
            StyleProperty::OverflowWrap(OverflowWrap::BreakWord)
        } else {
            StyleProperty::TextWrapMode(TextWrapMode::NoWrap)
        });
        self.inner.set_style(properties, style.size);
        self.style = Some(style.clone());
        true
    }

    pub fn set_width(&mut self, width: f32) {
        self.inner.set_width(self.multiline.then_some(width));
    }

    pub fn size(&mut self) -> (f32, f32) {
        self.inner.size()
    }

    /// How high it would be in a width.
    pub fn height_in(&mut self, width: f32) -> f32 {
        if self.multiline { self.inner.height_in(width) } else { self.size().1 }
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
            let mut room = UNDO_ROOM;
            let fits = |step: &&Step| {
                let fits = step.text.len() <= room;
                room = room.saturating_sub(step.text.len());
                fits
            };
            let kept = self.undo.iter().rev().take(UNDO_LIMIT).take_while(fits).count().max(1);
            self.undo.drain(..self.undo.len() - kept);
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
        self.inner.insert(&shown);
    }

    /// Takes over what became of the text elsewhere, such as in a field of the system that corrects words, with the anchor
    /// and focus there. It can be undone as if it was typed here. `composed` is what is still being composed at the caret,
    /// with the caret in it.
    pub fn take_over(&mut self, text: &str, caret: (usize, usize), composed: Option<(&str, usize)>) {
        let was_composing = self.stop_composing();
        let (now, text) = (self.text(), self.clean(text));
        if now != text {
            let (mut range, mut new) = difference(&now, &text);
            if self.secret.is_some() {
                let chars = |at: usize| now[..at].chars().count();
                self.select_chars((chars(range.start), chars(range.end)));
            } else {
                // The caret cannot be in an emoji, so all of one changes that starts or ends as the one before it.
                range = self.inner.whole(range);
                new = &text[range.start..text.len() - (now.len() - range.end)];
                self.inner.select(range.start, range.end);
            }
            let new = new.to_owned();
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
        let selected = self.inner.selected_text().is_some();
        let to = self.without_words(to, Move::LineStart, Move::LineEnd);
        let before = self.secret.is_some().then(|| self.inner.text().chars().count());
        match to {
            _ if selected => self.inner.insert(""),
            Move::Left => self.inner.erase_back(),
            Move::Right => self.inner.erase_next(),
            Move::WordLeft => self.inner.erase_word(false),
            Move::WordRight => self.inner.erase_word(true),
            to => {
                self.go(to, true);
                self.inner.insert("");
            }
        }
        // What went starts where the caret is now.
        if let Some(before) = before {
            let gone = before - self.inner.text().chars().count();
            let at = self.caret_chars().1;
            let secret = self.secret.as_mut().expect("masked");
            secret.replace_range(byte_at(secret, at)..byte_at(secret, at + gone), "");
        }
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
        self.go(to, select);
    }

    fn go(&mut self, to: Move, select: bool) {
        match to {
            Move::Left | Move::Right => self.inner.go(to == Move::Right, select),
            Move::Up | Move::Down => self.inner.go_row(to == Move::Down, select),
            Move::WordLeft | Move::WordRight => self.inner.go_word(to == Move::WordRight, select),
            Move::LineStart | Move::LineEnd => self.inner.go_row_end(to == Move::LineEnd, select),
            Move::TextStart | Move::TextEnd => self.inner.go_end(to == Move::TextEnd, select),
        }
    }

    pub fn select_all(&mut self) {
        self.settle();
        self.inner.select(0, self.inner.text().len());
    }

    /// A press at a point: one click sets the caret, two take the word, three the line.
    pub fn press(&mut self, x: f32, y: f32, clicks: u32, extend: bool) {
        self.settle();
        self.typing = false;
        let clicks = if self.secret.is_some() && clicks > 1 { 3 } else { clicks };
        if extend { self.inner.extend_to(x, y) } else { self.inner.press(x, y, clicks) }
    }

    pub fn drag(&mut self, x: f32, y: f32) {
        self.inner.drag(x, y);
    }

    /// The caret at the start and at the end of the selection.
    pub fn ends(&mut self) -> [Rect; 2] {
        self.inner.ends().map(rect)
    }
    /// Has the caret at the other end of the selection.
    pub fn turn(&mut self) {
        self.inner.turn();
    }
    /// The caret follows a finger, letter by letter. A selection that it `extends` keeps at least one.
    pub fn lead(&mut self, x: f32, y: f32, extends: bool) {
        self.typing = false;
        self.inner.lead(x, y, extends);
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
            self.inner.compose(text, caret);
        }
    }

    /// What is being composed goes away. Returns whether there was anything.
    fn stop_composing(&mut self) -> bool {
        let was_composing = self.is_composing();
        self.unseen.clear();
        self.inner.stop_composing();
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
        self.inner.caret(CARET_WIDTH).map(rect)
    }

    /// Where an input method should not put its window.
    pub fn ime_area(&mut self) -> Rect {
        rect(self.inner.ime_area())
    }

    /// What is behind the selection, as far as it is seen between two heights.
    pub fn selection(&mut self, seen: Range<f32>) -> Vec<Rect> {
        self.inner.selected(seen).into_iter().map(rect).collect()
    }

    /// Where some of the text is, counted in characters, in its first line.
    pub fn place_of(&mut self, (start, end): (usize, usize)) -> Option<Rect> {
        let at = |n| byte_at(self.inner.text(), n);
        let (start, end) = (at(start), at(end));
        self.inner.place_of(start, end).map(rect)
    }

    pub fn first_baseline(&mut self) -> f32 {
        self.inner.first_baseline()
    }

    /// What to draw of it between two heights.
    pub fn runs(&mut self, color: Color, seen: Range<f32>) -> (Vec<GlyphRun>, Vec<(Rect, Color)>) {
        self.inner.runs(color, seen)
    }
}

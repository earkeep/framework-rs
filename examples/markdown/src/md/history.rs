//! Undo and redo.
//!
//! A step is the whole file. An edit has no inverse to keep: markers are folded as they are made,
//! and get their ids later. Presses that go on where the last one left the caret are one step.

use std::rc::Rc;

use super::opened::Like;

/// An empty block that the file does not have, or the one with the caret.
#[derive(Clone, Debug, PartialEq)]
pub struct Ghost {
    /// Among all top blocks, and among those that the file has.
    pub at: usize,
    pub real: usize,
    /// From the top block down: an item, the list in it, an item of that.
    pub path: Vec<usize>,
    pub real_path: Vec<usize>,
    /// The file does have it. Only the caret needs help to get back into it.
    pub keep: bool,
    pub caret: bool,
    pub like: Option<Like>,
}

/// What neither the text nor a count of bytes says of a step.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Place {
    /// The empty lines, and how many top blocks there are beside those.
    pub ghosts: Vec<Ghost>,
    pub real: usize,
    /// The empty line with the caret, among the lines of the text.
    pub line: Option<usize>,
    /// The caret is at the start of a line, and not at the end of the one before.
    pub is_at_start: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub text: Rc<str>,
    /// As a count of the bytes shown before it, which means the same in each version of the file.
    pub caret: Option<usize>,
    pub place: Place,
    /// What is in the line with the caret, where `text` is without it: a fence just typed would be read with all that is
    /// below it as code.
    pub words: Option<Rc<str>>,
}

/// What made a step. Only one like it can continue it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Made {
    Type,
    Erase,
    Note,
    Field,
    Break,
}

#[derive(Clone)]
pub struct History {
    past: Vec<Step>,
    future: Vec<Step>,
    present: Step,
    last: Option<Made>,
}

impl History {
    pub fn new(present: Step) -> Self {
        Self { past: vec![], future: vec![], present, last: None }
    }

    /// The file changed. `before` is where the caret was, and where undo puts it.
    pub fn record(&mut self, made: Made, before: Option<usize>, after: Step) {
        let goes_on = self.last == Some(made) && made != Made::Note && before.is_some() && before == self.present.caret;
        if !goes_on {
            self.past.push(Step { caret: before.or(self.present.caret), ..self.present.clone() });
        }
        self.present = after;
        self.last = Some(made);
        self.future.clear();
    }

    /// How many steps there are to undo.
    pub fn depth(&self) -> usize {
        self.past.len()
    }
    /// Makes one step of all that came after there were this many.
    pub fn join(&mut self, depth: usize) {
        self.past.truncate(depth + 1);
    }
    /// What comes next is a step of its own.
    pub fn end_step(&mut self) {
        self.last = None;
    }

    pub fn undo(&mut self) -> Option<Step> {
        let step = self.past.pop()?;
        self.future.push(std::mem::replace(&mut self.present, step.clone()));
        self.last = None;
        Some(step)
    }
    pub fn redo(&mut self) -> Option<Step> {
        let step = self.future.pop()?;
        self.past.push(std::mem::replace(&mut self.present, step.clone()));
        self.last = None;
        Some(step)
    }

    /// The same step, with what is in the line with the caret kept beside the text.
    pub fn hold_words(&mut self, text: Rc<str>, place: Place, words: Rc<str>) {
        self.present = Step { text, place, words: Some(words), ..self.present.clone() };
    }
    /// The caret of this step has moved, or an empty line has come.
    pub fn place(&mut self, place: Place) {
        // With words beside the text, the place is about that text.
        if self.present.words.is_none() {
            self.present.place = place;
        }
    }
    /// Where the caret of this step is once its file is read again.
    pub fn place_caret(&mut self, caret: Option<usize>) {
        self.present.caret = caret;
    }
    /// The same step, spelled out: a commit gave its markers their ids.
    pub fn settle(&mut self, step: Step) {
        self.present = step;
        self.last = None;
    }
    /// Someone else wrote to the file, so every step is of another one.
    pub fn reset(&mut self, step: Step) {
        *self = Self::new(step);
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
}

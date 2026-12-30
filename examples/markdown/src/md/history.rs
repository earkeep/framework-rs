//! Undo and redo.
//!
//! A step is the whole file. An edit has no inverse to keep: markers are folded as they are made,
//! and get their ids later. Presses that go on where the last one left the caret are one step.

use std::rc::Rc;

/// Before which of the top blocks a line is, or in which of them, if that is a quote, and before which of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineAt {
    pub top: usize,
    pub in_quote: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub text: Rc<str>,
    /// As a count of the bytes shown before it, which means the same in each version of the file.
    pub caret: Option<usize>,
    /// The line with the caret, and among which blocks it is, where `text` is without it: a fence just typed would be read
    /// with all that is below it as code. An empty one is a line that the step opened.
    pub line: Option<(LineAt, Rc<str>)>,
    /// The empty line with the caret, among the lines of `text`. No count of bytes says which side of it.
    pub block: Option<usize>,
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

    /// The same step, with the line that the caret is in kept beside the text.
    pub fn hold_line(&mut self, text: Rc<str>, line: (LineAt, Rc<str>)) {
        (self.present.text, self.present.line) = (text, Some(line));
    }
    /// This step opened an empty line there, which is not in the text.
    pub fn open_line(&mut self, at: LineAt) {
        self.present.line = Some((at, "".into()));
    }
    pub fn opened_line(&self) -> bool {
        self.present.line.as_ref().is_some_and(|(_, words)| words.is_empty())
    }
    pub fn place_block(&mut self, block: Option<usize>) {
        self.present.block = block;
    }
    /// Where the caret of this step is once its file is read again.
    pub fn place_caret(&mut self, caret: Option<usize>) {
        self.present.caret = caret;
    }
    /// The same step, spelled out: a commit gave its markers their ids.
    pub fn settle(&mut self, step: Step) {
        let line = self.present.line.take().filter(|(_, words)| words.is_empty());
        self.present = Step { line, ..step };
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

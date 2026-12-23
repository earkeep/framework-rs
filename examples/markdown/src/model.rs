use std::{
    cell::{Cell, RefCell},
    time::{SystemTime, UNIX_EPOCH},
};

use earkeep_framework::prelude::*;

use crate::{
    editor::{Author, Editor, Mode},
    files::Files,
};

/// A second without a change, and the file is written.
pub const WRITE_AFTER: Duration = Duration::from_millis(1000);
/// How often to look whether someone else changed the file.
pub const LOOK_EVERY: Duration = Duration::from_millis(2000);

/// The open file. Everything that changes it goes through [`DocModel::change`], which has it
/// drawn again and written a moment later.
pub struct DocModel {
    pub loaded: Value<Op<()>>,
    pub save_error: Value<Option<String>>,
    /// Asks the page to take the focus.
    pub wanted: Value<u32>,
    pub files: Rc<dyn Files>,
    editor: RefCell<Option<Editor>>,
    version: Value<u64>,
    turn: Cell<u64>,
    life: RefCell<Option<Life>>,
}

#[service]
impl DocModel {
    pub fn new(files: Rc<dyn Files>) -> Self {
        Self {
            loaded: Value::new(Op::Running),
            save_error: Value::default(),
            wanted: Value::default(),
            files,
            editor: RefCell::default(),
            version: Value::default(),
            turn: Cell::default(),
            life: RefCell::default(),
        }
    }

    fn start(self: Rc<Self>, life: Life) {
        self.life.replace(Some(life.clone()));
        let (this, all) = (self.clone(), life.clone());
        life.spawn(async move {
            match this.files.read().await {
                Ok(read) => {
                    let author = Author { name: "You".to_owned(), now };
                    let mut editor = Editor::new(&read.text, &read.hash, Mode::Suggest, author);
                    if editor.doc().children(crate::md::node::ROOT).is_empty() {
                        editor.take_focus();
                        this.wanted.update(|n| *n += 1);
                    }
                    this.editor.replace(Some(editor));
                    this.loaded.set(Op::Done(()));
                    this.version.update(|v| *v += 1);
                    this.look_for_changes(&all);
                }
                Err(error) => this.loaded.set(Op::Failed(error)),
            }
        });
        life.on_end(move || self.write());
    }
    fn look_for_changes(self: Rc<Self>, life: &Life) {
        let all = life.clone();
        life.every(LOOK_EVERY, move || {
            let this = self.clone();
            all.spawn(async move {
                if let Ok(read) = this.files.read().await {
                    let changed = this.editor.borrow_mut().as_mut().is_some_and(|e| e.refresh(&read.text, &read.hash));
                    if changed {
                        this.version.update(|v| *v += 1);
                    }
                }
            });
        });
    }

    /// Reads from the editor; again whenever it changes. `None` until there is a file.
    pub fn read<R>(&self, f: impl FnOnce(&Editor) -> R) -> Option<R> {
        self.version.get();
        self.editor.borrow().as_ref().map(f)
    }
    pub fn change<R>(self: &Rc<Self>, f: impl FnOnce(&mut Editor) -> R) -> Option<R> {
        let (result, waits) = {
            let mut editor = self.editor.borrow_mut();
            let editor = editor.as_mut()?;
            (f(editor), editor.waits())
        };
        self.version.update(|v| *v += 1);
        if waits {
            self.write_later();
        }
        Some(result)
    }

    fn write_later(self: &Rc<Self>) {
        let turn = self.turn.get() + 1;
        self.turn.set(turn);
        let Some(life) = self.life.borrow().clone() else { return };
        let this = self.clone();
        life.after(WRITE_AFTER, move || {
            if this.turn.get() != turn {
                return;
            }
            // It would end the menu, whose `/` is not part of the text yet.
            if this.editor.borrow().as_ref().is_some_and(Editor::is_picking) {
                this.write_later();
            } else {
                this.write();
            }
        });
    }
    /// Writes what waits, now.
    pub fn write(self: &Rc<Self>) {
        let failed = {
            let mut place = self.editor.borrow_mut();
            let Some(editor) = place.as_mut().filter(|e| e.waits()) else { return };
            let before = editor.clone();
            let mut failed = None;
            editor.commit(&mut |text, hash| {
                self.files.write(text, hash).unwrap_or_else(|error| {
                    failed = Some(error);
                    crate::md::flush::Answer::Written { hash: hash.to_owned() }
                })
            });
            if failed.is_some() {
                *editor = before;
            }
            failed
        };
        self.save_error.set(failed.clone());
        self.version.update(|v| *v += 1);
        if failed.is_some() {
            self.write_later();
        }
    }

    pub fn set_mode(self: &Rc<Self>, mode: Mode) {
        // What was a suggestion must not become an edit, or the other way around.
        self.write();
        self.change(|e| e.set_mode(mode));
    }
    pub fn focus_page(&self) {
        self.wanted.update(|n| *n += 1);
    }
    /// Asks for a picture and puts it where the caret is.
    pub fn add_image(self: &Rc<Self>) {
        let Some(life) = self.life.borrow().clone() else { return };
        let this = self.clone();
        life.spawn(async move {
            if let Some(path) = this.files.pick_image().await {
                this.change(|e| e.insert_image(&path));
            }
            this.focus_page();
        });
    }
}

/// Now, as `2026-12-01T09:30:00Z`.
fn now() -> String {
    let seconds = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    let (year, month, day) = date(days);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z", rest / 3600, rest / 60 % 60, rest % 60)
}
/// From days since 1970, in years that start in March, whose leap day is their last.
fn date(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + u64::from(month <= 2), month, doy - (153 * mp + 2) / 5 + 1)
}

#[cfg(test)]
mod tests {
    use super::date;

    #[test]
    fn dates() {
        assert_eq!(date(0), (1970, 1, 1));
        assert_eq!(date(19_782), (2024, 2, 29));
        assert_eq!(date(20_788), (2026, 12, 1));
    }
}

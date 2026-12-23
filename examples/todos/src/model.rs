use std::cell::Cell;

use earkeep_framework::prelude::*;

use crate::{
    storage::{Saved, Storage},
    theme::token,
};

pub struct Todo {
    pub id: u32,
    pub title: Value<String>,
    pub notes: Value<String>,
    pub done: Value<bool>,
}

impl Todo {
    pub fn new(id: u32, saved: Saved) -> Rc<Self> {
        Rc::new(Self {
            id,
            title: Value::new(saved.title),
            notes: Value::new(saved.notes),
            done: Value::new(saved.done),
        })
    }
    /// For stories and tests.
    pub fn titled(id: u32, title: &str, done: bool) -> Rc<Self> {
        Self::new(id, Saved { title: title.into(), done, notes: String::new() })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Filter {
    #[default]
    All,
    Open,
    Done,
}
impl Filter {
    pub const EACH: [Filter; 3] = [Filter::All, Filter::Open, Filter::Done];

    pub fn title(self) -> &'static str {
        match self {
            Filter::All => "All",
            Filter::Open => "Open",
            Filter::Done => "Done",
        }
    }
    pub fn takes(self, todo: &Todo) -> bool {
        match self {
            Filter::All => true,
            Filter::Open => !todo.done.get(),
            Filter::Done => todo.done.get(),
        }
    }
}

/// All todos. Whatever changes them, the change is saved a moment later.
pub struct TodoModel {
    pub todos: List<Rc<Todo>>,
    pub filter: Value<Filter>,
    /// Whether the todos are here, and what went wrong if not.
    pub loaded: Value<Op<()>>,
    pub save_error: Value<Option<String>>,
    /// The todo whose dialog is open.
    pub editing: Value<Option<u32>>,
    next_id: Cell<u32>,
    storage: Rc<dyn Storage>,
}

const SAVE_AFTER: Duration = Duration::from_millis(400);

#[service]
impl TodoModel {
    pub fn new(storage: Rc<dyn Storage>) -> Self {
        Self {
            todos: List::default(),
            filter: Value::default(),
            loaded: Value::new(Op::Running),
            save_error: Value::default(),
            editing: Value::default(),
            next_id: Cell::new(1),
            storage,
        }
    }

    fn start(self: Rc<Self>, life: Life) {
        let all = life.clone();
        life.spawn(async move {
            match self.storage.load().await {
                Ok(saved) => {
                    let todos: Vec<_> = saved.into_iter().map(|s| Todo::new(self.new_id(), s)).collect();
                    self.todos.replace(todos);
                    self.loaded.set(Op::Done(()));
                    // Only now: what could not be read must not be overwritten.
                    self.save_changes(&all);
                }
                Err(error) => self.loaded.set(Op::Failed(error)),
            }
        });
    }

    fn save_changes(self: Rc<Self>, life: &Life) {
        let waiting = Rc::new(Cell::new(0_u32));
        let (this, all) = (self.clone(), life.clone());
        life.watch(
            move || this.to_save(),
            move |_, _| {
                // Typing changes a title many times; the last change counts.
                let turn = waiting.get() + 1;
                waiting.set(turn);
                let (this, waiting, life) = (self.clone(), waiting.clone(), all.clone());
                all.after(SAVE_AFTER, move || {
                    if waiting.get() == turn {
                        let this = this.clone();
                        life.spawn(async move { this.save_error.set(this.storage.save(this.to_save()).await.err()) });
                    }
                });
            },
        );
    }

    fn to_save(&self) -> Vec<Saved> {
        let saved = |t: &Rc<Todo>| Saved { title: t.title.get(), notes: t.notes.get(), done: t.done.get() };
        self.todos.snapshot().iter().map(saved).collect()
    }

    fn new_id(&self) -> u32 {
        self.next_id.replace(self.next_id.get() + 1)
    }

    pub fn add(&self, title: &str) {
        self.todos.push(Todo::new(self.new_id(), Saved { title: title.into(), ..Saved::default() }));
    }
    pub fn delete(&self, id: u32) {
        self.todos.retain(|t| t.id != id);
        if self.editing.get() == Some(id) {
            self.editing.set(None);
        }
    }
    pub fn clear_done(&self) {
        self.todos.retain(|t| !t.done.get());
    }
    pub fn count(&self, filter: Filter) -> usize {
        self.todos.snapshot().iter().filter(|t| filter.takes(t)).count()
    }
}

/// Light or dark, if someone chose; otherwise as the system says.
#[derive(Default)]
pub struct Appearance {
    pub dark: Value<Option<bool>>,
    system_dark: Value<bool>,
}
impl Appearance {
    /// Reading this in the app's theme makes the window follow the choice.
    pub fn theme(&self, system_dark: bool) -> Theme {
        self.system_dark.set(system_dark);
        if self.dark.get().unwrap_or(system_dark) { token::dark() } else { token::light() }
    }
    pub fn is_dark(&self) -> bool {
        self.dark.get().unwrap_or(self.system_dark.get())
    }
    pub fn toggle(&self) {
        self.dark.set(Some(!self.is_dark()));
    }
}
#[service]
impl Appearance {
    pub fn new() -> Self {
        Self::default()
    }
}

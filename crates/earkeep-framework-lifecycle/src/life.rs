use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    future::Future,
    rc::{Rc, Weak},
    time::Duration,
};

use earkeep_framework_reactive::{Effect, effect, untracked};

use crate::{clock, executor};

/// A lifetime: of a service, a connected view or a whole app.
///
/// Whoever made it calls [`Life::end`]. Dropping it ends nothing.
#[derive(Clone, Default)]
pub struct Life(Rc<Inner>);

#[derive(Default)]
struct Inner {
    ended: Cell<bool>,
    tasks: RefCell<Vec<executor::TaskId>>,
    timers: RefCell<Vec<Rc<Cell<clock::TimerId>>>>,
    effects: RefCell<Vec<Effect>>,
    /// In the order they were added.
    at_end: RefCell<BTreeMap<u64, AtEnd>>,
    next: Cell<u64>,
    /// Where the parent keeps this one, to be removed from there when it ends first.
    parent: RefCell<Option<(Weak<Inner>, u64)>>,
}

enum AtEnd {
    Child(Life),
    Call(Box<dyn FnOnce()>),
}

impl Inner {
    fn add(&self, item: AtEnd) -> u64 {
        let id = self.next.replace(self.next.get() + 1);
        self.at_end.borrow_mut().insert(id, item);
        id
    }
}

impl Life {
    pub fn new() -> Self {
        Self::default()
    }

    /// A life that ends with this one, or earlier.
    pub fn child(&self) -> Self {
        let child = Self::new();
        if self.ended() {
            child.0.ended.set(true);
        } else {
            let id = self.0.add(AtEnd::Child(child.clone()));
            *child.0.parent.borrow_mut() = Some((Rc::downgrade(&self.0), id));
        }
        child
    }

    pub fn ended(&self) -> bool {
        self.0.ended.get()
    }

    /// Runs a future on the UI thread. It is dropped, and so cancelled, when the life ends.
    pub fn spawn(&self, future: impl Future<Output = ()> + 'static) {
        if self.ended() {
            return;
        }
        let mut tasks = self.0.tasks.borrow_mut();
        tasks.retain(|id| executor::is_running(*id));
        tasks.push(executor::spawn(future));
    }

    /// Runs `f` on another thread, for work that would block the UI.
    pub fn background<T, F>(&self, f: F) -> impl Future<Output = T> + use<T, F>
    where
        T: Send + 'static,
        F: FnOnce() -> T + Send + 'static,
    {
        executor::background(f)
    }

    /// Calls `f` once, unless the life ends first.
    pub fn after(&self, delay: Duration, f: impl Fn() + 'static) {
        if !self.ended() {
            let id = clock::after(delay, f);
            self.0.timers.borrow_mut().push(Rc::new(Cell::new(id)));
        }
    }

    /// Calls `f` again and again. The first call comes after one interval.
    pub fn every(&self, interval: Duration, f: impl Fn() + 'static) {
        if self.ended() {
            return;
        }
        fn arm(interval: Duration, f: Rc<dyn Fn()>, slot: Weak<Cell<clock::TimerId>>) -> clock::TimerId {
            clock::after(interval, move || {
                // Set the next one first: `f` may end the life, which cancels it.
                if let Some(cell) = slot.upgrade() {
                    cell.set(arm(interval, f.clone(), slot.clone()));
                    f();
                }
            })
        }
        let f: Rc<dyn Fn()> = Rc::new(f);
        let slot = Rc::new(Cell::new(clock::after(Duration::MAX / 4, || ())));
        clock::cancel(slot.get());
        slot.set(arm(interval, f, Rc::downgrade(&slot)));
        self.0.timers.borrow_mut().push(slot);
    }

    /// Runs `f` now and after each change of what it read.
    pub fn effect(&self, f: impl Fn() + 'static) {
        if !self.ended() {
            let effect = untracked(|| effect(f));
            self.0.effects.borrow_mut().push(effect);
        }
    }

    /// Calls `changed(now, before)` when the result of `source` changes, not for its first one.
    pub fn watch<T: PartialEq + 'static>(&self, source: impl Fn() -> T + 'static, changed: impl Fn(&T, &T) + 'static) {
        let last: RefCell<Option<T>> = RefCell::new(None);
        self.effect(move || {
            let now = source();
            let before = last.borrow_mut().take();
            if let Some(before) = before
                && before != now
            {
                untracked(|| changed(&now, &before));
            }
            *last.borrow_mut() = Some(now);
        });
    }

    /// Calls `f` when the life ends; at once if it already has.
    pub fn on_end(&self, f: impl FnOnce() + 'static) {
        if self.ended() {
            f();
        } else {
            self.0.add(AtEnd::Call(Box::new(f)));
        }
    }

    fn stop_work(inner: &Inner) {
        let children: Vec<Life> = inner
            .at_end
            .borrow()
            .values()
            .filter_map(|item| if let AtEnd::Child(child) = item { Some(child.clone()) } else { None })
            .collect();
        children.iter().for_each(|c| Self::stop_work(&c.0));
        for task in inner.tasks.take() {
            executor::cancel(task);
        }
        for timer in inner.timers.take() {
            clock::cancel(timer.get());
        }
        drop(inner.effects.take());
    }

    /// Ends this life and those inside it. First every future, timer and effect stops (LC-5),
    /// then the `on_end` closures run, newest first (LC-6).
    pub fn end(&self) {
        if self.0.ended.replace(true) {
            return;
        }
        if let Some((parent, id)) = self.0.parent.take()
            && let Some(parent) = parent.upgrade()
        {
            parent.at_end.borrow_mut().remove(&id);
        }
        Self::stop_work(&self.0);
        loop {
            let next = self.0.at_end.borrow_mut().pop_last();
            match next {
                Some((_, AtEnd::Child(child))) => child.end(),
                Some((_, AtEnd::Call(f))) => f(),
                None => break,
            }
        }
    }
}

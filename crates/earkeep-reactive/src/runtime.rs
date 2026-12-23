use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap},
    rc::{Rc, Weak},
};

use crate::computed::Getter;

/// What a cell keeps: its readers, in the order they were created.
#[derive(Default)]
pub(crate) struct Dep {
    readers: RefCell<BTreeMap<u64, Weak<Reader>>>,
}

pub(crate) struct Reader {
    id: u64,
    deps: RefCell<Vec<Rc<Dep>>>,
    kind: ReaderKind,
}

pub(crate) enum ReaderKind {
    Effect { run: Box<dyn Fn()>, disposed: Cell<bool> },
    Getter(Weak<Getter>),
}

#[derive(Default)]
struct Runtime {
    next_id: u64,
    /// The reader now running. `None` is an `untracked` section.
    active: Vec<Option<Rc<Reader>>>,
    effects: BTreeMap<u64, Rc<Reader>>,
    stale_getters: Vec<Rc<Getter>>,
    flushing: bool,
    on_pending: Option<Rc<dyn Fn()>>,
}

thread_local! {
    static RUNTIME: RefCell<Runtime> = RefCell::default();
}

fn with<R>(f: impl FnOnce(&mut Runtime) -> R) -> R {
    RUNTIME.with(|r| f(&mut r.borrow_mut()))
}

/// Whether this thread can still react. When it ends, its variables go away in some order, and
/// what is dropped after them must not touch them.
pub fn is_alive() -> bool {
    RUNTIME.try_with(|_| ()).is_ok()
}

/// Pops the active reader even when the closure panics, so one broken view does not
/// make every later read subscribe to it.
struct Pop;
impl Drop for Pop {
    fn drop(&mut self) {
        with(|r| r.active.pop());
    }
}

impl Dep {
    /// Subscribes the running reader, if any.
    pub(crate) fn track(self: &Rc<Self>) {
        let Some(reader) = with(|r| r.active.last().cloned().flatten()) else { return };
        if self.readers.borrow_mut().insert(reader.id, Rc::downgrade(&reader)).is_none() {
            reader.deps.borrow_mut().push(self.clone());
        }
    }

    pub(crate) fn has_readers(&self) -> bool {
        !self.readers.borrow().is_empty()
    }

    /// Marks everything that depends on this as stale, now. Nothing runs before the flush, so a
    /// reader can never see one half of a change (RX-6).
    pub(crate) fn trigger(&self) {
        let readers: Vec<_> = self.readers.borrow().values().filter_map(Weak::upgrade).collect();
        for reader in readers {
            reader.tell();
        }
    }

    /// Tells the getters among the readers, which then wait to see whether their result differs.
    pub(crate) fn trigger_getters(&self) {
        let readers: Vec<_> = self.readers.borrow().values().filter_map(Weak::upgrade).collect();
        for reader in readers.iter().filter(|r| matches!(r.kind, ReaderKind::Getter(_))) {
            reader.tell();
        }
    }
}

impl Reader {
    pub(crate) fn new(kind: ReaderKind) -> Rc<Self> {
        let id = with(|r| {
            r.next_id += 1;
            r.next_id
        });
        Rc::new(Self { id, deps: RefCell::default(), kind })
    }

    fn tell(self: &Rc<Self>) {
        match &self.kind {
            ReaderKind::Getter(getter) => {
                if let Some(getter) = getter.upgrade() {
                    getter.mark_stale();
                }
            }
            ReaderKind::Effect { disposed, .. } => {
                if !disposed.get() {
                    with(|r| r.effects.insert(self.id, self.clone()));
                    announce();
                }
            }
        }
    }

    fn unsubscribe(&self) {
        for dep in self.deps.borrow_mut().drain(..) {
            dep.readers.borrow_mut().remove(&self.id);
        }
    }

    /// Runs `f` and subscribes this reader to exactly what it reads.
    pub(crate) fn track<R>(self: &Rc<Self>, f: impl FnOnce() -> R) -> R {
        self.unsubscribe();
        with(|r| r.active.push(Some(self.clone())));
        let _pop = Pop;
        f()
    }
}

pub(crate) fn queue_getter(getter: Rc<Getter>) {
    with(|r| r.stale_getters.push(getter));
    announce();
}

fn announce() {
    let hook = with(|r| (!r.flushing).then(|| r.on_pending.clone()).flatten());
    if let Some(hook) = hook {
        hook();
    }
}

/// Runs `f` without subscribing the reader around it.
pub fn untracked<R>(f: impl FnOnce() -> R) -> R {
    with(|r| r.active.push(None));
    let _pop = Pop;
    f()
}

/// Called when work is queued outside a flush, so a host can schedule one.
pub fn on_pending(hook: impl Fn() + 'static) {
    with(|r| r.on_pending = Some(Rc::new(hook)));
}

/// Whether a [`flush`] would do anything.
pub fn is_pending() -> bool {
    with(|r| !r.effects.is_empty() || !r.stale_getters.is_empty())
}

/// How often one effect may run in one flush before it is taken for a loop.
const LOOP_LIMIT: u32 = 200;

/// Settles stale getters, then runs the effects whose sources changed, oldest first, until
/// nothing is left. A parent is older than what it created, so it runs before its children and
/// can still dispose of them.
pub fn flush() {
    if with(|r| std::mem::replace(&mut r.flushing, true)) {
        return;
    }
    struct Done;
    impl Drop for Done {
        fn drop(&mut self) {
            with(|r| r.flushing = false);
        }
    }
    let _done = Done;
    let mut runs: HashMap<u64, u32> = HashMap::new();
    loop {
        let getters = with(|r| std::mem::take(&mut r.stale_getters));
        if !getters.is_empty() {
            for getter in getters {
                getter.settle();
            }
            continue;
        }
        let Some(reader) = with(|r| r.effects.pop_first().map(|(_, e)| e)) else { break };
        let ReaderKind::Effect { run, disposed } = &reader.kind else { continue };
        if disposed.get() {
            continue;
        }
        let count = runs.entry(reader.id).or_default();
        *count += 1;
        assert!(*count <= LOOP_LIMIT, "an effect keeps triggering itself: it writes a value that it also reads");
        reader.track(run);
    }
    crate::computed::sweep();
}

/// Keeps an effect running. Dropping it stops the effect.
#[must_use = "the effect stops when this is dropped"]
pub struct Effect(Rc<Reader>);

impl Drop for Effect {
    fn drop(&mut self) {
        if let ReaderKind::Effect { disposed, .. } = &self.0.kind {
            disposed.set(true);
        }
        self.0.unsubscribe();
    }
}

/// Runs `f` now, and again after anything it read has changed.
pub fn effect(f: impl Fn() + 'static) -> Effect {
    let reader = Reader::new(ReaderKind::Effect { run: Box::new(f), disposed: Cell::new(false) });
    if let ReaderKind::Effect { run, .. } = &reader.kind {
        reader.track(run);
    }
    Effect(reader)
}

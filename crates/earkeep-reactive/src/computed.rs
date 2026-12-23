use std::{
    any::{Any, TypeId},
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

use crate::runtime::{Dep, Reader, ReaderKind, queue_getter};

/// One cached getter of one instance.
pub(crate) struct Getter {
    reader: RefCell<Option<Rc<Reader>>>,
    dep: Rc<Dep>,
    stale: Cell<bool>,
    queued: Cell<bool>,
    value: RefCell<Option<Rc<dyn Any>>>,
    /// The result the readers were last told about. Comparing with this and not with `value`
    /// matters when another getter reads this one before it settles.
    announced: RefCell<Option<Rc<dyn Any>>>,
    compute: Box<dyn Fn() -> Option<Rc<dyn Any>>>,
    same: fn(&dyn Any, &dyn Any) -> bool,
}

impl Getter {
    pub(crate) fn mark_stale(self: &Rc<Self>) {
        if self.stale.replace(true) || !self.dep.has_readers() {
            return;
        }
        if !self.queued.replace(true) {
            queue_getter(self.clone());
        }
        self.dep.trigger_getters();
    }

    fn read(&self) -> Option<Rc<dyn Any>> {
        self.dep.track();
        if self.stale.get() {
            let reader = self.reader.borrow().clone()?;
            let value = reader.track(|| (self.compute)())?;
            *self.value.borrow_mut() = Some(value.clone());
            self.stale.set(false);
            self.announced.borrow_mut().get_or_insert(value);
        }
        self.value.borrow().clone()
    }

    pub(crate) fn settle(&self) {
        self.queued.set(false);
        if !self.dep.has_readers() {
            return;
        }
        let Some(new) = crate::untracked(|| self.read()) else { return };
        let old = self.announced.replace(Some(new.clone()));
        if old.is_none_or(|old| !(self.same)(&*old, &*new)) {
            self.dep.trigger();
        }
    }
}

struct Instance {
    this: Rc<dyn Any>,
    alive: Box<dyn Fn() -> bool>,
    getters: HashMap<TypeId, Rc<Getter>>,
}

#[derive(Default)]
struct Instances {
    map: HashMap<(TypeId, usize), Instance>,
    sweep_at: usize,
}

thread_local! {
    static INSTANCES: RefCell<Instances> = RefCell::default();
}

/// `Rc::new`, which also remembers the instance so that its `#[computed]` getters can cache.
pub fn share<T: 'static>(value: T) -> Rc<T> {
    let shared = Rc::new(value);
    let weak = Rc::downgrade(&shared);
    let key = (TypeId::of::<T>(), Rc::as_ptr(&shared) as usize);
    let alive = {
        let weak = weak.clone();
        Box::new(move || weak.strong_count() > 0)
    };
    // Replaces what a dropped instance at the same address may have left.
    let old = INSTANCES
        .with(|i| i.borrow_mut().map.insert(key, Instance { this: Rc::new(weak), alive, getters: HashMap::new() }));
    drop(old);
    shared
}

/// What `#[computed]` expands to: `f(this)`, kept until something it read changes.
///
/// An instance that was not [`share`]d gets the right answer, worked out each time.
pub fn computed<S, T, F>(this: &S, f: F) -> T
where
    S: 'static,
    T: Clone + PartialEq + 'static,
    F: Fn(&S) -> T + Copy + 'static,
{
    let key = (TypeId::of::<S>(), this as *const S as usize);
    let found = INSTANCES.with(|i| {
        let instances = i.borrow();
        let instance = instances.map.get(&key)?;
        Some((instance.this.clone(), instance.getters.get(&TypeId::of::<F>()).cloned()))
    });
    let Some((weak, getter)) = found else { return f(this) };
    let getter = getter.unwrap_or_else(|| {
        let weak: Weak<S> = weak.downcast_ref::<Weak<S>>().expect("keyed by type").clone();
        let getter = Rc::new(Getter {
            reader: RefCell::default(),
            dep: Rc::default(),
            stale: Cell::new(true),
            queued: Cell::new(false),
            value: RefCell::default(),
            announced: RefCell::default(),
            compute: Box::new(move || weak.upgrade().map(|this| Rc::new(f(&this)) as Rc<dyn Any>)),
            same: |a, b| a.downcast_ref::<T>() == b.downcast_ref::<T>(),
        });
        *getter.reader.borrow_mut() = Some(Reader::new(ReaderKind::Getter(Rc::downgrade(&getter))));
        INSTANCES.with(|i| {
            if let Some(instance) = i.borrow_mut().map.get_mut(&key) {
                instance.getters.insert(TypeId::of::<F>(), getter.clone());
            }
        });
        getter
    });
    match getter.read() {
        Some(value) => value.downcast_ref::<T>().expect("keyed by function").clone(),
        // The instance is being dropped.
        None => f(this),
    }
}

/// Forgets instances that are gone. Runs after a flush, once enough have gathered.
pub(crate) fn sweep() {
    let dead: Vec<_> = INSTANCES.with(|i| {
        let mut instances = i.borrow_mut();
        if instances.map.len() < instances.sweep_at.max(64) {
            return Vec::new();
        }
        let keys: Vec<_> = instances.map.iter().filter(|(_, i)| !(i.alive)()).map(|(k, _)| *k).collect();
        let dead = keys.iter().filter_map(|k| instances.map.remove(k)).collect();
        instances.sweep_at = instances.map.len() * 2;
        dead
    });
    drop(dead);
}

/// How many getters of living instances are cached. For tests.
pub fn live_getters() -> usize {
    INSTANCES.with(|i| i.borrow().map.values().filter(|i| (i.alive)()).map(|i| i.getters.len()).sum())
}

use std::{
    any::{Any, TypeId, type_name},
    cell::RefCell,
    collections::HashMap,
    rc::{Rc, Weak},
};

use earkeep_framework_lifecycle::Life;
use earkeep_framework_reactive::{share, untracked};

use crate::{Build, Container, PropSet, Props, Service};

type Make = Rc<dyn Fn(&Rc<Store>, Option<&Rc<dyn Any>>, &Life) -> Rc<dyn Any>>;

struct Entry {
    name: &'static str,
    per_view: bool,
    make: Make,
}

/// What a container provides, by type.
#[derive(Default)]
pub struct Entries(HashMap<TypeId, Entry>);

impl Entries {
    fn put<T: ?Sized + 'static>(&mut self, per_view: bool, make: Make) {
        self.0.insert(TypeId::of::<T>(), Entry { name: type_name::<T>(), per_view, make });
    }

    /// Provides `S` as itself.
    pub fn service<S: Service>(&mut self)
    where
        S::Props: Scope,
    {
        self.put::<S>(S::Props::PER_VIEW, Rc::new(|store, props, life| Rc::new(create::<S>(store, props, life))));
    }

    /// Provides `S` under the trait `T`; `cast` is `|s| s`. A shared service is one instance
    /// under both names.
    pub fn alias<S: Service, T: ?Sized + 'static>(&mut self, cast: fn(Rc<S>) -> Rc<T>)
    where
        S::Props: Scope,
    {
        self.put::<T>(
            S::Props::PER_VIEW,
            Rc::new(move |store, props, life| {
                let service = if S::Props::PER_VIEW { create::<S>(store, props, life) } else { store.get::<S>() };
                Rc::new(cast(service))
            }),
        );
    }

    /// Provides an instance made elsewhere.
    pub fn value<T: ?Sized + 'static>(&mut self, value: Rc<T>) {
        self.put::<T>(false, Rc::new(move |_, _, _| Rc::new(value.clone())));
    }

    /// Provides one instance per view, made from its props. For stories and tests.
    pub fn per_view<T: ?Sized + 'static, P: PropSet>(&mut self, make: impl Fn(Props<P>) -> Rc<T> + 'static) {
        self.put::<T>(true, Rc::new(move |_, props, _| Rc::new(make(downcast_props::<P>(props, type_name::<T>())))));
    }
}

/// Whether [`Service::Props`] means one instance per view.
pub trait Scope {
    const PER_VIEW: bool;
}
impl Scope for crate::Shared {
    const PER_VIEW: bool = false;
}
impl<P> Scope for crate::PerView<P> {
    const PER_VIEW: bool = true;
}

pub(crate) fn downcast_props<P: PropSet>(props: Option<&Rc<dyn Any>>, wanted_by: &str) -> Props<P> {
    let props = props.unwrap_or_else(|| {
        panic!("`{wanted_by}` is built from a view's props, so only a view or a `Factory` can ask for it")
    });
    props.downcast_ref::<Props<P>>().cloned().unwrap_or_else(|| {
        panic!("`{wanted_by}` is built from `{}`, which are not the props of the view that asked", type_name::<P>())
    })
}

pub(crate) fn create<S: Service>(store: &Rc<Store>, props: Option<&Rc<dyn Any>>, life: &Life) -> Rc<S> {
    let service = share(S::build(&Build { store, props, service: type_name::<S>() }));
    service.clone().start(life.child());
    service
}

/// The running side of a container: its instances, and the way up.
pub struct Store {
    name: &'static str,
    parent: Option<Rc<Store>>,
    entries: HashMap<TypeId, Entry>,
    built: RefCell<HashMap<TypeId, Rc<dyn Any>>>,
    building: RefCell<Vec<&'static str>>,
    below: RefCell<Vec<Weak<Store>>>,
    life: Life,
}

impl Store {
    fn new(name: &'static str, parent: Option<Rc<Store>>, life: Life, fill: impl FnOnce(&mut Entries)) -> Rc<Self> {
        let mut entries = Entries::default();
        fill(&mut entries);
        Rc::new(Self {
            name,
            parent,
            entries: entries.0,
            built: RefCell::default(),
            building: RefCell::default(),
            below: RefCell::default(),
            life,
        })
    }

    pub fn root(name: &'static str, fill: impl FnOnce(&mut Entries)) -> Rc<Self> {
        Self::new(name, None, Life::new(), fill)
    }

    /// A store below this one. It ends with `life`.
    pub fn child(self: &Rc<Self>, name: &'static str, life: Life, fill: impl FnOnce(&mut Entries)) -> Rc<Self> {
        let child = Self::new(name, Some(self.clone()), life, fill);
        let mut below = self.below.borrow_mut();
        below.retain(|s| s.strong_count() > 0);
        below.push(Rc::downgrade(&child));
        drop(below);
        child
    }

    pub fn open<C: Container>(self: &Rc<Self>, life: Life) -> Rc<Self> {
        self.child(type_name::<C>(), life, C::entries)
    }

    pub fn life(&self) -> &Life {
        &self.life
    }

    /// Ends every service, newest first.
    pub fn end(&self) {
        self.life.end();
        drop(self.built.take());
    }

    /// The shared `T`, built on first use in the nearest store that provides it (DI-10).
    pub fn get<T: ?Sized + 'static>(self: &Rc<Self>) -> Rc<T> {
        self.find(None, &self.life)
    }

    /// The shared `T` that a view further down is using, for tests. A service never gets at what
    /// is below it.
    pub fn in_use<T: ?Sized + 'static>(&self) -> Option<Rc<T>> {
        let own = self.built.borrow().get(&TypeId::of::<T>()).and_then(|any| any.downcast_ref::<Rc<T>>().cloned());
        own.or_else(|| self.below.borrow().iter().filter_map(Weak::upgrade).find_map(|s| s.in_use()))
    }

    /// The `T` for a view: the shared one, or a new one made from the view's props.
    pub fn get_for_view<T: ?Sized + 'static, P: PropSet>(self: &Rc<Self>, props: &Props<P>, life: &Life) -> Rc<T> {
        let props: Rc<dyn Any> = Rc::new(props.clone());
        self.find(Some(&props), life)
    }

    fn find<T: ?Sized + 'static>(self: &Rc<Self>, props: Option<&Rc<dyn Any>>, life: &Life) -> Rc<T> {
        let key = TypeId::of::<T>();
        let cast = |any: &Rc<dyn Any>| any.downcast_ref::<Rc<T>>().expect("keyed by type").clone();
        let mut store = self;
        let entry = loop {
            if let Some(built) = store.built.borrow().get(&key) {
                return cast(built);
            }
            if let Some(entry) = store.entries.get(&key) {
                break entry;
            }
            store = store.parent.as_ref().unwrap_or_else(|| {
                panic!("`{}` is not provided to `{}` or anything above it", type_name::<T>(), self.name)
            });
        };
        // DI-7: a circle would otherwise overflow the stack.
        if !entry.per_view && store.building.borrow().contains(&entry.name) {
            let mut chain = store.building.borrow().clone();
            chain.push(entry.name);
            panic!("services depend on each other in a circle: {}", chain.join(" -> "));
        }
        store.building.borrow_mut().push(entry.name);
        let life = if entry.per_view { life } else { &store.life };
        let made = untracked(|| (entry.make)(store, props, life));
        store.building.borrow_mut().pop();
        let service = cast(&made);
        if !entry.per_view {
            store.built.borrow_mut().insert(key, made);
        }
        service
    }
}

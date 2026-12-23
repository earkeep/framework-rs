use std::{
    any::{Any, TypeId, type_name},
    rc::Rc,
};

use earkeep_framework_container::{Entries, PropSet, Props, Store};
use earkeep_framework_lifecycle::Life;
use earkeep_framework_reactive::untracked;

use crate::{
    Template, dynamic,
    mount::{Cx, Host, Part},
};

/// A part of the interface, drawn from a ViewModel.
///
/// Write it with `#[view]`, which adds the members left out here and checks that everything the
/// view and its children need is provided. The struct's own fields are for what only the view
/// cares about, such as whether a menu is open.
pub trait View: Default + 'static {
    /// The ViewModel's trait, `dyn TodoListViewModel`, or `()` for none.
    type Vm: ?Sized + 'static;
    type Props: PropSet;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>, props: Props<Self::Props>) -> Template;

    /// Called once the elements exist. What it starts on `life` ends with the view.
    fn connected(self: Rc<Self>, _vm: Rc<Self::Vm>, _life: Life) {}

    /// Opens the view's own container.
    #[doc(hidden)]
    fn open(store: &Rc<Store>, _life: &Life) -> Rc<Store> {
        store.clone()
    }
}

/// Something a view tells its parent: the prop `on_remove: Callback` is `on:remove={…}` there.
pub struct Callback<T = ()>(Option<Rc<dyn Fn(T)>>);
impl<T: 'static> Callback<T> {
    pub fn new<R>(f: impl Fn(T) -> R + 'static) -> Self {
        Self(Some(Rc::new(move |value| drop(f(value)))))
    }
    pub fn call(&self, value: T) {
        if let Some(f) = &self.0 {
            f(value);
        }
    }
}
impl<T> Callback<T> {
    /// Whether anyone listens.
    pub fn is_set(&self) -> bool {
        self.0.is_some()
    }
}
impl<T> Default for Callback<T> {
    fn default() -> Self {
        Self(None)
    }
}
impl<T> Clone for Callback<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> PartialEq for Callback<T> {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        }
    }
}

type Fill = Rc<dyn Fn(&mut Entries)>;

/// Draws the view `V`.
pub fn component<V: View>(props: V::Props) -> Template {
    Template::View(Box::new(ViewNode::<V> { props, fill: None }))
}

/// Draws the view `V` with other services than the ones around it. For stories and tests.
pub fn scoped<V: View>(props: V::Props, fill: impl Fn(&mut Entries) + 'static) -> Template {
    Template::View(Box::new(ViewNode::<V> { props, fill: Some(Rc::new(fill)) }))
}

struct ViewNode<V: View> {
    props: V::Props,
    fill: Option<Fill>,
}

pub trait AnyView {
    fn mount(self: Box<Self>, cx: &Cx, host: &Rc<Host>) -> Box<dyn MountedView>;
    fn into_any(self: Box<Self>) -> Box<dyn Any>;
    fn type_id(&self) -> TypeId;
}

pub trait MountedView {
    fn type_id(&self) -> TypeId;
    /// Hands new props to the view that is there.
    fn update(&self, new: Box<dyn AnyView>);
    fn content(&self) -> &Rc<Part>;
    fn end(&self);
}

struct Drawn<V: View> {
    props: Props<V::Props>,
    part: Rc<Part>,
    life: Life,
}

/// `Rc<()>` as `Rc<V::Vm>`, if they are the same.
fn no_vm<T: ?Sized + 'static>() -> Option<Rc<T>> {
    (&Rc::new(()) as &dyn Any).downcast_ref::<Rc<T>>().cloned()
}

impl<V: View> AnyView for ViewNode<V> {
    fn mount(self: Box<Self>, cx: &Cx, host: &Rc<Host>) -> Box<dyn MountedView> {
        let life = cx.life.child();
        let mut store = cx.store.clone();
        if let Some(fill) = self.fill {
            store = store.child("story", life.child(), |entries| fill(entries));
        }
        let store = V::open(&store, &life);
        let props = Props::new(self.props);
        let vm: Rc<V::Vm> = no_vm().unwrap_or_else(|| store.get_for_view(&props, &life));
        let view = Rc::new(V::default());
        let render = {
            let (view, vm, props) = (view.clone(), vm.clone(), props.clone());
            move || view.clone().render(vm.clone(), props.clone())
        };
        let cx = Cx { store, life: life.clone(), view: type_name::<V>(), ..cx.clone() };
        let Template::Dynamic(render) = dynamic(render) else { unreachable!() };
        let part = Part::mount(&cx, host, render);
        untracked(|| view.connected(vm, life.child()));
        Box::new(Drawn::<V> { props, part, life })
    }
    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
    fn type_id(&self) -> TypeId {
        TypeId::of::<V>()
    }
}

impl<V: View> MountedView for Drawn<V> {
    fn type_id(&self) -> TypeId {
        TypeId::of::<V>()
    }
    fn update(&self, new: Box<dyn AnyView>) {
        if let Ok(new) = new.into_any().downcast::<ViewNode<V>>() {
            self.props.write(new.props);
        }
    }
    fn content(&self) -> &Rc<Part> {
        &self.part
    }
    fn end(&self) {
        self.life.end();
    }
}

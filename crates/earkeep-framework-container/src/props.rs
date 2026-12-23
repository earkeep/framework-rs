use std::{ops::Deref, rc::Rc};

use earkeep_framework_reactive::Value;

/// The props of a view. Written by `#[derive(Props)]`.
pub trait PropSet: 'static {
    /// The same fields, each a [`Prop`].
    type Cells: 'static;
    fn into_cells(self) -> Self::Cells;
    /// Writes the fields that differ.
    fn write(self, cells: &Self::Cells);
    /// Takes the props one by one, and can only be finished with those that are required.
    #[doc(hidden)]
    type Builder: Default;
}

/// The builder of a view without props.
#[doc(hidden)]
#[derive(Default)]
pub struct NoProps;
impl NoProps {
    pub fn build(self) {}
}

#[doc(hidden)]
#[diagnostic::on_unimplemented(message = "this view needs the prop `{Self}`", label = "`{Self}` is missing here")]
pub trait Given {}
/// A required prop that is there.
#[doc(hidden)]
pub struct Yes;
impl Given for Yes {}

impl PropSet for () {
    type Cells = ();
    type Builder = NoProps;
    fn into_cells(self) {}
    fn write(self, _: &()) {}
}

/// One prop. Reading it subscribes, as with a [`Value`], but only the parent writes it.
pub struct Prop<T>(Value<T>);

impl<T: Clone> Prop<T> {
    pub fn new(value: T) -> Self {
        Self(Value::new(value))
    }
    pub fn get(&self) -> T {
        self.0.get()
    }
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        self.0.with(f)
    }
    #[doc(hidden)]
    pub fn put(&self, value: T) {
        self.0.put(value);
    }
}

/// A view's props, live: `props.todo.get()`. A service that takes them in its constructor is
/// built once per view.
pub struct Props<P: PropSet>(Rc<P::Cells>);

impl<P: PropSet> Props<P> {
    pub fn new(props: P) -> Self {
        Self(Rc::new(props.into_cells()))
    }
    pub fn write(&self, props: P) {
        props.write(&self.0);
    }
}
impl<P: PropSet> Clone for Props<P> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<P: PropSet> Deref for Props<P> {
    type Target = P::Cells;
    fn deref(&self) -> &P::Cells {
        &self.0
    }
}

/// Decides whether a prop changed, by the best means its type has: the same `Rc`, then equality,
/// and otherwise it counts as changed. Picked by auto-ref, so there is nothing to implement.
#[doc(hidden)]
pub mod same {
    use std::rc::Rc;
    pub struct Same<'a, T>(pub &'a T, pub &'a T);
    pub trait ByPointer {
        fn same(&self) -> bool;
    }
    impl<T: ?Sized> ByPointer for &&Same<'_, Rc<T>> {
        fn same(&self) -> bool {
            Rc::ptr_eq(self.0, self.1)
        }
    }
    pub trait ByValue {
        fn same(&self) -> bool;
    }
    impl<T: PartialEq> ByValue for &Same<'_, T> {
        fn same(&self) -> bool {
            self.0 == self.1
        }
    }
    pub trait Never {
        fn same(&self) -> bool;
    }
    impl<T> Never for Same<'_, T> {
        fn same(&self) -> bool {
            false
        }
    }
}

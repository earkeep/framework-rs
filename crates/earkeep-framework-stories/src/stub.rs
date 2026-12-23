use std::{
    cell::{Ref, RefCell},
    rc::Rc,
};

use earkeep_framework_reactive::Value;

/// A stub of the ViewModel `T`. Written by `#[view_model]`.
#[diagnostic::on_unimplemented(message = "`{Self}` is not a stub of this view's ViewModel, `{T}`")]
pub trait StubOf<T: ?Sized>: 'static {
    fn into_vm(self: Rc<Self>) -> Rc<T>;
}

/// The answer of a stub's getter. It can change while a story runs.
pub struct Given<T> {
    value: Value<Option<T>>,
    place: &'static str,
}
impl<T: Clone + 'static> Given<T> {
    pub fn get(&self) -> T {
        self.value.get().unwrap_or_else(|| panic!("the story does not say what `{}` is", self.place))
    }
}
impl<T: Clone + PartialEq + 'static> Given<T> {
    pub fn set(&self, value: T) {
        self.value.set(Some(value));
    }
}
impl<T> From<T> for Given<T> {
    fn from(value: T) -> Self {
        Self { value: Value::new(Some(value)), place: "" }
    }
}
impl From<&str> for Given<String> {
    fn from(value: &str) -> Self {
        value.to_owned().into()
    }
}

/// The default of a getter: its type's, if there is one, and otherwise nothing yet. Picked by
/// auto-ref, because types without a default are fine as long as a story sets them.
#[doc(hidden)]
pub mod given {
    use std::marker::PhantomData;

    use super::{Given, Value};

    pub struct Of<T>(pub PhantomData<T>);
    pub trait Default<T> {
        fn make(&self, place: &'static str) -> Given<T>;
    }
    impl<T: std::default::Default> Default<T> for &Of<T> {
        fn make(&self, place: &'static str) -> Given<T> {
            Given { value: Value::new(Some(T::default())), place }
        }
    }
    pub trait Unset<T> {
        fn make(&self, place: &'static str) -> Given<T>;
    }
    impl<T> Unset<T> for Of<T> {
        fn make(&self, place: &'static str) -> Given<T> {
            Given { value: Value::new(None), place }
        }
    }
}

/// A stub's method: it does nothing but remember its calls.
pub struct Command<A = ()>(RefCell<Vec<A>>);
impl<A> Default for Command<A> {
    fn default() -> Self {
        Self(RefCell::default())
    }
}
impl<A> Command<A> {
    #[doc(hidden)]
    pub fn call(&self, args: A) {
        self.0.borrow_mut().push(args);
    }
    pub fn calls(&self) -> usize {
        self.0.borrow().len()
    }
    /// What each call got.
    pub fn args(&self) -> Ref<'_, Vec<A>> {
        self.0.borrow()
    }
}

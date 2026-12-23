//! Dependency injection that the compiler checks.
//!
//! A container is a type that implements [`Has<T>`] for everything it provides or takes from
//! above. A view carries the bound [`MountIn<S>`], a service [`BuildIn<S>`], and a container
//! [`OpensIn<S>`], each saying what `S` must have. These traits exist only for checking. At run
//! time a [`Store`] finds services by type, walking up; since every step was checked against the
//! one above it, the walk finds an answer.

mod inject;
mod props;
mod store;

pub use inject::{Build, Factory, Inject, InjectIn, Lazy, Owned};
pub use props::{Given, NoProps, Yes, same};
pub use props::{Prop, PropSet, Props};
pub use store::{Entries, Store};

use std::{marker::PhantomData, rc::Rc};

use earkeep_framework_lifecycle::Life;

/// `Self` can hand out a `T`.
#[diagnostic::on_unimplemented(
    message = "`{T}` is not provided to `{Self}`",
    label = "needed here, and nothing on this path provides it",
    note = "add it to `needs(...)` of the view, or to `needs` or `provides` of its container"
)]
pub trait Has<T: ?Sized> {
    /// [`Shared`], or [`PerView<P>`] when each view gets its own, built from its props.
    type Props;
}

/// One instance per container instance.
pub struct Shared;
/// One instance per view that asks, built from the view's props `P`.
pub struct PerView<P>(PhantomData<P>);
/// Not known here: checked where the container is.
pub struct AnyProps;

#[diagnostic::on_unimplemented(
    message = "this ViewModel is built from other props than the view has: `{Self}`, but the view's props are `{P}`"
)]
pub trait Fits<P> {}
impl<P> Fits<P> for Shared {}
impl<P> Fits<P> for PerView<P> {}
impl<P> Fits<P> for AnyProps {}

/// A view that can be drawn inside the scope `S`. Written by `#[view]`.
pub trait MountIn<S> {}
/// A service that can be built inside the container `S`. Written by `#[service]`.
pub trait BuildIn<S> {}
/// A container whose needs the scope `S` meets. Written by `container!`.
pub trait OpensIn<S> {}

pub const fn assert_mounts<V: MountIn<S>, S>() {}
pub const fn assert_builds<V: BuildIn<S>, S>() {}

/// Something a container can build. Written by `#[service]`.
pub trait Service: Sized + 'static {
    /// [`Shared`] or [`PerView<P>`].
    type Props;
    fn build(cx: &Build) -> Self;
    /// Called once it is built, after the services it depends on have started (LC-1).
    fn start(self: Rc<Self>, _life: Life) {}
}

/// Written by `container!`.
pub trait Container: 'static {
    fn entries(entries: &mut Entries);
}

/// What the app gets from outside. Written by `#[derive(Boundary)]`.
pub trait Boundary: 'static {
    fn into_store(self) -> Rc<Store>;
}

/// An app that needs nothing from outside.
impl Boundary for () {
    fn into_store(self) -> Rc<Store> {
        Store::root("app", |_| ())
    }
}

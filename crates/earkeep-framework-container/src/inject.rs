use std::{
    any::Any,
    marker::PhantomData,
    ops::Deref,
    rc::{Rc, Weak},
};

use earkeep_framework_lifecycle::Life;

use crate::{
    BuildIn, Has, PerView, PropSet, Props, Service, Shared, Store,
    store::{create, downcast_props},
};

/// What a constructor is built from.
pub struct Build<'a> {
    pub(crate) store: &'a Rc<Store>,
    pub(crate) props: Option<&'a Rc<dyn Any>>,
    pub(crate) service: &'static str,
}

/// A type a constructor may ask for: `Rc<T>`, `Lazy<T>`, `Factory<T, P>` or `Props<P>`.
pub trait Inject {
    fn inject(cx: &Build) -> Self;
}
/// The same, checked against the container `S`.
pub trait InjectIn<S>: Inject {}

impl<T: ?Sized + 'static> Inject for Rc<T> {
    fn inject(cx: &Build) -> Self {
        cx.store.get()
    }
}
impl<T: ?Sized + 'static, S: Has<T, Props = Shared>> InjectIn<S> for Rc<T> {}

impl<P: PropSet> Inject for Props<P> {
    fn inject(cx: &Build) -> Self {
        downcast_props(cx.props, cx.service)
    }
}
impl<P: PropSet, S> InjectIn<S> for Props<P> {}

/// A service looked up when first used. It also breaks a circle between two services.
pub struct Lazy<T: ?Sized>(Weak<Store>, PhantomData<Rc<T>>);

impl<T: ?Sized + 'static> Lazy<T> {
    pub fn get(&self) -> Rc<T> {
        self.0.upgrade().expect("the container has ended").get()
    }
}
impl<T: ?Sized> Clone for Lazy<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}
impl<T: ?Sized + 'static> Inject for Lazy<T> {
    fn inject(cx: &Build) -> Self {
        Self(Rc::downgrade(cx.store), PhantomData)
    }
}
impl<T: ?Sized + 'static, S: Has<T, Props = Shared>> InjectIn<S> for Lazy<T> {}

/// Makes services that need a value known only later, such as one per open document.
pub struct Factory<T, P: PropSet>(Weak<Store>, PhantomData<(Rc<T>, P)>);

impl<T: Service<Props = PerView<P>>, P: PropSet> Factory<T, P> {
    /// The result ends when it is dropped, or with the container that made the factory.
    pub fn create(&self, props: P) -> Owned<T> {
        let store = self.0.upgrade().expect("the container has ended");
        let life = store.life().child();
        let props: Rc<dyn Any> = Rc::new(Props::new(props));
        Owned(Rc::new(OwnedInner { service: create::<T>(&store, Some(&props), &life), life }))
    }
}
impl<T, P: PropSet> Clone for Factory<T, P> {
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}
impl<T: Service, P: PropSet> Inject for Factory<T, P> {
    fn inject(cx: &Build) -> Self {
        Self(Rc::downgrade(cx.store), PhantomData)
    }
}
impl<T: Service<Props = PerView<P>> + BuildIn<S>, P: PropSet, S> InjectIn<S> for Factory<T, P> {}

/// A service with an owner. When the last clone is dropped, the service ends.
pub struct Owned<T>(Rc<OwnedInner<T>>);
struct OwnedInner<T> {
    service: Rc<T>,
    life: Life,
}
impl<T> Drop for OwnedInner<T> {
    fn drop(&mut self) {
        self.life.end();
    }
}
impl<T> Clone for Owned<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> PartialEq for Owned<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
impl<T> Deref for Owned<T> {
    type Target = Rc<T>;
    fn deref(&self) -> &Rc<T> {
        &self.0.service
    }
}

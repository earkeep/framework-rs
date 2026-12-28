use std::{
    any::Any,
    hash::{DefaultHasher, Hash, Hasher},
    rc::Rc,
};

use earkeep_framework_style::Str;

use crate::{El, view::AnyView};

/// What to draw. A description: nothing exists until it is mounted.
#[derive(Default)]
pub enum Template {
    #[default]
    Empty,
    Text(Str),
    Element(Box<El>),
    Fragment(Vec<Template>),
    /// Runs again on its own when what it read changes.
    Dynamic(Rc<dyn Fn() -> Template>),
    /// Items that keep what they have, wherever they move.
    Keyed(Vec<(Key, Template)>),
    #[doc(hidden)]
    View(Box<dyn AnyView>),
}

/// Tells the items of a [`repeat`] apart.
#[derive(Clone)]
pub struct Key {
    hash: u64,
    value: Rc<dyn DynKey>,
}
trait DynKey: Any {
    fn same(&self, other: &dyn DynKey) -> bool;
}
impl<K: Eq + 'static> DynKey for K {
    fn same(&self, other: &dyn DynKey) -> bool {
        (other as &dyn Any).downcast_ref::<K>() == Some(self)
    }
}
impl Key {
    pub fn new<K: Hash + Eq + 'static>(key: K) -> Self {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        Self { hash: hasher.finish(), value: Rc::new(key) }
    }
}
impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash && self.value.same(&*other.value)
    }
}
impl Eq for Key {}
impl Hash for Key {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.hash.hash(state);
    }
}

/// One template per item. An item with the same key as before keeps its elements and state.
pub fn repeat<T, K, R>(
    items: impl IntoIterator<Item = T>,
    key: impl Fn(&T) -> K,
    item: impl Fn(T) -> R + 'static,
) -> Template
where
    T: Clone + 'static,
    K: Hash + Eq + 'static,
    R: IntoTemplate,
{
    let item = Rc::new(item);
    let row = |value: T| {
        let (key, item) = (Key::new(key(&value)), item.clone());
        (key, dynamic(move || item(value.clone())))
    };
    Template::Keyed(items.into_iter().map(row).collect())
}

pub fn dynamic<R: IntoTemplate>(f: impl Fn() -> R + 'static) -> Template {
    Template::Dynamic(Rc::new(move || f().into_template()))
}

pub fn fragment(parts: impl IntoIterator<Item = Template>) -> Template {
    Template::Fragment(parts.into_iter().collect())
}

/// What is between a view's tags, handed to it as the prop `children`.
#[derive(Clone)]
pub struct Children(Rc<dyn Fn() -> Template>);
impl Children {
    pub fn new<R: IntoTemplate>(f: impl Fn() -> R + 'static) -> Self {
        Self(Rc::new(move || f().into_template()))
    }
}
impl Default for Children {
    fn default() -> Self {
        Self::new(|| Template::Empty)
    }
}
impl PartialEq for Children {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// What can stand in a hole between tags.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be drawn",
    label = "a hole takes text, a number, a template, or an `Option` or `Vec` of these",
    note = "for a list, use `repeat(items, |item| key, |item| template! {{ … }})`"
)]
pub trait IntoTemplate {
    fn into_template(self) -> Template;
}
impl IntoTemplate for Template {
    fn into_template(self) -> Template {
        self
    }
}
impl IntoTemplate for El {
    fn into_template(self) -> Template {
        Template::Element(Box::new(self))
    }
}
impl IntoTemplate for Children {
    fn into_template(self) -> Template {
        Template::Dynamic(self.0)
    }
}
impl IntoTemplate for () {
    fn into_template(self) -> Template {
        Template::Empty
    }
}
impl<T: IntoTemplate> IntoTemplate for Option<T> {
    fn into_template(self) -> Template {
        self.map_or(Template::Empty, T::into_template)
    }
}
impl<T: IntoTemplate> IntoTemplate for Vec<T> {
    fn into_template(self) -> Template {
        fragment(self.into_iter().map(T::into_template))
    }
}
impl IntoTemplate for Str {
    fn into_template(self) -> Template {
        Template::Text(self)
    }
}
impl IntoTemplate for String {
    fn into_template(self) -> Template {
        Template::Text(self.into())
    }
}
impl IntoTemplate for &String {
    fn into_template(self) -> Template {
        Template::Text(self.as_str().into())
    }
}
impl IntoTemplate for &str {
    fn into_template(self) -> Template {
        Template::Text(self.into())
    }
}
impl IntoTemplate for std::borrow::Cow<'_, str> {
    fn into_template(self) -> Template {
        Template::Text((&*self).into())
    }
}
impl IntoTemplate for Rc<str> {
    fn into_template(self) -> Template {
        Template::Text(Str::from(&*self))
    }
}
macro_rules! by_display {
    ($($ty:ty),+) => { $(
        impl IntoTemplate for $ty {
            fn into_template(self) -> Template {
                Template::Text(self.to_string().into())
            }
        }
    )+ };
}
by_display!(u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize, f32, f64, char);

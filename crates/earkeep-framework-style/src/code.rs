use std::{fmt, fmt::Write, ops::Deref, sync::Arc};

/// Writes a value as the Rust expression that makes it. `css!` uses this to turn what the
/// parser found into constants.
pub trait ToCode {
    /// The type's name inside `earkeep_framework_style`.
    const NAME: &'static str;
    fn code(&self, out: &mut String);
}

/// A list that can be a constant. Shared between threads, so that styles can be in a `static`.
#[derive(Clone)]
pub enum Items<T: 'static> {
    Fixed(&'static [T]),
    Owned(Arc<[T]>),
}

impl<T> Deref for Items<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        match self {
            Items::Fixed(items) => items,
            Items::Owned(items) => items,
        }
    }
}
impl<T: PartialEq> PartialEq for Items<T> {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}
impl<T: fmt::Debug> fmt::Debug for Items<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).fmt(f)
    }
}
impl<T> From<Vec<T>> for Items<T> {
    fn from(items: Vec<T>) -> Self {
        Items::Owned(items.into())
    }
}
impl<T> FromIterator<T> for Items<T> {
    fn from_iter<I: IntoIterator<Item = T>>(items: I) -> Self {
        Items::Owned(items.into_iter().collect())
    }
}
impl<T: ToCode> ToCode for Items<T> {
    const NAME: &'static str = "Items<_>";
    fn code(&self, out: &mut String) {
        // A block with its own constant, since a plain `&[…]` is not promoted to `'static`
        // for types that could need dropping.
        write!(out, "Items::Fixed({{ const L: &[{}] = &[", T::NAME).unwrap();
        for item in self.iter() {
            item.code(out);
            out.push(',');
        }
        out.push_str("]; L })");
    }
}

/// Text that can be a constant.
#[derive(Clone)]
pub enum Str {
    Fixed(&'static str),
    Owned(Arc<str>),
}
impl Deref for Str {
    type Target = str;
    fn deref(&self) -> &str {
        match self {
            Str::Fixed(s) => s,
            Str::Owned(s) => s,
        }
    }
}
impl PartialEq for Str {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}
impl Eq for Str {}
impl std::hash::Hash for Str {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (**self).hash(state);
    }
}
impl fmt::Debug for Str {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).fmt(f)
    }
}
impl fmt::Display for Str {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self)
    }
}
impl Default for Str {
    fn default() -> Self {
        Str::Fixed("")
    }
}
impl From<&str> for Str {
    fn from(s: &str) -> Self {
        Str::Owned(s.into())
    }
}
impl From<String> for Str {
    fn from(s: String) -> Self {
        Str::Owned(s.into())
    }
}
impl ToCode for Str {
    const NAME: &'static str = "Str";
    fn code(&self, out: &mut String) {
        write!(out, "Str::Fixed({:?})", &**self).unwrap();
    }
}

macro_rules! numbers {
    ($($t:ident)+) => { $(impl ToCode for $t {
        const NAME: &'static str = stringify!($t);
        fn code(&self, out: &mut String) {
            write!(out, "{:?}{}", self, stringify!($t)).unwrap();
        }
    })+ };
}
numbers!(f32 i16 u16 u8 i32);

impl ToCode for bool {
    const NAME: &'static str = "bool";
    fn code(&self, out: &mut String) {
        write!(out, "{self}").unwrap();
    }
}

impl<T: ToCode> ToCode for Option<T> {
    const NAME: &'static str = "Option<_>";
    fn code(&self, out: &mut String) {
        match self {
            None => out.push_str("None"),
            Some(value) => {
                out.push_str("Some(");
                value.code(out);
                out.push(')');
            }
        }
    }
}

/// An enum of CSS keywords.
macro_rules! keywords {
    ($($(#[$doc:meta])* $name:ident { $($(#[$vdoc:meta])* $variant:ident = $css:literal),+ $(,)? })+) => { $(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name { $($(#[$vdoc])* $variant),+ }
        impl $crate::ToCode for $name {
            const NAME: &'static str = stringify!($name);
            fn code(&self, out: &mut String) {
                out.push_str(match self { $($name::$variant => concat!(stringify!($name), "::", stringify!($variant))),+ });
            }
        }
        impl $crate::Parse for $name {
            fn parse(t: &mut $crate::Tokens) -> Result<Self, $crate::ParseError> {
                t.keyword(&[$(($css, $name::$variant)),+])
            }
        }
    )+ };
}

/// An enum or struct whose parts implement [`ToCode`].
macro_rules! data {
    ($(#[$doc:meta])* enum $name:ident { $($(#[$vdoc:meta])* $variant:ident $(($($field:ident: $ty:ty),+))?),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq)]
        pub enum $name { $($(#[$vdoc])* $variant $(($($ty),+))?),+ }
        impl $crate::ToCode for $name {
            const NAME: &'static str = stringify!($name);
            fn code(&self, out: &mut String) {
                match self { $($name::$variant $(($($field),+))? => {
                    out.push_str(concat!(stringify!($name), "::", stringify!($variant)));
                    $(out.push('('); $($crate::ToCode::code($field, out); out.push(',');)+ out.push(')');)?
                })+ }
            }
        }
    };
    ($(#[$doc:meta])* struct $name:ident { $($(#[$fdoc:meta])* $field:ident: $ty:ty),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name { $($(#[$fdoc])* pub $field: $ty),+ }
        impl $crate::ToCode for $name {
            const NAME: &'static str = stringify!($name);
            fn code(&self, out: &mut String) {
                out.push_str(concat!(stringify!($name), " { "));
                $(out.push_str(concat!(stringify!($field), ": ")); $crate::ToCode::code(&self.$field, out); out.push(',');)+
                out.push('}');
            }
        }
    };
}
pub(crate) use {data, keywords};

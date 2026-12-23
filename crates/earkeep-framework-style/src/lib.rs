//! CSS properties and values, without the cascade.
//!
//! A [`Style`] is a list of declarations for one element. There are no selectors: a style
//! applies to the element it is set on (ST-1), and of two styles the later wins, property by
//! property (ST-2).
//!
//! [`parse()`] is the only parser. The `css!` macro runs it when your crate compiles and writes
//! the result out as constants through [`ToCode`], so what a style means cannot differ between
//! the two.

mod code;
pub mod hct;
mod lexer;
mod parser;
mod properties;
mod theme;
mod values;

pub use code::{Items, Str, ToCode};
pub use lexer::ParseError;
pub use parser::{Parse, Tokens, parse};
pub use properties::{Condition, Decl, Feature, Sheet, State, Surroundings};
pub use theme::{AnyToken, ColorToken, Derived, FamilyToken, LengthToken, Theme, token};
pub use values::*;

/// What `css!` writes out refers to these. The `token` module is left out on purpose: tokens are
/// looked up where the style is written.
#[doc(hidden)]
pub mod css {
    pub use crate::{
        AnyToken, ColorToken, Condition, Decl, FamilyToken, Feature, Items, LengthToken, Site, State, Str, Style,
        parse, values::*,
    };

    /// A style with holes, which can only be read once they are filled.
    pub fn filled(css: &str, site: Site, token: &dyn Fn(&str) -> Option<AnyToken>) -> Style {
        match parse(css, token) {
            Ok(decls) => Style { decls: decls.into(), site: Some(site) },
            Err(error) => {
                eprintln!("{}:{}: this style does not apply: {error} in `{css}`", site.file, site.line);
                Style::NONE
            }
        }
    }
}

/// Where a style was written, so that tools can find it and edits can replace it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Site {
    pub file: &'static str,
    pub line: u32,
    pub column: u32,
}

/// Declarations for one element. A `const` when made by `css!` without `{…}` holes.
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub decls: Items<Decl>,
    pub site: Option<Site>,
}

impl Style {
    pub const NONE: Style = Style { decls: Items::Fixed(&[]), site: None };

    pub const fn fixed(decls: &'static [Decl], site: Option<Site>) -> Self {
        Self { decls: Items::Fixed(decls), site }
    }

    /// For styles worked out at run time. Prefer `css!`, which reports mistakes when compiling.
    pub fn parse(css: &str) -> Result<Self, ParseError> {
        Ok(Self { decls: parse(css, &|name| token::find(name))?.into(), site: None })
    }

    /// This style, then `other`.
    pub fn then(&self, other: &Style) -> Style {
        Style { decls: self.decls.iter().chain(other.decls.iter()).cloned().collect(), site: None }
    }
}

/// Styles that were edited while the program runs, by where they are written.
///
/// Only tools fill this in. An empty map costs one check for each style that is worked out.
pub mod live {
    use std::{cell::RefCell, collections::HashMap};

    use crate::{Decl, Items, Site, Style};

    thread_local! {
        static EDITED: RefCell<HashMap<Site, Items<Decl>>> = RefCell::default();
        static SEEN: RefCell<HashMap<&'static str, Site>> = RefCell::default();
    }

    /// One style of each file that has any in use.
    pub fn sites() -> Vec<Site> {
        SEEN.with(|seen| seen.borrow().values().copied().collect())
    }

    /// Replaces the style written at `site`, wherever it is used.
    pub fn replace(site: Site, decls: Vec<Decl>) {
        EDITED.with(|edited| edited.borrow_mut().insert(site, decls.into()));
    }

    /// The declarations that count now.
    pub fn decls(style: &Style) -> Items<Decl> {
        if !cfg!(debug_assertions) {
            return style.decls.clone();
        }
        if let Some(site) = style.site {
            SEEN.with(|seen| _ = seen.borrow_mut().entry(site.file).or_insert(site));
        }
        let edited = style.site.and_then(|site| EDITED.with(|edited| edited.borrow().get(&site).cloned()));
        edited.unwrap_or_else(|| style.decls.clone())
    }
}

/// What `style={…}` takes: a style, an `Option`, or an array, slice or `Vec` of them.
pub trait IntoStyles {
    fn add_to(self, styles: &mut Vec<Style>);
}
impl IntoStyles for Style {
    fn add_to(self, styles: &mut Vec<Style>) {
        styles.push(self);
    }
}
impl IntoStyles for &Style {
    fn add_to(self, styles: &mut Vec<Style>) {
        styles.push(self.clone());
    }
}
impl<T: IntoStyles> IntoStyles for Option<T> {
    fn add_to(self, styles: &mut Vec<Style>) {
        if let Some(style) = self {
            style.add_to(styles);
        }
    }
}
impl<T: IntoStyles> IntoStyles for Vec<T> {
    fn add_to(self, styles: &mut Vec<Style>) {
        self.into_iter().for_each(|s| s.add_to(styles));
    }
}
impl<T: IntoStyles, const N: usize> IntoStyles for [T; N] {
    fn add_to(self, styles: &mut Vec<Style>) {
        self.into_iter().for_each(|s| s.add_to(styles));
    }
}
/// So that `style={[ROW, on.then_some(ON)]}` works although its items differ in type.
macro_rules! tuples {
    ($($t:ident)+) => {
        impl<$($t: IntoStyles),+> IntoStyles for ($($t,)+) {
            #[allow(non_snake_case)]
            fn add_to(self, styles: &mut Vec<Style>) {
                let ($($t,)+) = self;
                $($t.add_to(styles);)+
            }
        }
    };
}
tuples!(A);
tuples!(A B);
tuples!(A B C);
tuples!(A B C D);
tuples!(A B C D E);
tuples!(A B C D E F);
tuples!(A B C D E F G);
tuples!(A B C D E F G H);

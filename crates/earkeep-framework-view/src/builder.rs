use std::{ops::Range, rc::Rc};

use earkeep_framework_reactive::Value;
use earkeep_framework_scene::Picture;
use earkeep_framework_style::{IntoStyles, Str, Style};
use earkeep_framework_tree::{Attr, AttrKind, Draw, ElementRef, Event, Handler, On, Role, Tag, Tree, WebPage};

use crate::{Callback, IntoTemplate, Template};

/// An element to be made. Setters take a value, or [`live`] for one that is kept up to date.
pub struct El {
    pub(crate) tag: Tag,
    pub(crate) attrs: Vec<(AttrKind, AttrPart)>,
    pub(crate) handlers: Vec<Handler>,
    pub(crate) children: Vec<Template>,
    pub(crate) reference: Option<ElementRef>,
    pub(crate) place: Option<(&'static str, u32)>,
}

pub(crate) enum AttrPart {
    Fixed(Attr),
    Live(Rc<dyn Fn() -> Attr>),
}

pub fn el(tag: Tag) -> El {
    El { tag, attrs: vec![], handlers: vec![], children: vec![], reference: None, place: None }
}

/// A value that is worked out again when something it read changes.
pub struct Live<F>(F);
pub fn live<T, F: Fn() -> T + 'static>(f: F) -> Live<F> {
    Live(f)
}

/// Converts what a hole gives to what an attribute takes, inside the hole, so that it may
/// borrow from what the hole made.
pub fn conv<T, V: Into<T>>(value: V) -> T {
    value.into()
}
pub fn styles(value: impl IntoStyles) -> Vec<Style> {
    let mut styles = Vec::new();
    value.add_to(&mut styles);
    styles
}

pub enum PartOf<T> {
    Fixed(T),
    Live(Rc<dyn Fn() -> T>),
}

/// A value or a [`Live`] one. `M` only keeps the two apart.
pub trait IntoPart<T, M> {
    fn into_part(self) -> PartOf<T>;
}
pub struct IsValue;
pub struct IsLive;
impl<T, V: Into<T>> IntoPart<T, IsValue> for V {
    fn into_part(self) -> PartOf<T> {
        PartOf::Fixed(self.into())
    }
}
impl<T, F: Fn() -> T + 'static> IntoPart<T, IsLive> for Live<F> {
    fn into_part(self) -> PartOf<T> {
        PartOf::Live(Rc::new(self.0))
    }
}

macro_rules! setters {
    ($($(#[$doc:meta])* $name:ident($kind:ident: $ty:ty)),+ $(,)?) => { $(
        $(#[$doc])*
        pub fn $name<M>(self, value: impl IntoPart<$ty, M>) -> Self {
            self.part(AttrKind::$kind, value.into_part(), Attr::$kind)
        }
    )+ };
}

impl El {
    fn part<T: 'static>(mut self, kind: AttrKind, part: PartOf<T>, attr: fn(T) -> Attr) -> Self {
        let part = match part {
            PartOf::Fixed(value) => AttrPart::Fixed(attr(value)),
            PartOf::Live(f) => AttrPart::Live(Rc::new(move || attr(f()))),
        };
        self.attrs.push((kind, part));
        self
    }

    /// Styles, a later one winning over an earlier one, property by property.
    pub fn style<M>(self, value: impl IntoPart<Vec<Style>, M>) -> Self {
        self.part(AttrKind::Styles, value.into_part(), Attr::Styles)
    }

    setters! {
        /// The name for screen readers and tests, where there is no text.
        label(Label: Str),
        role(Role: Role),
        disabled(Disabled: bool),
        checked(Checked: bool),
        indeterminate(Indeterminate: bool),
        /// Dots instead of an input's text, as for a password.
        masked(Masked: bool),
        /// What an input takes, for the keyboard on the screen.
        inputmode(InputMode: earkeep_framework_tree::InputMode),
        /// Where that keyboard starts with a capital. An address or a number has none by itself.
        autocapitalize(Capitals: Option<earkeep_framework_tree::Capitals>),
        /// Whether that keyboard corrects words. In an address or a number it does not by itself.
        autocorrect(Corrects: Option<bool>),
        expanded(Expanded: bool),
        /// The chosen row, cell or item: `aria-selected`.
        chosen(Chosen: bool),
        level(Level: i32),
        sort(Sort: earkeep_framework_tree::Sort),
        placeholder(Placeholder: Str),
        value(Value: String),
        readonly(ReadOnly: bool),
        focusable(Focusable: bool),
        autofocus(AutoFocus: bool),
        /// `cmd+s`: a click from anywhere in the window.
        shortcut(Shortcut: Str),
        /// An `Image` or an `Svg`. In an icon, an SVG's `currentColor` is the icon's colour.
        src(Image: Option<Picture>),
        /// What a `canvas` draws.
        draw(Draw: Option<Draw>),
        /// An icon's SVG path.
        path(Path: Str),
        /// What an `embed` shows.
        tree(Tree: Option<Tree>),
        /// What a `webview` shows.
        page(Page: Option<WebPage>),
        viewbox(ViewBox: f32),
        stroke(Stroke: f32),
        /// Where a slider or a progress bar is, and between what.
        range(Range: Option<earkeep_framework_tree::Range>),
        modal(Modal: bool),
        /// What is read in a box that scrolls stays where it is seen when something above it comes, goes or grows. On
        /// what is in such a box, `false` says to go by what is next to it, as for a spinner above the rows it loads.
        keepsplace(KeepsPlace: bool),
        decorative(Decorative: bool),
        /// Where the caret is in a `text`, in bytes. It shows while the focus is on what it is in.
        caret(Caret: Option<usize>),
        /// The part of a `text` that is drawn as selected.
        selected(Selected: Option<Range<usize>>),
    }

    /// Ties the text of an input, or the state of a checkbox, to a [`Value`], both ways.
    pub fn bind(self, value: impl Bind) -> Self {
        value.bind(self)
    }

    /// The file and line it is written in. `template!` says so itself.
    pub fn at(mut self, file: &'static str, line: u32) -> Self {
        self.place = Some((file, line));
        self
    }

    pub(crate) fn fixed(mut self, attr: Attr) -> Self {
        self.attrs.push((attr.kind(), AttrPart::Fixed(attr)));
        self
    }

    pub fn on(mut self, on: On, call: Rc<dyn Fn(&Event)>) -> Self {
        self.handlers.push(Handler { on, call });
        self
    }

    pub fn reference(mut self, reference: impl Into<ElementRef>) -> Self {
        self.reference = Some(reference.into());
        self
    }

    pub fn child(mut self, child: impl IntoTemplate) -> Self {
        self.children.push(child.into_template());
        self
    }
}

pub trait Bind {
    fn bind(self, el: El) -> El;
}
impl Bind for Value<String> {
    fn bind(self, el: El) -> El {
        let value = self.clone();
        el.value(live(move || value.get())).fixed(Attr::OnEdit(Rc::new(move |text| self.set(text.to_owned()))))
    }
}
impl Bind for Value<bool> {
    fn bind(self, el: El) -> El {
        let value = self.clone();
        el.checked(live(move || value.get())).fixed(Attr::OnCheck(Rc::new(move |on| self.set(on))))
    }
}
impl<T: 'static> Bind for &Value<T>
where
    Value<T>: Bind,
{
    fn bind(self, el: El) -> El {
        self.clone().bind(el)
    }
}

/// Gives a closure the type of a handler, so that its argument needs none.
pub fn handler<R>(f: impl Fn(&Event) -> R + 'static) -> Rc<dyn Fn(&Event)> {
    Rc::new(move |event| drop(f(event)))
}

/// What `on:…={…}` takes besides a closure or a method.
pub trait IntoHandler {
    fn into_handler(self) -> Rc<dyn Fn(&Event)>;
}
impl IntoHandler for Callback {
    fn into_handler(self) -> Rc<dyn Fn(&Event)> {
        Rc::new(move |_| self.call(()))
    }
}
impl IntoHandler for Rc<dyn Fn(&Event)> {
    fn into_handler(self) -> Rc<dyn Fn(&Event)> {
        self
    }
}

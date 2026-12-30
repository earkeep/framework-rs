use std::{ops::Range, rc::Rc};

use earkeep_framework_scene::{Affine, Clip, Group, Picture, Point, Prim, Rect};
use earkeep_framework_style::{Color, ScrollbarWidth, Sheet, State, Str, Style};
use earkeep_framework_text::{Editor, Paragraph};

use crate::{
    Handler, Next, Painter, Role, Tree, WebPage,
    animate::Look,
    motion::{Motion, Owner},
    pose::Font,
};

slotmap::new_key_type! {
    pub struct NodeId;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tag {
    Box,
    /// One paragraph. Its children are strings and spans.
    Text,
    Span,
    Button,
    Input,
    TextArea,
    Checkbox,
    Image,
    Icon,
    Form,
    /// Covers the window, above everything else. For dialogs and menus.
    Layer,
    /// Another tree, with its own size, theme, focus and layers. For the gallery.
    Embed,
    /// Draws itself, with an [`Attr::Draw`]. For waveforms, charts and grids.
    Canvas,
    /// A page of the web, which the system draws. What is over it on the page is seen over it.
    WebView,
    /// A string inside an element.
    Chars,
}

/// One attribute of an element.
#[derive(Clone)]
pub enum Attr {
    Styles(Vec<Style>),
    Label(Str),
    Role(Role),
    Disabled(bool),
    Checked(bool),
    /// Neither checked nor not, as a checkbox over some of which are. It wins over `Checked`.
    Indeterminate(bool),
    /// Of an input: dots instead of its text.
    Masked(bool),
    /// Of an input: what it takes, for the keyboard on the screen.
    InputMode(InputMode),
    /// Of an input: where that keyboard starts with a capital. `None` leaves it to the input mode.
    Capitals(Option<Capitals>),
    /// Of an input: whether that keyboard corrects words. `None` leaves it to the input mode.
    Corrects(Option<bool>),
    /// Whether what it opens is open.
    Expanded(bool),
    /// Whether it is the chosen one, as a row or a tab is.
    Chosen(bool),
    /// How deep in a tree it is, from 1.
    Level(i32),
    /// How the column under a header is sorted.
    Sort(Sort),
    Placeholder(Str),
    /// The text of an input.
    Value(String),
    ReadOnly(bool),
    /// Whether Tab stops here, for elements that are not controls by themselves.
    Focusable(bool),
    AutoFocus(bool),
    /// `cmd+s`: a click from anywhere in the window. `cmd` is Ctrl where there is no Cmd key.
    Shortcut(Str),
    /// For an image, or for an icon instead of a path.
    Image(Option<Picture>),
    Draw(Option<Draw>),
    /// An icon's SVG path.
    Path(Str),
    Tree(Option<Tree>),
    /// What a `webview` shows.
    Page(Option<WebPage>),
    /// The size of the icon's coordinates, `24` unless set.
    ViewBox(f32),
    /// Draws the icon's lines this wide instead of filling it.
    Stroke(f32),
    /// Where a slider or a progress bar is.
    Range(Option<crate::semantics::Range>),
    /// Keeps focus and the pointer inside this layer.
    Modal(bool),
    /// What is read in a box that scrolls stays where it is seen when something above it comes, goes or grows. On what
    /// is in such a box, `false` says to go by what is next to it instead, as for a spinner above the rows it loads.
    KeepsPlace(bool),
    /// Not visible to screen readers.
    Decorative(bool),
    /// Where the caret is in a `text`, in bytes. It shows while the focus is on the text or on
    /// what it is in. For editors that do more than an input can.
    Caret(Option<usize>),
    /// The part of a `text` that is drawn as selected.
    Selected(Option<Range<usize>>),
    OnEdit(Rc<dyn Fn(&str)>),
    OnCheck(Rc<dyn Fn(bool)>),
}

macro_rules! kinds {
    ($($kind:ident),+) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum AttrKind { $($kind),+ }
        impl Attr {
            pub fn kind(&self) -> AttrKind {
                match self { $(Attr::$kind(..) => AttrKind::$kind),+ }
            }
        }
    };
}
kinds!(
    Styles,
    Label,
    Role,
    Disabled,
    Checked,
    Indeterminate,
    Masked,
    InputMode,
    Capitals,
    Corrects,
    Expanded,
    Chosen,
    Level,
    Sort,
    Placeholder,
    Value,
    ReadOnly,
    Focusable,
    AutoFocus,
    Shortcut,
    Image,
    Draw,
    Path,
    Tree,
    Page,
    ViewBox,
    Stroke,
    Range,
    Modal,
    KeepsPlace,
    Decorative,
    Caret,
    Selected,
    OnEdit,
    OnCheck
);

/// What a `canvas` draws. It is called for every frame that the canvas is seen in.
#[derive(Clone)]
pub struct Draw(pub(crate) Rc<dyn Fn(&mut Painter)>);
impl Draw {
    pub fn new(f: impl Fn(&mut Painter) + 'static) -> Self {
        Self(Rc::new(f))
    }
}
pub(crate) struct Embedded {
    pub prims: Vec<Prim>,
    pub groups: Vec<Group>,
    pub background: Color,
    pub next: Next,
}

/// As `aria-sort`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    None,
    Ascending,
    Descending,
}

/// What an input takes, as HTML's `inputmode`. The keyboard on the screen has the keys for it. It is only a wish: a page
/// still gets whatever is typed or pasted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputMode {
    #[default]
    Text,
    /// Digits and the decimal sign.
    Decimal,
    /// Digits, the decimal sign and a minus, which HTML has no mode for.
    Signed,
    /// Digits.
    Numeric,
    /// A phone number.
    Tel,
    /// Enter says that it searches.
    Search,
    Email,
    Url,
}

/// Where the keyboard on the screen starts with a capital, as HTML's `autocapitalize`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Capitals {
    None,
    #[default]
    Sentences,
    Words,
    Characters,
}

/// What an input, or a page that writes by itself, asks of the keyboard on the screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Typing {
    pub mode: InputMode,
    capitals: Option<Capitals>,
    corrects: Option<bool>,
}

impl Typing {
    pub(crate) fn set_capitals(&mut self, to: Option<Capitals>) {
        self.capitals = to;
    }
    pub(crate) fn set_corrects(&mut self, to: Option<bool>) {
        self.corrects = to;
    }
    /// An address or a number is no sentence, and no word in it is wrong.
    fn has_words(self) -> bool {
        matches!(self.mode, InputMode::Text | InputMode::Search)
    }
    pub fn capitals(self) -> Capitals {
        self.capitals.unwrap_or(if self.has_words() { Capitals::Sentences } else { Capitals::None })
    }
    pub fn corrects(self) -> bool {
        self.corrects.unwrap_or(self.has_words())
    }
}

/// Attributes most elements do not have.
#[derive(Default)]
pub(crate) struct Attrs {
    pub label: Option<Str>,
    pub role: Option<Role>,
    pub disabled: bool,
    pub checked: Option<bool>,
    pub indeterminate: bool,
    pub masked: bool,
    pub typing: Typing,
    pub expanded: Option<bool>,
    pub chosen: Option<bool>,
    pub level: Option<u32>,
    pub sort: Option<Sort>,
    pub placeholder: Str,
    pub read_only: bool,
    pub focusable: Option<bool>,
    pub auto_focus: bool,
    pub shortcut: Option<Str>,
    pub image: Option<Picture>,
    pub draw: Option<Draw>,
    pub path: Str,
    pub tree: Option<Tree>,
    /// What the embedded tree looked like last.
    pub embedded: Option<Rc<Embedded>>,
    pub page: Option<WebPage>,
    pub view_box: Option<f32>,
    pub stroke: Option<f32>,
    pub range: Option<crate::semantics::Range>,
    pub modal: bool,
    pub keeps_place: Option<bool>,
    pub decorative: bool,
    pub caret: Option<usize>,
    pub selected: Option<Range<usize>>,
    pub on_edit: Option<Rc<dyn Fn(&str)>>,
    pub on_check: Option<Rc<dyn Fn(bool)>>,
}

/// A set of [`State`]s.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct States(u8);
impl States {
    pub fn has(self, state: State) -> bool {
        self.0 & (1 << state as u8) != 0
    }
    pub fn set(&mut self, state: State, on: bool) {
        if on { self.0 |= 1 << state as u8 } else { self.0 &= !(1 << state as u8) }
    }
}

/// How much of a box a scrollbar covers.
pub(crate) const SCROLLBAR: f32 = 10.0;

/// Where layout put an element.
#[derive(Clone, Debug)]
pub(crate) struct Placed {
    /// The border box in the window, before transforms.
    pub rect: Rect,
    /// Applies to the element and what is in it.
    pub transform: Affine,
    pub clip: Clip,
    pub opacity: f32,
    pub visible: bool,
    /// By `visibility`, its own or that of what it is in. It takes its room, and what is in it may be seen.
    pub hidden: bool,
    /// It or what it is in has `will-change: transform`.
    pub moving: bool,
}
impl Default for Placed {
    fn default() -> Self {
        Self {
            rect: Rect::default(),
            transform: Affine::IDENTITY,
            clip: Clip::new(Rect::default()),
            opacity: 1.0,
            visible: false,
            hidden: false,
            moving: false,
        }
    }
}

/// Where an element comes from. For tools, such as the gallery's comments.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Origin {
    /// The view that drew it, with its path; empty outside of views.
    pub view: &'static str,
    /// Where it is written, if `template!` made it.
    pub place: Option<(&'static str, u32)>,
}

pub(crate) struct Node {
    pub tag: Tag,
    pub origin: Origin,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub attrs: Attrs,
    pub handlers: Vec<Handler>,

    pub styles: Vec<Style>,
    /// States and conditions the styles ask about, so that others cause no work.
    pub asks: States,
    pub asks_surroundings: bool,
    pub is: States,
    pub sheet: Sheet,
    /// How its text is set right now.
    pub font: Font,
    /// Has been styled at least once.
    pub styled: bool,
    /// Has a `@leaving` in its styles.
    pub leaves: bool,
    /// Was taken away, and is only still seen.
    pub gone: bool,
    /// Changes to what its `@leaving` says.
    pub is_leaving: bool,

    pub taffy: taffy::Style,
    pub cache: taffy::Cache,
    pub layout: taffy::Layout,
    /// The children that take part in layout: strings side by side count as one.
    pub boxes: Vec<NodeId>,
    /// Absolute descendants that this element positions.
    pub hoisted: Vec<NodeId>,

    /// For `Chars`.
    pub chars: String,
    /// For `Text`, and for the first of a row of strings in a box.
    pub paragraph: Option<Paragraph>,
    /// The element each span of the paragraph takes its colour from.
    pub span_owners: Vec<NodeId>,
    pub editor: Option<Editor>,

    pub scroll: Point,
    /// What is seen in it from the top on, and how far down in the content, if it keeps its place.
    pub seen: Vec<(NodeId, f32)>,
    /// How far what is in it is off whole pixels once it scrolled, so that what is read stays to the pixel when
    /// something above it comes whose height is not whole.
    pub off_pixels: f32,
    pub content: (f32, f32),
    pub placed: Placed,
    /// What clips the children.
    pub inside: Clip,
    /// The content's size when `@container` conditions were last answered.
    pub container_was: (f32, f32),
    pub size_was: Option<(f32, f32)>,
    /// What the styles say. While something moves, [`Node::shown`] differs.
    pub look: Look,
    pub motion: Option<Box<Motion>>,
    /// Animations that code started.
    pub played: Vec<Rc<Owner>>,
}

impl Node {
    pub fn new(tag: Tag) -> Self {
        Self {
            tag,
            origin: Origin::default(),
            parent: None,
            children: vec![],
            attrs: Attrs::default(),
            handlers: vec![],
            styles: vec![],
            asks: States::default(),
            asks_surroundings: false,
            is: States::default(),
            sheet: Sheet::INITIAL,
            font: Font::default(),
            styled: false,
            leaves: false,
            gone: false,
            is_leaving: false,
            taffy: taffy::Style::default(),
            cache: taffy::Cache::new(),
            layout: taffy::Layout::new(),
            boxes: vec![],
            hoisted: vec![],
            chars: String::new(),
            paragraph: None,
            span_owners: vec![],
            editor: matches!(tag, Tag::Input | Tag::TextArea).then(|| Editor::new(tag == Tag::TextArea)),
            scroll: Point::default(),
            seen: vec![],
            off_pixels: 0.0,
            content: (0.0, 0.0),
            placed: Placed::default(),
            inside: Clip::new(Rect::default()),
            container_was: (-1.0, -1.0),
            size_was: None,
            look: Look::default(),
            motion: None,
            played: vec![],
        }
    }

    /// Has no boxes of its own: it is part of a paragraph.
    pub fn is_inline(&self) -> bool {
        matches!(self.tag, Tag::Chars | Tag::Span)
    }

    pub fn is_control(&self) -> bool {
        matches!(self.tag, Tag::Button | Tag::Input | Tag::TextArea | Tag::Checkbox | Tag::Embed | Tag::WebView)
    }

    pub fn can_focus(&self) -> bool {
        self.attrs.focusable.unwrap_or(self.is_control()) && !self.attrs.disabled
    }

    /// How thick its scrollbars are: 0 for none.
    pub fn scrollbar(&self) -> f32 {
        match self.sheet.scrollbar_width {
            ScrollbarWidth::Auto => SCROLLBAR,
            ScrollbarWidth::Thin => 6.0,
            ScrollbarWidth::None => 0.0,
        }
    }

    pub fn borders(&self) -> [f32; 4] {
        let b = self.layout.border;
        [b.top, b.right, b.bottom, b.left]
    }

    /// Border and padding: top, right, bottom, left.
    pub fn insets(&self) -> [f32; 4] {
        let (b, p) = (self.layout.border, self.layout.padding);
        [b.top + p.top, b.right + p.right, b.bottom + p.bottom, b.left + p.left]
    }

    /// Where the content goes, in the window, before transforms.
    pub fn content_rect(&self) -> Rect {
        self.placed.rect.inset(self.insets())
    }

    pub fn scroll_limit(&self) -> Point {
        let inner = self.placed.rect.inset(self.borders());
        Point::new((self.content.0 - inner.w).max(0.0), (self.content.1 - inner.h).max(0.0))
    }
}

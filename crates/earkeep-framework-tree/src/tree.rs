use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    rc::{Rc, Weak},
    time::Duration,
};

use earkeep_framework_lifecycle::clock;
use earkeep_framework_scene::{Point, Rect};
use earkeep_framework_style::{Cursor, Decl, Overflow, State, Str, Style, Theme};
use slotmap::SlotMap;

use crate::{
    Attr, AttrKind, EventKind, GripLook, Handler, Next, NodeId, On, Origin, Playing, Tag,
    grips::Grips,
    node::{Node, States},
};

/// What the tree needs from the system.
pub trait Host {
    /// Something changed: call [`Tree::frame`] soon.
    fn request_frame(&self) {}
    fn copy(&self, _text: &str) {}
    /// Shows a page of the web in the person's browser.
    fn open(&self, _url: &str) {}
    fn paste(&self) -> Option<String> {
        None
    }
}

/// Passes on what an embedded tree asks for.
struct Outside(Weak<Shared>);
impl Host for Outside {
    fn request_frame(&self) {
        if let Some(outer) = self.0.upgrade() {
            Tree(outer).request_frame();
        }
    }
    fn copy(&self, text: &str) {
        if let Some(outer) = self.0.upgrade() {
            Tree(outer).host().copy(text);
        }
    }
    fn open(&self, url: &str) {
        if let Some(outer) = self.0.upgrade() {
            Tree(outer).host().open(url);
        }
    }
    fn paste(&self) -> Option<String> {
        Tree(self.0.upgrade()?).host().paste()
    }
}

/// A host without a system, with its own clipboard.
#[derive(Default)]
struct NoHost(RefCell<Option<String>>);
impl Host for NoHost {
    fn copy(&self, text: &str) {
        *self.0.borrow_mut() = Some(text.into());
    }
    fn paste(&self) -> Option<String> {
        self.0.borrow().clone()
    }
}

pub(crate) struct Pointer {
    pub position: Option<Point>,
    pub hovered: Vec<NodeId>,
    pub pressed: Option<NodeId>,
    pub captured: Option<NodeId>,
    pub last_press: Option<(Duration, Point, u32)>,
    /// A finger is down on it, and the focus moves there, or nowhere, when it lifts.
    pub will_focus: Option<Option<NodeId>>,
    pub scrollbar: Option<(NodeId, bool, f32)>,
}

/// What the system, or the shell in its place, puts over the top of a page that has no title bar
/// above it: `env(titlebar-height)` and the like in styles.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TitlebarArea {
    pub height: f32,
    /// The width of the buttons on the left, with the room around them.
    pub left: f32,
    pub right: f32,
}

/// What the system lays over the edges of the page: `env(safe-area-inset-top)` and the like in styles.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Covered {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
    /// From the bottom edge, with the bar that is there.
    pub keyboard: f32,
}
impl Covered {
    /// For a page that the keyboard makes lower, where it does not lie over it: by how much, and what still covers the
    /// page. The keyboard has the bar at the bottom in it.
    pub fn above_keyboard(self) -> (f32, Self) {
        let bottom = if self.keyboard > 0.0 { 0.0 } else { self.bottom };
        (self.keyboard, Self { bottom, keyboard: 0.0, ..self })
    }
}

pub(crate) struct Inner {
    pub nodes: SlotMap<NodeId, Node>,
    pub root: NodeId,
    pub layers: Vec<NodeId>,
    pub window_listeners: Vec<NodeId>,
    pub resize_listeners: Vec<NodeId>,
    pub size: (f32, f32),
    pub scale: f32,
    pub titlebar: TitlebarArea,
    pub covered: Covered,
    pub theme: Theme,
    pub reduced_motion: bool,
    pub reduced_transparency: bool,
    /// The system's setting, which the one of the theme comes on top of.
    pub text_scale: f32,
    pub restyle: HashSet<NodeId>,
    pub restyle_all: bool,
    /// Elements with a transition or an animation under way.
    pub moving: HashSet<NodeId>,
    /// Those that go to a size that only the layout knows.
    pub unmeasured: Vec<NodeId>,
    /// What came to its end since the last frame, with the name of an animation.
    pub ended: Vec<(NodeId, EventKind, Str)>,
    /// The next restyle shows another theme, all of it at once and not each part in its own time.
    pub theme_changed: bool,
    /// And that one has other fonts, so that all text is shaped again.
    pub fonts_changed: bool,
    pub grips: Option<Grips>,
    pub grip_look: GripLook,
    pub reflow: bool,
    pub repaint: bool,
    pub pointer: Pointer,
    pub focused: Option<NodeId>,
    /// Whether the last input came from the keyboard, which is when focus is shown.
    pub by_keyboard: bool,
    /// Those with `&:focus-within`.
    pub focus_within: Vec<NodeId>,
    pub focus_next_frame: Option<NodeId>,
    /// What had focus before each modal layer.
    pub before_layer: Vec<(NodeId, Option<NodeId>)>,
    pub caret_since: Duration,
    /// The `text` that was given a caret.
    pub caret_in: Option<NodeId>,
    /// Scroll so that the caret shows.
    pub show_caret: bool,
    /// When embedded trees change next.
    pub embedded_next: Vec<Next>,
    /// The input's text when it got focus, to know at blur whether it changed.
    pub value_at_focus: String,
}

/// A handle to the elements of one window. Cheap to clone.
#[derive(Clone)]
pub struct Tree(pub(crate) Rc<Shared>);

pub(crate) struct Shared {
    pub state: RefCell<Inner>,
    pub host: RefCell<Rc<dyn Host>>,
    requested: Cell<bool>,
    pub next_play: Cell<u64>,
    /// See [`Tree::watch_places`].
    watches: RefCell<Vec<std::rc::Weak<dyn Fn() -> bool>>>,
}

impl Default for Tree {
    fn default() -> Self {
        Self::new((800.0, 600.0), 1.0)
    }
}

type Look = Rc<dyn Fn() -> bool>;

/// Asked after each layout, until this is dropped.
#[doc(hidden)]
pub struct PlaceWatch(#[allow(dead_code)] Look);

/// What is seen of an element, from its own top, as far as it is scrolled.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct ViewInside {
    pub top: f32,
    pub bottom: f32,
    /// Between what is in it.
    pub gap: f32,
}

impl Tree {
    /// `look` is asked after each layout and before painting, and says whether it changed anything.
    #[doc(hidden)]
    pub fn watch_places(&self, look: impl Fn() -> bool + 'static) -> PlaceWatch {
        let look: Look = Rc::new(look);
        self.0.watches.borrow_mut().push(Rc::downgrade(&look));
        PlaceWatch(look)
    }
    pub(crate) fn ask_watches(&self) -> bool {
        self.0.watches.borrow_mut().retain(|look| look.strong_count() > 0);
        let all: Vec<_> = self.0.watches.borrow().iter().filter_map(std::rc::Weak::upgrade).collect();
        all.into_iter().fold(false, |changed, look| look() | changed)
    }
    /// The top and the bottom of an element in what it is in, before scrolling.
    #[doc(hidden)]
    pub fn laid_out(&self, id: NodeId) -> Option<(f32, f32)> {
        self.read(|s| {
            let node = s.nodes.get(id).filter(|n| n.placed.visible)?;
            Some((node.layout.location.y, node.layout.location.y + node.layout.size.height))
        })
    }
    #[doc(hidden)]
    pub fn view_inside(&self, id: NodeId) -> Option<ViewInside> {
        self.read(|s| {
            let node = s.nodes.get(id).filter(|n| n.placed.visible)?;
            let seen = node.placed.transform.inverse()?.bounds(node.inside.rect);
            let top = seen.y - node.placed.rect.y + node.scroll.y;
            let gap = match node.taffy.display {
                taffy::Display::Flex | taffy::Display::Grid => {
                    let gap = node.taffy.gap.height.into_raw();
                    if gap.tag() == taffy::CompactLength::LENGTH_TAG { gap.value() } else { 0.0 }
                }
                _ => 0.0,
            };
            Some(ViewInside { top, bottom: top + seen.h, gap })
        })
    }

    pub fn new(size: (f32, f32), scale: f32) -> Self {
        let mut nodes = SlotMap::with_key();
        let root = nodes.insert(Node::new(Tag::Box));
        nodes[root].styles = vec![Style::parse("width: 100%; height: 100%; position: relative").expect("valid")];
        Self(Rc::new(Shared {
            state: RefCell::new(Inner {
                nodes,
                root,
                layers: vec![],
                window_listeners: vec![],
                resize_listeners: vec![],
                size,
                scale,
                titlebar: TitlebarArea::default(),
                covered: Covered::default(),
                theme: Theme::light(),
                reduced_motion: false,
                reduced_transparency: false,
                text_scale: 1.0,
                restyle: HashSet::from([root]),
                restyle_all: false,
                moving: HashSet::new(),
                unmeasured: vec![],
                ended: vec![],
                theme_changed: false,
                fonts_changed: false,
                grips: None,
                grip_look: GripLook::default(),
                reflow: true,
                repaint: true,
                pointer: Pointer {
                    position: None,
                    hovered: vec![],
                    pressed: None,
                    captured: None,
                    last_press: None,
                    scrollbar: None,
                    will_focus: None,
                },
                focused: None,
                by_keyboard: false,
                focus_within: vec![],
                focus_next_frame: None,
                before_layer: vec![],
                caret_since: Duration::ZERO,
                caret_in: None,
                show_caret: false,
                embedded_next: vec![],
                value_at_focus: String::new(),
            }),
            host: RefCell::new(Rc::new(NoHost::default())),
            requested: Cell::new(false),
            next_play: Cell::new(1),
            watches: RefCell::default(),
        }))
    }

    pub fn set_host(&self, host: Rc<dyn Host>) {
        *self.0.host.borrow_mut() = host;
        self.0.requested.set(false);
        self.request_frame();
    }
    /// The text on the clipboard of the window that this is in.
    pub fn clipboard(&self) -> Option<String> {
        self.host().paste()
    }
    pub fn set_clipboard(&self, text: &str) {
        self.host().copy(text);
    }
    /// What [`Event::open`](crate::Event::open) does.
    #[doc(hidden)]
    pub fn browse(&self, url: &str) {
        let is_safe = ["https:", "http:", "mailto:"]
            .iter()
            .any(|s| url.get(..s.len()).is_some_and(|u| u.eq_ignore_ascii_case(s)));
        if is_safe {
            self.host().open(url);
        }
    }
    pub(crate) fn host(&self) -> Rc<dyn Host> {
        self.0.host.borrow().clone()
    }

    pub(crate) fn request_frame(&self) {
        if !self.0.requested.replace(true) {
            self.host().request_frame();
        }
    }
    pub(crate) fn frame_started(&self) {
        self.0.requested.set(false);
    }
    /// Whether a frame would look different from the last one.
    pub fn needs_frame(&self) -> bool {
        self.0.requested.get()
    }

    pub(crate) fn edit<R>(&self, f: impl FnOnce(&mut Inner) -> R) -> R {
        let result = f(&mut self.0.state.borrow_mut());
        self.request_frame();
        result
    }
    pub(crate) fn read<R>(&self, f: impl FnOnce(&Inner) -> R) -> R {
        f(&self.0.state.borrow())
    }

    pub fn root(&self) -> NodeId {
        self.read(|s| s.root)
    }
    pub fn size(&self) -> (f32, f32) {
        self.read(|s| s.size)
    }
    pub fn theme(&self) -> Theme {
        self.read(|s| s.theme.clone())
    }

    /// The window's size in logical pixels, and how many physical ones each has.
    pub fn resize(&self, size: (f32, f32), scale: f32) {
        self.edit(|s| {
            (s.size, s.scale) = (size, scale);
            // For `@media`, `vw` and `vh`.
            s.restyle_all = true;
            s.reflow = true;
        });
    }
    pub fn set_titlebar(&self, area: TitlebarArea) {
        if self.read(|s| s.titlebar != area) {
            self.edit(|s| {
                s.titlebar = area;
                s.restyle_all = true;
                s.reflow = true;
            });
        }
    }
    pub fn set_covered(&self, covered: Covered) {
        if self.read(|s| s.covered != covered) {
            self.edit(|s| {
                s.covered = covered;
                s.restyle_all = true;
                s.reflow = true;
            });
        }
    }
    pub fn set_theme(&self, theme: Theme) {
        if self.read(|s| s.theme != theme) {
            self.edit(|s| {
                s.fonts_changed |= s.theme.families != theme.families;
                s.theme = theme;
                s.theme_changed = true;
                s.restyle_all = true;
            });
        }
    }
    /// The system's setting. What has an end is then there at once: transitions, animations and
    /// what leaves. An endless animation goes on, unless its style asks for
    /// `@media (prefers-reduced-motion: reduce)`.
    pub fn set_reduced_motion(&self, on: bool) {
        if self.read(|s| s.reduced_motion != on) {
            self.edit(|s| {
                s.reduced_motion = on;
                s.restyle_all = true;
            });
        }
    }
    /// The system's setting. Glass is then opaque, and `prefers-reduced-transparency` holds. A
    /// [`Theme`] can ask for the same.
    pub fn set_reduced_transparency(&self, on: bool) {
        if self.read(|s| s.reduced_transparency != on) {
            self.edit(|s| {
                s.reduced_transparency = on;
                s.restyle_all = true;
            });
        }
    }
    /// The system's setting: how many times larger than usual the person wants text. It goes for every font size and
    /// line height, and [`Theme::text_scale`] comes on top of it.
    pub fn set_text_scale(&self, scale: f32) {
        if self.read(|s| s.text_scale != scale) {
            self.edit(|s| {
                s.text_scale = scale;
                // No text glides to its new size, as with a new theme.
                s.theme_changed = true;
                s.restyle_all = true;
                s.reflow = true;
            });
        }
    }
    /// Works out every style again, as after an edit to a style's source.
    pub fn restyle_all(&self) {
        self.edit(|s| s.restyle_all = true);
    }

    pub fn create(&self, tag: Tag) -> NodeId {
        self.edit(|s| {
            let id = s.nodes.insert(Node::new(tag));
            if tag != Tag::Chars {
                s.restyle.insert(id);
            }
            if tag == Tag::Layer {
                s.layers.push(id);
            }
            id
        })
    }

    pub fn create_chars(&self, text: &str) -> NodeId {
        let id = self.create(Tag::Chars);
        self.edit(|s| s.nodes[id].chars = text.into());
        id
    }

    pub fn set_chars(&self, id: NodeId, text: &str) {
        if self.read(|s| s.nodes[id].chars != text) {
            self.edit(|s| {
                s.nodes[id].chars = text.into();
                s.reshape(id);
            });
        }
    }

    /// Puts `children` into `parent`, in this order. An element that is moved keeps its state.
    pub fn set_children(&self, parent: NodeId, children: Vec<NodeId>) {
        if self.children(parent) == children {
            return;
        }
        self.edit(|s| {
            let old = std::mem::take(&mut s.nodes[parent].children);
            // What is leaving stays behind the one it was behind.
            let mut children = children;
            for (i, id) in old.iter().enumerate() {
                if s.nodes.get(*id).is_some_and(|n| n.gone) {
                    let before = old[..i].iter().rev().find_map(|b| children.iter().position(|c| c == b));
                    children.insert(before.map_or(0, |at| at + 1), *id);
                }
            }
            for id in old {
                if let Some(node) = s.nodes.get_mut(id)
                    && node.parent == Some(parent)
                {
                    node.parent = None;
                }
            }
            for &id in &children {
                s.nodes[id].parent = Some(parent);
                // The first of a row of strings may be another one now.
                if s.nodes[id].tag == Tag::Chars {
                    s.nodes[id].paragraph = None;
                }
            }
            s.nodes[parent].children = children;
            s.reshape(parent);
            s.find_boxes(parent);
            s.dirty_layout(parent);
        });
    }

    /// Deletes an element and what is in it. One with `@leaving` in its styles is still seen until
    /// that is over, but for everything else it is gone.
    pub fn remove(&self, id: NodeId) {
        if !self.exists(id) {
            return;
        }
        let refocus = self.edit(|s| {
            let mut refocus = None;
            let mut stack = vec![id];
            while let Some(id) = stack.pop() {
                let Some(node) = s.nodes.get(id) else { continue };
                stack.extend(&node.children);
                s.window_listeners.retain(|l| *l != id);
                s.resize_listeners.retain(|l| *l != id);
                if s.focused == Some(id) {
                    s.focused = None;
                }
                if s.caret_in == Some(id) {
                    s.caret_in = None;
                }
                if let Some(i) = s.before_layer.iter().position(|(layer, _)| *layer == id) {
                    refocus = s.before_layer.remove(i).1;
                }
            }
            if s.focused.is_none() && !s.focus_within.is_empty() {
                s.mark_focus_within();
            }
            for held in [s.pointer.pressed, s.pointer.captured].into_iter().flatten() {
                if s.path(held).contains(&id) {
                    (s.pointer.pressed, s.pointer.captured) = (None, None);
                }
            }
            refocus
        });
        if !self.keep_leaving(id) {
            self.erase(id);
        }
        if let Some(id) = refocus.filter(|id| self.exists(*id)) {
            self.focus(Some(id));
        }
    }

    /// Without a trace, however it wanted to leave.
    pub(crate) fn erase(&self, id: NodeId) {
        self.edit(|s| {
            let Some(parent) = s.nodes.get(id).map(|n| n.parent) else { return };
            let parent = parent.filter(|p| s.nodes.contains_key(*p));
            if let Some(parent) = parent {
                s.nodes[parent].children.retain(|c| *c != id);
            }
            let mut stack = vec![id];
            while let Some(id) = stack.pop() {
                let Some(node) = s.nodes.remove(id) else { continue };
                stack.extend(node.children);
                s.restyle.remove(&id);
                s.moving.remove(&id);
                s.layers.retain(|l| *l != id);
            }
            if let Some(parent) = parent {
                s.reshape(parent);
                s.find_boxes(parent);
                s.dirty_layout(parent);
            }
            s.reflow = true;
        });
    }

    /// Not for one that is only still seen while it leaves.
    pub fn exists(&self, id: NodeId) -> bool {
        self.read(|s| s.nodes.get(id).is_some_and(|n| !n.gone))
    }
    pub fn tag(&self, id: NodeId) -> Tag {
        self.read(|s| s.nodes[id].tag)
    }
    /// How many elements there are, for tests that look for leaks. Those that leave count.
    pub fn len(&self) -> usize {
        self.read(|s| s.nodes.len())
    }
    pub fn is_empty(&self) -> bool {
        false
    }
    pub fn parent(&self, id: NodeId) -> Option<NodeId> {
        self.read(|s| s.nodes.get(id)?.parent)
    }
    pub fn children(&self, id: NodeId) -> Vec<NodeId> {
        self.read(|s| s.nodes[id].children.iter().copied().filter(|c| !s.nodes[*c].gone).collect())
    }
    /// From the element up to the root.
    pub(crate) fn path(&self, id: NodeId) -> Vec<NodeId> {
        self.read(|s| s.path(id))
    }

    pub fn set_handlers(&self, id: NodeId, handlers: Vec<Handler>) {
        // Handlers change nothing that is drawn, so this asks for no frame.
        let mut s = self.0.state.borrow_mut();
        let keep = |list: &mut Vec<NodeId>, wanted: bool| match list.iter().position(|l| *l == id) {
            None if wanted => list.push(id),
            Some(i) if !wanted => drop(list.remove(i)),
            _ => {}
        };
        keep(&mut s.window_listeners, handlers.iter().any(|h| h.on.window));
        keep(&mut s.resize_listeners, handlers.iter().any(|h| h.on.kind == EventKind::Resize));
        s.nodes[id].handlers = handlers;
    }
    pub(crate) fn handlers(&self, id: NodeId, kind: EventKind, pick: &dyn Fn(&On) -> bool) -> Vec<Handler> {
        self.read(|s| {
            let Some(node) = s.nodes.get(id) else { return vec![] };
            node.handlers.iter().filter(|h| h.on.kind == kind && pick(&h.on)).cloned().collect()
        })
    }
    pub(crate) fn window_listeners(&self) -> Vec<NodeId> {
        self.read(|s| s.window_listeners.clone())
    }

    pub fn set(&self, id: NodeId, attr: Attr) {
        if let Attr::Value(text) = &attr {
            let same = self.read(|s| s.nodes[id].editor.as_ref().is_some_and(|e| e.text() == *text));
            if !same {
                self.edit(|s| {
                    if let Some(editor) = &mut s.nodes[id].editor {
                        editor.set_text(text);
                    }
                    s.dirty_layout(id);
                });
            }
            return;
        }
        if let Attr::Tree(Some(inner)) = &attr {
            inner.set_host(Rc::new(Outside(Rc::downgrade(&self.0))));
        }
        if let Attr::Page(Some(page)) = &attr {
            page.set_tree(self);
        }
        self.edit(|s| s.set(id, attr));
    }

    /// The embedded tree under a point, and the point in it.
    pub(crate) fn embedded(&self, id: NodeId, p: Point) -> Option<(Tree, Point)> {
        self.read(|s| {
            let node = s.nodes.get(id)?;
            let at = node.placed.transform.inverse()?.apply(p);
            let content = node.content_rect();
            Some((node.attrs.tree.clone()?, Point::new(at.x - content.x, at.y - content.y)))
        })
    }

    /// Puts an attribute back to what it is when nobody sets it.
    pub fn reset(&self, id: NodeId, kind: AttrKind) {
        self.edit(|s| {
            let attrs = &mut s.nodes[id].attrs;
            match kind {
                AttrKind::Label => attrs.label = None,
                AttrKind::Role => attrs.role = None,
                AttrKind::Focusable => attrs.focusable = None,
                AttrKind::Shortcut => attrs.shortcut = None,
                AttrKind::ViewBox => attrs.view_box = None,
                AttrKind::Stroke => attrs.stroke = None,
                AttrKind::OnEdit => attrs.on_edit = None,
                AttrKind::OnCheck => attrs.on_check = None,
                AttrKind::Indeterminate => s.set(id, Attr::Indeterminate(false)),
                AttrKind::Masked => s.set(id, Attr::Masked(false)),
                AttrKind::InputMode => attrs.typing.mode = Default::default(),
                AttrKind::Capitals => attrs.typing.set_capitals(None),
                AttrKind::Corrects => attrs.typing.set_corrects(None),
                AttrKind::Expanded => attrs.expanded = None,
                AttrKind::Chosen => attrs.chosen = None,
                AttrKind::Level => attrs.level = None,
                AttrKind::Sort => attrs.sort = None,
                AttrKind::Checked => {
                    attrs.checked = None;
                    s.set_state(id, State::Checked, false);
                }
                AttrKind::Value => {}
                AttrKind::Styles => s.set(id, Attr::Styles(vec![])),
                AttrKind::Disabled => s.set(id, Attr::Disabled(false)),
                AttrKind::Placeholder => s.set(id, Attr::Placeholder("".into())),
                AttrKind::ReadOnly => attrs.read_only = false,
                AttrKind::AutoFocus => attrs.auto_focus = false,
                AttrKind::Image => s.set(id, Attr::Image(None)),
                AttrKind::Draw => attrs.draw = None,
                AttrKind::Tree => (attrs.tree, attrs.embedded) = (None, None),
                AttrKind::Page => attrs.page = None,
                AttrKind::Path => attrs.path = "".into(),
                AttrKind::Range => attrs.range = None,
                AttrKind::Modal => attrs.modal = false,
                AttrKind::KeepsPlace => {
                    attrs.keeps_place = None;
                    s.nodes[id].seen.clear();
                }
                AttrKind::Decorative => attrs.decorative = false,
                AttrKind::Caret => s.set(id, Attr::Caret(None)),
                AttrKind::Selected => attrs.selected = None,
            }
        });
    }

    /// The text of an input.
    pub fn value_of(&self, id: NodeId) -> Option<String> {
        self.read(|s| s.nodes.get(id)?.editor.as_ref().map(|e| e.text()))
    }

    /// Where an element is drawn, transforms included. As of the last frame.
    pub fn bounds(&self, id: NodeId) -> Option<Rect> {
        self.read(|s| {
            let placed = &s.nodes.get(id)?.placed;
            Some(placed.transform.bounds(placed.rect))
        })
    }

    /// Scrolls whatever is around the element so that it shows.
    pub fn scroll_into_view(&self, id: NodeId) {
        self.scroll_into_view_at(id, Spot::Nearest);
    }
    /// The same, with a choice of where it ends up, as far as there is enough to scroll.
    pub fn scroll_into_view_at(&self, id: NodeId, spot: Spot) {
        self.edit(|s| s.scroll_into_view(id, spot));
    }

    /// The offset in a `text` nearest to a point of the window.
    pub fn offset_at(&self, id: NodeId, p: Point) -> Option<usize> {
        self.0.state.borrow_mut().in_paragraph(id, |paragraph, at, inverse| {
            let p = inverse.apply(p);
            paragraph.offset_at(p.x - at.x, p.y - at.y)
        })
    }
    /// Where the caret is, or would be, at an offset in a `text`. In the window.
    pub fn caret_rect(&self, id: NodeId, offset: usize) -> Option<Rect> {
        self.0.state.borrow_mut().text_caret(id, offset)
    }

    pub fn cursor(&self) -> Cursor {
        self.read(|s| {
            for id in &s.pointer.hovered {
                let Some(node) = s.nodes.get(*id) else { continue };
                match node.sheet.cursor {
                    Cursor::Auto => {}
                    cursor => return cursor,
                }
            }
            Cursor::Default
        })
    }

    #[doc(hidden)]
    pub fn set_origin(&self, id: NodeId, origin: Origin) {
        if let Some(node) = self.0.state.borrow_mut().nodes.get_mut(id) {
            node.origin = origin;
        }
    }
    pub fn origin(&self, id: NodeId) -> Origin {
        self.read(|s| s.nodes.get(id).map(|n| n.origin)).unwrap_or_default()
    }
    /// The `label` of an element.
    pub fn label_of(&self, id: NodeId) -> Option<Str> {
        self.read(|s| s.nodes.get(id)?.attrs.label.clone())
    }

    /// The strings in an element, joined.
    pub fn text_of(&self, id: NodeId) -> String {
        self.read(|s| {
            let mut out = String::new();
            s.collect_text(id, &mut out);
            out
        })
    }
}

impl Inner {
    pub fn path(&self, id: NodeId) -> Vec<NodeId> {
        std::iter::successors(Some(id), |id| self.nodes.get(*id)?.parent)
            .filter(|id| self.nodes.contains_key(*id))
            .collect()
    }

    pub fn collect_text(&self, id: NodeId, out: &mut String) {
        let Some(node) = self.nodes.get(id) else { return };
        out.push_str(&node.chars);
        let mut inline = true;
        for &child in &node.children {
            if self.nodes[child].gone {
                continue;
            }
            let is_inline = self.nodes[child].is_inline();
            if !(inline && is_inline) && !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
            }
            inline = is_inline;
            self.collect_text(child, out);
        }
    }

    /// The text of this element changed, or how it looks: shape its paragraph again.
    pub fn reshape(&mut self, id: NodeId) {
        let mut at = Some(id);
        while let Some(id) = at {
            let node = &mut self.nodes[id];
            node.paragraph = None;
            if !node.is_inline() {
                // The paragraph of strings in a box belongs to the first of them.
                for child in node.children.clone() {
                    if self.nodes[child].tag == Tag::Chars {
                        self.nodes[child].paragraph = None;
                        self.nodes[child].cache.clear();
                    }
                }
                self.dirty_layout(id);
                return;
            }
            at = node.parent;
        }
    }

    pub fn find_boxes(&mut self, id: NodeId) {
        let node = &self.nodes[id];
        let mut boxes = Vec::new();
        if node.tag != Tag::Text && !node.is_inline() {
            let mut in_row = false;
            for &child in &node.children {
                let tag = self.nodes[child].tag;
                let inline = self.nodes[child].is_inline();
                if tag != Tag::Layer && !(inline && in_row) {
                    boxes.push(child);
                }
                in_row = inline;
            }
        }
        self.nodes[id].boxes = boxes;
    }

    /// Forgets the sizes that may depend on this element's.
    pub fn dirty_layout(&mut self, id: NodeId) {
        self.reflow = true;
        let mut at = Some(id);
        while let Some(id) = at {
            let Some(node) = self.nodes.get_mut(id) else { break };
            // An empty cache with the way up already cleared would be a good place to stop, but
            // an element that has not been laid out yet also has one.
            node.cache.clear();
            at = node.parent;
        }
    }

    pub fn set_state(&mut self, id: NodeId, state: State, on: bool) {
        let Some(node) = self.nodes.get_mut(id) else { return };
        if node.is.has(state) != on {
            node.is.set(state, on);
            if node.asks.has(state) {
                self.restyle.insert(id);
            }
        }
    }

    fn unfocus(&mut self, id: NodeId) {
        self.focused = None;
        self.set_state(id, State::Focus, false);
        self.set_state(id, State::FocusVisible, false);
        self.mark_focus_within();
    }

    pub fn set(&mut self, id: NodeId, attr: Attr) {
        let node = &mut self.nodes[id];
        match attr {
            Attr::Styles(styles) => {
                if node.styles != styles {
                    node.styles = styles;
                    self.note_questions(id);
                    self.restyle.insert(id);
                }
            }
            Attr::Label(label) => node.attrs.label = Some(label),
            Attr::Role(role) => node.attrs.role = Some(role),
            Attr::Disabled(on) => {
                node.attrs.disabled = on;
                self.set_state(id, State::Disabled, on);
                if on && self.focused == Some(id) {
                    self.unfocus(id);
                }
            }
            Attr::Checked(on) => {
                node.attrs.checked = Some(on);
                self.set_state(id, State::Checked, on);
            }
            Attr::Indeterminate(on) => {
                node.attrs.indeterminate = on;
                self.set_state(id, State::Indeterminate, on);
            }
            Attr::InputMode(mode) => node.attrs.typing.mode = mode,
            Attr::Capitals(to) => node.attrs.typing.set_capitals(to),
            Attr::Corrects(to) => node.attrs.typing.set_corrects(to),
            Attr::Masked(on) => {
                node.attrs.masked = on;
                if let Some(editor) = &mut node.editor {
                    editor.set_masked(on);
                    self.dirty_layout(id);
                }
            }
            Attr::Expanded(on) => node.attrs.expanded = Some(on),
            Attr::Chosen(on) => node.attrs.chosen = Some(on),
            Attr::Level(level) => node.attrs.level = Some(level.max(1) as u32),
            Attr::Sort(sort) => node.attrs.sort = Some(sort),
            Attr::Placeholder(text) => {
                node.attrs.placeholder = text;
                node.paragraph = None;
            }
            Attr::Value(_) => unreachable!("handled by `Tree::set`"),
            Attr::ReadOnly(on) => node.attrs.read_only = on,
            Attr::Focusable(on) => {
                node.attrs.focusable = Some(on);
                if !on && self.focused == Some(id) {
                    self.unfocus(id);
                }
            }
            Attr::AutoFocus(on) => {
                // Only when it appears; later it would steal the focus.
                if on && !node.styled {
                    self.focus_next_frame = Some(id);
                }
                node.attrs.auto_focus = on;
            }
            Attr::Shortcut(keys) => node.attrs.shortcut = Some(keys),
            Attr::Image(image) => {
                if node.attrs.image != image {
                    node.attrs.image = image;
                    self.dirty_layout(id);
                }
            }
            Attr::Draw(draw) => node.attrs.draw = draw,
            Attr::Tree(tree) => (node.attrs.tree, node.attrs.embedded) = (tree, None),
            Attr::Page(page) => node.attrs.page = page,
            Attr::Path(path) => node.attrs.path = path,
            Attr::ViewBox(size) => node.attrs.view_box = Some(size),
            Attr::Stroke(width) => node.attrs.stroke = Some(width),
            Attr::Range(range) => node.attrs.range = range,
            Attr::Modal(on) => node.attrs.modal = on,
            Attr::KeepsPlace(on) => node.attrs.keeps_place = Some(on),
            Attr::Decorative(on) => node.attrs.decorative = on,
            Attr::Caret(at) => {
                if std::mem::replace(&mut node.attrs.caret, at) != at {
                    if at.is_some() {
                        self.caret_in = Some(id);
                        self.caret_since = clock::now();
                        self.show_caret = true;
                    } else if self.caret_in == Some(id) {
                        self.caret_in = None;
                    }
                }
            }
            Attr::Selected(range) => node.attrs.selected = range,
            Attr::OnEdit(f) => node.attrs.on_edit = Some(f),
            Attr::OnCheck(f) => node.attrs.on_check = Some(f),
        }
        self.repaint = true;
    }

    /// Remembers which states and conditions an element's styles ask about.
    pub fn note_questions(&mut self, id: NodeId) {
        let node = &mut self.nodes[id];
        let (mut asks, mut surroundings, mut leaves) = (States::default(), false, false);
        let mut look = |decl: &Decl| match decl {
            Decl::When(state, _) => asks.set(*state, true),
            Decl::If(..) => surroundings = true,
            Decl::Leaving(_) => leaves = true,
            _ => {}
        };
        for style in crate::restyle::defaults(node.tag).iter().chain(&node.styles) {
            earkeep_framework_style::live::decls(style).iter().for_each(|d| d.visit(&mut look));
        }
        node.asks = asks;
        node.asks_surroundings = surroundings;
        node.leaves = leaves;
    }

    pub fn scroll_into_view(&mut self, id: NodeId, spot: Spot) {
        let Some(node) = self.nodes.get(id) else { return };
        self.show_rect(id, node.placed.rect, spot);
    }

    /// Scrolls whatever is around the element so that a part of it shows, which is given in the
    /// window, before transforms. Returns whether it scrolled.
    pub fn show_rect(&mut self, id: NodeId, mut rect: Rect, spot: Spot) -> bool {
        let mut scrolled = false;
        // A keyboard that lies over the page hides what is below this.
        let keyboard = self.size.1 - self.covered.keyboard;
        for up in self.path(id).into_iter().skip(1) {
            let node = &mut self.nodes[up];
            let mut limit = node.scroll_limit();
            // As in CSS: code scrolls what is hidden, and nothing scrolls what just hangs out.
            let stays = |o: Overflow| matches!(o, Overflow::Visible | Overflow::Clip);
            if stays(node.sheet.overflow_x) {
                limit.x = 0.0;
            }
            if stays(node.sheet.overflow_y) && node.tag != Tag::TextArea {
                limit.y = 0.0;
            }
            if limit == Point::default() {
                continue;
            }
            let mut view = node.placed.rect.inset(node.borders());
            if view.y < keyboard {
                view.h = view.h.min(keyboard - view.y);
            }
            let nudge = |start: f32, end: f32, from: f32, to: f32| {
                if start < from || end - start > to - from { start - from } else { (end - to).max(0.0) }
            };
            let down = match spot {
                Spot::Nearest => nudge(rect.y, rect.bottom(), view.y, view.bottom()),
                Spot::Start => rect.y - view.y,
                Spot::Center => rect.y + rect.h / 2.0 - view.y - view.h / 2.0,
                Spot::End => rect.bottom() - view.bottom(),
            };
            let old = node.scroll;
            node.scroll.x = (old.x + nudge(rect.x, rect.right(), view.x, view.right())).clamp(0.0, limit.x);
            node.scroll.y = (old.y + down).clamp(0.0, limit.y);
            rect.x += old.x - node.scroll.x;
            rect.y += old.y - node.scroll.y;
            scrolled |= old != node.scroll;
        }
        scrolled
    }
}

/// Where an element that is scrolled into view ends up, as with `block` of `scrollIntoView` in browsers.
/// To the sides it always scrolls as little as it can.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Spot {
    /// Scrolls as little as it can, and not at all when all of it shows.
    #[default]
    Nearest,
    /// At the top.
    Start,
    Center,
    /// At the bottom.
    End,
}

/// A handle for code to an element, set by `ref={…}` while it is drawn.
#[derive(Clone, Default)]
pub struct ElementRef(Rc<RefCell<Option<(Weak<Shared>, NodeId)>>>);

impl ElementRef {
    #[doc(hidden)]
    pub fn set(&self, tree: &Tree, id: NodeId) {
        *self.0.borrow_mut() = Some((Rc::downgrade(&tree.0), id));
    }
    #[doc(hidden)]
    pub fn unset(&self, id: NodeId) {
        let mut slot = self.0.borrow_mut();
        if slot.as_ref().is_some_and(|(_, old)| *old == id) {
            *slot = None;
        }
    }
    fn get(&self) -> Option<(Tree, NodeId)> {
        let slot = self.0.borrow();
        let (tree, id) = slot.as_ref()?;
        Some((Tree(tree.upgrade()?), *id))
    }
    pub fn focus(&self) {
        if let Some((tree, id)) = self.get() {
            tree.focus(Some(id));
        }
    }
    /// Runs the `animation` of a style on the element, on top of what its own styles do. The
    /// `@keyframes` are in that style.
    pub fn play(&self, style: &Style) -> Playing {
        self.get().map_or_else(Playing::none, |(tree, id)| tree.play(id, style))
    }
    pub fn scroll_into_view(&self) {
        if let Some((tree, id)) = self.get() {
            tree.scroll_into_view(id);
        }
    }
    /// The same, with a choice of where it ends up.
    pub fn scroll_into_view_at(&self, spot: Spot) {
        if let Some((tree, id)) = self.get() {
            tree.scroll_into_view_at(id, spot);
        }
    }
    /// The size of the window it is in.
    pub fn window(&self) -> Option<(f32, f32)> {
        self.get().map(|(tree, _)| tree.size())
    }
    /// Where it was drawn in the last frame.
    pub fn bounds(&self) -> Option<Rect> {
        let (tree, id) = self.get()?;
        tree.bounds(id)
    }
    /// The offset in a `text` nearest to a point of the window.
    pub fn offset_at(&self, p: Point) -> Option<usize> {
        let (tree, id) = self.get()?;
        tree.offset_at(id, p)
    }
    /// Where the caret is, or would be, at an offset in a `text`. In the window.
    pub fn caret_rect(&self, offset: usize) -> Option<Rect> {
        let (tree, id) = self.get()?;
        tree.caret_rect(id, offset)
    }
}

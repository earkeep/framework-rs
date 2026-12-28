use std::{cell::Cell, fmt, rc::Rc};

use earkeep_framework_scene::{Point, Rect};
use earkeep_framework_style::Str;

use crate::{NodeId, Tag, Tree};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventKind {
    Click,
    DoubleClick,
    ContextMenu,
    PointerDown,
    PointerMove,
    PointerUp,
    PointerEnter,
    PointerLeave,
    Wheel,
    KeyDown,
    KeyUp,
    /// The text of an input was edited.
    Input,
    /// An input method finished a text, and the focused element is no input. `value` has it.
    Commit,
    /// A checkbox was toggled, or an input was edited and then left.
    Change,
    Submit,
    Focus,
    Blur,
    /// Esc, or a click beside the content of a layer.
    Dismiss,
    /// The element has another size than in the last frame, or has one for the first time.
    Resize,
    /// A transition of the element came to its end.
    TransitionEnd,
    /// An animation of the element came to its end. `value` has the name of its keyframes.
    AnimationEnd,
}

impl EventKind {
    fn bubbles(self) -> bool {
        use EventKind::*;
        !matches!(self, PointerEnter | PointerLeave | Focus | Blur | Dismiss | Resize)
    }
}

/// When a handler listens: the event, and the modifiers written after `$`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct On {
    pub kind: EventKind,
    /// On the way down, before the elements inside.
    pub capture: bool,
    pub prevent: bool,
    pub stop: bool,
    /// Only when the event happened on this element and not inside it.
    pub only_self: bool,
    /// Anywhere in the window.
    pub window: bool,
}

impl On {
    pub const fn new(kind: EventKind) -> Self {
        Self { kind, capture: false, prevent: false, stop: false, only_self: false, window: false }
    }
}

#[derive(Clone)]
pub struct Handler {
    pub on: On,
    pub call: Rc<dyn Fn(&Event)>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Button {
    #[default]
    Left,
    Right,
    Middle,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    /// Cmd on a Mac, the Windows key elsewhere.
    pub meta: bool,
}
impl Modifiers {
    pub const NONE: Modifiers = Modifiers { shift: false, ctrl: false, alt: false, meta: false };
    pub const SHIFT: Modifiers = Modifiers { shift: true, ..Self::NONE };
    /// The key for commands on this system: Cmd on a Mac, Ctrl elsewhere.
    pub const CMD: Modifiers = if cfg!(target_vendor = "apple") {
        Modifiers { meta: true, ..Self::NONE }
    } else {
        Modifiers { ctrl: true, ..Self::NONE }
    };

    pub fn cmd(self) -> bool {
        if cfg!(target_vendor = "apple") { self.meta } else { self.ctrl }
    }
    /// The key that moves by words: Alt on a Mac, Ctrl elsewhere.
    pub fn word(self) -> bool {
        if cfg!(target_vendor = "apple") { self.alt } else { self.ctrl }
    }
}

/// A key as the DOM names it: `Enter`, `ArrowLeft`, `a`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyPress {
    pub key: Str,
    /// What it types, if anything.
    pub text: Option<Str>,
    pub modifiers: Modifiers,
    pub repeat: bool,
}
impl KeyPress {
    /// `Enter`, `a`, `Space`, `cmd+shift+z`. `cmd` is Ctrl where there is no Cmd.
    pub fn parse(keys: &str) -> Result<Self, String> {
        let mut modifiers = Modifiers::NONE;
        let mut key = keys;
        while let Some((modifier, rest)) = key.split_once('+').filter(|(_, rest)| !rest.is_empty()) {
            match modifier {
                "cmd" => (modifiers.meta, modifiers.ctrl) = (Modifiers::CMD.meta, Modifiers::CMD.ctrl),
                "ctrl" => modifiers.ctrl = true,
                "alt" => modifiers.alt = true,
                "shift" => modifiers.shift = true,
                other => return Err(format!("no modifier `{other}`: there are cmd, ctrl, alt and shift")),
            }
            key = rest;
        }
        let key = if key == "Space" { " " } else { key };
        let text = (key.chars().count() == 1).then(|| key.into());
        Ok(KeyPress { key: key.into(), text, modifiers, repeat: false })
    }
}

pub struct Event {
    pub kind: EventKind,
    /// In the window.
    pub position: Point,
    pub button: Button,
    /// How many clicks came in a row.
    pub clicks: u32,
    /// For `wheel`, in pixels.
    pub delta: Point,
    pub key: KeyPress,
    pub modifiers: Modifiers,
    /// For `pointerup`: the system took the pointer away, such as for a pinch, and it was no press.
    pub is_cancelled: bool,
    pub target: NodeId,
    pub(crate) value: Option<String>,
    pub(crate) checked: bool,
    pub(crate) current: Cell<NodeId>,
    pub(crate) stopped: Cell<bool>,
    pub(crate) prevented: Cell<bool>,
    pub(crate) tree: Tree,
}

impl fmt::Debug for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Event").field("kind", &self.kind).field("position", &self.position).finish_non_exhaustive()
    }
}

impl Event {
    pub(crate) fn new(tree: &Tree, kind: EventKind, target: NodeId) -> Self {
        Self {
            kind,
            position: Point::default(),
            button: Button::Left,
            clicks: 0,
            delta: Point::default(),
            key: KeyPress::default(),
            modifiers: Modifiers::default(),
            is_cancelled: false,
            target,
            value: None,
            checked: false,
            current: Cell::new(target),
            stopped: Cell::new(false),
            prevented: Cell::new(false),
            tree: tree.clone(),
        }
    }

    /// Puts a text on the clipboard.
    pub fn copy(&self, text: &str) {
        self.tree.host().copy(text);
    }
    /// Shows a page of the web in the person's browser: an address with `https:` or `http:`, or a letter to write with
    /// `mailto:`. Others are ignored, as they could start any program.
    pub fn open(&self, url: &str) {
        let is_safe = ["https:", "http:", "mailto:"]
            .iter()
            .any(|s| url.get(..s.len()).is_some_and(|u| u.eq_ignore_ascii_case(s)));
        if is_safe {
            self.tree.host().open(url);
        }
    }
    /// The text on the clipboard.
    pub fn paste(&self) -> Option<String> {
        self.tree.host().paste()
    }
    /// The text of the input this is about.
    pub fn value(&self) -> String {
        self.value.clone().or_else(|| self.tree.value_of(self.target)).unwrap_or_default()
    }
    /// What the checkbox is changing to.
    pub fn checked(&self) -> bool {
        self.checked
    }
    /// Ends the event's way through the tree.
    pub fn stop(&self) {
        self.stopped.set(true);
    }
    /// Keeps the framework from doing what it does by default, such as typing the key.
    pub fn prevent_default(&self) {
        self.prevented.set(true);
    }
    /// The element whose handler is running.
    pub fn current(&self) -> NodeId {
        self.current.get()
    }
    /// Whether the key goes to a field that takes text.
    pub fn is_typing(&self) -> bool {
        self.tree.exists(self.target) && matches!(self.tree.tag(self.target), Tag::Input | Tag::TextArea)
    }
    /// Where the current element is, in the window.
    pub fn bounds(&self) -> Rect {
        self.tree.bounds(self.current.get()).unwrap_or_default()
    }
    /// The position from the current element's top left corner.
    pub fn local(&self) -> Point {
        let bounds = self.bounds();
        self.position - Point::new(bounds.x, bounds.y)
    }
    /// Sends the pointer's moves to the current element until the button is released, wherever
    /// the pointer goes. For dragging.
    pub fn capture_pointer(&self) {
        self.tree.capture(self.current.get());
    }
}

/// Sends an event down and up the path from the window to `event.target`. Returns false if a
/// handler prevented the default.
pub(crate) fn dispatch(tree: &Tree, event: &Event) -> bool {
    let call = |node: NodeId, pick: &dyn Fn(&On) -> bool| {
        event.current.set(node);
        // Taken out first: a handler may change the element it is on.
        for handler in tree.handlers(node, event.kind, pick) {
            if handler.on.only_self && node != event.target {
                continue;
            }
            if handler.on.prevent {
                event.prevented.set(true);
            }
            if handler.on.stop {
                event.stopped.set(true);
            }
            (handler.call)(event);
        }
    };
    let path = tree.path(event.target);
    for node in tree.window_listeners() {
        call(node, &|on| on.window && on.capture);
    }
    for &node in path.iter().rev() {
        if event.stopped.get() {
            break;
        }
        call(node, &|on| on.capture && !on.window);
    }
    for &node in &path {
        if event.stopped.get() || (!event.kind.bubbles() && node != event.target) {
            break;
        }
        call(node, &|on| !on.capture && !on.window);
    }
    if !event.stopped.get() {
        for node in tree.window_listeners() {
            call(node, &|on| on.window && !on.capture);
        }
    }
    !event.prevented.get()
}

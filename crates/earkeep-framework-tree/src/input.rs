//! What a host tells the tree, and what elements do by themselves.

use std::{rc::Rc, time::Duration};
use unicode_segmentation::UnicodeSegmentation;

use earkeep_framework_lifecycle::clock;
use earkeep_framework_scene::{Affine, Point, Rect};
use earkeep_framework_style::{AppRegion, State};
use earkeep_framework_text::{Editor, Move};

use crate::{
    Button, Event, EventKind, Handler, KeyPress, Modifiers, NodeId, Tag, Tree, Typing, event::dispatch, grips::Aim,
    node::SCROLLBAR, tree::Inner,
};

const MULTI_CLICK: Duration = Duration::from_millis(400);

/// The text of the input that has the focus, and its selection.
#[derive(Clone, Debug, PartialEq)]
pub struct Written {
    pub id: NodeId,
    pub text: String,
    /// The anchor and the focus, in characters.
    pub caret: (usize, usize),
    /// Whether an input method is composing something, which `text` is without.
    pub is_composing: bool,
    pub is_masked: bool,
    pub is_multiline: bool,
}

/// How many letters as people see them `wanted` reaches into, how much further the last one goes, and that one.
fn letters_in<'a>(
    letters: impl Iterator<Item = &'a str>,
    wanted: usize,
    len: &impl Fn(char) -> usize,
) -> (usize, usize, &'a str) {
    let (mut taken, mut times, mut last) = (0, 0, "");
    for letter in letters {
        if taken >= wanted {
            break;
        }
        (taken, times, last) = (taken + letter.chars().map(len).sum::<usize>(), times + 1, letter);
    }
    // What is left goes on in the paragraph before or after, which is not known here.
    if taken < wanted { (times + wanted - taken, 0, "") } else { (times, taken - wanted, last) }
}

/// What is around the caret of a `text` that the app writes in by itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AroundCaret {
    /// The last words before it, or before what is selected.
    pub before: String,
    /// Whether there is more before those.
    pub is_cut: bool,
    /// The rest of the word that it is in.
    pub after: String,
    /// Whether something is selected, which the next letter replaces.
    pub is_selected: bool,
}

impl Tree {
    fn pointer_event(&self, kind: EventKind, target: NodeId, p: Point, button: Button, modifiers: Modifiers) -> Event {
        Event { position: p, button, modifiers, ..Event::new(self, kind, target) }
    }

    pub(crate) fn capture(&self, id: NodeId) {
        self.edit(|s| s.pointer.captured = Some(id));
    }

    pub fn hit_test(&self, p: Point) -> Option<NodeId> {
        self.read(|s| s.hit(p))
    }

    /// The page of a `webview` that a point is on, if nothing of this page lies over it there.
    pub fn web_at(&self, p: Point) -> Option<u64> {
        // The system may ask in the middle of anything.
        let hit = {
            let s = self.0.state.try_borrow().ok()?;
            let hit = s.hit(p).filter(|_| s.scrollbar_at(p).is_none())?;
            if s.nodes[hit].tag == Tag::WebView {
                return Some(s.nodes[hit].attrs.page.as_ref()?.id());
            }
            hit
        };
        let (inner, p) = self.embedded(hit, p)?;
        inner.web_at(p)
    }
    /// [`Tree::web_at`] for who must not keep the tree alive.
    pub fn web_finder(&self) -> impl Fn(Point) -> Option<u64> + 'static {
        let tree = Rc::downgrade(&self.0);
        move |p| Tree(tree.upgrade()?).web_at(p)
    }
    /// [`Tree::key_pressed`] for who must not keep the tree alive.
    pub fn key_taker(&self) -> impl Fn(KeyPress) -> bool + 'static {
        let tree = Rc::downgrade(&self.0);
        move |press| tree.upgrade().is_some_and(|tree| Tree(tree).key_pressed(press))
    }
    /// The page of the `webview` with the focus.
    pub fn focused_web(&self) -> Option<u64> {
        let id = self.focused()?;
        if let Some((inner, _)) = self.embedded(id, Point::default()) {
            return inner.focused_web();
        }
        self.read(|s| Some(s.nodes[id].attrs.page.as_ref()?.id()))
    }

    /// Looks again at what is under the pointer.
    pub(crate) fn refresh_hover(&self) {
        let (old, new, p) = self.read(|s| {
            let p = s.pointer.position;
            let hit = p.and_then(|p| s.hit(p));
            (s.pointer.hovered.clone(), hit.map(|h| s.path(h)).unwrap_or_default(), p.unwrap_or_default())
        });
        if old == new {
            return;
        }
        {
            let mut s = self.0.state.borrow_mut();
            for id in old.iter().filter(|id| !new.contains(id)) {
                s.set_state(*id, State::Hover, false);
            }
            for id in &new {
                s.set_state(*id, State::Hover, true);
            }
            s.pointer.hovered = new.clone();
            if !s.restyle.is_empty() {
                drop(s);
                self.request_frame();
            }
        }
        let send = |kind, id: NodeId| {
            if self.exists(id) {
                dispatch(self, &self.pointer_event(kind, id, p, Button::Left, Modifiers::NONE));
            }
        };
        for id in old.iter().filter(|id| !new.contains(id)) {
            if let Some((inner, _)) = self.embedded(*id, p) {
                inner.pointer_left();
            }
        }
        old.iter().filter(|id| !new.contains(id)).for_each(|id| send(EventKind::PointerLeave, *id));
        new.iter().rev().filter(|id| !old.contains(id)).for_each(|id| send(EventKind::PointerEnter, *id));
    }

    pub fn pointer_moved(&self, p: Point, modifiers: Modifiers) {
        self.0.state.borrow_mut().pointer.position = Some(p);
        if let Some((id, vertical, grabbed)) = self.read(|s| s.pointer.scrollbar) {
            self.edit(|s| s.drag_scrollbar(id, vertical, p, grabbed));
            return;
        }
        self.refresh_hover();
        let (captured, pressed) = self.read(|s| (s.pointer.captured, s.pointer.pressed));
        let selects = |id: &NodeId| self.read(|s| s.nodes[*id].editor.is_some() && s.pointer.will_focus.is_none());
        if let Some(id) = pressed.filter(|id| captured.is_none() && selects(id)) {
            self.edit(|s| {
                let at = s.in_text(id, p);
                if let Some(editor) = &mut s.nodes[id].editor {
                    editor.drag(at.x, at.y);
                }
                s.show_caret = true;
            });
        }
        // An embedded tree keeps a drag that began in it.
        let over = captured.or(pressed.filter(|id| self.tag(*id) == Tag::Embed)).or_else(|| self.hit_test(p));
        if let Some((inner, p)) = over.and_then(|id| self.embedded(id, p)) {
            inner.pointer_moved(p, modifiers);
        }
        if let Some(target) = over {
            dispatch(self, &self.pointer_event(EventKind::PointerMove, target, p, Button::Left, modifiers));
        }
    }

    /// Where the pointer is, if it is over the window, and whether it holds something down.
    pub fn pointer(&self) -> Option<(Point, bool)> {
        self.read(|s| {
            let p = &s.pointer;
            Some((p.position?, p.pressed.is_some() || p.captured.is_some() || p.scrollbar.is_some()))
        })
    }

    /// The pointer is outside of the window.
    pub fn pointer_left(&self) {
        self.0.state.borrow_mut().pointer.position = None;
        self.refresh_hover();
    }

    /// Whether a press here is meant for the window: it is on an `app-region: drag`, and nothing in
    /// between wants it.
    pub fn drags_window(&self, p: Point) -> bool {
        use EventKind::{Click, DoubleClick, PointerDown, PointerUp};
        let Some(hit) = self.hit_test(p).filter(|_| self.read(|s| s.scrollbar_at(p).is_none())) else { return false };
        self.read(|s| {
            for node in s.path(hit).into_iter().map(|id| &s.nodes[id]) {
                let takes =
                    |h: &Handler| !h.on.window && [Click, DoubleClick, PointerDown, PointerUp].contains(&h.on.kind);
                let own = node.is_control() || node.can_focus() || node.handlers.iter().any(takes);
                if own || node.tag == Tag::Layer || node.sheet.app_region == AppRegion::NoDrag {
                    return false;
                }
                if node.sheet.app_region == AppRegion::Drag {
                    return true;
                }
            }
            false
        })
    }

    pub fn pointer_pressed(&self, p: Point, button: Button, modifiers: Modifiers) {
        self.press(p, button, modifiers, false, None);
    }

    /// As [`Tree::pointer_pressed`], by a finger. As in browsers, the focus only moves when it lifts: a keyboard on the
    /// screen comes and goes with the focus, and what the finger is on would move away from under it.
    pub fn finger_pressed(&self, p: Point) {
        self.press(p, Button::Left, Modifiers::NONE, true, None);
    }

    /// Clicks are counted if there is no `aim`.
    pub(crate) fn press(&self, p: Point, button: Button, modifiers: Modifiers, is_finger: bool, aim: Option<Aim>) {
        self.let_go();
        self.0.state.borrow_mut().pointer.will_focus = None;
        self.pointer_moved(p, modifiers);
        let grabbed = (button == Button::Left && aim.is_none()).then(|| self.read(|s| s.scrollbar_at(p))).flatten();
        if grabbed.is_some() {
            self.edit(|s| s.pointer.scrollbar = grabbed);
            return;
        }
        let on = aim.and_then(|aim| aim.on).filter(|id| self.exists(*id));
        let Some(target) = on.or_else(|| self.hit_test(p)) else { return };
        let clicks = {
            let mut s = self.0.state.borrow_mut();
            s.by_keyboard = false;
            let now = clock::now();
            let clicks = match s.pointer.last_press {
                Some((then, at, clicks)) if now.saturating_sub(then) < MULTI_CLICK && at.distance(p) < 4.0 => {
                    clicks + 1
                }
                _ => 1,
            };
            let clicks = aim.map_or(clicks, |aim| aim.clicks);
            s.pointer.last_press = Some((now, p, clicks));
            clicks
        };
        let mut event = self.pointer_event(EventKind::PointerDown, target, p, button, modifiers);
        event.clicks = clicks;
        let focuses = dispatch(self, &event);
        if !self.exists(target) || button != Button::Left {
            return;
        }
        let path = self.path(target);
        self.edit(|s| {
            s.pointer.pressed = Some(target);
            path.iter().for_each(|id| s.set_state(*id, State::Active, true));
        });
        // As in browsers, a click still follows.
        if !focuses {
            return;
        }
        let takes = path.iter().copied().find(|id| self.read(|s| s.nodes[*id].can_focus()));
        let waits = is_finger && takes != self.focused();
        if waits {
            self.edit(|s| s.pointer.will_focus = Some(takes));
        } else {
            self.focus(takes);
        }
        if let Some((inner, p)) = self.embedded(target, p) {
            inner.press(p, button, modifiers, is_finger, aim);
        }
        if let Some(id) = takes.filter(|_| !waits) {
            self.place_caret(id, p, clicks, modifiers.shift);
        }
    }

    fn place_caret(&self, id: NodeId, p: Point, clicks: u32, extends: bool) {
        self.settle();
        if !self.exists(id) {
            return;
        }
        self.edit(|s| {
            let at = s.in_text(id, p);
            s.caret_since = clock::now();
            if let Some(editor) = &mut s.nodes[id].editor {
                editor.press(at.x, at.y, clicks, extends);
            }
        });
    }

    pub fn pointer_released(&self, p: Point, button: Button, modifiers: Modifiers) {
        self.0.state.borrow_mut().pointer.position = Some(p);
        if self.read(|s| s.pointer.scrollbar.is_some()) {
            self.edit(|s| s.pointer.scrollbar = None);
            return;
        }
        let (captured, pressed, will_focus) = self.edit(|s| {
            for id in s.nodes.keys().collect::<Vec<_>>() {
                s.set_state(id, State::Active, false);
            }
            (s.pointer.captured.take(), s.pointer.pressed.take(), s.pointer.will_focus.take())
        });
        let clicks = self.read(|s| s.pointer.last_press.map_or(1, |(_, _, clicks)| clicks));
        if let (Some(takes), Some(pressed)) = (will_focus, pressed) {
            // A finger that has left what it was on was no tap.
            let on = takes.unwrap_or(pressed);
            let is_tap = self.hit_test(p).is_some_and(|hit| self.path(hit).contains(&on));
            if captured.is_some() || is_tap {
                self.focus(takes);
                if let Some(id) = takes {
                    self.place_caret(id, p, clicks, modifiers.shift);
                }
            }
        }
        if let Some((inner, p)) = pressed.and_then(|id| self.embedded(id, p)) {
            inner.pointer_released(p, button, modifiers);
        }
        let hit = self.hit_test(p);
        if let Some(target) = captured.or(hit) {
            dispatch(self, &self.pointer_event(EventKind::PointerUp, target, p, button, modifiers));
        }
        let Some(hit) = hit.filter(|h| self.exists(*h)) else { return };
        if button == Button::Right {
            dispatch(self, &self.pointer_event(EventKind::ContextMenu, hit, p, button, modifiers));
            return;
        }
        if clicks == 0 {
            return;
        }
        // As in browsers, a click is on what both the press and the release were in.
        let Some(pressed) = pressed.filter(|id| self.exists(*id)) else { return };
        let above = self.path(pressed);
        let Some(target) = self.path(hit).into_iter().find(|id| above.contains(id)) else { return };
        self.click_at(target, p, clicks, modifiers);
        if clicks == 2 && self.exists(target) {
            dispatch(self, &self.pointer_event(EventKind::DoubleClick, target, p, button, modifiers));
        }
        self.refresh_hover();
    }

    /// The system took the pointer away: what was pressed is let go, and nothing is clicked.
    pub fn pointer_cancelled(&self) {
        let (held, p) = self.edit(|s| {
            for id in s.nodes.keys().collect::<Vec<_>>() {
                s.set_state(id, State::Active, false);
            }
            s.pointer.scrollbar = None;
            s.pointer.will_focus = None;
            let (captured, pressed) = (s.pointer.captured.take(), s.pointer.pressed.take());
            (captured.or(pressed), s.pointer.position.unwrap_or_default())
        });
        let Some(held) = held.filter(|id| self.exists(*id)) else { return };
        if let Some((inner, _)) = self.embedded(held, p) {
            inner.pointer_cancelled();
        }
        let up = self.pointer_event(EventKind::PointerUp, held, p, Button::Left, Modifiers::NONE);
        dispatch(self, &Event { is_cancelled: true, ..up });
        self.pointer_left();
    }

    /// Whether a finger that moves from here scrolls something. It does not on what follows the pointer itself, such as
    /// a slider or a map.
    pub fn scrolls_by_touch(&self, p: Point) -> bool {
        use earkeep_framework_style::Overflow::{Auto, Scroll};
        let Some(hit) = self.hit_test(p) else { return false };
        if self.embedded(hit, p).is_some_and(|(inner, p)| inner.scrolls_by_touch(p)) {
            return true;
        }
        // There a finger that rests selects, and one that moves scrolls.
        let is_text = self.is_text_at(p);
        self.read(|s| {
            for node in s.path(hit).into_iter().map(|id| &s.nodes[id]) {
                let hears = |kind| node.handlers.iter().any(|h| !h.on.window && h.on.kind == kind);
                if hears(EventKind::PointerDown) && hears(EventKind::PointerMove) && !is_text {
                    return false;
                }
                let limit = node.scroll_limit();
                let across = limit.x > 0.0 && matches!(node.sheet.overflow_x, Auto | Scroll);
                let down = matches!(node.sheet.overflow_y, Auto | Scroll) || node.tag == Tag::TextArea;
                if across || (limit.y > 0.0 && down) {
                    return true;
                }
            }
            false
        })
    }

    pub fn wheel(&self, p: Point, delta: Point, modifiers: Modifiers) {
        self.0.state.borrow_mut().pointer.position = Some(p);
        let Some(target) = self.hit_test(p) else { return };
        // As in browsers, these zoom: a trackpad's pinch comes as a wheel with Ctrl.
        let zooms = modifiers.ctrl || modifiers.meta;
        if let Some((inner, p)) = self.embedded(target, p)
            && inner.wheel_scrolls(p, delta, modifiers)
        {
            return;
        }
        let mut event = self.pointer_event(EventKind::Wheel, target, p, Button::Left, modifiers);
        event.delta = delta;
        if dispatch(self, &event) && !zooms {
            // Shift turns the wheel sideways.
            let delta = if modifiers.shift && delta.x == 0.0 { Point::new(delta.y, 0.0) } else { delta };
            self.scroll_from(target, delta);
        }
    }

    /// As [`Tree::wheel`], and returns whether anything scrolled.
    pub fn wheel_scrolls(&self, p: Point, delta: Point, modifiers: Modifiers) -> bool {
        let before = self.read(|s| s.nodes.values().map(|n| n.scroll.x + n.scroll.y).sum::<f32>());
        self.wheel(p, delta, modifiers);
        before != self.read(|s| s.nodes.values().map(|n| n.scroll.x + n.scroll.y).sum::<f32>())
    }

    /// Scrolls the nearest ancestor that can still move in this direction.
    fn scroll_from(&self, id: NodeId, delta: Point) -> bool {
        self.edit(|s| {
            for id in s.path(id) {
                let node = &mut s.nodes[id];
                let (limit, old) = (node.scroll_limit(), node.scroll);
                let scrolls = |o: earkeep_framework_style::Overflow| {
                    matches!(o, earkeep_framework_style::Overflow::Auto | earkeep_framework_style::Overflow::Scroll)
                };
                let types = node.tag == Tag::TextArea;
                if scrolls(node.sheet.overflow_x) {
                    node.scroll.x = (old.x + delta.x).clamp(0.0, limit.x);
                }
                if scrolls(node.sheet.overflow_y) || types {
                    node.scroll.y = (old.y + delta.y).clamp(0.0, limit.y);
                }
                if node.scroll != old {
                    return true;
                }
            }
            false
        })
    }

    /// How far an element is scrolled, and how far it can be.
    pub fn scroll_position(&self, id: NodeId) -> (Point, Point) {
        self.read(|s| (s.nodes[id].scroll, s.nodes[id].scroll_limit()))
    }
    pub fn scroll_to(&self, id: NodeId, to: Point) {
        self.edit(|s| {
            let limit = s.nodes[id].scroll_limit();
            s.nodes[id].scroll = Point::new(to.x.clamp(0.0, limit.x), to.y.clamp(0.0, limit.y));
            // There, whatever was read before.
            s.nodes[id].seen.clear();
        });
    }

    /// A click without a pointer: from the keyboard, a screen reader or a test.
    pub fn click(&self, id: NodeId) {
        let p = self.bounds(id).unwrap_or_default().center();
        self.click_at(id, p, 1, Modifiers::NONE);
    }

    fn click_at(&self, target: NodeId, p: Point, clicks: u32, modifiers: Modifiers) {
        let path = self.path(target);
        if self.read(|s| path.iter().any(|id| s.nodes[*id].attrs.disabled)) {
            return;
        }
        let mut event = self.pointer_event(EventKind::Click, target, p, Button::Left, modifiers);
        event.clicks = clicks;
        // A click beside what is in a layer closes it.
        if self.tag(target) == Tag::Layer {
            dispatch(self, &Event::new(self, EventKind::Dismiss, target));
            if !self.exists(target) {
                return;
            }
        }
        if !dispatch(self, &event) {
            return;
        }
        for id in path {
            if !self.exists(id) {
                return;
            }
            match self.tag(id) {
                Tag::Checkbox => return self.toggle(id),
                Tag::Button => {
                    // A button with nothing to do of its own sends the form it is in.
                    if self.handlers(id, EventKind::Click, &|on| !on.window).is_empty() {
                        self.submit_from(id);
                    }
                    return;
                }
                _ => {}
            }
        }
    }

    fn toggle(&self, id: NodeId) {
        let (on, call, bound) = self.read(|s| {
            let node = &s.nodes[id];
            let on = node.is.has(State::Indeterminate) || !node.is.has(State::Checked);
            (on, node.attrs.on_check.clone(), node.attrs.checked.is_some())
        });
        // What a view says stays true until the view says otherwise.
        if !bound {
            self.edit(|s| s.set_state(id, State::Checked, on));
        }
        if let Some(call) = call {
            call(on);
        }
        if self.exists(id) {
            dispatch(self, &Event { checked: on, ..Event::new(self, EventKind::Change, id) });
        }
    }

    fn submit_from(&self, id: NodeId) -> bool {
        let changed = self.edit(|s| {
            let text = s.nodes[id].editor.as_ref()?.text();
            let changed = text != s.value_at_focus;
            s.value_at_focus = text;
            Some(changed)
        });
        if changed == Some(true) {
            dispatch(self, &Event::new(self, EventKind::Change, id));
        }
        if !self.exists(id) {
            return true;
        }
        let form = self.path(id).into_iter().find(|id| self.tag(*id) == Tag::Form);
        if let Some(form) = form {
            dispatch(self, &Event::new(self, EventKind::Submit, form));
        }
        form.is_some() || changed == Some(true)
    }

    /// Returns whether the key did something, so that the system need not.
    pub fn key_pressed(&self, press: KeyPress) -> bool {
        let shown = self.edit(|s| {
            let modifier = matches!(&*press.key, "Shift" | "Control" | "Alt" | "Meta");
            if !modifier {
                s.by_keyboard = true;
                // What copies or selects all is done with what they hold.
                if !(press.modifiers.cmd() && matches!(&*press.key, "c" | "a")) {
                    s.grips = None;
                }
            }
            s.focused
        });
        if let Some((inner, _)) = shown.and_then(|id| self.embedded(id, Point::default())) {
            // What the story does not use is for the window around it.
            if inner.key_pressed(press.clone()) {
                return true;
            }
        }
        let layer = self.read(|s| s.modal());
        let target = shown.or(layer).unwrap_or_else(|| self.root());
        let event =
            Event { key: press.clone(), modifiers: press.modifiers, ..Event::new(self, EventKind::KeyDown, target) };
        if !dispatch(self, &event) {
            return true;
        }
        if self.run_shortcut(&press) {
            return true;
        }
        let Some(target) = Some(target).filter(|id| self.exists(*id)) else { return true };
        if self.read(|s| s.nodes[target].editor.is_some() && s.focused == Some(target)) && self.type_key(target, &press)
        {
            return true;
        }
        let plain = !(press.modifiers.ctrl || press.modifiers.alt || press.modifiers.meta);
        let tag = self.tag(target);
        match &*press.key {
            "Tab" if plain => self.focus_next(press.modifiers.shift),
            "Escape" => match self.top_layer() {
                Some(layer) => {
                    dispatch(self, &Event::new(self, EventKind::Dismiss, layer));
                }
                None => return false,
            },
            "Enter" | " " if plain && tag == Tag::Button => self.click(target),
            " " if plain && tag == Tag::Checkbox => self.click(target),
            "Enter" if plain && matches!(tag, Tag::Input | Tag::Checkbox) => return self.submit_from(target),
            "Enter" | " " if plain && self.focused() == Some(target) && tag == Tag::Box => self.click(target),
            key => {
                let page = self.size().1 * 0.8;
                let by = match key {
                    "ArrowDown" => Point::new(0.0, 40.0),
                    "ArrowUp" => Point::new(0.0, -40.0),
                    "ArrowRight" => Point::new(40.0, 0.0),
                    "ArrowLeft" => Point::new(-40.0, 0.0),
                    "PageDown" => Point::new(0.0, page),
                    "PageUp" => Point::new(0.0, -page),
                    "Home" => Point::new(0.0, f32::MIN),
                    "End" => Point::new(0.0, f32::MAX),
                    _ => return false,
                };
                return self.scroll_from(target, by);
            }
        }
        true
    }

    /// The Back of a phone, and whether there was something to go back from. What lies over the page closes first; then
    /// the page is asked, with the key `BrowserBack`; then it is as Escape.
    pub fn go_back(&self) -> bool {
        let press = |key: &str| self.key_pressed(KeyPress { key: key.into(), ..KeyPress::default() });
        let went = (self.top_layer().is_some() && press("Escape")) || press("BrowserBack") || press("Escape");
        // Who goes back with a thumb needs no ring to see where the focus is.
        self.edit(|s| s.by_keyboard = false);
        went
    }

    pub fn key_released(&self, press: KeyPress) {
        let target = self.focused().unwrap_or_else(|| self.root());
        let modifiers = press.modifiers;
        dispatch(self, &Event { key: press, modifiers, ..Event::new(self, EventKind::KeyUp, target) });
    }

    fn run_shortcut(&self, press: &KeyPress) -> bool {
        let found = self.read(|s| {
            let typing = s.focused.is_some_and(|id| s.nodes[id].editor.is_some());
            let types = press.text.is_some() && !press.modifiers.cmd() && !press.modifiers.ctrl;
            let inside = s.modal();
            s.nodes.iter().find_map(|(id, node)| {
                let keys = node.attrs.shortcut.as_ref()?;
                let reachable = inside.is_none_or(|modal| s.path(id).contains(&modal));
                let on = !node.attrs.disabled && node.placed.visible && reachable && !(typing && types);
                (on && matches_shortcut(keys, press)).then_some(id)
            })
        });
        if let Some(id) = found {
            self.click(id);
        }
        found.is_some()
    }

    /// Runs `change` on an input's editor, and tells everyone if the text is another one.
    fn edit_text(&self, id: NodeId, change: impl FnOnce(&mut Editor)) {
        let edited = self.edit(|s| {
            s.caret_since = clock::now();
            s.show_caret = true;
            let editor = s.nodes[id].editor.as_mut()?;
            let before = editor.text();
            change(editor);
            let after = editor.text();
            (before != after).then(|| {
                s.grips = None;
                if s.nodes[id].tag == Tag::TextArea {
                    s.dirty_layout(id);
                }
                (after, s.nodes[id].attrs.on_edit.clone())
            })
        });
        if let Some((text, call)) = edited {
            if let Some(call) = call {
                call(&text);
            }
            if self.exists(id) {
                dispatch(self, &Event { value: Some(text), ..Event::new(self, EventKind::Input, id) });
            }
        }
    }

    /// Replaces what is in an input as if the user had: for screen readers and tests.
    pub fn enter_text(&self, id: NodeId, text: &str) {
        if self.read(|s| s.nodes[id].attrs.disabled || s.nodes[id].attrs.read_only) {
            return;
        }
        self.edit_text(id, |editor| {
            editor.select_all();
            editor.insert(text);
        });
    }

    fn type_key(&self, id: NodeId, press: &KeyPress) -> bool {
        let m = press.modifiers;
        let (writes, multiline) = self.read(|s| (!s.nodes[id].attrs.read_only, s.nodes[id].tag == Tag::TextArea));
        let edit = |change: &dyn Fn(&mut Editor)| {
            if writes {
                self.edit_text(id, change);
            }
            true
        };
        let go = |to: Move| {
            self.edit_text(id, |e| e.move_caret(to, m.shift));
            true
        };
        let mac = cfg!(target_vendor = "apple");
        if m.cmd() && !m.alt {
            match press.key.to_lowercase().as_str() {
                "a" => self.edit_text(id, |e| e.select_all()),
                "c" | "x" => {
                    let text = self.read(|s| s.nodes[id].editor.as_ref().and_then(|e| e.selected_text()));
                    if let Some(text) = text {
                        self.host().copy(&text);
                        if &*press.key.to_lowercase() == "x" {
                            edit(&|e| e.insert(""));
                        }
                    }
                }
                "v" => {
                    if let Some(text) = self.host().paste() {
                        edit(&|e| e.insert(&text));
                    }
                }
                "z" if m.shift => return edit(&|e| _ = e.redo()),
                "z" => return edit(&|e| _ = e.undo()),
                "y" if !mac => return edit(&|e| _ = e.redo()),
                "enter" => return self.submit_from(id),
                "arrowleft" if mac => return go(Move::LineStart),
                "arrowright" if mac => return go(Move::LineEnd),
                "arrowup" if mac => return go(Move::TextStart),
                "arrowdown" if mac => return go(Move::TextEnd),
                "backspace" if mac => return edit(&|e| e.delete(Move::LineStart)),
                "arrowleft" => return go(Move::WordLeft),
                "arrowright" => return go(Move::WordRight),
                "home" => return go(Move::TextStart),
                "end" => return go(Move::TextEnd),
                "backspace" => return edit(&|e| e.delete(Move::WordLeft)),
                "delete" => return edit(&|e| e.delete(Move::WordRight)),
                _ => return false,
            }
            return true;
        }
        match &*press.key {
            "ArrowLeft" => go(if m.word() { Move::WordLeft } else { Move::Left }),
            "ArrowRight" => go(if m.word() { Move::WordRight } else { Move::Right }),
            "ArrowUp" => go(if multiline { Move::Up } else { Move::TextStart }),
            "ArrowDown" => go(if multiline { Move::Down } else { Move::TextEnd }),
            "Home" => go(Move::LineStart),
            "End" => go(Move::LineEnd),
            "Backspace" => edit(&|e| e.delete(if m.word() { Move::WordLeft } else { Move::Left })),
            "Delete" => edit(&|e| e.delete(if m.word() { Move::WordRight } else { Move::Right })),
            "Enter" if multiline => edit(&|e| e.insert("\n")),
            "Enter" | "Tab" | "Escape" => false,
            _ => match &press.text {
                Some(text) if !m.meta && !(m.ctrl && !m.alt) && !text.chars().any(char::is_control) => {
                    edit(&|e| e.insert(text))
                }
                _ => false,
            },
        }
    }

    /// Text an input method is still composing, with the caret in it.
    pub fn compose(&self, text: &str, caret: Option<(usize, usize)>) {
        if let Some(id) = self.focused() {
            if let Some((inner, _)) = self.embedded(id, Point::default()) {
                return inner.compose(text, caret);
            }
            if self.read(|s| !s.nodes[id].attrs.read_only) {
                self.edit_text(id, |editor| editor.compose(text, caret));
            }
        }
    }

    /// Whether a text is being composed in the input with the focus.
    pub fn is_composing(&self) -> bool {
        let Some(id) = self.focused() else { return false };
        if let Some((inner, _)) = self.embedded(id, Point::default()) {
            return inner.is_composing();
        }
        self.read(|s| s.nodes[id].editor.as_ref().is_some_and(|e| e.is_composing()))
    }

    /// Text that is being composed stays as it is. The input method is to be told, or it would write it again.
    pub fn settle(&self) {
        let Some(id) = self.focused() else { return };
        if let Some((inner, _)) = self.embedded(id, Point::default()) {
            return inner.settle();
        }
        if self.is_composing() {
            self.edit_text(id, Editor::settle);
        }
    }

    /// The input that has the focus, for a system that writes in a field of its own.
    pub fn written(&self) -> Option<Written> {
        let id = self.focused()?;
        if let Some((inner, _)) = self.embedded(id, Point::default()) {
            return inner.written();
        }
        self.read(|s| {
            let node = &s.nodes[id];
            let editor = node.editor.as_ref().filter(|_| !node.attrs.read_only)?;
            let (is_masked, is_multiline) = (node.attrs.masked, node.tag == Tag::TextArea);
            let (text, caret, is_composing) = (editor.settled_text(), editor.caret_chars(), editor.is_composing());
            Some(Written { id, text, caret, is_composing, is_masked, is_multiline })
        })
    }

    /// What the element with the focus asks of the keyboard on the screen, be it an input or a page that writes by itself.
    pub fn typing(&self) -> Typing {
        let Some(id) = self.focused() else { return Typing::default() };
        if let Some((inner, _)) = self.embedded(id, Point::default()) {
            return inner.typing();
        }
        self.read(|s| s.nodes[id].attrs.typing)
    }

    /// What is around the caret of what is no input, for a system that goes by the words before it. `None` without a caret.
    pub fn around_caret(&self) -> Option<AroundCaret> {
        /// As many bytes tell where a sentence starts, and a long text is not copied for each letter.
        const MOST: usize = 200;
        let focused = self.focused()?;
        if let Some((inner, _)) = self.embedded(focused, Point::default()) {
            return inner.around_caret();
        }
        let (id, caret, selected) = self.read(|s| {
            let (id, caret) = s.shown_caret()?;
            Some((id, caret, s.nodes[id].attrs.selected.clone().filter(|range| !range.is_empty())))
        })?;
        let text = self.text_of(id);
        let (from, to) = selected.as_ref().map_or((caret, caret), |s| (s.start.min(caret), s.end.max(caret)));
        let (before, after) = (text.get(..from)?, text.get(to..)?);
        let start = before.len().saturating_sub(MOST);
        let start = if start == 0 { 0 } else { before.ceil_char_boundary(start) };
        // Not from the middle of a word.
        let cut = if start == 0 { 0 } else { before[start..].find(char::is_whitespace).unwrap_or(0) };
        let is_in_word = before.ends_with(char::is_alphanumeric);
        let rest = after.find(|c: char| !c.is_alphanumeric()).unwrap_or(after.len());
        Some(AroundCaret {
            before: before[start + cut..].to_owned(),
            is_cut: start + cut > 0,
            after: if is_in_word { after[..rest].to_owned() } else { String::new() },
            is_selected: selected.is_some(),
        })
    }

    /// A keyboard takes so much before the caret and after it out of what is no input. It counts in units of its own, which
    /// `len` gives for a character. Backspace takes a whole emoji of many units, so it is pressed once for each letter as
    /// people see them. `settle` has the page show what became of it.
    pub fn take_around(&self, before: usize, after: usize, len: impl Fn(char) -> usize, settle: impl Fn()) {
        if let Some((inner, _)) = self.focused().and_then(|id| self.embedded(id, Point::default())) {
            return inner.take_around(before, after, len, settle);
        }
        let press = |key: &str, times: usize| {
            for _ in 0..times {
                self.key_pressed(KeyPress { key: key.into(), ..KeyPress::default() });
            }
        };
        settle();
        let shown = || {
            let (id, caret) = self.read(|s| s.shown_caret())?;
            Some((id, caret, self.text_of(id)))
        };
        let Some((id, caret, text)) = shown().filter(|(_, caret, text)| text.is_char_boundary(*caret)) else {
            press("Backspace", before);
            return press("Delete", after);
        };
        // That goes as a whole, and a keyboard that knew of it would not count.
        if self.read(|s| s.nodes[id].attrs.selected.as_ref().is_some_and(|range| !range.is_empty())) {
            return press(if before > 0 { "Backspace" } else { "Delete" }, 1);
        }
        let (times, too_much, last) = letters_in(text[..caret].graphemes(true).rev(), before, &len);
        press("Backspace", times);
        // Only an accent was to go, and the letter below it stays. A part of an emoji is none.
        let mut left = 0;
        let kept: String =
            last.chars().take_while(|c| (left + len(*c) <= too_much).then(|| left += len(*c)).is_some()).collect();
        if kept.starts_with(char::is_alphabetic) {
            settle();
            // Some pages take the accent alone, as inputs do.
            let whole =
                text[..caret].len() - text[..caret].graphemes(true).rev().take(times).map(str::len).sum::<usize>();
            if shown().is_some_and(|(now, at, _)| now == id && at == whole) {
                self.commit(&kept);
            }
        }
        press("Delete", letters_in(text[caret..].graphemes(true), after, &len).0);
    }

    /// Where some of the text of the input with the focus is, counted in characters, in its first line.
    pub fn place_of_written(&self, range: (usize, usize)) -> Option<Rect> {
        let focused = self.focused()?;
        if let Some((inner, zero)) = self.embedded(focused, Point::default()) {
            let place = inner.place_of_written(range)?;
            return Some(Rect::new(place.x - zero.x, place.y - zero.y, place.w, place.h));
        }
        let mut state = self.0.state.borrow_mut();
        let node = &mut state.nodes[focused];
        let content = node.content_rect();
        let editor = node.editor.as_mut()?;
        // As it is painted.
        let above = if node.tag == Tag::Input { ((content.h - editor.size().1) / 2.0).max(0.0) } else { 0.0 };
        let place = editor.place_of(range)?;
        let (x, y) = (content.x - node.scroll.x + place.x, content.y + above - node.scroll.y + place.y);
        Some(node.placed.transform.bounds(Rect::new(x, y, place.w, place.h)))
    }

    /// Takes over what the system made of [`written`](Self::written), unless another input has the focus by now.
    /// `composed` is what is being composed at the caret, with the caret in it, in bytes.
    pub fn write(&self, id: NodeId, text: &str, caret: (usize, usize), composed: Option<(&str, usize)>) {
        let Some(focused) = self.focused() else { return };
        if let Some((inner, _)) = self.embedded(focused, Point::default()) {
            return inner.write(id, text, caret, composed);
        }
        if focused == id && self.written().is_some() {
            self.edit_text(id, |editor| editor.take_over(text, caret, composed));
        }
    }

    /// Whether here is an input for which the page has no menu of its own, so that the system's is wanted.
    pub fn wants_text_menu(&self, p: Point) -> bool {
        let Some(hit) = self.hit_test(p) else { return false };
        if let Some((inner, p)) = self.embedded(hit, p) {
            return inner.wants_text_menu(p);
        }
        self.read(|s| {
            let path = s.path(hit);
            let has_own = |h: &Handler| !h.on.window && h.on.kind == EventKind::ContextMenu;
            let mut nodes = path.iter().map(|id| &s.nodes[*id]);
            nodes.clone().any(|n| n.editor.is_some() && !n.attrs.disabled)
                && !nodes.any(|n| n.handlers.iter().any(has_own))
        })
    }

    /// Text an input method has finished.
    pub fn commit(&self, text: &str) {
        if let Some((inner, _)) = self.focused().and_then(|id| self.embedded(id, Point::default())) {
            return inner.commit(text);
        }
        self.let_go();
        if let Some(id) = self.focused().filter(|id| self.read(|s| s.nodes[*id].editor.is_none())) {
            dispatch(self, &Event { value: Some(text.into()), ..Event::new(self, EventKind::Commit, id) });
        } else if let Some(id) = self.focused().filter(|id| self.read(|s| !s.nodes[*id].attrs.read_only)) {
            self.edit_text(id, |editor| editor.commit(text));
        }
    }
}

impl Inner {
    /// A point of the window from the top left corner of an input's text.
    pub fn in_text(&mut self, id: NodeId, p: Point) -> Point {
        let node = &mut self.nodes[id];
        let content = node.content_rect();
        let local = node.placed.transform.inverse().unwrap_or(Affine::IDENTITY).apply(p);
        let above = match (&mut node.editor, node.tag) {
            (Some(editor), Tag::Input) => ((content.h - editor.size().1) / 2.0).max(0.0),
            _ => 0.0,
        };
        Point::new(local.x - content.x + node.scroll.x, local.y - content.y - above + node.scroll.y)
    }

    fn scrollbar_at(&self, p: Point) -> Option<(NodeId, bool, f32)> {
        let hit = self.hit(p)?;
        for id in self.path(hit) {
            let Some(inverse) = self.nodes[id].placed.transform.inverse() else { continue };
            let local = inverse.apply(p);
            // One that is thin to see is not harder to take hold of.
            let (inner, thick) = (self.inner_rect(id), SCROLLBAR);
            for vertical in [true, false] {
                let Some(thumb) = self.scrollbar(id, vertical) else { continue };
                let (at, start, end) =
                    if vertical { (local.y, thumb.y, thumb.bottom()) } else { (local.x, thumb.x, thumb.right()) };
                let across = if vertical { local.x > inner.right() - thick } else { local.y > inner.bottom() - thick };
                if across && at >= start && at < end && inner.contains(local) {
                    return Some((id, vertical, at - start));
                }
            }
        }
        None
    }

    fn drag_scrollbar(&mut self, id: NodeId, vertical: bool, p: Point, grabbed: f32) {
        let Some(thumb) = self.nodes.contains_key(id).then(|| self.scrollbar(id, vertical)).flatten() else { return };
        let local = self.nodes[id].placed.transform.inverse().unwrap_or(Affine::IDENTITY).apply(p);
        let inner = self.inner_rect(id);
        let node = &mut self.nodes[id];
        let limit = node.scroll_limit();
        if vertical {
            let part = (local.y - grabbed - inner.y) / (inner.h - thumb.h).max(1.0);
            node.scroll.y = (part * limit.y).clamp(0.0, limit.y);
        } else {
            let part = (local.x - grabbed - inner.x) / (inner.w - thumb.w).max(1.0);
            node.scroll.x = (part * limit.x).clamp(0.0, limit.x);
        }
    }
}

/// `cmd+shift+s`, `escape`, `?`.
fn matches_shortcut(keys: &str, press: &KeyPress) -> bool {
    let mut wanted = Modifiers::NONE;
    let mut key = "";
    for part in keys.split('+').map(str::trim) {
        match part.to_lowercase().as_str() {
            "cmd" => (wanted.meta, wanted.ctrl) = (Modifiers::CMD.meta, Modifiers::CMD.ctrl),
            "ctrl" => wanted.ctrl = true,
            "alt" => wanted.alt = true,
            "shift" => wanted.shift = true,
            "esc" => key = "Escape",
            "space" => key = " ",
            _ => key = part,
        }
    }
    // `?` needs Shift on many keyboards; whoever asks for the letter means the letter.
    let symbol = key.chars().count() == 1 && !key.chars().all(char::is_alphanumeric);
    let same = wanted == press.modifiers || (symbol && wanted == Modifiers { shift: false, ..press.modifiers });
    same && press.key.eq_ignore_ascii_case(key)
}

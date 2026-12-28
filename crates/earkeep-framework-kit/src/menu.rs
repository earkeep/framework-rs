//! Menus with submenus, separators and items that stay chosen. [`menu_bar`](crate::menu_bar) and
//! [`context_menu`](crate::context_menu) open them.
//!
//! As in the ARIA menu pattern: arrows go up and down and around, Right opens a submenu and Left
//! closes it, Home and End, the first letter, Escape closes one level and Tab all of them.

use std::cell::{Cell, RefCell};

use earkeep_framework::{lifecycle::clock, prelude::*, reactive, scene::Point, scene::Rect, style::Str};

use crate::{
    press::{Touch, touch},
    props::MenuItem,
};

/// A line of a menu.
#[derive(Clone)]
pub enum Entry {
    Item(MenuItem),
    /// Turns something on or off.
    Check(MenuItem, Value<bool>),
    /// One of those that share the value.
    Radio(MenuItem, Value<usize>, usize),
    /// Opens another menu beside this one.
    Sub(MenuItem, Vec<Entry>),
    Separator,
    /// What the lines below are.
    Header(String),
}

impl Entry {
    pub fn item(label: impl Into<String>, action: impl Fn() + 'static) -> Self {
        Entry::Item(MenuItem::new(label, action))
    }
    pub fn check(label: impl Into<String>, on: Value<bool>) -> Self {
        Entry::Check(MenuItem::new(label, || {}), on)
    }
    pub fn radio(label: impl Into<String>, chosen: Value<usize>, this: usize) -> Self {
        Entry::Radio(MenuItem::new(label, || {}), chosen, this)
    }
    pub fn sub(label: impl Into<String>, entries: Vec<Entry>) -> Self {
        Entry::Sub(MenuItem::new(label, || {}), entries)
    }

    fn line(&self) -> Option<&MenuItem> {
        match self {
            Entry::Item(item) | Entry::Check(item, _) | Entry::Radio(item, ..) | Entry::Sub(item, _) => Some(item),
            Entry::Separator | Entry::Header(_) => None,
        }
    }
    fn can_focus(&self) -> bool {
        self.line().is_some_and(|i| !i.is_disabled)
    }
}

impl From<MenuItem> for Entry {
    fn from(item: MenuItem) -> Self {
        Entry::Item(item)
    }
}

pub struct MenuLook {
    /// Behind all of it, such as nothing at all.
    pub backdrop: Style,
    pub list: Style,
    pub item: Style,
    /// While its submenu is open.
    pub item_open: Style,
    pub text: Style,
    pub text_danger: Style,
    /// Also the place of the check mark.
    pub icon: Style,
    pub icon_danger: Style,
    /// The dot of the chosen one of several, or the check mark if `None`.
    pub radio: Option<Style>,
    pub keys: Style,
    pub chevron: Style,
    pub separator: Style,
    pub header: Style,
    /// To know where it fits.
    pub item_height: f32,
    pub separator_height: f32,
    pub edges: f32,
    pub width: f32,
    /// Drawn in it while it is pressed.
    pub press: Option<crate::press::Press>,
}

/// Where the first menu goes.
#[derive(Clone, Copy)]
pub(crate) enum Place {
    /// Under what opened it.
    Below(Rect),
    /// At the pointer.
    At(Point),
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum First {
    /// Nothing is chosen until a key goes down or the pointer moves over an item.
    None,
    Top,
    Bottom,
}

pub(crate) struct Menus {
    pub entries: Vec<Entry>,
    pub at: Place,
    /// The size of the window.
    pub window: (f32, f32),
    pub look: &'static MenuLook,
    pub label: Str,
    pub first: First,
    pub close: Rc<dyn Fn()>,
    /// Left or Right where no submenu is in the way, by -1 or 1.
    pub side: Option<Rc<dyn Fn(i32)>>,
    /// Where the pointer is, for those who care what else is there.
    pub pointer: Option<Rc<dyn Fn(Point)>>,
    /// Esc or a press beside the menus. Where the pointer was.
    pub dismiss: Option<Rc<dyn Fn()>>,
}

/// How long the pointer rests on an item before its submenu opens or another closes.
const REST: Duration = Duration::from_millis(250);
const APART: f32 = 4.0;
const EDGE: f32 = 8.0;
const RIGHT: &str = "M9 6l6 6-6 6";
const CHECK: &str = "M5 12.5l4.5 4.5L19 7.5";

/// The entries of the menu that the path of open submenus leads to.
fn at_path<'a>(entries: &'a [Entry], path: &[usize]) -> &'a [Entry] {
    path.iter().fold(entries, |menu, i| match menu.get(*i) {
        Some(Entry::Sub(_, inner)) => inner,
        _ => &[],
    })
}

/// The next that can take the focus from `from`, going `by` -1 or 1 and around.
fn next(menu: &[Entry], from: Option<usize>, by: isize) -> Option<usize> {
    let count = menu.len() as isize;
    let start = from.map_or(if by > 0 { -1 } else { count }, |f| f as isize);
    (1..=count).map(|n| (start + by * n).rem_euclid(count) as usize).find(|i| menu[*i].can_focus())
}

fn height(menu: &[Entry], look: &MenuLook) -> f32 {
    menu.iter()
        .map(|e| if matches!(e, Entry::Separator) { look.separator_height } else { look.item_height })
        .sum::<f32>()
        + look.edges
}

struct State {
    /// Which submenus are open, one inside the other.
    path: Value<Vec<usize>>,
    /// Elements of the lines, by level and place.
    refs: RefCell<Vec<(usize, usize, ElementRef)>>,
    /// The line that has the focus.
    focused: Cell<Option<(usize, usize)>>,
    rest: Cell<u64>,
}

impl State {
    fn line(&self, level: usize, i: usize) -> ElementRef {
        let mut refs = self.refs.borrow_mut();
        if let Some((.., r)) = refs.iter().find(|(l, n, _)| (*l, *n) == (level, i)) {
            return r.clone();
        }
        let new = ElementRef::default();
        refs.push((level, i, new.clone()));
        new
    }
    fn focus(&self, level: usize, i: usize) {
        reactive::flush();
        self.focused.set(Some((level, i)));
        self.line(level, i).focus();
    }
    fn open_path(&self, level: usize, sub: Option<usize>) {
        self.path.update(|path| {
            path.truncate(level);
            path.extend(sub);
        });
    }
}

pub(crate) fn menus(menus: Menus) -> Template {
    let Menus { entries, at, window: size, look, label, first, close, side, pointer, dismiss } = menus;
    let state = Rc::new(State {
        path: Value::new(Vec::new()),
        refs: RefCell::default(),
        focused: Cell::new(None),
        rest: Cell::new(0),
    });
    let entries = Rc::new(entries);
    let choose: Rc<dyn Fn(&Entry)> = {
        let close = close.clone();
        Rc::new(move |entry: &Entry| {
            close();
            match entry {
                Entry::Item(item) => item.action.call(()),
                Entry::Check(item, on) => {
                    on.toggle();
                    item.action.call(());
                }
                Entry::Radio(item, chosen, this) => {
                    chosen.set(*this);
                    item.action.call(());
                }
                _ => {}
            }
        })
    };
    let keys = {
        let (state, entries, close, side) = (state.clone(), entries.clone(), close.clone(), side.clone());
        let choose = choose.clone();
        move |event: &Event| {
            // What opened the menu has keys of its own.
            event.stop();
            let path = state.path.get();
            let (level, now) = match state.focused.get() {
                Some((level, i)) => (level, Some(i)),
                None => (0, None),
            };
            let menu = at_path(&entries, &path[..level.min(path.len())]);
            let go = |to: Option<usize>| {
                if let Some(to) = to {
                    state.open_path(level, None);
                    state.focus(level, to);
                }
            };
            let enter = |i: usize| {
                if let Some(Entry::Sub(_, inner)) = menu.get(i) {
                    state.open_path(level, Some(i));
                    if let Some(to) = next(inner, None, 1) {
                        state.focus(level + 1, to);
                    }
                    true
                } else {
                    false
                }
            };
            match &*event.key.key {
                "ArrowDown" => go(next(menu, now, 1)),
                "ArrowUp" => go(next(menu, now, -1)),
                "Home" | "PageUp" => go(next(menu, None, 1)),
                "End" | "PageDown" => go(next(menu, None, -1)),
                "ArrowRight" => {
                    if !now.is_some_and(enter)
                        && let Some(side) = &side
                    {
                        side(1);
                    }
                }
                "ArrowLeft" => match level.checked_sub(1) {
                    Some(up) => {
                        state.open_path(up, None);
                        state.focus(up, path[up]);
                    }
                    None => {
                        if let Some(side) = &side {
                            side(-1);
                        }
                    }
                },
                "Enter" | " " => {
                    if let Some(i) = now
                        && !enter(i)
                    {
                        event.prevent_default();
                        if let Some(entry) = menu.get(i).filter(|e| e.can_focus()) {
                            choose(entry);
                        }
                    }
                }
                "Escape" => match level.checked_sub(1) {
                    Some(up) => {
                        state.open_path(up, None);
                        state.focus(up, path[up]);
                    }
                    // Falls through to what dismisses the layer.
                    None => return,
                },
                "Tab" => close(),
                _ => {
                    let Some(letter) = event.key.text.as_ref().filter(|t| !t.trim().is_empty()) else { return };
                    let letter = letter.to_lowercase();
                    let count = menu.len();
                    let from = now.unwrap_or(count.saturating_sub(1));
                    let found = (1..=count).map(|by| (from + by) % count.max(1)).find(|i| {
                        menu[*i].can_focus()
                            && menu[*i].line().is_some_and(|l| l.label.to_lowercase().starts_with(&letter))
                    });
                    go(found);
                }
            }
            event.prevent_default();
        }
    };
    // The line that takes the focus when the menu appears. Without one, the list takes it.
    let start =
        (first != First::None).then(|| next(&entries, None, if first == First::Top { 1 } else { -1 })).flatten();
    let panels = {
        let state = state.clone();
        move || (0..=state.path.get().len()).collect::<Vec<_>>()
    };
    let panel = {
        let (state, entries, label) = (state.clone(), entries.clone(), label.clone());
        let choose = choose.clone();
        move |level: usize| {
            let path = state.path.get();
            let menu: Vec<Entry> = at_path(&entries, &path[..level.min(path.len())]).to_vec();
            let tall = height(&menu, look);
            let parent = level.checked_sub(1).and_then(|up| Some((up, *path.get(up)?)));
            let anchor = parent.map(|(up, i)| state.line(up, i));
            let window = anchor.as_ref().and_then(ElementRef::window);
            let place = match (parent, anchor.as_ref().and_then(ElementRef::bounds)) {
                (Some(_), Some(line)) => {
                    let window = window.unwrap_or_default();
                    let right = line.right() + APART;
                    let left = if right + look.width + EDGE > window.0 { line.x - look.width - APART } else { right };
                    let top = (line.y - look.edges / 2.0).min(window.1 - tall - EDGE).max(EDGE);
                    css! { position: absolute; left: {left.max(EDGE)}px; top: {top}px; }
                }
                _ => first_place(at, size, tall, look),
            };
            let has_marks = menu.iter().any(|e| {
                matches!(e, Entry::Check(..) | Entry::Radio(..)) || e.line().is_some_and(|l| l.icon.is_some())
            });
            let name = match parent {
                Some((up, i)) => at_path(&entries, &path[..up]).get(i).and_then(Entry::line).map(|l| l.label.clone()),
                None => None,
            };
            let name: Str = name.map_or_else(|| label.clone(), Into::into);
            let (state, choose) = (state.clone(), choose.clone());
            let lines: Vec<_> = menu.into_iter().enumerate().collect();
            template! {
                <box role="menu" label={name.clone()} focusable={level == 0} style={[look.list.clone(), place.clone()]}>
                    {repeat(lines.clone(), |l| l.0, move |(i, entry)| {
                        line(&state, &choose, look, level, i, entry, has_marks, level == 0 && start == Some(i))
                    })}
                </box>
            }
        }
    };
    let moved = pointer.clone();
    let out = dismiss.unwrap_or_else(|| close.clone());
    template! {
        <layer
            modal label={label.clone()} style={look.backdrop.clone()} on:dismiss={|_| out()}
            on:keydown={|e| keys(e)} on:click={|e| e.stop()} on:contextmenu={|e| {
                e.stop();
                e.prevent_default();
            }}
            on:pointermove={|e| {
                if let Some(moved) = &moved {
                    moved(e.position);
                }
            }}
        >
            {repeat(panels(), |level| (*level, state.path.get().get(..*level).map(<[usize]>::to_vec)), panel.clone())}
        </layer>
    }
}

/// Under or at its place, or the other way when there is no room.
fn first_place(at: Place, window: (f32, f32), tall: f32, look: &MenuLook) -> Style {
    let (x, y, over) = match at {
        Place::Below(r) => (r.x, r.bottom() + APART, r.y - APART),
        Place::At(p) => (p.x, p.y, p.y),
    };
    let left = match at {
        Place::At(p) if x + look.width + EDGE > window.0 => p.x - look.width,
        _ => x.min(window.0 - look.width - EDGE),
    }
    .max(EDGE);
    let top = if y + tall + EDGE > window.1 { (over - tall).max(EDGE) } else { y };
    css! { position: absolute; left: {left}px; top: {top}px; }
}

fn line(
    state: &Rc<State>,
    choose: &Rc<dyn Fn(&Entry)>,
    look: &'static MenuLook,
    level: usize,
    i: usize,
    entry: Entry,
    has_marks: bool,
    is_first: bool,
) -> Template {
    let item = match &entry {
        Entry::Separator => return template! { <box role="separator" style={look.separator.clone()} /> },
        Entry::Header(text) => {
            let text = text.clone();
            return template! { <text style={look.header.clone()}>{text.clone()}</text> };
        }
        _ => entry.line().cloned().unwrap_or_default(),
    };
    let is_sub = matches!(entry, Entry::Sub(..));
    let is_checked = {
        let entry = entry.clone();
        move || match &entry {
            Entry::Check(_, on) => on.get(),
            Entry::Radio(_, chosen, this) => chosen.get() == *this,
            _ => false,
        }
    };
    let is_checkable = matches!(entry, Entry::Check(..) | Entry::Radio(..));
    let role = match entry {
        Entry::Check(..) => Role::MenuItemCheckbox,
        Entry::Radio(..) => Role::MenuItemRadio,
        _ => Role::MenuItem,
    };
    let is_radio = matches!(entry, Entry::Radio(..));
    let is_open = {
        let state = state.clone();
        move || is_sub && state.path.get().get(level) == Some(&i)
    };
    let can_focus = entry.can_focus();
    let enter = {
        let state = state.clone();
        move |_: &Event| {
            if can_focus {
                state.focus(level, i);
            }
            let turn = state.rest.get() + 1;
            state.rest.set(turn);
            let state = state.clone();
            clock::after(REST, move || {
                if state.rest.get() == turn {
                    state.open_path(level, is_sub.then_some(i));
                }
            });
        }
    };
    let click = {
        let (state, choose, entry) = (state.clone(), choose.clone(), entry.clone());
        move |_: &Event| {
            if is_sub {
                state.open_path(level, Some(i));
                state.focus(level, i);
            } else {
                choose(&entry);
            }
        }
    };
    let focused = state.clone();
    let reference = state.line(level, i);
    let is_danger = item.is_danger;
    let pick = move |base: &Style, danger: &Style| [base.clone(), if is_danger { danger.clone() } else { Style::NONE }];
    let icon = pick(&look.icon, &look.icon_danger);
    let text = pick(&look.text, &look.text_danger);
    let label = item.label.clone();
    let (checked, is_on) = (is_checked.clone(), is_checked);
    let Touch { press, release, layer } = touch(look.press);
    let leave = release.clone();
    template! {
        <button
            ref={reference} role={role} label={label.clone()} checked={checked()} disabled={item.is_disabled} autofocus={is_first}
            style={[look.item.clone(), if is_open() { look.item_open.clone() } else { Style::NONE }]}
            on:click={|e| click(e)} on:pointerenter={|e| enter(e)}
            on:focus={|_| focused.focused.set(Some((level, i)))}
            on:pointerdown={|e| press(e)} on:pointerup={|_| release()} on:pointerleave={|_| leave()}
        >
            {layer.clone()}
            {if is_checkable {
                let is_on = is_on.clone();
                template! {
                    <box style={icon.clone()}>
                        {is_on().then(|| match &look.radio {
                            Some(dot) if is_radio => template! { <box style={dot.clone()} /> },
                            _ => template! { <icon path={CHECK} stroke={1.8} style={icon.clone()} /> },
                        })}
                    </box>
                }
            } else {
                match item.icon.clone() {
                    Some(src) => template! { <icon src={src.clone()} style={icon.clone()} /> },
                    None if has_marks => template! { <box style={icon.clone()} /> },
                    None => ().into_template(),
                }
            }}
            <text style={text.clone()}>{label.clone()}</text>
            {(!item.keys.is_empty()).then(|| template! { <text style={look.keys.clone()}>{item.keys.clone()}</text> })}
            {is_sub.then(|| template! { <icon path={RIGHT} stroke={1.6} style={look.chevron.clone()} /> })}
        </button>
    }
}

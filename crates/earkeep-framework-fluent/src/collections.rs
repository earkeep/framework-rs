//! Lists and grids to choose from, pages to flip through, rows to swipe and two zooms of one
//! collection.

use std::{cell::Cell, cell::RefCell};

use earkeep_framework::{prelude::*, reactive, scene::Point, style::Str};

use crate::theme::token;

/// An item of a [`ListView`] or a [`GridView`].
#[derive(Clone, Default, PartialEq)]
pub struct Item {
    pub title: String,
    pub detail: String,
    pub icon: Option<Picture>,
    /// The heading that the item is under. Items of a group follow each other.
    pub group: String,
}

impl Item {
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), ..Self::default() }
    }
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }
    pub fn icon(mut self, icon: impl Into<Picture>) -> Self {
        self.icon = Some(icon.into());
        self
    }
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = group.into();
        self
    }
}

/// How many items can be chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectionMode {
    /// Items are only invoked.
    None,
    #[default]
    Single,
    /// With a check box each.
    Multiple,
}

#[derive(Props)]
pub struct CollectionProps {
    pub label: Str,
    pub items: Vec<Item>,
    /// Which items are chosen.
    #[prop(default)]
    pub selected: Value<Vec<usize>>,
    #[prop(default)]
    pub mode: SelectionMode,
    /// Whether items can be dragged to another place, or moved with Alt+Shift and the arrows.
    #[prop(default)]
    pub can_reorder: bool,
    /// An item was moved: from where and to where. The new order is the caller's to make.
    #[prop(default)]
    pub on_reorder: Callback<(usize, usize)>,
    /// A click or Enter on an item.
    #[prop(default)]
    pub on_invoke: Callback<usize>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

#[derive(Default)]
struct Refs(RefCell<Vec<ElementRef>>);
impl Refs {
    fn get(&self, i: usize) -> ElementRef {
        let mut all = self.0.borrow_mut();
        while all.len() <= i {
            all.push(ElementRef::default());
        }
        all[i].clone()
    }
}

/// Where a key goes among `count` items in rows of `across`.
fn moved(key: &str, now: usize, count: usize, across: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    let to = match key {
        "Home" => 0,
        "End" => last,
        "ArrowLeft" if across > 1 => now.saturating_sub(1),
        "ArrowRight" if across > 1 => (now + 1).min(last),
        "ArrowUp" => now.checked_sub(across).unwrap_or(now),
        "ArrowDown" => Some(now + across).filter(|to| *to <= last).unwrap_or(now),
        _ => return None,
    };
    Some(to)
}

const CHECK: &str = "M5 12.5l4.5 4.5L19 7.5";

fn collection(props: Props<CollectionProps>, is_grid: bool) -> Template {
    // The one that Tab goes to, where the keyboard is.
    let at = Value::new(reactive::untracked(|| props.selected().get().first().copied().unwrap_or(0)));
    let refs: Rc<Refs> = Rc::default();
    // Where a range that Shift makes starts.
    let from = Rc::new(Cell::new(reactive::untracked(|| at.get())));
    let choose = {
        let (props, from) = (props.clone(), from.clone());
        move |i: usize, range: bool| {
            if !range {
                from.set(i);
            }
            match props.mode() {
                SelectionMode::None => {}
                SelectionMode::Single => props.selected().set(vec![i]),
                SelectionMode::Multiple if range => {
                    let (a, b) = (from.get().min(i), from.get().max(i));
                    props.selected().set((a..=b).collect());
                }
                SelectionMode::Multiple => props.selected().update(|all| match all.iter().position(|s| *s == i) {
                    Some(found) => {
                        all.remove(found);
                    }
                    None => all.push(i),
                }),
            }
        }
    };
    // Moves an item, and what is chosen with it.
    let reorder = {
        let (props, at, refs) = (props.clone(), at.clone(), refs.clone());
        move |from: usize, to: usize| {
            if from == to || to >= props.items().len() {
                return;
            }
            props.selected().update(|all| {
                for i in all.iter_mut() {
                    *i = if *i == from {
                        to
                    } else if from < *i && *i <= to {
                        *i - 1
                    } else if to <= *i && *i < from {
                        *i + 1
                    } else {
                        *i
                    };
                }
            });
            props.on_reorder().call((from, to));
            at.set(to);
            reactive::flush();
            refs.get(to).focus();
        }
    };
    // The item under the pointer while one is dragged, and where the drag started.
    let dragged: Rc<Cell<Option<(usize, Point)>>> = Rc::default();
    let has_moved = Rc::new(Cell::new(false));
    let over = Value::new(None::<usize>);
    let keys = {
        let (props, at, refs, choose) = (props.clone(), at.clone(), refs.clone(), choose.clone());
        let reorder = reorder.clone();
        move |event: &Event| {
            let now = at.get();
            let key = &*event.key.key;
            // How many are beside each other is what the screen shows.
            let across = if is_grid {
                let top = refs.get(0).bounds().map(|r| r.y);
                (0..props.items().len()).take_while(|i| refs.get(*i).bounds().map(|r| r.y) == top).count().max(1)
            } else {
                1
            };
            if key == " " {
                event.prevent_default();
                return choose(now, event.modifiers.shift);
            }
            if key == "Enter" {
                event.prevent_default();
                if props.mode() == SelectionMode::Single {
                    choose(now, false);
                }
                return props.on_invoke().call(now);
            }
            if key == "a" && event.modifiers.cmd() && props.mode() == SelectionMode::Multiple {
                event.prevent_default();
                return props.selected().set((0..props.items().len()).collect());
            }
            let Some(to) = moved(key, now, props.items().len(), across) else { return };
            event.prevent_default();
            if props.can_reorder() && event.modifiers.alt && event.modifiers.shift {
                return reorder(now, to);
            }
            at.set(to);
            if props.mode() == SelectionMode::Single {
                choose(to, false);
            } else if props.mode() == SelectionMode::Multiple && event.modifiers.shift {
                choose(to, true);
            }
            reactive::flush();
            refs.get(to).focus();
        }
    };
    let items = {
        let props = props.clone();
        move || props.items().into_iter().enumerate().collect::<Vec<_>>()
    };
    let one = {
        let (props, at, refs, choose) = (props.clone(), at.clone(), refs.clone(), choose.clone());
        move |(i, item): (usize, Item)| {
            // The heading is where the group starts.
            let heading = {
                let (props, group) = (props.clone(), item.group.clone());
                move || {
                    !group.is_empty() && (i == 0 || props.items().get(i - 1).is_none_or(|before| before.group != group))
                }
            };
            let group = item.group.clone();
            let press = {
                let (props, dragged, has_moved) = (props.clone(), dragged.clone(), has_moved.clone());
                move |event: &Event| {
                    has_moved.set(false);
                    if props.can_reorder() {
                        event.capture_pointer();
                        dragged.set(Some((i, event.position)));
                    }
                }
            };
            let drag = {
                let (props, dragged, has_moved, over, refs) =
                    (props.clone(), dragged.clone(), has_moved.clone(), over.clone(), refs.clone());
                move |event: &Event| {
                    let Some((_, start)) = dragged.get() else { return };
                    let at = event.position;
                    if !has_moved.get() && (at.x - start.x).abs() + (at.y - start.y).abs() < 4.0 {
                        return;
                    }
                    has_moved.set(true);
                    let under = (0..props.items().len()).find(|i| {
                        refs.get(*i).bounds().is_some_and(|r| {
                            at.y >= r.y && at.y < r.bottom() && (!is_grid || (at.x >= r.x && at.x < r.right()))
                        })
                    });
                    if over.get() != under {
                        over.set(under);
                    }
                }
            };
            let release = {
                let (dragged, over, reorder) = (dragged.clone(), over.clone(), reorder.clone());
                move |_: &Event| {
                    if let (Some((from, _)), Some(to)) = (dragged.take(), over.get()) {
                        reorder(from, to);
                    }
                    over.set(None);
                }
            };
            let target = over.clone();
            let clicked = has_moved.clone();
            let is_on = {
                let props = props.clone();
                move || props.selected().with(|all| all.contains(&i))
            };
            let (checked, styled, pilled, ticked, mode) =
                (is_on.clone(), is_on.clone(), is_on.clone(), is_on, props.clone());
            let (choose, invoke, tab, focus) = (choose.clone(), props.clone(), at.clone(), at.clone());
            let base = if is_grid { TILE } else { LINE };
            let on = if is_grid { TILE_ON } else { LINE_ON };
            let (icon, detail) = (item.icon.clone(), item.detail.clone());
            template! {
                <box style={if is_grid { Style::NONE } else { ENTRY }}>
                {heading().then(|| template! { <text role="heading" style={HEADING}>{group.clone()}</text> })}
                <button
                    ref={refs.get(i)} role="option" label={item.title.clone()} checked={checked()} focusable={tab.get() == i}
                    style={[base.clone(), if styled() { on.clone() } else { Style::NONE },
                        if target.get() == Some(i) { TARGET } else { Style::NONE }]}
                    on:focus={|_| focus.set(i)}
                    on:pointerdown={|e| press(e)} on:pointermove={|e| drag(e)} on:pointerup={|e| release(e)}
                    on:click={|e| {
                        // The end of a drag is not a click.
                        if clicked.replace(false) {
                            return;
                        }
                        choose(i, e.modifiers.shift);
                        invoke.on_invoke().call(i);
                    }}
                >
                    {(!is_grid).then(|| {
                        let pilled = pilled.clone();
                        template! { <box style={[PILL, if pilled() { SHOWN } else { Style::NONE }]} /> }
                    })}
                    {(mode.mode() == SelectionMode::Multiple).then(|| {
                        let ticked = ticked.clone();
                        let (boxed, marked) = (ticked.clone(), ticked);
                        template! {
                            <box style={[MARK, if boxed() { MARK_ON } else { Style::NONE }, if is_grid { CORNER } else { Style::NONE }]}>
                                {marked().then(|| template! { <icon path={CHECK} stroke={2.0} style={TICK} /> })}
                            </box>
                        }
                    })}
                    {icon.clone().map(|icon| template! { <icon src={icon.clone()} style={if is_grid { BIG_ICON } else { ICON }} /> })}
                    <box style={if is_grid { CAPTIONS } else { TEXTS }}>
                        <text style={TITLE}>{item.title.clone()}</text>
                        {(!detail.is_empty()).then(|| template! { <text style={DETAIL}>{detail.clone()}</text> })}
                    </box>
                </button>
                </box>
            }
        }
    };
    template! {
        <box role="listbox" label={props.label()} style={[if is_grid { GRID } else { LIST }, props.style()]} on:keydown={|e| keys(e)}>
            {repeat(items(), |i| (i.0, i.1.title.clone(), i.1.detail.clone()), one.clone())}
        </box>
    }
}

/// ListView: items below each other, with a pill at the chosen one.
#[derive(Default)]
pub struct ListView;

#[view]
impl View for ListView {
    type Props = CollectionProps;
    fn render(&self, props: Props<CollectionProps>) -> Template {
        collection(props, false)
    }
}

/// GridView: items side by side that wrap, with a ring around the chosen one.
#[derive(Default)]
pub struct GridView;

#[view]
impl View for GridView {
    type Props = CollectionProps;
    fn render(&self, props: Props<CollectionProps>) -> Template {
        collection(props, true)
    }
}

const ENTRY: Style = css! { display: flex; flex-direction: column; flex-shrink: 0; };
const HEADING: Style = css! {
    padding: 12px 16px 6px; font-family: $sans; font-size: $text-size; font-weight: 600; color: $ink;
    white-space: nowrap;
};
const TARGET: Style = css! { box-shadow: inset 0 2px 0 $accent; };
const LIST: Style =
    css! { display: flex; flex-direction: column; gap: 4px; padding: 4px; overflow-y: auto; min-height: 0; };
const GRID: Style = css! { display: flex; flex-wrap: wrap; align-content: flex-start; gap: 8px; padding: 4px; overflow-y: auto; min-height: 0; };
/// ListViewItem_themeresources: 40 high at least, corners of 4.
const LINE: Style = css! {
    position: relative; justify-content: flex-start; gap: 12px; flex-shrink: 0; min-height: 40px; padding: 4px 12px 4px 16px;
    border-radius: $radius; cursor: default;
    &:hover { background: $subtle-hover; } &:active { background: $subtle-press; }
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
};
const LINE_ON: Style = css! { background: $subtle-hover; };
const TILE: Style = css! {
    position: relative; flex-direction: column; justify-content: center; gap: 8px; width: 120px; min-height: 104px; padding: 8px;
    border: 2px solid transparent; border-radius: $radius; background: $card; cursor: default;
    &:hover { border-color: $control-edge-low; }
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 1px; }
};
const TILE_ON: Style = css! { border-color: $accent; &:hover { border-color: $accent; } };
const PILL: Style = css! { position: absolute; left: 0; top: 12px; width: 3px; height: 16px; border-radius: 2px; opacity: 0; background: $accent; };
const SHOWN: Style = css! { opacity: 1; };
const MARK: Style = css! {
    display: flex; align-items: center; justify-content: center; flex-shrink: 0; width: 20px; height: 20px;
    border: 1px solid $strong-edge; border-radius: 3px; background: $control-alt;
};
const MARK_ON: Style = css! { background: $accent; border-color: $accent; };
const CORNER: Style = css! { position: absolute; top: 4px; right: 4px; };
const TICK: Style = css! { width: 14px; height: 14px; color: $on-accent; };
const ICON: Style = css! { width: 20px; height: 20px; flex-shrink: 0; color: $ink; };
const BIG_ICON: Style = css! { width: 32px; height: 32px; color: $ink; };
const TEXTS: Style = css! { display: flex; flex-direction: column; align-items: flex-start; min-width: 0; };
const CAPTIONS: Style = css! { display: flex; flex-direction: column; align-items: center; min-width: 0; };
const TITLE: Style =
    css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; };
const DETAIL: Style =
    css! { font-family: $sans; font-size: $text-small; font-weight: 400; color: $text-2; white-space: nowrap; };

#[derive(Props)]
pub struct FlipViewProps {
    pub label: Str,
    pub pages: Vec<Children>,
    /// The page on show.
    pub bind: Value<usize>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// FlipView: one page at a time, with buttons at the sides, arrows and the wheel.
#[derive(Default)]
pub struct FlipView;

#[view]
impl View for FlipView {
    type Props = FlipViewProps;
    fn render(&self, props: Props<FlipViewProps>) -> Template {
        let go = {
            let props = props.clone();
            move |by: isize| {
                let last = props.pages().len().saturating_sub(1);
                props.bind().set(props.bind().get().saturating_add_signed(by).min(last));
            }
        };
        let keys = {
            let go = go.clone();
            move |event: &Event| {
                match &*event.key.key {
                    "ArrowLeft" | "ArrowUp" => go(-1),
                    "ArrowRight" | "ArrowDown" => go(1),
                    "Home" => go(isize::MIN),
                    "End" => go(isize::MAX),
                    _ => return,
                }
                event.prevent_default();
            }
        };
        let turned = Cell::new(0.0f32);
        let wheel = {
            let go = go.clone();
            move |event: &Event| {
                event.prevent_default();
                let all = turned.get() + event.delta.y + event.delta.x;
                let steps = (all / 80.0) as isize;
                turned.set(all - steps as f32 * 80.0);
                if steps != 0 {
                    go(steps.signum());
                }
            }
        };
        // The side that the next page comes in from.
        let was = Cell::new(reactive::untracked(|| props.bind().get()));
        let now = {
            let props = props.clone();
            move || {
                let at = props.bind().get();
                let before = was.replace(at);
                vec![(at, at < before)]
            }
        };
        let page = {
            let props = props.clone();
            move |(at, is_back): (usize, bool)| {
                let from = if is_back { FROM_LEFT } else { FROM_RIGHT };
                let props = props.clone();
                template! {
                    <box style={[PAGE, from]}>{props.pages().into_iter().nth(at).map(|page| page.into_template())}</box>
                }
            }
        };
        let name = {
            let props = props.clone();
            move || format!("{}, {} of {}", props.label(), props.bind().get() + 1, props.pages().len())
        };
        let (back, forth) = (go.clone(), go);
        let (first, last) = (props.clone(), props.clone());
        template! {
            <box role="group" label={name()} focusable style={[FLIP, props.style()]} on:keydown={|e| keys(e)} on:wheel={|e| wheel(e)}>
                {repeat(now(), |p| p.0, page.clone())}
                <button label="Previous" style={[SIDE, LEFT]} focusable={false} disabled={first.bind().get() == 0} on:click={|_| back(-1)}>
                    <icon path="M15 6l-7 6 7 6z" style={ARROW} />
                </button>
                <button
                    label="Next" style={[SIDE, RIGHT]} focusable={false}
                    disabled={last.bind().get() + 1 >= last.pages().len()} on:click={|_| forth(1)}
                >
                    <icon path="M9 6l7 6-7 6z" style={ARROW} />
                </button>
            </box>
        }
    }
}
const FLIP: Style = css! {
    display: flex; position: relative; min-height: 120px; border-radius: $radius; overflow: hidden; background: $card;
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
};
const PAGE: Style = css! {
    display: flex; flex: 1; align-items: center; justify-content: center; min-width: 0; padding: 0 32px;
    @leaving { position: absolute; left: 0; right: 0; top: 0; bottom: 0; opacity: 0; transition: opacity 120ms linear; }
};
const FROM_RIGHT: Style =
    css! { transition: transform 250ms cubic-bezier(0, 0, 0, 1); @starting { transform: translate(120px, 0px); } };
const FROM_LEFT: Style =
    css! { transition: transform 250ms cubic-bezier(0, 0, 0, 1); @starting { transform: translate(-120px, 0px); } };
const SIDE: Style = css! {
    position: absolute; top: 50%; width: 20px; height: 40px; margin-top: -20px; border-radius: $radius; background: $control-solid;
    border: 1px solid $control-edge; cursor: default; &:disabled { opacity: 0.0; }
};
const LEFT: Style = css! { left: 4px; };
const RIGHT: Style = css! { right: 4px; };
const ARROW: Style = css! { width: 8px; height: 8px; color: $text-2; };

/// Something a swiped row offers.
#[derive(Clone, PartialEq)]
pub struct SwipeItem {
    pub label: String,
    pub icon: Picture,
    pub action: Callback,
    pub is_danger: bool,
}

impl SwipeItem {
    pub fn new(label: impl Into<String>, icon: impl Into<Picture>, action: impl Fn() + 'static) -> Self {
        Self { label: label.into(), icon: icon.into(), action: Callback::new(move |()| action()), is_danger: false }
    }
    pub fn danger(mut self) -> Self {
        self.is_danger = true;
        self
    }
}

#[derive(Props)]
pub struct SwipeControlProps {
    /// Names the row.
    pub label: Str,
    /// Shown when the row is dragged to the right.
    #[prop(default)]
    pub left: Vec<SwipeItem>,
    /// Shown when it is dragged to the left.
    #[prop(default)]
    pub right: Vec<SwipeItem>,
    /// The execute mode: a drag far enough runs the first action of that side at once, and the row
    /// goes back.
    #[prop(default)]
    pub execute: bool,
    #[prop(default)]
    pub children: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// How wide each action is.
const ACTION: f32 = 68.0;

/// SwipeControl: drag a row aside to reach what can be done with it. The keyboard gets there with
/// Left and Right.
#[derive(Default)]
pub struct SwipeControl;

#[view]
impl View for SwipeControl {
    type Props = SwipeControlProps;
    fn render(&self, props: Props<SwipeControlProps>) -> Template {
        // How far the row is moved.
        let shift = Value::new(0.0f32);
        let held: Rc<Cell<Option<(Point, f32)>>> = Rc::default();
        let room = {
            let props = props.clone();
            move || (props.left().len() as f32 * ACTION, props.right().len() as f32 * ACTION)
        };
        let press = {
            let (held, shift) = (held.clone(), shift.clone());
            move |event: &Event| {
                event.capture_pointer();
                held.set(Some((event.position, shift.get())));
            }
        };
        let drag = {
            let (held, shift, room) = (held.clone(), shift.clone(), room.clone());
            move |event: &Event| {
                if let Some((from, was)) = held.get() {
                    let (left, right) = room();
                    shift.set((was + event.position.x - from.x).clamp(-right, left));
                }
            }
        };
        let release = {
            let (held, shift, room, props) = (held.clone(), shift.clone(), room.clone(), props.clone());
            move |_: &Event| {
                held.set(None);
                let (left, right) = room();
                let now = shift.get();
                if props.execute() {
                    let items = if now > 0.0 { props.left() } else { props.right() };
                    let enough = if now > 0.0 { left } else { right };
                    shift.set(0.0);
                    if let Some(item) = items.first().filter(|_| now.abs() >= enough && enough > 0.0) {
                        item.action.call(());
                    }
                    return;
                }
                // More than half of it stays open.
                shift.set(if now > left / 2.0 && left > 0.0 {
                    left
                } else if -now > right / 2.0 && right > 0.0 {
                    -right
                } else {
                    0.0
                });
            }
        };
        let keys = {
            let (shift, room) = (shift.clone(), room.clone());
            move |event: &Event| {
                let (left, right) = room();
                let now = shift.get();
                let to = match &*event.key.key {
                    "ArrowRight" if now < 0.0 => 0.0,
                    "ArrowRight" => left,
                    "ArrowLeft" if now > 0.0 => 0.0,
                    "ArrowLeft" => -right,
                    "Escape" if now != 0.0 => 0.0,
                    _ => return,
                };
                event.prevent_default();
                shift.set(to);
            }
        };
        let side = {
            let (props, shift, room) = (props.clone(), shift.clone(), room.clone());
            move |is_left: bool| {
                let (props, shift, room) = (props.clone(), shift.clone(), room.clone());
                let shown = {
                    let shift = shift.clone();
                    move || if is_left { shift.get() > 0.0 } else { shift.get() < 0.0 }
                };
                let items = {
                    let props = props.clone();
                    move || {
                        let all = if is_left { props.left() } else { props.right() };
                        all.into_iter().enumerate().collect::<Vec<_>>()
                    }
                };
                template! {
                    {shown().then(|| {
                        let (items, shift, room, at) = (items.clone(), shift.clone(), room.clone(), shift.clone());
                        // Beside the row, which pushes them in and out.
                        let beside = move || {
                            let x = if is_left { at.get() - room().0 } else { at.get() + room().1 };
                            css! { transform: translate({x}px, 0px); }
                        };
                        template! {
                            <box style={[ACTIONS, if is_left { AT_LEFT } else { AT_RIGHT }, beside()]}>
                                {repeat(items(), |i| (i.0, i.1.label.clone()), move |(_, item)| swipe_action(item, &shift))}
                            </box>
                        }
                    })}
                }
            }
        };
        let moved = {
            let shift = shift.clone();
            move || {
                let x = shift.get();
                css! { transform: translate({x}px, 0px); }
            }
        };
        template! {
            <box style={[SWIPE, props.style()]} on:keydown={|e| keys(e)}>
                {side.clone()(true)}
                {side.clone()(false)}
                <box
                    role="group" label={props.label()} focusable style={[CONTENT, moved()]}
                    on:pointerdown={|e| press(e)} on:pointermove={|e| drag(e)} on:pointerup={|e| release(e)}
                >
                    {props.children()}
                </box>
            </box>
        }
    }
}

fn swipe_action(item: SwipeItem, shift: &Value<f32>) -> Template {
    let shift = shift.clone();
    let action = item.action.clone();
    template! {
        <button
            label={item.label.clone()} style={[SWIPE_ACTION, if item.is_danger { DANGEROUS } else { Style::NONE }]}
            on:click={|_| {
                shift.set(0.0);
                action.call(());
            }}
        >
            <icon src={item.icon.clone()} style={[ICON, if item.is_danger { ON_DANGER } else { Style::NONE }]} />
            <text style={[DETAIL, if item.is_danger { ON_DANGER } else { Style::NONE }]}>{item.label.clone()}</text>
        </button>
    }
}
const SWIPE: Style = css! { display: flex; position: relative; border-radius: $radius; overflow: hidden; };
const CONTENT: Style = css! {
    display: flex; align-items: center; flex: 1; min-height: 48px; padding: 4px 12px; border: 1px solid $card-edge;
    border-radius: $radius; background: $card; transition: transform 167ms cubic-bezier(0, 0, 0, 1);
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
};
const ACTIONS: Style = css! {
    display: flex; position: absolute; top: 0; bottom: 0; background: $neutral-back;
    transition: transform 167ms cubic-bezier(0, 0, 0, 1);
};
const AT_LEFT: Style =
    css! { left: 0; @starting { transform: translate(-100%, 0px); } @leaving { transform: translate(-100%, 0px); } };
const AT_RIGHT: Style =
    css! { right: 0; @starting { transform: translate(100%, 0px); } @leaving { transform: translate(100%, 0px); } };
const SWIPE_ACTION: Style = css! {
    flex-direction: column; justify-content: center; gap: 4px; width: 68px; cursor: default;
    &:hover { background: $subtle-hover; }
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
};
const DANGEROUS: Style = css! { background: $danger; &:hover { background: $danger; opacity: 0.9; } };
const ON_DANGER: Style = css! { color: $on-accent; };

#[derive(Props)]
pub struct SemanticZoomProps {
    pub label: Str,
    /// Whether the overview is on show.
    pub zoomed_out: Value<bool>,
    /// Every item.
    pub zoomed_in: Children,
    /// The groups of the items.
    pub overview: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// SemanticZoom: two views of one collection. The button in the corner, Ctrl with the wheel and
/// Ctrl with plus and minus go between them.
#[derive(Default)]
pub struct SemanticZoom;

#[view]
impl View for SemanticZoom {
    type Props = SemanticZoomProps;
    fn render(&self, props: Props<SemanticZoomProps>) -> Template {
        let out = props.zoomed_out();
        let keys = {
            let out = out.clone();
            move |event: &Event| {
                if !event.modifiers.cmd() {
                    return;
                }
                match &*event.key.key {
                    "-" => out.set(true),
                    "+" | "=" => out.set(false),
                    _ => return,
                }
                event.prevent_default();
            }
        };
        let wheel = {
            let out = out.clone();
            move |event: &Event| {
                if event.modifiers.ctrl || event.modifiers.meta {
                    event.prevent_default();
                    out.set(event.delta.y > 0.0);
                }
            }
        };
        let body = {
            let props = props.clone();
            // The overview comes from afar, and the items from nearby.
            move |is_out: bool| {
                let (inside, from) =
                    if is_out { (props.overview(), FROM_AFAR) } else { (props.zoomed_in(), FROM_NEARBY) };
                template! { <box style={[LEVEL, from]}>{inside}</box> }
            }
        };
        let (toggle, shown, named, level) = (out.clone(), out.clone(), out, props.clone());
        template! {
            <box role="group" label={props.label()} style={[ZOOM, props.style()]} on:keydown={|e| keys(e)} on:wheel={|e| wheel(e)}>
                {repeat([level.zoomed_out().get()], |out| *out, body.clone())}
                <button
                    label={if named.get() { "Zoom in" } else { "Zoom out" }} style={ZOOM_BUTTON}
                    on:click={|_| toggle.update(|on| *on = !*on)}
                >
                    <icon path={if shown.get() { "M12 5v14M5 12h14" } else { "M5 12h14" }} stroke={1.6} style={ARROW_INK} />
                </button>
            </box>
        }
    }
}
const ZOOM: Style =
    css! { display: flex; flex-direction: column; position: relative; min-height: 0; overflow: hidden; };
const LEVEL: Style = css! {
    display: flex; flex-direction: column; flex: 1 1 auto; min-height: 0;
    transition: opacity 167ms linear, transform 250ms cubic-bezier(0, 0, 0, 1);
    @leaving { position: absolute; left: 0; right: 0; top: 0; opacity: 0; transition: opacity 83ms linear; }
};
const FROM_AFAR: Style = css! { @starting { opacity: 0; transform: scale(1.15); } };
const FROM_NEARBY: Style = css! { @starting { opacity: 0; transform: scale(0.85); } };
const ZOOM_BUTTON: Style = css! {
    position: absolute; right: 8px; bottom: 8px; width: 28px; height: 28px; border-radius: $radius; background: $control-solid;
    border: 1px solid $control-edge; cursor: default;
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 1px; }
};
const ARROW_INK: Style = css! { width: 14px; height: 14px; color: $ink; };

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_move_in_a_grid() {
        assert_eq!(moved("ArrowDown", 1, 7, 3), Some(4));
        assert_eq!(moved("ArrowDown", 5, 7, 3), Some(5));
        assert_eq!(moved("ArrowUp", 1, 7, 3), Some(1));
        assert_eq!(moved("ArrowRight", 6, 7, 3), Some(6));
        assert_eq!(moved("ArrowRight", 0, 7, 1), None);
        assert_eq!(moved("End", 0, 0, 1), None);
    }
}

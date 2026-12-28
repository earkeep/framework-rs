//! The controls that every kit has, where WinUI does more than the shared part: a ComboBox whose
//! list opens over it, a slider that says its value and has ticks, a switch whose knob can be
//! dragged and radio buttons in columns.

use std::{cell::Cell, cell::RefCell, collections::HashMap};

use earkeep_framework::{prelude::*, reactive, scene::Point, scene::Rect, style::Str, tree::Range};
use earkeep_framework_kit::{ChoiceProps, SliderProps, ToggleProps, parts::stepped};

use crate::{looks, theme::token};

/// Around the list, and from the edges of the window.
const PADDING: f32 = 5.0;
const EDGE: f32 = 8.0;

/// The chosen item over the box, as far as the window lets it.
fn over_box(at: Rect, window: (f32, f32), chosen: usize, count: usize) -> Style {
    let row = looks::POPUP.item_height;
    let height = count as f32 * row + 2.0 * PADDING;
    let wanted = at.y + (at.h - row) / 2.0 - PADDING - chosen as f32 * row;
    let top = wanted.min(window.1 - height - EDGE).max(EDGE);
    let left = at.x.max(EDGE);
    let width = at.w;
    css! {
        position: absolute; left: {left}px; top: {top}px; min-width: {width}px; max-height: {window.1 - top - EDGE}px;
        overflow-y: auto;
    }
}

type Refs = Rc<RefCell<HashMap<usize, ElementRef>>>;

fn nth(refs: &Refs, i: usize) -> ElementRef {
    refs.borrow_mut().entry(i).or_default().clone()
}

fn combo_list(props: &Props<ChoiceProps>, open: &Value<bool>, anchor: &ElementRef) -> Template {
    let chosen = reactive::untracked(|| props.bind().get());
    let options = props.options();
    let place =
        over_box(anchor.bounds().unwrap_or_default(), anchor.window().unwrap_or_default(), chosen, options.len());
    let refs: Refs = Rc::default();
    let now = Rc::new(Cell::new(chosen));
    let keys = {
        let (refs, options, open) = (refs.clone(), options.clone(), open.clone());
        move |event: &Event| {
            let (key, count, from) = (&*event.key.key, options.len(), now.get());
            if key == "Tab" {
                event.prevent_default();
                return open.set(false);
            }
            let to = match key {
                "ArrowDown" => Some((from + 1).min(count.saturating_sub(1))),
                "ArrowUp" => Some(from.saturating_sub(1)),
                "Home" => Some(0),
                "End" => count.checked_sub(1),
                _ => event.key.text.as_ref().filter(|t| !t.trim().is_empty()).and_then(|letter| {
                    let letter = letter.to_lowercase();
                    (1..=count).map(|by| (from + by) % count).find(|i| options[*i].to_lowercase().starts_with(&letter))
                }),
            };
            if let Some(to) = to {
                event.prevent_default();
                now.set(to);
                nth(&refs, to).focus();
            }
        }
    };
    let lines: Vec<_> = options.into_iter().enumerate().collect();
    let one = {
        let (props, open) = (props.clone(), open.clone());
        move |(i, text): (usize, String)| {
            let look = &looks::POPUP;
            let is_on = chosen == i;
            let (props, open) = (props.clone(), open.clone());
            template! {
                <button
                    ref={nth(&refs, i)} role="option" label={text.clone()} checked={is_on} autofocus={is_on}
                    style={[look.item.clone(), if is_on { look.item_on.clone() } else { Style::NONE }]}
                    on:click={|_| {
                        open.set(false);
                        props.bind().set(i);
                        props.on_change().call(i);
                    }}
                >
                    <box style={[PILL, if is_on { SHOWN } else { Style::NONE }]} />
                    <text style={look.text.clone()}>{text.clone()}</text>
                </button>
            }
        }
    };
    let (dismiss, label) = (open.clone(), props.label());
    template! {
        <layer modal role="listbox" label={label.clone()} on:dismiss={|_| dismiss.set(false)} on:keydown={|e| keys(e)}>
            <box style={[looks::POPUP.list.clone(), place.clone()]}>
                {repeat(lines.clone(), |l| l.0, one.clone())}
            </box>
        </layer>
    }
}

const PILL: Style = css! { position: absolute; left: 0; top: 8px; width: 3px; height: 16px; border-radius: 2px; background: $accent; opacity: 0; };
const SHOWN: Style = css! { opacity: 1; };

/// ComboBox: one of many, in a list that opens over the box with the chosen item where it was.
#[derive(Default)]
pub struct Select;

#[view]
impl View for Select {
    type Props = ChoiceProps;
    fn render(&self, props: Props<ChoiceProps>) -> Template {
        let look = &looks::SELECT;
        let (open, anchor) = (Value::new(reactive::untracked(|| props.open())), ElementRef::default());
        // A list that is down from the start finds its place once there is a layout.
        let measured = Value::new(0u32);
        let now = {
            let props = props.clone();
            move || props.options().get(props.bind().get()).cloned().unwrap_or_default()
        };
        let name = {
            let (props, now) = (props.clone(), now.clone());
            move || format!("{}, {}", props.label(), now())
        };
        let keys = {
            let open = open.clone();
            move |event: &Event| {
                if matches!(&*event.key.key, "ArrowDown" | "ArrowUp") && !open.get() {
                    event.prevent_default();
                    open.set(true);
                }
            }
        };
        let listed = {
            let (props, open, anchor) = (props.clone(), open.clone(), anchor.clone());
            move || combo_list(&props, &open, &anchor)
        };
        template! {
            <box style={[look.column.clone(), props.style()]}>
                <text decorative style={look.label.clone()}>{props.label()}</text>
                <button
                    ref={anchor} role="combobox" label={name()} disabled={props.disabled()} style={look.button.clone()}
                    on:click={|_| open.set(true)} on:keydown={|e| keys(e)} on:resize={|_| measured.update(|n| *n += 1)}
                >
                    <text style={look.text.clone()}>{now()}</text>
                    <icon path="M6 9l6 6 6-6" stroke={1.6} style={look.chevron.clone()} />
                </button>
                {{
                    measured.get();
                    open.get().then(&listed)
                }}
            </box>
        }
    }
}

struct Scale {
    label: Str,
    bind: Value<f32>,
    min: f32,
    max: f32,
    step: f32,
    /// How far apart the tick marks are, or 0 for none.
    ticks: f32,
    disabled: bool,
    /// Up and down, the largest value at the top.
    vertical: bool,
    style: Style,
}

/// The slider: the shared one with the tooltip of the value on the thumb, and tick marks.
fn scale(all: impl Fn() -> Scale + Clone + 'static) -> Template {
    let look = &looks::SLIDER;
    let rail = ElementRef::default();
    let part = {
        let all = all.clone();
        move || {
            let s = all();
            let size = s.max - s.min;
            if size == 0.0 { 0.0 } else { ((s.bind.get() - s.min) / size).clamp(0.0, 1.0) }
        }
    };
    let put = {
        let all = all.clone();
        move |value: f32| {
            let s = all();
            let value = stepped(value, s.min, s.max, s.step);
            if value != s.bind.get() {
                s.bind.set(value);
            }
        }
    };
    let point = {
        let (all, put, rail) = (all.clone(), put.clone(), rail.clone());
        move |at: Point| {
            if let Some(room) = rail.bounds().filter(|room| room.w > 0.0 && room.h > 0.0) {
                let s = all();
                let part = if s.vertical { (room.bottom() - at.y) / room.h } else { (at.x - room.x) / room.w };
                put(s.min + part * (s.max - s.min));
            }
        }
    };
    let held = Value::new(false);
    let press = {
        let (all, point, held) = (all.clone(), point.clone(), held.clone());
        move |event: &Event| {
            if !all().disabled {
                event.capture_pointer();
                held.set(true);
                point(event.position);
            }
        }
    };
    let drag = {
        let held = held.clone();
        move |event: &Event| {
            if held.get() {
                point(event.position)
            }
        }
    };
    // The tooltip also shows while the keys move the thumb.
    let keyed = Value::new(false);
    let keys = {
        let (all, keyed) = (all.clone(), keyed.clone());
        move |event: &Event| {
            let s = all();
            let size = s.max - s.min;
            let step = if s.step > 0.0 { s.step } else { size / 100.0 };
            let now = s.bind.get();
            let to = match &*event.key.key {
                "ArrowRight" | "ArrowUp" => now + step,
                "ArrowLeft" | "ArrowDown" => now - step,
                "PageUp" => now + (size / 10.0).max(step),
                "PageDown" => now - (size / 10.0).max(step),
                "Home" => s.min,
                "End" => s.max,
                _ => return,
            };
            if !s.disabled {
                event.prevent_default();
                keyed.set(true);
                put(to);
            }
        }
    };
    let ticks = {
        let all = all.clone();
        move || {
            let s = all();
            let size = s.max - s.min;
            if s.ticks <= 0.0 || size <= 0.0 {
                return Vec::new();
            }
            let count = (size / s.ticks).floor() as usize;
            (0..=count.min(200)).map(|i| i as f32 * s.ticks / size).collect::<Vec<_>>()
        }
    };
    let value = {
        let all = all.clone();
        move || {
            let s = all();
            let now = s.bind.get();
            if s.step >= 1.0 || (s.max - s.min) >= 20.0 { format!("{now:.0}") } else { format!("{now:.1}") }
        }
    };
    // Read once: a slider does not turn while it is on show.
    let vertical = reactive::untracked(|| all().vertical);
    // How far along the rail a part is, from the start of the values.
    let along = move |t: f32| {
        if vertical {
            css! { bottom: {t * 100.0}%; }
        } else {
            css! { left: {t * 100.0}%; }
        }
    };
    let extent = move |t: f32| {
        if vertical {
            css! { height: {t * 100.0}%; }
        } else {
            css! { width: {t * 100.0}%; }
        }
    };
    let turned = move |base: &Style, upright: Style| [base.clone(), if vertical { upright } else { Style::NONE }];
    let (fill, thumb, tipped) = (part.clone(), part.clone(), part);
    let (first, second, third, fourth) = (all.clone(), all.clone(), all.clone(), all);
    let (shown, let_go, away) = (held.clone(), held, keyed.clone());
    template! {
        <box
            role="slider" label={first().label} focusable={!second().disabled}
            range={{ let s = third(); Range { now: s.bind.get(), min: s.min, max: s.max } }}
            style={[look.area.clone(), if vertical { UPRIGHT } else { Style::NONE },
                if fourth().disabled { look.disabled.clone() } else { Style::NONE }, fourth().style]}
            on:pointerdown={|e| press(e)} on:pointermove={|e| drag(e)} on:pointerup={|_| let_go.set(false)}
            on:keydown={|e| keys(e)} on:blur={|_| away.set(false)}
        >
            <box ref={rail} style={turned(&look.rail, UPRIGHT_RAIL)}>
                {repeat(ticks(), |t| t.to_bits(), move |t| template! {
                    <box style={[if vertical { SIDE_TICK } else { TICK }, along(t)]} />
                })}
                <box style={turned(&look.track, UPRIGHT_TRACK)} />
                <box style={[look.fill.clone(), if vertical { UPRIGHT_FILL } else { Style::NONE }, extent(fill())]} />
                <box style={[look.thumb.clone(), if vertical { UPRIGHT_THUMB } else { Style::NONE }, along(thumb())]} />
                {(shown.get() || keyed.get()).then(|| {
                    let (tipped, value) = (tipped.clone(), value.clone());
                    template! {
                        <box style={[TIP_AT, if vertical { TIP_BESIDE } else { Style::NONE }, along(tipped())]}>
                            <text decorative style={TIP}>{value()}</text>
                        </box>
                    }
                })}
            </box>
        </box>
    }
}
const UPRIGHT: Style = css! {
    display: flex; flex-direction: column; width: $control-height; min-width: 0; height: 160px; padding: 9px 0;
};
const UPRIGHT_RAIL: Style = css! { flex: 1; width: 100%; };
const UPRIGHT_TRACK: Style = css! { left: 14px; right: auto; top: -9px; bottom: -9px; width: 4px; height: auto; };
const UPRIGHT_FILL: Style = css! {
    left: 14px; top: auto; bottom: -9px; width: 4px; padding-right: 0px; padding-bottom: 9px;
};
const UPRIGHT_THUMB: Style = css! { left: 7px; top: auto; margin-left: 0px; margin-bottom: -9px; };
const SIDE_TICK: Style = css! { position: absolute; left: 22px; width: 4px; height: 1px; background: $strong-edge; };
const TIP_BESIDE: Style = css! { left: -44px; top: auto; margin-left: 0px; margin-bottom: -13px; };
/// `TickBar`: 4 high, under the track.
const TICK: Style = css! { position: absolute; top: 22px; width: 1px; height: 4px; background: $strong-edge; };
const TIP_AT: Style = css! { display: flex; justify-content: center; position: absolute; top: -26px; width: 48px; margin-left: -24px; z-index: 1; };
const TIP: Style = css! {
    padding: 4px 9px; border: 1px solid $flyout-edge; border-radius: $radius; background: $flyout; font-family: $sans;
    font-size: $text-small; color: $ink; white-space: nowrap; box-shadow: 0 4px 8px $shadow;
};

/// Slider. Its value shows over the thumb while it is moved. `vertical` turns it upright. `size`,
/// `centered` and `icon` are not drawn: the WinUI Slider comes in one size and has neither.
#[derive(Default)]
pub struct Slider;

#[view]
impl View for Slider {
    type Props = SliderProps;
    fn render(&self, props: Props<SliderProps>) -> Template {
        scale(move || Scale {
            label: props.label(),
            bind: props.bind(),
            min: props.min(),
            max: props.max(),
            step: props.step(),
            ticks: 0.0,
            disabled: props.disabled(),
            vertical: props.vertical(),
            style: props.style(),
        })
    }
}

#[derive(Props)]
pub struct TickSliderProps {
    pub label: Str,
    pub bind: Value<f32>,
    #[prop(default = 0.0)]
    pub min: f32,
    #[prop(default = 1.0)]
    pub max: f32,
    /// `0` for any value.
    #[prop(default = 0.0)]
    pub step: f32,
    /// `TickFrequency`: how far apart the marks are.
    pub ticks: f32,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A [`Slider`] with tick marks.
#[derive(Default)]
pub struct TickSlider;

#[view]
impl View for TickSlider {
    type Props = TickSliderProps;
    fn render(&self, props: Props<TickSliderProps>) -> Template {
        scale(move || Scale {
            label: props.label(),
            bind: props.bind(),
            min: props.min(),
            max: props.max(),
            step: props.step(),
            ticks: props.ticks(),
            disabled: props.disabled(),
            vertical: false,
            style: props.style(),
        })
    }
}

/// How far the knob of the switch can go.
const TRAVEL: f32 = 20.0;

/// ToggleSwitch without its "On" and "Off". The knob can be dragged.
#[derive(Default)]
pub struct Switch;

#[view]
impl View for Switch {
    type Props = ToggleProps;
    fn render(&self, props: Props<ToggleProps>) -> Template {
        let look = &looks::SWITCH;
        // Where the drag started, and where the knob is while it lasts.
        let from: Rc<Cell<Option<f32>>> = Rc::default();
        let dragged = Value::new(None::<f32>);
        let was_dragged = Rc::new(Cell::new(false));
        let set = {
            let props = props.clone();
            move |on: bool| {
                if props.bind().get() != on {
                    props.bind().set(on);
                    props.on_change().call(on);
                }
            }
        };
        let press = {
            let (props, from, was_dragged) = (props.clone(), from.clone(), was_dragged.clone());
            move |event: &Event| {
                was_dragged.set(false);
                if !props.disabled() {
                    event.capture_pointer();
                    from.set(Some(event.position.x));
                }
            }
        };
        let drag = {
            let (props, from, dragged, was_dragged) =
                (props.clone(), from.clone(), dragged.clone(), was_dragged.clone());
            move |event: &Event| {
                let Some(start) = from.get() else { return };
                let by = event.position.x - start;
                if by.abs() > 3.0 || was_dragged.get() {
                    was_dragged.set(true);
                    let base = if props.bind().get() { TRAVEL } else { 0.0 };
                    dragged.set(Some((base + by).clamp(0.0, TRAVEL)));
                }
            }
        };
        let release = {
            let (from, dragged, set) = (from.clone(), dragged.clone(), set.clone());
            move |_: &Event| {
                from.set(None);
                if let Some(at) = dragged.get() {
                    dragged.set(None);
                    set(at > TRAVEL / 2.0);
                }
            }
        };
        let click = {
            let props = props.clone();
            move || {
                // The end of a drag has set it already.
                if !was_dragged.replace(false) {
                    set(!props.bind().get());
                }
            }
        };
        let (on_track, on_thumb, followed) = (props.clone(), props.clone(), dragged);
        template! {
            <button
                role="switch" label={props.label()} checked={props.bind().get()} disabled={props.disabled()}
                style={[look.track.clone(), if on_track.bind().get() { look.track_on.clone() } else { Style::NONE },
                    props.style()]}
                on:pointerdown={|e| press(e)} on:pointermove={|e| drag(e)} on:pointerup={|e| release(e)}
                on:click={|_| click()}
            >
                <box style={[look.thumb.clone(), if on_thumb.bind().get() { look.thumb_on.clone() } else { Style::NONE },
                    followed.get().map_or(Style::NONE, |x| css! { transform: translate({x}px, 0px); transition: none; })]} />
            </button>
        }
    }
}

#[derive(Props)]
pub struct RadioButtonsProps {
    pub label: Str,
    pub options: Vec<String>,
    pub bind: Value<usize>,
    /// `MaxColumns`: the options fill one column after the other.
    #[prop(default = 1)]
    pub columns: usize,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// RadioButtons with a header and columns. Arrows go through them, column after column.
#[derive(Default)]
pub struct RadioButtons;

#[view]
impl View for RadioButtons {
    type Props = RadioButtonsProps;
    fn render(&self, props: Props<RadioButtonsProps>) -> Template {
        let look = &looks::RADIO;
        let refs: Refs = Rc::default();
        let keys = {
            let (props, refs) = (props.clone(), refs.clone());
            move |event: &Event| {
                let (now, count) = (props.bind().get(), props.options().len().max(1));
                let rows = count.div_ceil(props.columns().max(1));
                let to = match &*event.key.key {
                    "ArrowDown" => (now + 1) % count,
                    "ArrowUp" => (now + count - 1) % count,
                    "ArrowRight" if now + rows < count => now + rows,
                    "ArrowLeft" if now >= rows => now - rows,
                    _ => return,
                };
                event.prevent_default();
                props.bind().set(to);
                reactive::flush();
                nth(&refs, to).focus();
            }
        };
        let columns = {
            let props = props.clone();
            move || {
                let options: Vec<_> = props.options().into_iter().enumerate().collect();
                let rows = options.len().div_ceil(props.columns().max(1)).max(1);
                options.chunks(rows).map(<[_]>::to_vec).enumerate().collect::<Vec<_>>()
            }
        };
        let column = {
            let (props, refs) = (props.clone(), refs.clone());
            move |(_, options): (usize, Vec<(usize, String)>)| {
                let (props, refs) = (props.clone(), refs.clone());
                template! {
                    <box style={look.group.clone()}>
                        {repeat(options.clone(), |o| o.clone(), move |(i, text)| {
                            let props = props.clone();
                            let is_on = {
                                let props = props.clone();
                                move || props.bind().get() == i
                            };
                            let (checked, tab, marked) = (is_on.clone(), is_on.clone(), is_on);
                            template! {
                                <button
                                    ref={nth(&refs, i)} role="radio" label={text.clone()} checked={checked()}
                                    focusable={tab()} disabled={props.disabled()} style={look.item.clone()}
                                    on:click={|_| props.bind().set(i)}
                                >
                                    <box style={[look.mark.clone().unwrap_or(Style::NONE),
                                        if marked() { look.mark_on.clone() } else { Style::NONE }]} />
                                    <text style={look.text.clone()}>{text.clone()}</text>
                                </button>
                            }
                        })}
                    </box>
                }
            }
        };
        template! {
            <box style={[HEADED, props.style()]}>
                <text decorative style={looks::SELECT.label.clone()}>{props.label()}</text>
                <box role="radiogroup" label={props.label()} style={SIDE_BY_SIDE} on:keydown={|e| keys(e)}>
                    {repeat(columns(), |c| c.clone(), column.clone())}
                </box>
            </box>
        }
    }
}
const HEADED: Style = css! { display: flex; flex-direction: column; gap: 8px; };
const SIDE_BY_SIDE: Style = css! { display: flex; align-items: flex-start; gap: 28px; };

/// The headers of a Pivot: one of a few views, chosen by name, with an icon where `icons` has one.
/// With `scrollable` those that there is no room for are scrolled to.
#[derive(Default)]
pub struct Tabs;

#[view]
impl View for Tabs {
    type Props = ChoiceProps;
    fn render(&self, props: Props<ChoiceProps>) -> Template {
        let look = &looks::TABS;
        let refs: Refs = Rc::default();
        let keys = {
            let (props, refs) = (props.clone(), refs.clone());
            move |event: &Event| {
                let (now, count) = (props.bind().get(), props.options().len().max(1));
                let to = match &*event.key.key {
                    "ArrowRight" => (now + 1) % count,
                    "ArrowLeft" => (now + count - 1) % count,
                    "Home" => 0,
                    "End" => count - 1,
                    _ => return,
                };
                event.prevent_default();
                props.bind().set(to);
                reactive::flush();
                nth(&refs, to).focus();
                props.on_change().call(to);
            }
        };
        let options = {
            let props = props.clone();
            move || props.options().into_iter().enumerate().collect::<Vec<_>>()
        };
        let one = {
            let (props, refs) = (props.clone(), refs.clone());
            move |(i, text): (usize, String)| {
                let is_on = {
                    let props = props.clone();
                    move || props.bind().get() == i
                };
                let (checked, tab, marked, texted) = (is_on.clone(), is_on.clone(), is_on.clone(), is_on);
                let props = props.clone();
                let icon = props.icons().get(i).cloned();
                let label = text.clone();
                template! {
                    <button
                        ref={nth(&refs, i)} role="tab" label={label.clone()} checked={checked()} focusable={tab()}
                        disabled={props.disabled()}
                        style={[look.item.clone(), if props.scrollable() { OWN_WIDTH } else { Style::NONE }]}
                        on:click={|_| {
                            props.bind().set(i);
                            props.on_change().call(i);
                        }}
                    >
                        {icon.clone().map(|icon| template! { <icon src={icon.clone()} style={TAB_ICON} /> })}
                        <text style={[look.text.clone(), if texted() { look.text_on.clone() } else { Style::NONE }]}>
                            {text.clone()}
                        </text>
                        <box style={[look.mark.clone().unwrap_or(Style::NONE),
                            if marked() { look.mark_on.clone() } else { Style::NONE }]} />
                    </button>
                }
            }
        };
        template! {
            <box
                role="tablist" label={props.label()} on:keydown={|e| keys(e)}
                style={[look.group.clone(), if props.scrollable() { SCROLLED } else { Style::NONE }, props.style()]}
            >
                {repeat(options(), |o| o.clone(), one.clone())}
            </box>
        }
    }
}
// The scroll bar lies under the marks, not over them.
const SCROLLED: Style = css! { min-width: 0; overflow-x: auto; padding-bottom: 8px; };
const OWN_WIDTH: Style = css! { flex-shrink: 0; };
const TAB_ICON: Style = css! { width: 16px; height: 16px; margin-right: 8px; color: $ink; };

//! The components, from a look and their props.

use std::cell::RefCell;

use earkeep_framework::{
    prelude::*,
    reactive,
    scene::{Point, Rect},
    style::Str,
    tree::{Draw, Painter, Range},
};

use crate::{looks::*, props::*};

const CHECK: &str = "M5 12.5l4.5 4.5L19 7.5";
const CHEVRON: &str = "M6 9l6 6 6-6";
const CROSS: &str = "M6 6l12 12M18 6L6 18";
const INFO: &str = "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M12 11v5M12 7.6v.2";
const WARNING: &str = "M12 4L2.8 20h18.4zM12 10v4.5M12 17.2v.2";

fn when(on: bool, style: &Style) -> Style {
    if on { style.clone() } else { Style::NONE }
}
fn tone(tone: Tone) -> usize {
    Tone::ALL.iter().position(|t| *t == tone).unwrap_or(0)
}

/// Elements that take the focus from each other.
#[derive(Clone, Default)]
struct Refs(Rc<RefCell<Vec<ElementRef>>>);
impl Refs {
    fn get(&self, i: usize) -> ElementRef {
        let mut all = self.0.borrow_mut();
        while all.len() <= i {
            all.push(ElementRef::default());
        }
        all[i].clone()
    }
}

/// Where an arrow key goes from `now` among `count` items, around the ends.
fn arrow(key: &str, now: usize, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(match key {
        "ArrowDown" | "ArrowRight" => (now + 1) % count,
        "ArrowUp" | "ArrowLeft" => (now + last) % count,
        "Home" => 0,
        "End" => last,
        _ => return None,
    })
}

pub fn button(props: Props<ButtonProps>, look: &'static ButtonLook) -> Template {
    let of = |kind: Kind| &look.kinds[Kind::ALL.iter().position(|k| *k == kind).unwrap_or(1)];
    view! {
        <button
            style={[look.base.clone(), of(props.kind()).base.clone(), props.style()]} label={props.label()}
            disabled={props.disabled()} shortcut={props.shortcut()} on:click={|_| props.on_click().call(())}
        >
            {props.icon().map(|icon| view! { <icon src={icon.clone()} style={of(props.kind()).icon.clone()} /> })}
            {props.children()}
        </button>
    }
}

pub fn icon_button(props: Props<IconButtonProps>, look: &'static IconButtonLook) -> Template {
    view! {
        <button
            style={[look.base.clone(), when(props.chosen(), &look.on), props.style()]} label={props.label()}
            disabled={props.disabled()} shortcut={props.shortcut()} on:click={|_| props.on_click().call(())}
        >
            <icon src={props.icon()} style={[look.icon.clone(), when(props.chosen(), &look.icon_on)]} />
        </button>
    }
}

pub fn switch(props: Props<ToggleProps>, look: &'static SwitchLook) -> Template {
    let is_on = {
        let props = props.clone();
        move || props.bind().get()
    };
    view! {
        <button
            role="switch" label={props.label()} checked={props.bind().get()} disabled={props.disabled()}
            style={[look.track.clone(), when(props.bind().get(), &look.track_on), props.style()]}
            on:click={|_| props.bind().update(|on| *on = !*on)}
        >
            <box style={[look.thumb.clone(), when(is_on(), &look.thumb_on)]} />
        </button>
    }
}

pub fn checkbox(props: Props<ToggleProps>, look: &'static CheckboxLook) -> Template {
    view! {
        <button
            role="checkbox" label={props.label()} checked={props.bind().get()} disabled={props.disabled()}
            style={[look.row.clone(), props.style()]} on:click={|_| props.bind().update(|on| *on = !*on)}
        >
            <box style={[look.mark.clone(), when(props.bind().get(), &look.mark_on)]}>
                {props.bind().get().then(|| view! { <icon path={CHECK} stroke={3.0} style={look.check.clone()} /> })}
            </box>
            <text style={look.text.clone()}>{props.label()}</text>
        </button>
    }
}

/// What radio buttons, segments and tabs are to a screen reader.
#[derive(Clone, Copy, PartialEq)]
pub enum ChoiceRole {
    Radio,
    Tab,
}

/// Radio buttons, segments and tabs. Tab goes to the chosen one, the arrow keys choose another.
pub fn choice(props: Props<ChoiceProps>, look: &'static ChoiceLook, role: ChoiceRole) -> Template {
    let (group, item) = match role {
        ChoiceRole::Radio => (Role::RadioGroup, Role::Radio),
        ChoiceRole::Tab => (Role::TabList, Role::Tab),
    };
    let refs = Refs::default();
    let keys = {
        let (props, refs) = (props.clone(), refs.clone());
        move |event: &Event| {
            if let Some(to) = arrow(&event.key.key, props.bind().get(), props.options().len()) {
                event.prevent_default();
                props.bind().set(to);
                // Only the chosen one takes the focus, and it has to know that it is.
                reactive::flush();
                refs.get(to).focus();
            }
        }
    };
    let options = {
        let props = props.clone();
        move || props.options().into_iter().enumerate().collect::<Vec<_>>()
    };
    view! {
        <box role={group} label={props.label()} style={[look.group.clone(), props.style()]} on:keydown={|e| keys(e)}>
            {repeat(options(), |o| o.clone(), |(i, text)| view! {
                <button
                    ref={refs.get(i)} role={item} checked={props.bind().get() == i} disabled={props.disabled()}
                    focusable={props.bind().get() == i} label={text.clone()}
                    style={[look.item.clone(), when(props.bind().get() == i, &look.item_on)]}
                    on:click={|_| props.bind().set(i)}
                >
                    {look.mark.as_ref().map(|mark| view! {
                        <box style={[mark.clone(), when(props.bind().get() == i, &look.mark_on)]} />
                    })}
                    {look.check.as_ref().filter(|_| props.bind().get() == i).map(|check| view! {
                        <icon path={CHECK} stroke={2.5} style={check.clone()} />
                    })}
                    <text style={[look.text.clone(), when(props.bind().get() == i, &look.text_on)]}>{text.clone()}</text>
                </button>
            })}
        </box>
    }
}

pub fn navigation(props: Props<NavigationProps>, look: &'static NavigationLook) -> Template {
    let refs = Refs::default();
    let keys = {
        let (props, refs) = (props.clone(), refs.clone());
        move |event: &Event| {
            if let Some(to) = arrow(&event.key.key, props.bind().get(), props.places().len()) {
                event.prevent_default();
                props.bind().set(to);
                // Only the chosen one takes the focus, and it has to know that it is.
                reactive::flush();
                refs.get(to).focus();
            }
        }
    };
    let places = {
        let props = props.clone();
        move || props.places().into_iter().enumerate().collect::<Vec<_>>()
    };
    view! {
        <box role="navigation" label={props.label()} style={[look.group.clone(), props.style()]} on:keydown={|e| keys(e)}>
            {repeat(places(), |p| (p.0, p.1.label.clone()), |(i, place)| view! {
                <button
                    ref={refs.get(i)} checked={props.bind().get() == i} focusable={props.bind().get() == i}
                    label={place.label.clone()} style={[look.item.clone(), when(props.bind().get() == i, &look.item_on)]}
                    on:click={|_| props.bind().set(i)}
                >
                    {look.mark.as_ref().map(|mark| view! {
                        <box style={[mark.clone(), when(props.bind().get() == i, &look.mark_on)]} />
                    })}
                    <box style={[look.pill.clone(), when(props.bind().get() == i, &look.pill_on)]}>
                        <icon
                            src={place.icon.clone()}
                            style={[look.icon.clone(), when(props.bind().get() == i, &look.icon_on)]}
                        />
                    </box>
                    <text style={[look.text.clone(), when(props.bind().get() == i, &look.text_on)]}>{place.label.clone()}</text>
                </button>
            })}
        </box>
    }
}

/// The nearest step to a value, inside the range.
pub fn stepped(value: f32, min: f32, max: f32, step: f32) -> f32 {
    let value = if step > 0.0 { min + ((value - min) / step).round() * step } else { value };
    value.clamp(min.min(max), max.max(min))
}

pub fn slider(props: Props<SliderProps>, look: &'static SliderLook) -> Template {
    let rail = ElementRef::default();
    let part = {
        let props = props.clone();
        move || {
            let size = props.max() - props.min();
            if size == 0.0 { 0.0 } else { ((props.bind().get() - props.min()) / size).clamp(0.0, 1.0) }
        }
    };
    let put = {
        let props = props.clone();
        move |value: f32| {
            let value = stepped(value, props.min(), props.max(), props.step());
            if value != props.bind().get() {
                props.bind().set(value);
            }
        }
    };
    let point = {
        let (props, put, rail) = (props.clone(), put.clone(), rail.clone());
        move |at: Point| {
            if let Some(room) = rail.bounds().filter(|room| room.w > 0.0) {
                put(props.min() + (at.x - room.x) / room.w * (props.max() - props.min()));
            }
        }
    };
    let held = Rc::new(std::cell::Cell::new(false));
    let press = {
        let (props, point, held) = (props.clone(), point.clone(), held.clone());
        move |event: &Event| {
            if !props.disabled() {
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
    let keys = {
        let props = props.clone();
        move |event: &Event| {
            let size = props.max() - props.min();
            let step = if props.step() > 0.0 { props.step() } else { size / 100.0 };
            let now = props.bind().get();
            let to = match &*event.key.key {
                "ArrowRight" | "ArrowUp" => now + step,
                "ArrowLeft" | "ArrowDown" => now - step,
                "PageUp" => now + (size / 10.0).max(step),
                "PageDown" => now - (size / 10.0).max(step),
                "Home" => props.min(),
                "End" => props.max(),
                _ => return,
            };
            if !props.disabled() {
                event.prevent_default();
                put(to);
            }
        }
    };
    let (fill, thumb) = (part.clone(), part);
    view! {
        <box
            role="slider" label={props.label()} focusable={!props.disabled()}
            range={Range { now: props.bind().get(), min: props.min(), max: props.max() }}
            style={[look.area.clone(), when(props.disabled(), &look.disabled), props.style()]}
            on:pointerdown={|e| press(e)} on:pointermove={|e| drag(e)} on:pointerup={|_| held.set(false)}
            on:keydown={|e| keys(e)}
        >
            <box ref={rail} style={look.rail.clone()}>
                <box style={look.track.clone()} />
                <box style={[look.fill.clone(), css! { width: {fill() * 100.0}%; }]} />
                <box style={[look.thumb.clone(), css! { left: {thumb() * 100.0}%; }]} />
            </box>
        </box>
    }
}

fn below(props: &Props<TextFieldProps>) -> String {
    props.error().unwrap_or_else(|| props.hint().to_string())
}

pub fn text_field(props: Props<TextFieldProps>, look: &'static FieldLook) -> Template {
    let has_focus = Value::new(false);
    let is_up = {
        let (props, has_focus) = (props.clone(), has_focus.clone());
        move || has_focus.get() || props.bind().with(|text| !text.is_empty())
    };
    let placeholder = {
        let (props, is_up) = (props.clone(), is_up.clone());
        move || if look.is_label_inside && !is_up() { "".into() } else { props.placeholder() }
    };
    view! {
        <box style={[look.column.clone(), props.style()]}>
            <text decorative style={[
                look.label.clone(), when(is_up(), &look.label_up), when(has_focus.get(), &look.label_focus),
                when(props.error().is_some(), &look.label_error),
            ]}>{props.label()}</text>
            <input
                label={props.label()} placeholder={placeholder()} disabled={props.disabled()} bind={props.bind()}
                style={[look.input.clone(), when(props.error().is_some(), &look.input_error)]}
                on:focus={|_| has_focus.set(true)} on:blur={|_| has_focus.set(false)}
            />
            {Some(below(&props)).filter(|text| !text.is_empty()).map(|text| view! {
                <text
                    role={if props.error().is_some() { Role::Alert } else { Role::Text }}
                    style={[look.hint.clone(), when(props.error().is_some(), &look.hint_error)]}
                >{text.clone()}</text>
            })}
        </box>
    }
}

/// How far a popup is from what opened it, and from the edges of the window.
const APART: f32 = 4.0;
const EDGE: f32 = 8.0;

/// Below what opened it, or above it when there is more room.
fn beside(anchor: Rect, window: (f32, f32), height: f32) -> Style {
    let (below, above) = (window.1 - anchor.bottom() - APART - EDGE, anchor.y - APART - EDGE);
    let left = anchor.x.min(window.0 - anchor.w - EDGE).max(EDGE);
    let width = anchor.w;
    if height > below && above > below {
        css! {
            position: absolute; left: {left}px; bottom: {window.1 - anchor.y + APART}px; min-width: {width}px;
            max-height: {above.max(0.0)}px; overflow-y: auto;
        }
    } else {
        css! {
            position: absolute; left: {left}px; top: {anchor.bottom() + APART}px; min-width: {width}px;
            max-height: {below.max(0.0)}px; overflow-y: auto;
        }
    }
}

struct Popup {
    open: Value<bool>,
    anchor: ElementRef,
    look: &'static PopupLook,
    label: Str,
    /// Of the list and of what is in it.
    roles: (Role, Role),
    /// The line that has the focus first.
    first: usize,
}

fn popup(popup: Popup, items: Vec<MenuItem>, chosen: Option<usize>) -> Template {
    let Popup { open, anchor, look, label, roles, first } = popup;
    let place = beside(
        anchor.bounds().unwrap_or_default(),
        anchor.window().unwrap_or_default(),
        items.len() as f32 * look.item_height + look.edges,
    );
    let refs = Refs::default();
    let now = Rc::new(std::cell::Cell::new(first));
    let has_icons = chosen.is_some() || items.iter().any(|i| i.icon.is_some());
    let keys = {
        let (refs, now, items, open) = (refs.clone(), now.clone(), items.clone(), open.clone());
        move |event: &Event| {
            let key = &*event.key.key;
            if key == "Tab" {
                event.prevent_default();
                return open.set(false);
            }
            let mut to = now.get();
            // Past what cannot be chosen; after one round there is nothing else.
            for _ in 0..items.len() {
                let Some(next) = arrow(
                    if matches!(key, "Home" | "End") && to != now.get() {
                        if key == "Home" { "ArrowDown" } else { "ArrowUp" }
                    } else {
                        key
                    },
                    to,
                    items.len(),
                ) else {
                    break;
                };
                to = next;
                if !items[to].is_disabled {
                    event.prevent_default();
                    now.set(to);
                    return refs.get(to).focus();
                }
            }
            // By its first letter, as every system does.
            if let Some(letter) = event.key.text.as_ref().filter(|t| !t.trim().is_empty()) {
                let starts =
                    |i: &MenuItem| !i.is_disabled && i.label.to_lowercase().starts_with(&*letter.to_lowercase());
                let count = items.len();
                if let Some(to) = (1..=count).map(|by| (now.get() + by) % count).find(|i| starts(&items[*i])) {
                    event.prevent_default();
                    now.set(to);
                    refs.get(to).focus();
                }
            }
        }
    };
    let lines: Vec<_> = items.into_iter().enumerate().collect();
    view! {
        <layer modal role={roles.0} label={label.clone()} on:dismiss={|_| open.set(false)} on:keydown={|e| keys(e)}>
            <box style={[look.list.clone(), place.clone()]}>
                {repeat(lines.clone(), |l| l.0, |(i, item)| {
                    let (is_on, is_danger) = (chosen == Some(i), item.is_danger);
                    let pick = |on: &Style, danger: &Style| [when(is_on, on), when(is_danger, danger)];
                    let action = item.action.clone();
                    let icon_style = [look.icon.clone()].into_iter().chain(pick(&look.icon_on, &look.icon_danger)).collect::<Vec<_>>();
                    let line = [look.item.clone()].into_iter().chain(pick(&look.item_on, &look.item_danger)).collect::<Vec<_>>();
                    let text = [look.text.clone()].into_iter().chain(pick(&look.text_on, &look.text_danger)).collect::<Vec<_>>();
                    view! {
                        <button
                            ref={refs.get(i)} role={roles.1} label={item.label.clone()} checked={is_on}
                            disabled={item.is_disabled} autofocus={i == first} style={line.clone()}
                            on:click={|_| { open.set(false); action.call(()); }}
                        >
                            {match item.icon.clone() {
                                Some(icon) => view! { <icon src={icon.clone()} style={icon_style.clone()} /> },
                                None if is_on => view! { <icon path={CHECK} stroke={2.5} style={icon_style.clone()} /> },
                                // Keeps the texts in one column.
                                None if has_icons => view! { <box style={icon_style.clone()} /> },
                                None => ().into_template(),
                            }}
                            <text style={text.clone()}>{item.label.clone()}</text>
                            {(!item.keys.is_empty()).then(|| view! { <text style={look.keys.clone()}>{item.keys.clone()}</text> })}
                        </button>
                    }
                })}
            </box>
        </layer>
    }
}

pub fn select(props: Props<ChoiceProps>, look: &'static SelectLook) -> Template {
    let (open, anchor) = (Value::new(false), ElementRef::default());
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
    let list = {
        let (props, open, anchor) = (props.clone(), open.clone(), anchor.clone());
        move || {
            let chosen = props.bind().get();
            let items = props.options().into_iter().enumerate().map(|(i, option)| {
                let bind = props.bind();
                MenuItem::new(option, move || bind.set(i))
            });
            let at = Popup {
                open: open.clone(),
                anchor: anchor.clone(),
                look: look.popup,
                label: props.label(),
                roles: (Role::ListBox, Role::Option),
                first: chosen,
            };
            popup(at, items.collect(), Some(chosen))
        }
    };
    view! {
        <box style={[look.column.clone(), props.style()]}>
            <text decorative style={look.label.clone()}>{props.label()}</text>
            <button
                ref={anchor} role="combobox" label={name()} disabled={props.disabled()} style={look.button.clone()}
                on:click={|_| open.set(true)} on:keydown={|e| keys(e)}
            >
                <text style={look.text.clone()}>{now()}</text>
                <icon path={CHEVRON} stroke={2.0} style={look.chevron.clone()} />
            </button>
            {open.get().then(&list)}
        </box>
    }
}

pub fn menu_button(props: Props<MenuButtonProps>, button: &'static ButtonLook, look: &'static PopupLook) -> Template {
    let (open, anchor) = (Value::new(false), ElementRef::default());
    let of = |kind: Kind| &button.kinds[Kind::ALL.iter().position(|k| *k == kind).unwrap_or(1)];
    let list = {
        let (props, open, anchor) = (props.clone(), open.clone(), anchor.clone());
        move || {
            let items = props.items();
            let first = items.iter().position(|i| !i.is_disabled).unwrap_or(0);
            let at = Popup {
                open: open.clone(),
                anchor: anchor.clone(),
                look,
                label: props.text(),
                roles: (Role::Menu, Role::MenuItem),
                first,
            };
            popup(at, items, None)
        }
    };
    view! {
        <box style={props.style()}>
            <button
                ref={anchor} style={[button.base.clone(), of(props.kind()).base.clone()]} disabled={props.disabled()}
                on:click={|_| open.set(true)}
            >
                {props.text()}
                <icon path={CHEVRON} stroke={2.0} style={of(props.kind()).icon.clone()} />
            </button>
            {open.get().then(&list)}
        </box>
    }
}

/// A bar that comes and goes, for a progress nobody knows. `seconds` is one round.
pub fn draw_waiting(p: &mut Painter, seconds: f64) {
    let t = (p.animate() / seconds).fract() as f32;
    let ((w, h), color) = (p.size(), p.foreground());
    // The front runs ahead of the back and waits for it at the end.
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (from, to) = (ease((t * 1.5 - 0.5).clamp(0.0, 1.0)), ease((t * 1.5).clamp(0.0, 1.0)));
    p.rect(Rect::new(from * w, 0.0, (to - from) * w, h), color, h / 2.0);
}

pub fn progress(props: Props<ProgressProps>, look: &'static ProgressLook) -> Template {
    let range = {
        let props = props.clone();
        move || props.value().map(|now| Range { now: now.clamp(0.0, 1.0), min: 0.0, max: 1.0 })
    };
    view! {
        <box role="progressbar" label={props.label()} range={range()} style={[look.track.clone(), props.style()]}>
            {match props.value() {
                Some(value) => {
                    let part = value.clamp(0.0, 1.0) * 100.0;
                    view! { <box style={[look.fill.clone(), css! { width: {part}%; }]} /> }
                }
                None => view! { <canvas style={look.canvas.clone()} draw={Draw::new(|p| draw_waiting(p, 1.8))} /> },
            }}
        </box>
    }
}

pub fn spinner(props: Props<SpinnerProps>, look: &'static SpinnerLook) -> Template {
    let draw = look.draw;
    view! {
        <box role="progressbar" label={props.label()} style={props.style()}>
            <canvas style={look.canvas.clone()} draw={Draw::new(draw)} />
        </box>
    }
}

pub fn card(props: Props<CardProps>, look: &'static Style) -> Template {
    view! { <box style={[look.clone(), props.style()]}>{props.children()}</box> }
}

pub fn rows(props: Props<RowsProps>, look: &'static Style) -> Template {
    view! { <box role="list" label={props.label()} style={[look.clone(), props.style()]}>{props.children()}</box> }
}

fn in_row(props: Props<RowProps>, look: &'static RowLook) -> Template {
    view! {
        {props.icon().map(|icon| view! { <icon src={icon.clone()} style={look.icon.clone()} /> })}
        <box style={look.texts.clone()}>
            <text style={look.title.clone()}>{props.title()}</text>
            {(!props.detail().is_empty()).then(|| view! { <text style={look.detail.clone()}>{props.detail()}</text> })}
        </box>
        {props.children()}
    }
}

pub fn row(props: Props<RowProps>, look: &'static RowLook) -> Template {
    let is_button = {
        let props = props.clone();
        move || props.on_click().is_set()
    };
    view! {
        <box role="listitem" label={props.title()}>
            {if is_button() {
                view! {
                    <button
                        style={[look.row.clone(), look.button.clone(), props.style()]} label={props.title()}
                        on:click={|_| props.on_click().call(())}
                    >{in_row(props.clone(), look)}</button>
                }
            } else {
                view! { <box style={[look.row.clone(), props.style()]}>{in_row(props.clone(), look)}</box> }
            }}
        </box>
    }
}

pub fn dialog(props: Props<DialogProps>, look: &'static DialogLook) -> Template {
    view! {
        {props.open().get().then(|| view! {
            <layer modal label={props.title()} style={look.backdrop.clone()} on:dismiss={|_| props.open().set(false)}>
                <box style={[look.panel.clone(), props.style()]}>
                    <text role="heading" style={look.title.clone()}>{props.title()}</text>
                    <box style={look.body.clone()}>{props.children()}</box>
                    <box style={look.actions.clone()}>{props.actions()}</box>
                </box>
            </layer>
        })}
    }
}

pub fn badge(props: Props<BadgeProps>, look: &'static BadgeLook) -> Template {
    view! { <text style={[look.base.clone(), look.tones[tone(props.tone())].clone(), props.style()]}>{props.text()}</text> }
}

pub fn banner(props: Props<BannerProps>, look: &'static BannerLook) -> Template {
    let icon = |tone: Tone| match tone {
        Tone::Neutral | Tone::Accent => INFO,
        Tone::Success => CHECK,
        Tone::Warning | Tone::Danger => WARNING,
    };
    view! {
        <box
            role={if props.tone() == Tone::Danger { Role::Alert } else { Role::Status }} label={props.title()}
            style={[look.base.clone(), look.tones[tone(props.tone())].base.clone(), props.style()]}
        >
            <icon path={icon(props.tone())} stroke={2.0} style={look.tones[tone(props.tone())].icon.clone()} />
            <box style={look.texts.clone()}>
                <text style={[look.title.clone(), look.tones[tone(props.tone())].text.clone()]}>{props.title()}</text>
                {(!props.text().is_empty()).then(|| view! {
                    <text style={[look.text.clone(), look.tones[tone(props.tone())].text.clone()]}>{props.text()}</text>
                })}
            </box>
            {props.children()}
            {props.on_close().is_set().then(|| view! {
                <button label="Close" style={look.close.clone()} on:click={|_| props.on_close().call(())}>
                    <icon path={CROSS} stroke={2.0} style={[look.close_icon.clone(), look.tones[tone(props.tone())].icon.clone()]} />
                </button>
            })}
        </box>
    }
}

fn near(anchor: &ElementRef) -> Style {
    let (at, window) = (anchor.bounds().unwrap_or_default(), anchor.window().unwrap_or_default());
    let x = at.center().x;
    if at.bottom() + 40.0 < window.1 {
        css! { position: absolute; left: {x}px; top: {at.bottom() + 6.0}px; transform: translate(-50%, 0px); }
    } else {
        css! { position: absolute; left: {x}px; bottom: {window.1 - at.y + 6.0}px; transform: translate(-50%, 0px); }
    }
}

pub fn tooltip(props: Props<TooltipProps>, look: &'static TooltipLook) -> Template {
    let (open, anchor) = (Value::new(false), ElementRef::default());
    view! {
        <box
            ref={anchor} on:pointerenter={|_| open.set(true)} on:pointerleave={|_| open.set(false)}
            on:pointerdown={|_| open.set(false)}
        >
            {props.children()}
            {open.get().then(|| view! {
                <layer style={css! { pointer-events: none; }}>
                    <text role="tooltip" style={[look.bubble.clone(), near(&anchor)]}>{props.text()}</text>
                </layer>
            })}
        </box>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_go_around() {
        assert_eq!(arrow("ArrowDown", 2, 3), Some(0));
        assert_eq!(arrow("ArrowLeft", 0, 3), Some(2));
        assert_eq!(arrow("End", 0, 3), Some(2));
        assert_eq!(arrow("ArrowDown", 0, 0), None);
        assert_eq!(arrow("a", 0, 3), None);
    }

    #[test]
    fn values_stay_on_steps_and_in_range() {
        assert_eq!(stepped(0.34, 0.0, 1.0, 0.25), 0.25);
        assert_eq!(stepped(12.0, 0.0, 10.0, 0.0), 10.0);
        assert_eq!(stepped(-3.0, -2.0, 2.0, 1.0), -2.0);
    }
}

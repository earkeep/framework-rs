//! The switch, sliders and chips.

use earkeep_framework::{
    prelude::*,
    scene::{Point, Rect},
    style::Str,
    tree::{Draw, Painter, Range},
};
use earkeep_framework_kit::{ControlSize, SliderProps, ToggleProps, parts::stepped};

use crate::{buttons::when, macros::component, ripple::Ripple, style::paths, theme::token};

const SWITCH: Style = css! {
    display: block; position: relative; flex-shrink: 0; width: 52px; height: 32px; border: 2px solid $outline;
    border-radius: 16px; background: $surface-highest;
    transition: background 200ms cubic-bezier(0.34, 0.8, 0.34, 1), border-color 200ms cubic-bezier(0.34, 0.8, 0.34, 1);
    &:focus-visible { outline: 3px solid $secondary; outline-offset: 2px; } &:disabled { opacity: 0.38; }
};
const SWITCH_ON: Style = css! { background: $primary; border-color: $primary; };
/// The state layer around the handle, which it carries from one end to the other.
const HALO: Style = css! {
    position: absolute; left: -6px; top: -6px; width: 40px; height: 40px; border-radius: 20px;
    transition: transform 350ms cubic-bezier(0.42, 1.67, 0.21, 0.9);
    &:hover { background: color-mix(in srgb, transparent, $ink 8%); }
};
const HALO_ON: Style = css! {
    transform: translate(20px, 0px); &:hover { background: color-mix(in srgb, transparent, $primary 8%); }
};
/// As large as while pressed, and scaled down: sizes do not animate. 16, 24 and 28 pixels.
const HANDLE: Style = css! {
    display: flex; align-items: center; justify-content: center; position: absolute; left: 6px; top: 6px; width: 28px; height: 28px; border-radius: 14px; background: $outline;
    transform: scale(0.5714); transition: transform 350ms cubic-bezier(0.42, 1.67, 0.21, 0.9), background 150ms ease;
};
const HANDLE_WITH_ICON: Style = css! { transform: scale(0.8571); };
const SWITCH_ICON: Style = css! { width: 19px; height: 19px; };
const CHECKED_ICON: Style = css! { color: $on-primary-container; };
const UNCHECKED_ICON: Style = css! { color: $surface-highest; };
const HANDLE_ON: Style = css! { background: $on-primary; transform: scale(0.8571); };
const HANDLE_PRESSED: Style = css! { transform: scale(1); };

component! {
    /// On or off, at once.
    Switch(ToggleProps) => |props| {
        let pressed = Value::new(false);
        let (down, up, leave) = (pressed.clone(), pressed.clone(), pressed.clone());
        let is_on = {
            let props = props.clone();
            move || props.bind().get()
        };
        let halo = {
            let is_on = is_on.clone();
            move || [HALO, when(is_on(), &HALO_ON)]
        };
        let handle = {
            let (is_on, props) = (is_on.clone(), props.clone());
            move || [HANDLE, when(props.icons(), &HANDLE_WITH_ICON), when(is_on(), &HANDLE_ON), when(pressed.get(), &HANDLE_PRESSED)]
        };
        let icon = {
            let (is_on, props) = (is_on.clone(), props.clone());
            move || props.icons().then(|| {
                let (path, color) = if is_on() { (paths::CHECK, CHECKED_ICON) } else { (paths::CROSS, UNCHECKED_ICON) };
                template! { <icon path={path} stroke={2.5} style={[SWITCH_ICON, color.clone()]} /> }
            })
        };
        template! {
            <button
                role="switch" label={props.label()} checked={props.bind().get()} disabled={props.disabled()}
                style={[SWITCH, when(props.bind().get(), &SWITCH_ON), props.style()]}
                on:click={|_| { props.bind().update(|on| *on = !*on); props.on_change().call(props.bind().get()) }}
                on:pointerdown={|_| down.set(true)} on:pointerup={|_| up.set(false)} on:pointerleave={|_| leave.set(false)}
            >
                <box style={halo()}><box style={handle()}>{icon()}</box></box>
            </button>
        }
    };
}

// Sliders: a thick track that stops short of a thin handle.

/// Where the handle's middle can go: this far from the ends.
const INSET: f32 = 2.0;
const TRACK: Style = css! { position: relative; display: flex; align-items: center; width: 100%; height: 44px; };
const AREA: Style = css! {
    display: flex; flex-shrink: 0; min-width: 120px; height: 44px; cursor: pointer; border-radius: $radius;
    &:focus-visible { outline: 3px solid $secondary; outline-offset: 2px; }
};
const DISABLED: Style = css! { opacity: 0.38; cursor: default; };
const ACTIVE: Style = css! {
    height: 16px; min-width: 0; background: $primary; border-radius: 2px;
};
const INACTIVE: Style = css! { height: 16px; min-width: 0; background: $secondary-container; border-radius: 2px; };
const OUTER_LEFT: Style = css! { border-top-left-radius: 8px; border-bottom-left-radius: 8px; };
const OUTER_RIGHT: Style = css! { border-top-right-radius: 8px; border-bottom-right-radius: 8px; };
/// The handle with the gap of 6 pixels on each side of it.
const HANDLE_BOX: Style = css! {
    display: flex; justify-content: center; flex-shrink: 0; width: 16px; height: 44px; border-radius: 8px;
};
const IN_TRACK: Style = css! { position: absolute; color: $on-primary; pointer-events: none; };
const BAR: Style = css! {
    width: 4px; height: 44px; border-radius: 2px; background: $primary;
    transition: transform 150ms ease; transform: scale(1, 1);
};
const BAR_HELD: Style = css! { transform: scale(0.5, 1); };
const BUBBLE: Style = css! {
    position: absolute; display: flex; justify-content: center; align-items: center; height: 44px;
    min-width: 48px; padding: 0 12px; border-radius: 22px; background: $inverse-surface; color: $inverse-ink;
    transform: translate(-50%, 0px); font-family: $sans; font-size: $text-size; font-weight: 500; white-space: nowrap;
};
const MARKS: Style = css! {
    position: absolute; left: 0; top: 0; width: 100%; height: 44px; color: $on-secondary-container;
    accent-color: $on-primary; pointer-events: none;
};

/// A number as a value label shows it: without what the step cannot make.
fn shown(value: f32, step: f32, size: f32) -> String {
    if step >= 1.0 || (step == 0.0 && size >= 10.0) {
        format!("{value:.0}")
    } else if step >= 0.1 {
        format!("{value:.1}")
    } else {
        format!("{value:.2}")
    }
}

fn part(value: f32, min: f32, max: f32) -> f32 {
    if max == min { 0.0 } else { ((value - min) / (max - min)).clamp(0.0, 1.0) }
}

/// The stop at the far end, and one at every step where they are not too many. Those under a
/// handle are left out. A vertical track starts at the bottom.
fn marks(p: &mut Painter, stops: &[f32], handles: &[f32], filled: (f32, f32), vertical: bool) {
    let (w, h) = p.size();
    let (long, across) = if vertical { (h, w) } else { (w, h) };
    let (on_track, on_fill) = (p.foreground(), p.color(&token::on_accent));
    for &stop in stops {
        if handles.iter().any(|at| (at - stop).abs() * (long - 2.0 * INSET) < 10.0) {
            continue;
        }
        let x = (INSET + stop * (long - 2.0 * INSET)).clamp(8.0, long - 8.0);
        let color = if stop > filled.0 && stop < filled.1 { on_fill } else { on_track };
        let (x, y) = if vertical { (across / 2.0, long - x) } else { (x, across / 2.0) };
        p.rect(Rect::new(x - 2.0, y - 2.0, 4.0, 4.0), color, 2.0);
    }
}

fn stops(min: f32, max: f32, step: f32) -> Vec<f32> {
    let count = if step > 0.0 { ((max - min) / step).round() } else { 0.0 };
    if (1.0..=20.0).contains(&count) { (0..=count as u32).map(|i| i as f32 / count).collect() } else { vec![1.0] }
}

/// What the arrows and the page keys make of a value.
fn key_step(key: &str, now: f32, min: f32, max: f32, step: f32) -> Option<f32> {
    let size = max - min;
    let step = if step > 0.0 { step } else { size / 100.0 };
    Some(match key {
        "ArrowRight" | "ArrowUp" => now + step,
        "ArrowLeft" | "ArrowDown" => now - step,
        "PageUp" => now + (size / 10.0).max(step),
        "PageDown" => now - (size / 10.0).max(step),
        "Home" => min,
        "End" => max,
        _ => return None,
    })
}

fn value_at(at: Point, rail: &ElementRef, min: f32, max: f32, vertical: bool) -> Option<f32> {
    let room = rail.bounds().filter(|room| room.w > 2.0 * INSET && room.h > 2.0 * INSET)?;
    let (along, long) = if vertical { (room.bottom() - at.y, room.h) } else { (at.x - room.x, room.w) };
    Some(min + (along - INSET) / (long - 2.0 * INSET) * (max - min))
}

/// A share of the track, as `flex-grow`.
fn grow(share: f32) -> Style {
    // Zero would give back the size of the content, so a hair of it stays.
    let share = share.max(0.0001);
    css! { flex-grow: {share}; flex-shrink: 1; flex-basis: 0px; }
}

/// The measures of a slider's sizes: the track, the handle, the outer corners and the icon.
fn measures(size: ControlSize) -> (f32, f32, f32, f32) {
    match size {
        ControlSize::ExtraSmall => (16.0, 44.0, 8.0, 0.0),
        ControlSize::Small => (24.0, 44.0, 8.0, 0.0),
        ControlSize::Medium => (40.0, 52.0, 12.0, 24.0),
        ControlSize::Large => (56.0, 68.0, 16.0, 24.0),
        ControlSize::ExtraLarge => (96.0, 108.0, 28.0, 32.0),
    }
}

/// A part of the track. `first` and `last` are whether it is at an end of the whole.
fn segment(size: ControlSize, vertical: bool, share: f32, filled: bool, first: bool, last: bool) -> Style {
    let (thick, _, round, _) = measures(size);
    let (start, end) = (if first { round } else { 2.0 }, if last { round } else { 2.0 });
    let shape = if vertical {
        css! {
            width: {thick}px; min-height: 0; border-bottom-left-radius: {start}px; border-bottom-right-radius: {start}px;
            border-top-left-radius: {end}px; border-top-right-radius: {end}px;
        }
    } else {
        css! {
            height: {thick}px; min-width: 0; border-top-left-radius: {start}px; border-bottom-left-radius: {start}px;
            border-top-right-radius: {end}px; border-bottom-right-radius: {end}px;
        }
    };
    let paint = if filled {
        css! { background: $primary; }
    } else {
        css! { background: $secondary-container; }
    };
    shape.then(&paint).then(&grow(share))
}

/// The handle with the gap of 6 pixels on each side of it, and the bar in it.
fn handle(size: ControlSize, vertical: bool, held: bool) -> Template {
    let (_, tall, _, _) = measures(size);
    let around = if vertical {
        css! { width: {tall}px; height: 16px; }
    } else {
        css! { width: 16px; height: {tall}px; }
    };
    let bar = if vertical {
        css! { width: {tall}px; height: 4px; }
    } else {
        css! { width: 4px; height: {tall}px; }
    };
    let thin = match (held, vertical) {
        (false, _) => Style::NONE,
        (true, false) => BAR_HELD,
        (true, true) => css! { transform: scale(1, 0.5); },
    };
    template! { <box style={[HANDLE_BOX, around.clone()]}><box style={[BAR, bar.clone(), thin.clone()]} /></box> }
}

/// The track from its start to its end, with the handle in it at `at`, a share of the whole.
fn track_parts(size: ControlSize, vertical: bool, centered: bool, at: f32, held: bool) -> Template {
    let part = |share, filled, first, last| {
        let style = segment(size, vertical, share, filled, first, last);
        template! { <box style={style.clone()} /> }
    };
    let grip = handle(size, vertical, held);
    Template::Fragment(if !centered {
        vec![part(at, true, true, false), grip, part(1.0 - at, false, false, true)]
    } else if at < 0.5 {
        vec![part(at, false, true, false), grip, part(0.5 - at, true, false, false), part(0.5, false, false, true)]
    } else {
        vec![
            part(0.5, false, true, false),
            part(at - 0.5, true, false, false),
            grip,
            part(1.0 - at, false, false, true),
        ]
    })
}

fn slider(props: Props<SliderProps>) -> Template {
    let (size, vertical) = (props.size().unwrap_or(ControlSize::ExtraSmall), props.vertical());
    let (_, tall, _, icon_size) = measures(size);
    let rail = ElementRef::default();
    let held = Value::new(false);
    let now = {
        let props = props.clone();
        move || part(props.bind().get(), props.min(), props.max())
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
            if let Some(value) = value_at(at, &rail, props.min(), props.max(), vertical) {
                put(value);
            }
        }
    };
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
            let to = key_step(&event.key.key, props.bind().get(), props.min(), props.max(), props.step());
            if let (Some(to), false) = (to, props.disabled()) {
                event.prevent_default();
                put(to);
            }
        }
    };
    let parts = {
        let (props, now, held) = (props.clone(), now.clone(), held.clone());
        move || track_parts(size, vertical, props.centered(), now(), held.get())
    };
    let draw = {
        let (props, now) = (props.clone(), now.clone());
        move || {
            let at = now();
            let mut all = stops(props.min(), props.max(), props.step());
            let filled = if props.centered() {
                if all.len() == 1 {
                    all.push(0.0);
                }
                (at.min(0.5), at.max(0.5))
            } else {
                (0.0, at)
            };
            Draw::new(move |p| marks(p, &all, &[at], filled, vertical))
        }
    };
    let bubble = {
        let (props, now) = (props.clone(), now.clone());
        move || {
            let value = shown(props.bind().get(), props.step(), props.max() - props.min());
            let along = now() * 100.0;
            let place = if vertical {
                css! { right: {tall + 4.0}px; bottom: {along}%; transform: translate(0px, 50%); }
            } else {
                css! { bottom: {tall + 4.0}px; left: {along}%; }
            };
            template! { <box style={[BUBBLE, place.clone()]}><text decorative>{value.clone()}</text></box> }
        }
    };
    let inside = {
        let props = props.clone();
        move || {
            let place = if vertical {
                css! { bottom: 12px; left: {(tall - icon_size) / 2.0}px; }
            } else {
                css! { left: 12px; top: {(tall - icon_size) / 2.0}px; }
            };
            props.icon().filter(|_| icon_size > 0.0).map(|picture| template! {
                <icon src={picture.clone()} style={[IN_TRACK, place.clone(), css! { width: {icon_size}px; height: {icon_size}px; }]} />
            })
        }
    };
    let (area, rail_style) = if vertical {
        (
            css! { flex-direction: column; min-width: {tall}px; width: {tall}px; min-height: 160px; height: 200px; },
            css! { flex-direction: column-reverse; width: {tall}px; height: 100%; },
        )
    } else {
        (css! { height: {tall}px; }, css! { height: {tall}px; })
    };
    let release = held.clone();
    template! {
        <box
            role="slider" label={props.label()} focusable={!props.disabled()}
            range={Range { now: props.bind().get(), min: props.min(), max: props.max() }}
            style={[AREA, area.clone(), when(props.disabled(), &DISABLED), props.style()]}
            on:pointerdown={|e| press(e)} on:pointermove={|e| drag(e)} on:pointerup={|_| release.set(false)}
            on:keydown={|e| keys(e)}
        >
            <box ref={rail} style={[TRACK, rail_style.clone()]}>
                {parts()}
                <canvas style={[MARKS, css! { height: 100%; }]} draw={draw()} />
                {inside()}
                {held.get().then(&bubble)}
            </box>
        </box>
    }
}

component! {
    /// A number in a range. Its value shows beside the handle while it is held.
    Slider(SliderProps) => slider;
}

#[derive(Props)]
pub struct RangeSliderProps {
    /// The handles are called "label, from" and "label, to".
    pub label: Str,
    pub low: Value<f32>,
    pub high: Value<f32>,
    #[prop(default = 0.0)]
    pub min: f32,
    #[prop(default = 1.0)]
    pub max: f32,
    /// `0` for any value.
    #[prop(default = 0.0)]
    pub step: f32,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// Moves one end, which cannot pass the other.
fn put_end(props: &Props<RangeSliderProps>, is_high: bool, value: f32) {
    let value = stepped(value, props.min(), props.max(), props.step());
    let value = if is_high { value.max(props.low().get()) } else { value.min(props.high().get()) };
    let end = if is_high { props.high() } else { props.low() };
    if value != end.get() {
        end.set(value);
    }
}

fn end(props: Props<RangeSliderProps>, is_high: bool, held: Value<Option<bool>>, at: ElementRef) -> Template {
    let value = {
        let props = props.clone();
        move || if is_high { props.high().get() } else { props.low().get() }
    };
    let name = {
        let props = props.clone();
        move || format!("{}, {}", props.label(), if is_high { "to" } else { "from" })
    };
    let range = {
        let (props, value) = (props.clone(), value.clone());
        move || Range { now: value(), min: props.min(), max: props.max() }
    };
    let keys = {
        let (props, value) = (props.clone(), value.clone());
        move |event: &Event| {
            let to = key_step(&event.key.key, value(), props.min(), props.max(), props.step());
            if let (Some(to), false) = (to, props.disabled()) {
                event.prevent_default();
                put_end(&props, is_high, to);
            }
        }
    };
    let bar = move || [BAR, when(held.get() == Some(is_high), &BAR_HELD)];
    template! {
        <box
            ref={at} role="slider" label={name()} focusable={!props.disabled()} range={range()} style={HANDLE_BOX}
            on:keydown={|e| keys(e)}
        >
            <box style={bar()} />
        </box>
    }
}

component! {
    /// Two numbers in a range: from one to the other.
    RangeSlider(RangeSliderProps) => |props| {
        let rail = ElementRef::default();
        let held: Value<Option<bool>> = Value::new(None);
        let (low_ref, high_ref) = (ElementRef::default(), ElementRef::default());
        let low = {
            let props = props.clone();
            move || part(props.low().get(), props.min(), props.max())
        };
        let high = {
            let props = props.clone();
            move || part(props.high().get(), props.min(), props.max())
        };
        let point = {
            let (props, rail, held) = (props.clone(), rail.clone(), held.clone());
            move |at: Point| {
                if let (Some(value), Some(is_high)) = (value_at(at, &rail, props.min(), props.max(), false), held.get()) {
                    put_end(&props, is_high, value);
                }
            }
        };
        let press = {
            let (props, point, held, rail) = (props.clone(), point.clone(), held.clone(), rail.clone());
            let (low_ref, high_ref) = (low_ref.clone(), high_ref.clone());
            move |event: &Event| {
                let Some(value) = value_at(event.position, &rail, props.min(), props.max(), false) else { return };
                if props.disabled() {
                    return;
                }
                let (a, b) = (props.low().get(), props.high().get());
                let is_high = (value - b).abs() < (value - a).abs() || value > b;
                event.capture_pointer();
                held.set(Some(is_high));
                if is_high { high_ref.focus() } else { low_ref.focus() }
                point(event.position);
            }
        };
        let drag = move |event: &Event| point(event.position);
        let (first, middle, middle_too, last) = (low.clone(), low.clone(), high.clone(), high.clone());
        let draw = {
            let (props, low, high) = (props.clone(), low.clone(), high.clone());
            move || {
                let (mut all, a, b) = (stops(props.min(), props.max(), props.step()), low(), high());
                all.push(0.0);
                Draw::new(move |p| marks(p, &all, &[a, b], (a, b), false))
            }
        };
        let (from, to) = {
            let (props, held, low_ref, high_ref) = (props.clone(), held.clone(), low_ref, high_ref);
            let (a, b) = ((props.clone(), held.clone()), (props, held));
            (
                move || end(a.0.clone(), false, a.1.clone(), low_ref.clone()),
                move || end(b.0.clone(), true, b.1.clone(), high_ref.clone()),
            )
        };
        let release = held.clone();
        template! {
            <box
                role="group" label={props.label()} style={[AREA, when(props.disabled(), &DISABLED), props.style()]}
                on:pointerdown={|e| press(e)} on:pointermove={|e| drag(e)} on:pointerup={|_| release.set(None)}
            >
                <box ref={rail} style={TRACK}>
                    <box style={[INACTIVE, OUTER_LEFT, grow(first())]} />
                    {from()}
                    <box style={[ACTIVE, grow(middle_too() - middle())]} />
                    {to()}
                    <box style={[INACTIVE, OUTER_RIGHT, grow(1.0 - last())]} />
                    <canvas style={MARKS} draw={draw()} />
                </box>
            </box>
        }
    };
}

// Chips.

const CHIP: Style = css! {
    position: relative; overflow: hidden; flex-shrink: 0; height: 32px; gap: 8px; padding: 0 16px;
    border: 1px solid $outline-variant; border-radius: $radius; font-family: $sans; font-size: $text-size; font-weight: 500;
    letter-spacing: 0.1px; white-space: nowrap; color: $text-2;
    transition: color 150ms ease, background 150ms ease, padding-left 150ms ease,
        border-radius 350ms cubic-bezier(0.42, 1.67, 0.21, 0.9);
    &:hover { background: color-mix(in srgb, transparent, $text-2 8%); }
    &:focus-visible { outline: 3px solid $secondary; outline-offset: 2px; } &:disabled { opacity: 0.38; }
};
const CHIP_WITH_ICON: Style = css! { padding: 0 16px 0 8px; };
const CHIP_ON: Style = css! {
    border-color: transparent; background: $secondary-container; color: $on-secondary-container;
    &:hover { background: color-mix(in srgb, $secondary-container, $on-secondary-container 8%); }
};
const CHIP_ELEVATED: Style = css! {
    border-color: transparent; background: $surface-low; box-shadow: 0 1px 2px $shadow-strong, 0 1px 3px 1px $shadow;
    &:hover { background: color-mix(in srgb, $surface-low, $text-2 8%); }
};
const CHIP_ICON: Style = css! { width: 18px; height: 18px; flex-shrink: 0; color: $primary; };
const CHIP_ICON_ON: Style = css! { color: $on-secondary-container; };
/// The check makes its own room. Going, it takes the gap beside it along.
const CHIP_CHECK: Style = css! {
    transition: width 150ms ease, margin-right 150ms ease, opacity 150ms ease;
    @starting { width: 0; opacity: 0; } @leaving { width: 0; margin-right: -8px; opacity: 0; }
};
const CHIP_INK: Style = css! { color: $text-2; };
const CHIP_INK_ON: Style = css! { color: $on-secondary-container; };

#[derive(Props)]
pub struct ChipProps {
    pub label: Str,
    pub bind: Value<bool>,
    #[prop(default)]
    pub icon: Option<Picture>,
    #[prop(default)]
    pub elevated: bool,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

component! {
    /// A filter chip: a filter that is on or off.
    Chip(ChipProps) => |props| {
        let ripple = Ripple::new();
        let (down, up, leave, layer) = (ripple.clone(), ripple.clone(), ripple.clone(), ripple);
        let is_on = {
            let props = props.clone();
            move || props.bind().get()
        };
        let style = {
            let (props, is_on) = (props.clone(), is_on.clone());
            move || [
                CHIP, when(is_on() || props.icon().is_some(), &CHIP_WITH_ICON), when(props.elevated(), &CHIP_ELEVATED),
                when(is_on(), &CHIP_ON), props.style(),
            ]
        };
        let color = {
            let is_on = is_on.clone();
            move || if is_on() { CHIP_INK_ON } else { CHIP_INK }
        };
        let leading = {
            let (props, is_on) = (props.clone(), is_on.clone());
            move || {
                if is_on() {
                    Some(template! { <icon path={paths::CHECK} stroke={2.5} style={[CHIP_ICON, CHIP_ICON_ON, when(props.icon().is_none(), &CHIP_CHECK)]} /> })
                } else {
                    props.icon().map(|picture| template! { <icon src={picture.clone()} style={CHIP_ICON} /> })
                }
            }
        };
        template! {
            <button
                role="checkbox" label={props.label()} checked={props.bind().get()} disabled={props.disabled()}
                style={style()} on:click={|_| props.bind().update(|on| *on = !*on)}
                on:pointerdown={|e| down.press(e)} on:pointerup={|_| up.release()} on:pointerleave={|_| leave.release()}
            >
                {layer.layer(color())}
                {leading()}
                {props.label()}
            </button>
        }
    };
}

#[derive(Props)]
pub struct ActionChipProps {
    pub label: Str,
    #[prop(default)]
    pub icon: Option<Picture>,
    #[prop(default)]
    pub elevated: bool,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default)]
    pub on_click: Callback,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

const CHIP_STRONG: Style = css! { color: $ink; };

fn action_chip(props: Props<ActionChipProps>, ink: Style) -> Template {
    let ripple = Ripple::new();
    let (down, up, leave, layer) = (ripple.clone(), ripple.clone(), ripple.clone(), ripple);
    template! {
        <button
            label={props.label()} disabled={props.disabled()}
            style={[CHIP, ink.clone(), when(props.icon().is_some(), &CHIP_WITH_ICON), when(props.elevated(), &CHIP_ELEVATED), props.style()]}
            on:click={|_| props.on_click().call(())}
            on:pointerdown={|e| down.press(e)} on:pointerup={|_| up.release()} on:pointerleave={|_| leave.release()}
        >
            {layer.layer(CHIP_INK)}
            {props.icon().map(|picture| template! { <icon src={picture.clone()} style={CHIP_ICON} /> })}
            {props.label()}
        </button>
    }
}

component! {
    /// A chip that does something with what is around it.
    AssistChip(ActionChipProps) => |props| action_chip(props, CHIP_STRONG);
    /// A chip that offers a way to go on, such as a reply.
    SuggestionChip(ActionChipProps) => |props| action_chip(props, Style::NONE);
}

#[derive(Props)]
pub struct InputChipProps {
    pub label: Str,
    #[prop(default)]
    pub icon: Option<Picture>,
    #[prop(default)]
    pub selected: bool,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default)]
    pub on_click: Callback,
    /// Shows the cross, and is called for it, Delete and Backspace.
    #[prop(default)]
    pub on_remove: Callback,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

const INPUT_CHIP: Style =
    css! { display: flex; align-items: center; padding: 0; gap: 0; &:hover { background: transparent; } };
const INPUT_CHIP_MAIN: Style = css! {
    height: 30px; padding: 0 4px 0 12px; gap: 8px; border-radius: $radius;
    &:focus-visible { outline: 3px solid $secondary; }
};
const INPUT_CHIP_REMOVE: Style = css! {
    width: 26px; height: 26px; margin-right: 4px; border-radius: 13px;
    &:hover { background: color-mix(in srgb, transparent, $text-2 8%); } &:focus-visible { outline: 3px solid $secondary; }
};
const REMOVE_ICON: Style = css! { width: 18px; height: 18px; color: $text-2; };

component! {
    /// A chip for something that was entered, such as an address, with a cross to take it out.
    InputChip(InputChipProps) => |props| {
        let keys = {
            let props = props.clone();
            move |event: &Event| {
                if matches!(&*event.key.key, "Delete" | "Backspace") && !props.disabled() {
                    event.prevent_default();
                    props.on_remove().call(());
                }
            }
        };
        let ink = {
            let props = props.clone();
            move || if props.selected() { CHIP_INK_ON } else { CHIP_STRONG }
        };
        let text = {
            let ink = ink.clone();
            move || [css! { font-family: $sans; font-size: $text-size; font-weight: 500; white-space: nowrap; }, ink()]
        };
        template! {
            <box style={[CHIP, INPUT_CHIP, when(props.selected(), &CHIP_ON), props.style()]} on:keydown={|e| keys(e)}>
                <button
                    label={props.label()} checked={props.selected()} disabled={props.disabled()} style={INPUT_CHIP_MAIN}
                    on:click={|_| props.on_click().call(())}
                >
                    {props.icon().map(|picture| template! { <icon src={picture.clone()} style={CHIP_ICON} /> })}
                    <text style={text()}>{props.label()}</text>
                </button>
                {props.on_remove().is_set().then(|| template! {
                    <button
                        label={format!("Remove {}", props.label())} disabled={props.disabled()} style={INPUT_CHIP_REMOVE}
                        on:click={|_| props.on_remove().call(())}
                    >
                        <icon path={paths::CROSS} stroke={2.0} style={REMOVE_ICON} />
                    </button>
                })}
            </box>
        }
    };
}

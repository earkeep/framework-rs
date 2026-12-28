//! Sliders: horizontal with a lozenge of a knob that turns into glass while it is held, with tick
//! marks, vertical, and circular.

use std::cell::Cell;

use earkeep_framework::{
    prelude::*,
    scene::Point,
    style::Str,
    tree::{Draw, Painter, Range},
};
use earkeep_framework_kit::{ControlSize, SliderProps, parts::stepped};

use crate::{looks, theme::token};

pub struct GlassSliderLook {
    pub area: Style,
    pub disabled: Style,
    pub rail: Style,
    pub track: Style,
    pub fill: Style,
    pub tick: Style,
    pub tick_text: Style,
    pub ticks: Style,
    pub thumb: Style,
    pub thumb_held: Style,
}

/// How a slider lies, which says where the pointer's place on it is.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    Across,
    Up,
    Around,
}

/// The track and the knob of a control size of AppKit, measured on macOS 26.7.
#[derive(Clone, Copy)]
struct Measure {
    track: f32,
    knob: (f32, f32),
}

impl Measure {
    const REGULAR: Self = Self { track: 6.0, knob: (20.0, 16.0) };
    fn of(size: Option<ControlSize>) -> Self {
        match size {
            Some(ControlSize::ExtraSmall) => Self { track: 4.0, knob: (16.0, 12.0) },
            Some(ControlSize::Small) => Self { track: 4.0, knob: (18.0, 14.0) },
            Some(ControlSize::Large | ControlSize::ExtraLarge) => Self { track: 6.0, knob: (24.0, 20.0) },
            Some(ControlSize::Medium) | None => Self::REGULAR,
        }
    }
}

/// The height of a horizontal slider and the width of an upright one.
const THICK: f32 = 22.0;

/// What a slider is, whatever its props are called.
#[derive(Clone)]
struct Model {
    label: Str,
    bind: Value<f32>,
    min: f32,
    max: f32,
    step: f32,
    disabled: bool,
}

impl Model {
    fn part(&self) -> f32 {
        let size = self.max - self.min;
        if size == 0.0 { 0.0 } else { ((self.bind.get() - self.min) / size).clamp(0.0, 1.0) }
    }
    fn put(&self, value: f32) {
        let value = stepped(value, self.min, self.max, self.step);
        if !self.disabled && value != self.bind.get() {
            self.bind.set(value);
        }
    }
    fn key(&self, event: &Event) {
        let size = self.max - self.min;
        let step = if self.step > 0.0 { self.step } else { size / 100.0 };
        let now = self.bind.get();
        let to = match &*event.key.key {
            "ArrowRight" | "ArrowUp" => now + step,
            "ArrowLeft" | "ArrowDown" => now - step,
            "PageUp" => now + (size / 10.0).max(step),
            "PageDown" => now - (size / 10.0).max(step),
            "Home" => self.min,
            "End" => self.max,
            _ => return,
        };
        event.prevent_default();
        self.put(to);
    }
    fn range(&self) -> Range {
        Range { now: self.bind.get(), min: self.min, max: self.max }
    }
}

/// The pointer and the keys of a slider whose travel is `rail`.
#[derive(Clone)]
struct Hands {
    rail: ElementRef,
    held: Value<bool>,
    down: Rc<Cell<bool>>,
    way: Way,
}

impl Hands {
    fn new(way: Way) -> Self {
        Self { rail: ElementRef::default(), held: Value::new(false), down: Rc::default(), way }
    }
    fn point(&self, model: &Model, at: Point) {
        let Some(room) = self.rail.bounds().filter(|room| room.w > 0.0 && room.h > 0.0) else { return };
        let part = match self.way {
            Way::Across => (at.x - room.x) / room.w,
            Way::Up => (room.bottom() - at.y) / room.h,
            Way::Around => {
                let middle = room.center();
                // From the top, clockwise.
                let turn = (at.x - middle.x).atan2(middle.y - at.y) / std::f32::consts::TAU;
                turn.rem_euclid(1.0)
            }
        };
        model.put(model.min + part.clamp(0.0, 1.0) * (model.max - model.min));
    }
    fn press(&self, model: &Model, event: &Event) {
        if !model.disabled {
            event.capture_pointer();
            self.down.set(true);
            self.held.set(true);
            self.point(model, event.position);
        }
    }
    fn drag(&self, model: &Model, event: &Event) {
        if self.down.get() {
            self.point(model, event.position);
        }
    }
    fn release(&self) {
        self.down.set(false);
        self.held.set(false);
    }
}

fn when(on: bool, style: &Style) -> Style {
    if on { style.clone() } else { Style::NONE }
}

/// Where the filled part starts and how long it is, in percent: from the start of the track, or from
/// its middle where the value goes both ways.
fn filled(part: f32, centered: bool) -> (f32, f32) {
    let zero = if centered { 0.5 } else { 0.0 };
    (part.min(zero) * 100.0, (part - zero).abs() * 100.0)
}

/// A horizontal slider. `ticks` marks are spread over it, and it keeps to them if `model.step` says.
fn across(model: Model, shape: (Measure, bool), ticks: usize, labels: Vec<String>, style: Style) -> Template {
    let look = &looks::SLIDER;
    let (measure, centered) = shape;
    let Measure { track, knob: (w, h) } = measure;
    let (half, above) = (w / 2.0, (THICK - track) / 2.0);
    let area = css! { padding: 0 {half}px; };
    let rail_line =
        css! { left: {-half}px; right: {-half}px; top: {above}px; height: {track}px; border-radius: {track / 2.0}px; };
    let filling = css! { top: {above}px; height: {track}px; border-radius: {track / 2.0}px; };
    let knob_shape = css! {
        top: {(THICK - h) / 2.0}px; width: {w}px; height: {h}px; margin-left: {-half}px; border-radius: {h / 2.0}px;
    };
    let hands = Hands::new(Way::Across);
    let (press, drag, release, keys) = (model.clone(), model.clone(), hands.clone(), model.clone());
    let (down, moved) = (hands.clone(), hands.clone());
    let (fill, knob, range) = (model.clone(), model.clone(), model.clone());
    let marks = (0..ticks).map(|i| (i, i as f32 / (ticks.max(2) - 1) as f32 * 100.0)).collect::<Vec<_>>();
    let under = labels.into_iter().enumerate().collect::<Vec<_>>();
    let has_labels = !under.is_empty();
    let slider = move || {
        template! {
            <box
                role="slider" label={model.label.clone()} focusable={!model.disabled} range={range.range()}
                style={[look.area.clone(), area.clone(), when(model.disabled, &look.disabled)]}
                on:pointerdown={|e| down.press(&press, e)} on:pointermove={|e| moved.drag(&drag, e)}
                on:pointerup={|_| release.release()} on:keydown={|e| if !keys.disabled { keys.key(e) }}
            >
                <box ref={hands.rail.clone()} style={look.rail.clone()}>
                    <box style={[look.track.clone(), rail_line.clone()]} />
                    <box style={[look.fill.clone(), filling.clone(), {
                        let (from, long) = filled(fill.part(), centered);
                        if centered {
                            css! { left: {from}%; width: {long}%; padding: 0; border-radius: 0; }
                        } else {
                            css! { left: {-half}px; width: {long}%; padding-right: {half}px; }
                        }
                    }]} />
                    {repeat(marks.clone(), |m| m.0, |(_, at)| template! { <box style={[look.tick.clone(), css! { left: {at}%; }]} /> })}
                    <box style={[look.thumb.clone(), knob_shape.clone(), css! { left: {knob.part() * 100.0}%; }, when(hands.held.get(), &look.thumb_held)]} />
                </box>
            </box>
        }
    };
    template! {
        <box style={[css! { display: flex; flex-direction: column; min-width: 0; }, style.clone()]}>
            {slider()}
            {has_labels.then(|| template! {
                <box style={look.ticks.clone()}>
                    {repeat(under.clone(), |l| l.0, |(_, text)| template! { <text style={look.tick_text.clone()}>{text.clone()}</text> })}
                </box>
            })}
        </box>
    }
}

fn of(props: &Props<SliderProps>) -> Model {
    Model {
        label: props.label(),
        bind: props.bind(),
        min: props.min(),
        max: props.max(),
        step: props.step(),
        disabled: props.disabled(),
    }
}

fn glyph(icon: Picture) -> Template {
    template! { <icon src={icon.clone()} style={SYMBOL} /> }
}
const SYMBOL: Style = css! { width: 16px; height: 16px; flex-shrink: 0; color: $text-2; };

/// A number in a range. With `vertical` it goes up.
#[derive(Default)]
pub struct Slider;

#[view]
impl View for Slider {
    type Props = SliderProps;
    fn render(&self, props: Props<SliderProps>) -> Template {
        if props.vertical() {
            return upright(props);
        }
        let shape = (Measure::of(props.size()), props.centered());
        let bar = {
            let model = of(&props);
            move || across(model.clone(), shape, 0, Vec::new(), css! { flex: 1; })
        };
        match props.icon() {
            // Before the track, as the minimum value label of SwiftUI.
            Some(icon) => template! {
                <box style={[css! { display: flex; align-items: center; gap: 8px; min-width: 0; }, props.style()]}>
                    {glyph(icon.clone())}
                    {bar()}
                </box>
            },
            None => {
                template! { <box style={[css! { display: flex; flex-direction: column; min-width: 0; }, props.style()]}>{bar()}</box> }
            }
        }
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
    /// How many tick marks, the ends included.
    #[prop(default = 5)]
    pub ticks: usize,
    /// Texts under the ticks, or only under the ends.
    #[prop(default)]
    pub labels: Vec<String>,
    /// Only the values at ticks.
    #[prop(default = true)]
    pub snap: bool,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A slider with tick marks.
#[derive(Default)]
pub struct TickSlider;

#[view]
impl View for TickSlider {
    type Props = TickSliderProps;
    fn render(&self, props: Props<TickSliderProps>) -> Template {
        let step = if props.snap() { (props.max() - props.min()) / (props.ticks().max(2) - 1) as f32 } else { 0.0 };
        let model = Model {
            label: props.label(),
            bind: props.bind(),
            min: props.min(),
            max: props.max(),
            step,
            disabled: props.disabled(),
        };
        template! { <box style={css! { display: flex; flex-direction: column; min-width: 0; }}>
            {across(model.clone(), (Measure::REGULAR, false), props.ticks(), props.labels(), props.style())}
        </box> }
    }
}

fn upright(props: Props<SliderProps>) -> Template {
    let look = &looks::SLIDER;
    let model = of(&props);
    let hands = Hands::new(Way::Up);
    let (press, drag, release, keys) = (model.clone(), model.clone(), hands.clone(), model.clone());
    let (down, moved) = (hands.clone(), hands.clone());
    let (fill, knob, range) = (model.clone(), model.clone(), model.clone());
    let centered = props.centered();
    // The knob of a slider that goes up lies on its side.
    let Measure { track, knob: (h, w) } = Measure::of(props.size());
    let (half, beside) = (h / 2.0, (THICK - track) / 2.0);
    let line = css! { left: {beside}px; width: {track}px; border-radius: {track / 2.0}px; };
    let ends = css! { top: {-half}px; bottom: {-half}px; };
    let knob_shape = css! {
        left: {(THICK - w) / 2.0}px; width: {w}px; height: {h}px; margin-bottom: {-half}px; border-radius: {w / 2.0}px;
    };
    let slider = move || {
        template! {
            <box
                role="slider" label={model.label.clone()} focusable={!model.disabled} range={range.range()}
                style={[UPRIGHT, css! { padding: {half}px 0; }, when(model.disabled, &look.disabled)]}
                on:pointerdown={|e| down.press(&press, e)} on:pointermove={|e| moved.drag(&drag, e)}
                on:pointerup={|_| release.release()} on:keydown={|e| if !keys.disabled { keys.key(e) }}
            >
                <box ref={hands.rail.clone()} style={UP_RAIL}>
                    <box style={[UP_TRACK, line.clone(), ends.clone()]} />
                    <box style={[UP_FILL, line.clone(), {
                        let (from, long) = filled(fill.part(), centered);
                        if centered {
                            css! { bottom: {from}%; height: {long}%; border-radius: 0; }
                        } else {
                            css! { bottom: {-half}px; height: {long}%; padding-bottom: {half}px; }
                        }
                    }]} />
                    <box style={[
                        UP_THUMB, knob_shape.clone(), css! { bottom: {knob.part() * 100.0}%; },
                        when(hands.held.get(), &look.thumb_held),
                    ]} />
                </box>
            </box>
        }
    };
    template! {
        <box style={[COLUMN, props.style()]}>
            {slider()}
            {props.icon().map(glyph)}
        </box>
    }
}
const COLUMN: Style = css! { display: flex; flex-direction: column; align-items: center; gap: 8px; };
const UPRIGHT: Style = css! { display: flex; justify-content: center; width: 22px; height: 120px; };
const UP_RAIL: Style = css! { position: relative; width: 22px; height: 100%; };
const UP_TRACK: Style = css! { position: absolute; background: $well; };
const UP_FILL: Style = css! { position: absolute; background: $accent; };
const UP_THUMB: Style = css! {
    position: absolute; background: $knob; box-shadow: 0 0 0 0.5px $border, 0 1px 4px $shadow-strong;
};

/// A slider that goes up, with the smallest value at the bottom, as `Slider` with `vertical`.
#[derive(Default)]
pub struct VerticalSlider;

#[view]
impl View for VerticalSlider {
    type Props = SliderProps;
    fn render(&self, props: Props<SliderProps>) -> Template {
        upright(props)
    }
}

/// The ring with its tick-less knob at the value, clockwise from the top.
fn dial(p: &mut Painter, part: f32) {
    let (w, h) = p.size();
    let side = w.min(h);
    let (middle, radius) = (Point::new(w / 2.0, h / 2.0), side / 2.0 - 7.0);
    let at = std::f32::consts::TAU * part;
    let (x, y) = (middle.x + radius * at.sin(), middle.y - radius * at.cos());
    let knob = p.color(&token::accent);
    p.rect(earkeep_framework::scene::Rect::new(x - 4.0, y - 4.0, 8.0, 8.0), knob, 4.0);
}

/// A circular slider, for values that go around, such as an angle. The end meets the start.
#[derive(Default)]
pub struct CircularSlider;

#[view]
impl View for CircularSlider {
    type Props = SliderProps;
    fn render(&self, props: Props<SliderProps>) -> Template {
        let look = &looks::SLIDER;
        let model = of(&props);
        let hands = Hands::new(Way::Around);
        let (press, drag, release, keys) = (model.clone(), model.clone(), hands.clone(), model.clone());
        let (down, moved) = (hands.clone(), hands.clone());
        let (drawn, range) = (model.clone(), model.clone());
        template! {
            <box
                ref={hands.rail.clone()} role="slider" label={model.label.clone()} focusable={!model.disabled}
                range={range.range()} style={[DIAL, when(model.disabled, &look.disabled), props.style()]}
                on:pointerdown={|e| down.press(&press, e)} on:pointermove={|e| moved.drag(&drag, e)}
                on:pointerup={|_| release.release()} on:keydown={|e| if !keys.disabled { keys.key(e) }}
            >
                <canvas style={DIAL_CANVAS} draw={{
                    let part = drawn.part();
                    Draw::new(move |p| dial(p, part))
                }} />
            </box>
        }
    }
}
const DIAL: Style = css! {
    width: 40px; height: 40px; border-radius: 20px; background: $control;
};
const DIAL_CANVAS: Style = css! { width: 100%; height: 100%; };

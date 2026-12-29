//! Picking a date or a colour.

use std::cell::Cell;

use earkeep_framework::{
    prelude::*,
    reactive,
    scene::{Point, Rect},
    style::{Color, Str},
    tree::{Draw, Range},
};
use earkeep_framework_kit::{
    CalendarProps,
    calendar::{Date, Names},
    time::Wheel,
};

use crate::{
    looks::{CALENDAR, TIME_PICKER},
    theme::token,
};

/// CalendarView: a month to choose a day or a range of days from.
#[derive(Default)]
pub struct Calendar;

#[view]
impl View for Calendar {
    type Props = CalendarProps;
    fn render(&self, props: Props<CalendarProps>) -> Template {
        earkeep_framework_kit::calendar::calendar(props, &CALENDAR)
    }
}

#[derive(Props)]
pub struct DateProps {
    pub label: Str,
    /// `None` until one is chosen.
    pub bind: Value<Option<Date>>,
    #[prop(default = "".into())]
    pub placeholder: Str,
    #[prop(default = 1920)]
    pub first_year: i32,
    #[prop(default = 2120)]
    pub last_year: i32,
    #[prop(default = Date::today())]
    pub today: Date,
    #[prop(default)]
    pub disabled: bool,
    /// Whether the calendar or the columns are shown.
    #[prop(default)]
    pub open: Value<bool>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// CalendarDatePicker: a field that opens a calendar.
#[derive(Default)]
pub struct CalendarDatePicker;

#[view]
impl View for CalendarDatePicker {
    type Props = DateProps;
    fn render(&self, props: Props<DateProps>) -> Template {
        let (open, anchor) = (props.open(), ElementRef::default());
        let measured = Value::new(0u32);
        let month = Value::new(reactive::untracked(|| props.bind().get().unwrap_or(props.today())));
        let text = {
            let props = props.clone();
            move || match props.bind().get() {
                Some(d) => format!("{}/{}/{}", d.month, d.day, d.year),
                None if props.placeholder().is_empty() => "Pick a date".to_owned(),
                None => props.placeholder().to_string(),
            }
        };
        let flyout = {
            let (props, open, anchor, month) = (props.clone(), open.clone(), anchor.clone(), month.clone());
            move || {
                let at = anchor.bounds().unwrap_or_default();
                let window = anchor.window().unwrap_or_default();
                let left = at.x.min(window.0 - 304.0).max(8.0);
                // Under the field, or over it when there is more room there.
                let place = if at.bottom() + 340.0 > window.1 && at.y > window.1 - at.bottom() {
                    css! { position: absolute; left: {left}px; bottom: {window.1 - at.y + 4.0}px; }
                } else {
                    css! { position: absolute; left: {left}px; top: {at.bottom() + 4.0}px; }
                };
                let (props, open, month, shut) = (props.clone(), open.clone(), month.clone(), open.clone());
                template! {
                    <layer modal label={props.label()} on:dismiss={|_| shut.set(false)}>
                        <box style={[SHADOWED, place.clone()]}>
                            <Calendar
                                label={props.label()} month={month.clone()} selected={props.bind()} today={props.today()} autofocus
                                on:select={|_| open.set(false)}
                            />
                        </box>
                    </layer>
                }
            }
        };
        let name = {
            let (props, text) = (props.clone(), text.clone());
            move || format!("{}, {}", props.label(), text())
        };
        let shown = text;
        let chosen = props.clone();
        template! {
            <box style={[COLUMN, props.style()]}>
                <text decorative style={LABEL}>{props.label()}</text>
                <button
                    ref={anchor} label={name()} disabled={props.disabled()} style={FIELD}
                    on:click={|_| {
                        month.set(props.bind().get().unwrap_or(props.today()));
                        open.set(true);
                    }}
                    on:resize={|_| measured.update(|n| *n += 1)}
                >
                    <text style={[LABEL, if chosen.bind().get().is_none() { DIM } else { Style::NONE }]}>{shown()}</text>
                    <icon path="M4 6h16v14H4zM4 10h16M8 3v4M16 3v4" stroke={1.4} style={GLYPH} />
                </button>
                {{
                    measured.get();
                    open.get().then(&flyout)
                }}
            </box>
        }
    }
}
const COLUMN: Style = css! { display: flex; flex-direction: column; gap: 8px; min-width: 0; };
const LABEL: Style = css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; };
const DIM: Style = css! { color: $text-2; };
const FIELD: Style = css! {
    justify-content: space-between; gap: 12px; min-width: 130px; height: $control-height; padding: 0 11px;
    border: 1px solid $control-edge; border-bottom-color: $control-edge-low; border-radius: $radius; background: $control;
    cursor: default; &:hover { background: $control-hover; } &:active { background: $control-press; }
    &:disabled { opacity: 0.4; }
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 1px; box-shadow: 0 0 0 1px $focus-inner; }
};
const GLYPH: Style = css! { width: 14px; height: 14px; color: $text-2; };
const SHADOWED: Style = css! {
    border-radius: $radius-panel; background: $flyout; box-shadow: 0 8px 16px $shadow;
    transition: opacity 83ms linear; @starting { opacity: 0; } @leaving { opacity: 0; }
};

/// DatePicker: month, day and year, each a column to scroll through.
#[derive(Default)]
pub struct DatePicker;

#[view]
impl View for DatePicker {
    type Props = DateProps;
    fn render(&self, props: Props<DateProps>) -> Template {
        let (open, anchor) = (props.open(), ElementRef::default());
        let measured = Value::new(0u32);
        let parts = {
            let props = props.clone();
            move || match props.bind().get() {
                Some(d) => [Names::default().month(d).to_owned(), d.day.to_string(), d.year.to_string()],
                None => ["month", "day", "year"].map(str::to_owned),
            }
        };
        let name = {
            let props = props.clone();
            move || match props.bind().get() {
                Some(d) => format!("{}, {} {} {}", props.label(), Names::default().month(d), d.day, d.year),
                None => format!("{}, not set", props.label()),
            }
        };
        let flyout = {
            let (props, open, anchor) = (props.clone(), open.clone(), anchor.clone());
            move || date_flyout(&props, &open, &anchor)
        };
        let shown = {
            let parts = parts.clone();
            move || parts().into_iter().enumerate().collect::<Vec<_>>()
        };
        let dimmed = props.clone();
        template! {
            <box style={[COLUMN, props.style()]}>
                <text decorative style={LABEL}>{props.label()}</text>
                <button ref={anchor} label={name()} disabled={props.disabled()} style={TRIPLE} on:click={|_| open.set(true)}
                    on:resize={|_| measured.update(|n| *n += 1)}
                >
                    {repeat(shown(), |p| p.clone(), move |(i, part)| {
                        let dimmed = dimmed.clone();
                        template! {
                            {(i > 0).then(|| template! { <box style={DIVIDER} /> })}
                            <box style={if i == 0 { WIDE_PART } else { PART }}>
                                <text style={[LABEL, if dimmed.bind().get().is_none() { DIM } else { Style::NONE }]}>{part.clone()}</text>
                            </box>
                        }
                    })}
                </button>
                {{
                    measured.get();
                    open.get().then(&flyout)
                }}
            </box>
        }
    }
}
const TRIPLE: Style = css! {
    display: flex; min-width: 296px; height: $control-height; border: 1px solid $control-edge;
    border-bottom-color: $control-edge-low; border-radius: $radius; background: $control; cursor: default;
    &:hover { background: $control-hover; } &:active { background: $control-press; } &:disabled { opacity: 0.4; }
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 1px; box-shadow: 0 0 0 1px $focus-inner; }
};
const PART: Style = css! { display: flex; flex: 1; justify-content: center; align-items: center; };
const WIDE_PART: Style = css! { display: flex; flex: 1.6; justify-content: center; align-items: center; };
const DIVIDER: Style = css! { width: 1px; align-self: stretch; background: $divider; };

fn date_flyout(props: &Props<DateProps>, open: &Value<bool>, anchor: &ElementRef) -> Template {
    let look = &TIME_PICKER;
    let now = props.bind().get().unwrap_or(props.today());
    let (first, last) = (props.first_year(), props.last_year().max(props.first_year()));
    let month = Value::new(usize::from(now.month) - 1);
    let day = Value::new(usize::from(now.day) - 1);
    let year = Value::new((now.year.clamp(first, last) - first) as usize);
    let months: Vec<String> = Names::default().months.map(str::to_owned).to_vec();
    let years: Vec<String> = (first..=last).map(|y| y.to_string()).collect();
    // As many days as the month and year in the columns have.
    let days = {
        let (month, year) = (month.clone(), year.clone());
        move || {
            let length = Date::new(first + year.get() as i32, month.get() as u8 + 1, 1).month_length();
            (1..=length).map(|d| d.to_string()).collect::<Vec<_>>()
        }
    };
    let accept = {
        let (props, open, month, day, year) = (props.clone(), open.clone(), month.clone(), day.clone(), year.clone());
        move || {
            props.bind().set(Some(Date::new(first + year.get() as i32, month.get() as u8 + 1, day.get() as u8 + 1)));
            open.set(false);
        }
    };
    let keys = {
        let accept = accept.clone();
        move |event: &Event| {
            if &*event.key.key == "Enter" {
                event.prevent_default();
                accept();
            }
        }
    };
    let at = anchor.bounds().unwrap_or_default();
    let window = anchor.window().unwrap_or_default();
    let left = at.x.min(window.0 - 296.0 - 8.0).max(8.0);
    let top = (at.center().y - look.middle).min(window.1 - look.middle * 2.0 - 8.0).max(8.0);
    let place = css! { position: absolute; left: {left}px; top: {top}px; width: 296px; };
    let (label, shut, dismiss) = (props.label(), open.clone(), open.clone());
    template! {
        <layer modal label={label.clone()} on:dismiss={|_| shut.set(false)}>
            <box style={[look.flyout.clone(), place.clone()]} on:keydown={|e| keys(e)} on:click={|e| e.stop()}>
                <box style={look.columns.clone()}>
                    <Wheel label="Month" items={months.clone()} at={month.clone()} looping autofocus look={&look.wheel} />
                    <box style={look.divider.clone()} />
                    <Wheel label="Day" items={days()} at={day.clone()} looping look={&look.wheel} />
                    <box style={look.divider.clone()} />
                    <Wheel label="Year" items={years.clone()} at={year.clone()} look={&look.wheel} />
                </box>
                <box style={look.actions.clone()}>
                    <button label="Accept" style={look.action.clone()} on:click={|_| accept()}>
                        <icon path="M5 12.5l4.5 4.5L19 7.5" stroke={1.6} style={look.icon.clone()} />
                    </button>
                    <button label="Dismiss" style={look.action.clone()} on:click={|_| dismiss.set(false)}>
                        <icon path="M6 6l12 12M18 6L6 18" stroke={1.6} style={look.icon.clone()} />
                    </button>
                </box>
            </box>
        </layer>
    }
}

/// Hue from 0 to 360, saturation and value from 0 to 1.
pub fn to_hsv(c: Color) -> (f32, f32, f32) {
    let [r, g, b] = [c.r, c.g, c.b].map(|v| f32::from(v) / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let span = max - min;
    let hue = if span == 0.0 {
        0.0
    } else if max == r {
        60.0 * ((g - b) / span).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / span + 2.0)
    } else {
        60.0 * ((r - g) / span + 4.0)
    };
    (hue, if max == 0.0 { 0.0 } else { span / max }, max)
}

pub fn from_hsv(hue: f32, saturation: f32, value: f32) -> Color {
    let channel = |n: f32| {
        let k = (n + hue / 60.0).rem_euclid(6.0);
        ((value - value * saturation * k.min(4.0 - k).clamp(0.0, 1.0)) * 255.0).round() as u8
    };
    Color { r: channel(5.0), g: channel(3.0), b: channel(1.0), a: 255 }
}

/// `#1a2b3c` or `1A2B3C`.
pub fn from_hex(text: &str) -> Option<Color> {
    let digits = text.trim().trim_start_matches('#');
    let all = digits.len() == 6 && digits.chars().all(|c| c.is_ascii_hexdigit());
    all.then(|| u32::from_str_radix(digits, 16).ok()).flatten().map(|rgb| Color::hex((rgb << 8) | 0xff))
}

fn hex(c: Color) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)
}

#[derive(Props)]
pub struct ColorPickerProps {
    pub label: Str,
    pub bind: Value<Color>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// ColorPicker: a spectrum of hue and saturation, a slider of brightness and the number of the colour.
#[derive(Default)]
pub struct ColorPicker;

/// The size of the spectrum.
const SIDE: f32 = 256.0;

#[view]
impl View for ColorPicker {
    type Props = ColorPickerProps;
    fn render(&self, props: Props<ColorPickerProps>) -> Template {
        // Kept apart from the colour: grey has no hue and black no saturation to come back to.
        let held: Value<Option<(f32, f32, f32)>> = Value::new(None);
        let hsv = {
            let (props, held) = (props.clone(), held.clone());
            move || {
                let color = props.bind().get();
                held.get().filter(|(h, s, v)| from_hsv(*h, *s, *v) == color).unwrap_or_else(|| to_hsv(color))
            }
        };
        let put = {
            let (props, held) = (props.clone(), held.clone());
            move |h: f32, s: f32, v: f32| {
                let next = (h.clamp(0.0, 359.9), s.clamp(0.0, 1.0), v.clamp(0.0, 1.0));
                held.set(Some(next));
                props.bind().set(from_hsv(next.0, next.1, next.2));
            }
        };
        let (square, bar) = (ElementRef::default(), ElementRef::default());
        let holding: Rc<Cell<bool>> = Rc::default();
        let pick = {
            let (hsv, put, square) = (hsv.clone(), put.clone(), square.clone());
            move |p: Point| {
                if let Some(r) = square.bounds() {
                    let (_, _, v) = hsv();
                    put((p.x - r.x) / r.w * 360.0, 1.0 - (p.y - r.y) / r.h, v);
                }
            }
        };
        let dim = {
            let (hsv, put, bar) = (hsv.clone(), put.clone(), bar.clone());
            move |p: Point| {
                if let Some(r) = bar.bounds() {
                    let (h, s, _) = hsv();
                    put(h, s, (p.x - r.x) / r.w);
                }
            }
        };
        let keys = {
            let (hsv, put) = (hsv.clone(), put.clone());
            move |event: &Event| {
                let (h, s, v) = hsv();
                match &*event.key.key {
                    "ArrowLeft" => put(h - 4.0, s, v),
                    "ArrowRight" => put(h + 4.0, s, v),
                    "ArrowUp" => put(h, s + 0.04, v),
                    "ArrowDown" => put(h, s - 0.04, v),
                    _ => return,
                }
                event.prevent_default();
            }
        };
        let bar_keys = {
            let (hsv, put) = (hsv.clone(), put.clone());
            move |event: &Event| {
                let (h, s, v) = hsv();
                match &*event.key.key {
                    "ArrowLeft" | "ArrowDown" => put(h, s, v - 0.02),
                    "ArrowRight" | "ArrowUp" => put(h, s, v + 0.02),
                    "Home" => put(h, s, 0.0),
                    "End" => put(h, s, 1.0),
                    _ => return,
                }
                event.prevent_default();
            }
        };
        // Hue across, then white coming up from below, then black over it all for the brightness:
        // together that is HSV, without steps.
        let shade = {
            let hsv = hsv.clone();
            move || {
                let black = Color::BLACK.fade(1.0 - hsv().2);
                css! { background: {black}; }
            }
        };
        let ramp = {
            let hsv = hsv.clone();
            move || {
                let (h, s, _) = hsv();
                let full = from_hsv(h, s, 1.0);
                Draw::new(move |p| {
                    let (w, height) = p.size();
                    const STEPS: u32 = 64;
                    let step = w / STEPS as f32;
                    for i in 0..STEPS {
                        let color = Color::BLACK.mix(full, i as f32 / (STEPS - 1) as f32);
                        p.rect(Rect::new(i as f32 * step, 0.0, step + 0.5, height), color, 0.0);
                    }
                })
            }
        };
        let dot = {
            let hsv = hsv.clone();
            move || {
                let (h, s, _) = hsv();
                let (x, y) = (h / 360.0 * SIDE, (1.0 - s) * SIDE);
                css! { left: {x - 8.0}px; top: {y - 8.0}px; }
            }
        };
        let knob = {
            let hsv = hsv.clone();
            move || css! { left: {hsv().2 * (SIDE - 16.0)}px; }
        };
        let draft: Value<Option<String>> = Value::new(None);
        let written = {
            let (props, draft) = (props.clone(), draft.clone());
            move || draft.get().unwrap_or_else(|| hex(props.bind().get()))
        };
        let commit = {
            let (props, draft) = (props.clone(), draft.clone());
            move || {
                if let Some(color) = draft.get().as_deref().and_then(from_hex) {
                    props.bind().set(color);
                }
                draft.set(None);
            }
        };
        let (place_name, bright_name) = (hsv.clone(), hsv.clone());
        let (ranged, bright_range) = (hsv.clone(), hsv);
        let (held_square, held_bar) = (holding.clone(), holding.clone());
        let (square_up, bar_up) = (holding.clone(), holding);
        let (pick_move, dim_move) = (pick.clone(), dim.clone());
        let (down_square, down_bar) = (held_square.clone(), held_bar.clone());
        let (typed, left, entered) = (draft, commit.clone(), commit);
        let swatch = props.clone();
        template! {
            <box role="group" label={props.label()} style={[PICKER, props.style()]}>
                <box style={ROW}>
                    <box
                        ref={square} role="slider" focusable
                        label={format!("Hue and saturation, hue {:.0}, saturation {:.0}%", place_name().0, place_name().1 * 100.0)}
                        range={Range { now: ranged().0, min: 0.0, max: 360.0 }} style={SPECTRUM} on:keydown={|e| keys(e)}
                        on:pointerdown={|e| {
                            e.capture_pointer();
                            down_square.set(true);
                            pick(e.position);
                        }}
                        on:pointermove={|e| {
                            if held_square.get() {
                                pick_move(e.position);
                            }
                        }}
                        on:pointerup={|_| square_up.set(false)}
                    >
                        <box style={[HALF_HUES, FIRST_HUES]} />
                        <box style={[HALF_HUES, LAST_HUES]} />
                        <box style={[LAYER, WHITES]} />
                        <box style={[LAYER, shade()]} />
                        <box style={[DOT, dot()]} />
                    </box>
                    <box role="img" label={format!("Chosen colour {}", hex(swatch.bind().get()))} style={[
                        SWATCH, css! { background: {swatch.bind().get()}; }
                    ]} />
                </box>
                <box
                    ref={bar} role="slider" focusable label={format!("Brightness, {:.0}%", bright_name().2 * 100.0)}
                    range={Range { now: bright_range().2 * 100.0, min: 0.0, max: 100.0 }} style={BRIGHTNESS}
                    on:keydown={|e| bar_keys(e)}
                    on:pointerdown={|e| {
                        e.capture_pointer();
                        down_bar.set(true);
                        dim(e.position);
                    }}
                    on:pointermove={|e| {
                        if held_bar.get() {
                            dim_move(e.position);
                        }
                    }}
                    on:pointerup={|_| bar_up.set(false)}
                >
                    <canvas style={RAMP} draw={ramp()} />
                    <box style={[KNOB, knob()]} />
                </box>
                <input
                    label="Hex" value={written()} autocorrect={false} style={HEX} on:input={|e| typed.set(Some(e.value()))}
                    on:blur={|_| left()} on:change={|_| entered()}
                />
            </box>
        }
    }
}
const PICKER: Style = css! { display: flex; flex-direction: column; align-items: flex-start; gap: 12px; };
const ROW: Style = css! { display: flex; gap: 12px; };
const SPECTRUM: Style = css! {
    display: block; position: relative; width: 256px; height: 256px; border-radius: $radius;
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 2px; }
};
const LAYER: Style = css! { position: absolute; left: 0; top: 0; right: 0; bottom: 0; border-radius: $radius; };
// A gradient takes four colours at most, so the six of the hue are two halves.
const HALF_HUES: Style = css! { position: absolute; top: 0; bottom: 0; width: 50%; };
const FIRST_HUES: Style = css! {
    left: 0; border-top-left-radius: $radius; border-bottom-left-radius: $radius;
    background: linear-gradient(90deg, #ff0000 0%, #ffff00 33.333%, #00ff00 66.667%, #00ffff 100%);
};
const LAST_HUES: Style = css! {
    right: 0; border-top-right-radius: $radius; border-bottom-right-radius: $radius;
    background: linear-gradient(90deg, #00ffff 0%, #0000ff 33.333%, #ff00ff 66.667%, #ff0000 100%);
};
const WHITES: Style = css! { background: linear-gradient(180deg, #ffffff00 0%, #ffffff 100%); };
const DOT: Style = css! { position: absolute; width: 16px; height: 16px; border: 2px solid $knob; border-radius: 8px; box-shadow: 0 0 0 1px $focus-outer; };
const SWATCH: Style = css! { width: 44px; height: 256px; border: 1px solid $card-edge; border-radius: $radius; };
const BRIGHTNESS: Style = css! {
    display: block; position: relative; width: 256px; height: 16px; border-radius: 8px;
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 2px; }
};
const RAMP: Style = css! { width: 100%; height: 12px; margin-top: 2px; };
const KNOB: Style = css! { position: absolute; top: 0; width: 16px; height: 16px; border: 4px solid $knob; border-radius: 8px; box-shadow: 0 0 0 1px $control-edge-low; };
const HEX: Style = css! {
    width: 120px; height: $control-height; padding: 0 10px; border: 1px solid $control-edge; border-bottom-color: $strong-edge;
    border-radius: $radius; background: $control; font-family: $sans; font-size: $text-size; color: $ink;
    &:focus { border-bottom: 2px solid $accent; background: $control-input; outline: 0px solid $accent; }
};

#[derive(Props)]
pub struct ColorButtonProps {
    pub label: Str,
    pub bind: Value<Color>,
    #[prop(default)]
    pub open: Value<bool>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A button with a swatch of the colour that opens a [`ColorPicker`] in a flyout.
#[derive(Default)]
pub struct ColorPickerButton;

#[view]
impl View for ColorPickerButton {
    type Props = ColorButtonProps;
    fn render(&self, props: Props<ColorButtonProps>) -> Template {
        let (open, anchor) = (props.open(), ElementRef::default());
        let measured = Value::new(0u32);
        let flyout = {
            let (props, open, anchor) = (props.clone(), open.clone(), anchor.clone());
            move || {
                let at = anchor.bounds().unwrap_or_default();
                let window = anchor.window().unwrap_or_default();
                let left = at.x.min(window.0 - 370.0).max(8.0);
                let top = (at.bottom() + 4.0).min(window.1 - 370.0).max(8.0);
                let place = css! { position: absolute; left: {left}px; top: {top}px; };
                let (props, shut) = (props.clone(), open.clone());
                template! {
                    <layer modal label={props.label()} on:dismiss={|_| shut.set(false)}>
                        <box style={[FLYOUT_PICKER, place.clone()]} on:click={|e| e.stop()}>
                            <ColorPicker label={props.label()} bind={props.bind()} />
                        </box>
                    </layer>
                }
            }
        };
        let swatch = props.clone();
        template! {
            <box style={[HOLDER, props.style()]}>
                <button
                    ref={anchor} label={format!("{}, {}", props.label(), hex(props.bind().get()))} style={[FIELD, HUGGED]}
                    on:click={|_| open.set(true)} on:resize={|_| measured.update(|n| *n += 1)}
                >
                    <box style={[CHIP, css! { background: {swatch.bind().get()}; }]} />
                    <text style={LABEL}>{props.label()}</text>
                </button>
                {{
                    measured.get();
                    open.get().then(&flyout)
                }}
            </box>
        }
    }
}
const HOLDER: Style = css! { display: flex; flex-direction: column; align-items: flex-start; };
const HUGGED: Style = css! { align-self: flex-start; gap: 8px; justify-content: flex-start; };
const CHIP: Style = css! { width: 16px; height: 16px; border: 1px solid $card-edge; border-radius: $radius; };
const FLYOUT_PICKER: Style = css! {
    padding: 16px; border: 1px solid $flyout-edge; border-radius: $radius-panel; box-shadow: 0 8px 16px $shadow;
    transition: opacity 83ms linear; @starting { opacity: 0; } @leaving { opacity: 0; }
    background: $acrylic; backdrop-filter: blur(30px) saturate(125%);
    @media (prefers-reduced-transparency: reduce) { backdrop-filter: none; background: $flyout; }
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_go_to_hsv_and_back() {
        for rgba in [0x000000ff, 0xffffffff, 0x005fb8ff, 0xc42b1cff, 0x0f7b0fff, 0x808080ff] {
            let color = Color::hex(rgba);
            let (h, s, v) = to_hsv(color);
            assert_eq!(from_hsv(h, s, v), color, "{rgba:08x}");
        }
        assert_eq!(from_hex("#005FB8"), Some(Color::hex(0x005fb8ff)));
        assert_eq!(from_hex("5fb8"), None);
    }
}

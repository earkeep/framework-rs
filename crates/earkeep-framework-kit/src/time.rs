//! A time of day: typed into segments, or picked from columns.
//!
//! - [`time_field`]: hours, minutes and AM or PM, each its own segment. Arrows change a segment and
//!   go to the next, digits type it.
//! - [`time_picker`]: a button that opens columns to scroll through, with accept and dismiss.
//! - [`Wheel`]: one such column, also for dates or anything else.

use std::cell::{Cell, RefCell};

use earkeep_framework::{lifecycle::clock, prelude::*, reactive, style::Str, tree::Range};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time {
    /// From 0 to 23.
    pub hour: u8,
    pub minute: u8,
}

impl Time {
    pub fn new(hour: u8, minute: u8) -> Self {
        Self { hour: hour % 24, minute: minute % 60 }
    }

    /// `14:05`, `2:05 pm`, `1405`, `7`.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim().to_lowercase().replace('.', "");
        let (digits, is_pm) = match text.strip_suffix("am") {
            Some(rest) => (rest.trim_end(), Some(false)),
            None => match text.strip_suffix("pm") {
                Some(rest) => (rest.trim_end(), Some(true)),
                None => (&*text, None),
            },
        };
        if !digits.chars().all(|c| c.is_ascii_digit() || matches!(c, ':' | ' ')) {
            return None;
        }
        let (hour, minute) = match digits.split_once([':', ' ']) {
            Some(parts) => parts,
            None if digits.len() > 2 => digits.split_at(digits.len() - 2),
            None => (digits, "0"),
        };
        let (mut hour, minute) = (hour.parse::<u8>().ok()?, minute.trim().parse::<u8>().ok()?);
        if let Some(is_pm) = is_pm {
            if !(1..=12).contains(&hour) {
                return None;
            }
            hour = hour % 12 + if is_pm { 12 } else { 0 };
        }
        (hour < 24 && minute < 60).then_some(Self { hour, minute })
    }

    pub fn is_pm(self) -> bool {
        self.hour >= 12
    }

    /// The hour as a clock with AM and PM shows it.
    pub fn hour_of_12(self) -> u8 {
        match self.hour % 12 {
            0 => 12,
            hour => hour,
        }
    }

    /// `14:05`, or `2:05 PM`.
    pub fn format(self, is_24h: bool) -> String {
        if is_24h {
            format!("{:02}:{:02}", self.hour, self.minute)
        } else {
            format!("{}:{:02} {}", self.hour_of_12(), self.minute, if self.is_pm() { "PM" } else { "AM" })
        }
    }
}

#[derive(Props)]
pub struct TimeProps {
    pub label: Str,
    /// `None` until one is chosen.
    pub bind: Value<Option<Time>>,
    /// A clock of 24 hours, or one with AM and PM.
    #[prop(default)]
    pub is_24h: bool,
    /// Minutes go in steps of this.
    #[prop(default = 1)]
    pub minute_step: u8,
    /// Whether the columns of a picker are shown.
    #[prop(default)]
    pub open: Value<bool>,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

pub struct TimeFieldLook {
    pub column: Style,
    pub label: Style,
    pub field: Style,
    pub disabled: Style,
    pub segment: Style,
    pub text: Style,
    pub placeholder: Style,
    /// Between hours and minutes.
    pub separator: Style,
}

/// A column to scroll through.
pub struct WheelLook {
    pub column: Style,
    pub item: Style,
    /// The one in the middle.
    pub item_on: Style,
    pub text: Style,
    pub text_on: Style,
    /// How many items are shown, an odd number.
    pub visible: usize,
}

pub struct TimeLook {
    pub column: Style,
    pub label: Style,
    pub button: Style,
    /// A part of the time in the button.
    pub part: Style,
    pub text: Style,
    pub placeholder: Style,
    /// Between the parts.
    pub divider: Style,
    /// Behind the columns.
    pub backdrop: Style,
    pub flyout: Style,
    pub columns: Style,
    pub wheel: WheelLook,
    pub actions: Style,
    pub action: Style,
    pub icon: Style,
    /// From the top of the flyout to the middle of its columns, for where it opens: over the button.
    pub middle: f32,
    pub width: f32,
}

#[derive(Props)]
pub struct WheelProps {
    pub label: Str,
    pub items: Vec<String>,
    /// Which of the items is in the middle.
    pub at: Value<usize>,
    /// Whether the last is followed by the first.
    #[prop(default)]
    pub looping: bool,
    #[prop(default)]
    pub autofocus: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
    pub look: &'static WheelLook,
}

/// One column that scrolls through items, by the wheel of the mouse, the arrows or a click.
#[derive(Default)]
pub struct Wheel;

#[view]
impl View for Wheel {
    type Props = WheelProps;
    fn render(&self, props: Props<WheelProps>) -> Template {
        wheel(props)
    }
}

/// Where `by` steps from `now` go among `count`.
fn turn(now: usize, by: i32, count: usize, looping: bool) -> usize {
    let (now, count) = (now as i32, count.max(1) as i32);
    let to = now + by;
    (if looping { to.rem_euclid(count) } else { to.clamp(0, count - 1) }) as usize
}

fn wheel(props: Props<WheelProps>) -> Template {
    let look = props.look();
    let move_by = {
        let props = props.clone();
        move |by: i32| {
            let to = turn(props.at().get(), by, props.items().len(), props.looping());
            props.at().set(to);
        }
    };
    let keys = {
        let (props, move_by) = (props.clone(), move_by.clone());
        move |event: &Event| {
            let page = look.visible as i32 - 1;
            match &*event.key.key {
                "ArrowUp" => move_by(-1),
                "ArrowDown" => move_by(1),
                "PageUp" => move_by(-page),
                "PageDown" => move_by(page),
                "Home" => props.at().set(0),
                "End" => props.at().set(props.items().len().saturating_sub(1)),
                _ => return,
            }
            event.prevent_default();
        }
    };
    // What the wheel of the mouse has turned and not yet used.
    let turned = Cell::new(0.0f32);
    let scroll = {
        let move_by = move_by.clone();
        move |event: &Event| {
            event.prevent_default();
            let all = turned.get() + event.delta.y;
            let steps = (all / 40.0) as i32;
            turned.set(all - steps as f32 * 40.0);
            if steps != 0 {
                move_by(steps);
            }
        }
    };
    let half = (look.visible / 2) as i32;
    let slots = move || (-half..=half).collect::<Vec<_>>();
    let item = {
        let (props, move_by) = (props.clone(), move_by.clone());
        move |off: i32| {
            let text = {
                let props = props.clone();
                move || {
                    let (items, now) = (props.items(), props.at().get() as i32 + off);
                    let count = items.len() as i32;
                    let at = if props.looping() && count > 0 { now.rem_euclid(count) } else { now };
                    usize::try_from(at).ok().and_then(|i| items.get(i).cloned()).unwrap_or_default()
                }
            };
            let move_by = move_by.clone();
            let style =
                if off == 0 { [look.item.clone(), look.item_on.clone()] } else { [look.item.clone(), Style::NONE] };
            let text_style = if off == 0 { look.text_on.clone() } else { Style::NONE };
            let (named, empty, shown) = (text.clone(), text.clone(), text);
            template! {
                <button
                    role="option" focusable={false} label={named()} checked={off == 0} style={style.clone()}
                    disabled={empty().is_empty()} on:click={|_| move_by(off)}
                >
                    <text style={[look.text.clone(), text_style.clone()]}>{shown()}</text>
                </button>
            }
        }
    };
    let name = {
        let props = props.clone();
        move || format!("{}, {}", props.label(), props.items().get(props.at().get()).cloned().unwrap_or_default())
    };
    template! {
        <box
            role="listbox" label={name()} focusable autofocus={props.autofocus()} style={[look.column.clone(), props.style()]}
            on:keydown={|e| keys(e)} on:wheel={|e| scroll(e)}
        >
            {repeat(slots(), |off| *off, item.clone())}
        </box>
    }
}

/// The numbers a segment or a column goes through.
fn minutes(step: u8) -> Vec<u8> {
    (0..60).step_by(usize::from(step.clamp(1, 59))).collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Segment {
    Hour,
    Minute,
    Period,
}

/// The next value of a segment, around its ends.
fn nudge(time: Option<Time>, segment: Segment, by: i32, minute_step: u8) -> Time {
    let Some(time) = time else { return Time::default() };
    match segment {
        Segment::Hour => Time { hour: (i32::from(time.hour) + by).rem_euclid(24) as u8, ..time },
        Segment::Minute => {
            let all = minutes(minute_step);
            let at = all.partition_point(|m| *m < time.minute) as i32;
            // From between two steps, the first move goes onto one.
            let by = if all.get(at as usize) != Some(&time.minute) && by > 0 { by - 1 } else { by };
            Time { minute: all[(at + by).rem_euclid(all.len() as i32) as usize], ..time }
        }
        Segment::Period => Time { hour: (time.hour + 12) % 24, ..time },
    }
}

/// How long digits belong to the same number.
const TYPING: Duration = Duration::from_millis(1500);

pub fn time_field(props: Props<TimeProps>, look: &'static TimeFieldLook) -> Template {
    let refs: [ElementRef; 3] = Default::default();
    // The first digit of two, and when it came.
    let typed: Rc<RefCell<Option<(Segment, u8, Duration)>>> = Rc::default();
    let segment = {
        let (props, refs) = (props.clone(), refs.clone());
        move |segment: Segment| {
            let (props, refs, typed) = (props.clone(), refs.clone(), typed.clone());
            let at = segment as usize;
            let shown = {
                let props = props.clone();
                move || match (segment, props.bind().get()) {
                    (Segment::Period, time) => if time.is_some_and(Time::is_pm) { "PM" } else { "AM" }.to_owned(),
                    (_, None) => "--".to_owned(),
                    (Segment::Hour, Some(t)) if props.is_24h() => format!("{:02}", t.hour),
                    (Segment::Hour, Some(t)) => t.hour_of_12().to_string(),
                    (Segment::Minute, Some(t)) => format!("{:02}", t.minute),
                }
            };
            let name = {
                let (props, shown) = (props.clone(), shown.clone());
                move || {
                    let what = match segment {
                        Segment::Hour => "hour",
                        Segment::Minute => "minute",
                        Segment::Period => "AM or PM",
                    };
                    format!("{}, {what}, {}", props.label(), shown())
                }
            };
            let range = {
                let props = props.clone();
                move || {
                    let time = props.bind().get().unwrap_or_default();
                    let (now, max) = match segment {
                        Segment::Hour => (time.hour, 23u8),
                        Segment::Minute => (time.minute, 59),
                        Segment::Period => (u8::from(time.is_pm()), 1),
                    };
                    Range { now: now.into(), min: 0.0, max: max.into() }
                }
            };
            let keys = {
                let (props, refs) = (props.clone(), refs.clone());
                move |event: &Event| {
                    let last = if props.is_24h() { 1 } else { 2 };
                    let set = |time| props.bind().set(Some(time));
                    let now = props.bind().get();
                    match &*event.key.key {
                        "ArrowUp" => set(nudge(now, segment, 1, props.minute_step())),
                        "ArrowDown" => set(nudge(now, segment, -1, props.minute_step())),
                        "ArrowLeft" => refs[at.saturating_sub(1)].focus(),
                        "ArrowRight" => refs[(at + 1).min(last)].focus(),
                        "Backspace" | "Delete" => props.bind().set(None),
                        key @ ("a" | "A" | "p" | "P") if segment == Segment::Period => {
                            let time = now.unwrap_or_default();
                            let hour = time.hour % 12 + if key.eq_ignore_ascii_case("p") { 12 } else { 0 };
                            set(Time { hour, ..time });
                        }
                        key => {
                            let Some(digit) = key.parse::<u8>().ok().filter(|d| *d < 10 && segment != Segment::Period)
                            else {
                                return;
                            };
                            let max = match segment {
                                Segment::Hour if props.is_24h() => 23,
                                Segment::Hour => 12,
                                _ => 59,
                            };
                            let first = typed
                                .take()
                                .filter(|(s, _, at)| *s == segment && clock::now().saturating_sub(*at) < TYPING)
                                .map(|(_, d, _)| d);
                            let value = match first {
                                Some(first) if first * 10 + digit <= max => first * 10 + digit,
                                _ => digit,
                            };
                            let time = now.unwrap_or_default();
                            match segment {
                                Segment::Hour if props.is_24h() => set(Time { hour: value, ..time }),
                                Segment::Hour => {
                                    let hour = value % 12 + if time.is_pm() { 12 } else { 0 };
                                    set(Time { hour, ..time })
                                }
                                _ => set(Time { minute: value, ..time }),
                            }
                            // No second digit can follow, so on to the next.
                            if first.is_some() || value * 10 > max {
                                reactive::flush();
                                refs[(at + 1).min(last)].focus();
                            } else {
                                *typed.borrow_mut() = Some((segment, value, clock::now()));
                            }
                        }
                    }
                    event.prevent_default();
                }
            };
            let focus = refs[at].clone();
            template! {
                <box
                    ref={refs[at].clone()} role="spinbutton" label={name()} range={range()} focusable={!props.disabled()}
                    style={look.segment.clone()} on:keydown={|e| keys(e)} on:click={|_| focus.focus()}
                >
                    <text style={[look.text.clone(), if props.bind().get().is_none() && segment != Segment::Period {
                        look.placeholder.clone()
                    } else {
                        Style::NONE
                    }]}>{shown()}</text>
                </box>
            }
        }
    };
    let style = {
        let props = props.clone();
        move || [look.field.clone(), if props.disabled() { look.disabled.clone() } else { Style::NONE }]
    };
    template! {
        <box style={[look.column.clone(), props.style()]}>
            <text decorative style={look.label.clone()}>{props.label()}</text>
            <box role="group" label={props.label()} style={style()}>
                {segment.clone()(Segment::Hour)}
                <text decorative style={look.separator.clone()}>":"</text>
                {segment.clone()(Segment::Minute)}
                {(!props.is_24h()).then(|| segment.clone()(Segment::Period))}
            </box>
        </box>
    }
}

pub fn time_picker(props: Props<TimeProps>, look: &'static TimeLook) -> Template {
    let (open, anchor) = (props.open(), ElementRef::default());
    let measured = Value::new(0u32);
    let parts = {
        let props = props.clone();
        move || {
            let time = props.bind().get();
            let mut parts = match time {
                Some(t) if props.is_24h() => vec![format!("{:02}", t.hour), format!("{:02}", t.minute)],
                Some(t) => vec![t.hour_of_12().to_string(), format!("{:02}", t.minute)],
                None => vec!["hour".to_owned(), "minute".to_owned()],
            };
            if !props.is_24h() {
                parts.push(if time.is_some_and(Time::is_pm) { "PM" } else { "AM" }.to_owned());
            }
            parts.into_iter().enumerate().collect::<Vec<_>>()
        }
    };
    let name = {
        let props = props.clone();
        move || match props.bind().get() {
            Some(time) => format!("{}, {}", props.label(), time.format(props.is_24h())),
            None => format!("{}, not set", props.label()),
        }
    };
    let flyout = {
        let (props, open, anchor) = (props.clone(), open.clone(), anchor.clone());
        move || picker_flyout(&props, &open, &anchor, look)
    };
    template! {
        <box style={[look.column.clone(), props.style()]}>
            <text decorative style={look.label.clone()}>{props.label()}</text>
            <button
                ref={anchor} label={name()} disabled={props.disabled()} style={look.button.clone()}
                on:click={|_| open.set(true)} on:resize={|_| measured.update(|n| *n += 1)}
            >
                {repeat(parts(), |p| p.clone(), |(i, part)| {
                    let empty = part == "hour" || part == "minute";
                    template! {
                        {(i > 0).then(|| template! { <box style={look.divider.clone()} /> })}
                        <box style={look.part.clone()}>
                            <text style={[look.text.clone(), if empty { look.placeholder.clone() } else { Style::NONE }]}>
                                {part.clone()}
                            </text>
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

const CHECK: &str = "M5 12.5l4.5 4.5L19 7.5";
const CROSS: &str = "M6 6l12 12M18 6L6 18";

fn picker_flyout(
    props: &Props<TimeProps>,
    open: &Value<bool>,
    anchor: &ElementRef,
    look: &'static TimeLook,
) -> Template {
    let now = props.bind().get().unwrap_or(Time::new(12, 0));
    let is_24h = props.is_24h();
    let all = minutes(props.minute_step());
    let hours: Vec<String> = if is_24h {
        (0..24).map(|h| format!("{h:02}")).collect()
    } else {
        (0..12).map(|h| if h == 0 { "12".to_owned() } else { h.to_string() }).collect()
    };
    let hour = Value::new(usize::from(if is_24h { now.hour } else { now.hour % 12 }));
    let minute = Value::new(all.partition_point(|m| *m < now.minute).min(all.len() - 1));
    let period = Value::new(usize::from(now.is_pm()));
    let accept = {
        let (props, open, all) = (props.clone(), open.clone(), all.clone());
        let (hour, minute, period) = (hour.clone(), minute.clone(), period.clone());
        move || {
            let hour = hour.get() as u8 + if !is_24h && period.get() == 1 { 12 } else { 0 };
            props.bind().set(Some(Time::new(hour, all[minute.get()])));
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
    let left = (at.center().x - look.width / 2.0).min(window.0 - look.width - 8.0).max(8.0);
    let height = look.middle * 2.0;
    let top = (at.center().y - look.middle).min(window.1 - height - 8.0).max(8.0);
    let place = css! { position: absolute; left: {left}px; top: {top}px; width: {look.width}px; };
    let label = props.label();
    let minute_names: Vec<String> = all.iter().map(|m| format!("{m:02}")).collect();
    let dismiss = open.clone();
    let close = open.clone();
    template! {
        <layer modal label={label.clone()} style={look.backdrop.clone()} on:dismiss={|_| close.set(false)}>
            <box style={[look.flyout.clone(), place.clone()]} on:keydown={|e| keys(e)}>
                <box style={look.columns.clone()}>
                    <Wheel label="Hour" items={hours.clone()} at={hour.clone()} looping autofocus look={&look.wheel} />
                    <box style={look.divider.clone()} />
                    <Wheel label="Minute" items={minute_names.clone()} at={minute.clone()} looping look={&look.wheel} />
                    {(!is_24h).then(|| template! {
                        <box style={look.divider.clone()} />
                        <Wheel label="AM or PM" items={vec!["AM".to_owned(), "PM".to_owned()]} at={period.clone()} look={&look.wheel} />
                    })}
                </box>
                <box style={look.actions.clone()}>
                    <button label="Accept" style={look.action.clone()} on:click={|_| accept()}>
                        <icon path={CHECK} stroke={1.6} style={look.icon.clone()} />
                    </button>
                    <button label="Dismiss" style={look.action.clone()} on:click={|_| dismiss.set(false)}>
                        <icon path={CROSS} stroke={1.6} style={look.icon.clone()} />
                    </button>
                </box>
            </box>
        </layer>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_are_read_as_people_write_them() {
        assert_eq!(Time::parse("14:05"), Some(Time::new(14, 5)));
        assert_eq!(Time::parse("2:05 pm"), Some(Time::new(14, 5)));
        assert_eq!(Time::parse("12 a.m."), Some(Time::new(0, 0)));
        assert_eq!(Time::parse("1405"), Some(Time::new(14, 5)));
        assert_eq!(Time::parse("24:00"), None);
        assert_eq!(Time::parse("13 pm"), None);
        assert_eq!(Time::parse("noon"), None);
        assert_eq!(Time::new(0, 7).format(false), "12:07 AM");
        assert_eq!(Time::new(13, 7).format(true), "13:07");
    }

    #[test]
    fn segments_go_around_and_onto_steps() {
        let at = |h, m| Some(Time::new(h, m));
        assert_eq!(nudge(at(23, 0), Segment::Hour, 1, 1), Time::new(0, 0));
        assert_eq!(nudge(at(9, 7), Segment::Minute, 1, 15), Time::new(9, 15));
        assert_eq!(nudge(at(9, 7), Segment::Minute, -1, 15), Time::new(9, 0));
        assert_eq!(nudge(at(9, 0), Segment::Minute, -1, 15), Time::new(9, 45));
        assert_eq!(nudge(at(9, 0), Segment::Period, 1, 1), Time::new(21, 0));
        assert_eq!(turn(0, -1, 12, true), 11);
        assert_eq!(turn(0, -1, 2, false), 0);
    }
}

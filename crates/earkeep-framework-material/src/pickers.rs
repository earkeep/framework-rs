//! Date pickers and Material's time picker with a dial.

use earkeep_framework::{
    prelude::*,
    reactive,
    scene::{Point, Rect},
    style::Str,
    tree::{Draw, Painter, Range},
};
use earkeep_framework_kit::{
    Kind, Time,
    calendar::{self, CalendarProps, Date},
};

use crate::{Button, IconButton, buttons::when, looks, macros::component, theme::token};

fn calendar_icon() -> Svg {
    svg!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><path d='M8 2v4M16 2v4M3 10h18M5 4h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z'/></svg>"
    )
}

fn pencil_icon() -> Svg {
    svg!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><path d='M12 20h9M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z'/></svg>"
    )
}

fn keyboard_icon() -> Svg {
    svg!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round'><path d='M4 6h16a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2zM6 10h.01M10 10h.01M14 10h.01M18 10h.01M6 14h.01M18 14h.01M10 14h4'/></svg>"
    )
}

fn clock_icon() -> Svg {
    svg!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><path d='M12 2a10 10 0 1 0 0 20a10 10 0 1 0 0-20M12 6v6l4 2'/></svg>"
    )
}

/// The button that goes between choosing and typing.
fn mode_button(
    typing: &Value<bool>,
    choosing: (fn() -> Svg, &'static str),
    typed: (fn() -> Svg, &'static str),
    style: Style,
) -> Template {
    let (to, name) = if typing.get() { typed } else { choosing };
    let typing = typing.clone();
    template! { <IconButton label={name} icon={to()} style={style.clone()} on:click={|_| typing.update(|on| *on = !*on)} /> }
}

component! {
    /// The calendar of a date picker, to stand in a page.
    Calendar(CalendarProps) => |props| calendar::calendar(props, &looks::CALENDAR);
}

/// How a date is written and read: `12/23/2026`.
pub fn written(date: Date) -> String {
    format!("{:02}/{:02}/{}", date.month, date.day, date.year)
}

/// Reads what [`written`] writes, with one or two digits for month and day.
pub fn read(text: &str) -> Option<Date> {
    let mut parts = text.trim().split('/');
    let (month, day, year) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() || year.len() != 4 {
        return None;
    }
    let (month, day, year) = (month.parse().ok()?, day.parse().ok()?, year.parse().ok()?);
    let first: Date = Date::new(year, month, 1);
    (first.month == month && day >= 1 && u32::from(day) <= u32::from(first.month_length()))
        .then(|| Date::new(year, month, day))
}

#[derive(Props)]
pub struct DatePickerProps {
    pub label: Str,
    pub bind: Value<Option<Date>>,
    #[prop(default)]
    pub min: Option<Date>,
    #[prop(default)]
    pub max: Option<Date>,
    #[prop(default = Date::today())]
    pub today: Date,
    #[prop(default)]
    pub disabled: bool,
    /// The calendar of the docked one is down from the start, as for a picture of it.
    #[prop(default)]
    pub open: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

const COLUMN: Style =
    css! { display: flex; position: relative; flex-direction: column; flex-shrink: 0; gap: 4px; width: 296px; };
const FIELD_ROW: Style = css! {
    display: flex; align-items: center; height: $field-height; border: 1px solid $outline; border-radius: $radius-field;
};
const FIELD_ERROR: Style = css! { border-color: $danger; };
const LABEL: Style = css! { font-family: $sans; font-size: $text-small; line-height: 16px; color: $text-2; };
const LABEL_ERROR: Style = css! { color: $danger; };
const INPUT: Style = css! {
    flex: 1; min-width: 0; height: 54px; padding: 0 15px; border: 0px solid transparent; background: transparent; font-family: $sans; font-size: $text-large; color: $ink;
};
const OPEN: Style = css! { margin-right: 8px; flex-shrink: 0; };
const DOCK: Style = css! {
    border-radius: $radius-large; background: $surface-high; box-shadow: 0 1px 3px $shadow-strong, 0 4px 8px 3px $shadow;
    transition: opacity 150ms ease; @starting { opacity: 0; } @leaving { opacity: 0; }
};

/// The text field of a date, which shows the bound date and sets it from what is typed.
fn date_input(props: Props<DatePickerProps>, trailing: Rc<dyn Fn() -> Template>) -> Template {
    let draft: Value<Option<String>> = Value::new(None);
    let shown = {
        let (props, draft) = (props.clone(), draft.clone());
        move || draft.get().unwrap_or_else(|| props.bind().get().map(written).unwrap_or_default())
    };
    let text = Value::new(reactive::untracked(&shown));
    let is_wrong = {
        let draft = draft.clone();
        move || draft.get().is_some_and(|text| text.len() >= 10 && read(&text).is_none())
    };
    let typed = {
        let (props, draft) = (props.clone(), draft.clone());
        move |value: String| {
            if value.is_empty() {
                props.bind().set(None);
            } else if let Some(date) = read(&value) {
                let inside = props.min().is_none_or(|min| date >= min) && props.max().is_none_or(|max| date <= max);
                if inside {
                    props.bind().set(Some(date));
                }
            }
            draft.set(Some(value));
        }
    };
    let sync = {
        let (text, shown) = (text.clone(), shown);
        move || {
            let now = shown();
            if text.with(|t| *t != now) {
                text.set(now);
            }
            Template::Empty
        }
    };
    let (wrong_row, wrong_label) = (is_wrong.clone(), is_wrong);
    let leave = draft.clone();
    template! {
        <text decorative style={[LABEL, when(wrong_label(), &LABEL_ERROR)]}>{props.label()}</text>
        <box style={[FIELD_ROW, when(wrong_row(), &FIELD_ERROR)]}>
            <input
                label={props.label()} placeholder="mm/dd/yyyy" bind={text.clone()} disabled={props.disabled()} style={INPUT}
                on:input={|e| typed(e.value())} on:blur={|_| leave.set(None)}
            />
            {trailing()}
        </box>
        {sync()}
    }
}

fn dock(props: Props<DatePickerProps>, open: Value<bool>, anchor: ElementRef) -> Template {
    let (at, window) = (anchor.bounds().unwrap_or_default(), anchor.window().unwrap_or_default());
    let x = at.x.min(window.0 - 304.0).max(8.0);
    let place = if window.1 - at.bottom() > 360.0 || at.y < 360.0 {
        css! { position: absolute; left: {x}px; top: {at.bottom() + 4.0}px; }
    } else {
        css! { position: absolute; left: {x}px; bottom: {window.1 - at.y + 4.0}px; }
    };
    let now = reactive::untracked(|| props.bind().get());
    let (done, month) = (open.clone(), Value::new(now.unwrap_or(props.today())));
    template! {
        <layer modal label={props.label()} on:dismiss={|_| open.set(false)}>
            <box style={[DOCK, place.clone()]}>
                <Calendar
                    label={props.label()} month={month.clone()} selected={props.bind()} today={props.today()} min={props.min()}
                    max={props.max()} on:select={move |_| done.set(false)}
                />
            </box>
        </layer>
    }
}

fn open_button(props: Props<DatePickerProps>, open: Value<bool>) -> Template {
    template! {
        <IconButton label="Choose a date" icon={calendar_icon()} disabled={props.disabled()} style={OPEN} on:click={|_| open.set(true)} />
    }
}

component! {
    /// The docked date picker: a field to type the date in, with a calendar under it.
    DatePicker(DatePickerProps) => |props| {
        let (open, anchor) = (Value::new(reactive::untracked(|| props.open())), ElementRef::default());
        // The calendar is placed by the field, which has to be laid out first.
        let measured = Value::new(0u32);
        let button: Rc<dyn Fn() -> Template> = {
            let (props, toggle) = (props.clone(), open.clone());
            Rc::new(move || open_button(props.clone(), toggle.clone()))
        };
        let calendar = {
            let (props, open, anchor) = (props.clone(), open.clone(), anchor.clone());
            move || dock(props.clone(), open.clone(), anchor.clone())
        };
        template! {
            <box ref={anchor} style={[COLUMN, props.style()]} on:resize={|_| measured.update(|n| *n += 1)}>
                {date_input(props.clone(), button.clone())}
                {{ measured.get(); open.get().then(&calendar) }}
            </box>
        }
    };
    /// The date input alone.
    DateInput(DatePickerProps) => |props| template! {
        <box style={[COLUMN, props.style()]}>{date_input(props.clone(), Rc::new(|| Template::Empty))}</box>
    };
}

#[derive(Props)]
pub struct DatePickerDialogProps {
    /// The line over the chosen date, such as "Select date".
    pub title: Str,
    pub open: Value<bool>,
    /// Set by OK.
    pub bind: Value<Option<Date>>,
    /// Makes it pick a range, from `bind` to this.
    #[prop(default)]
    pub end: Option<Value<Option<Date>>>,
    #[prop(default)]
    pub min: Option<Date>,
    #[prop(default)]
    pub max: Option<Date>,
    #[prop(default = Date::today())]
    pub today: Date,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

const BACKDROP: Style = css! {
    display: flex; align-items: center; justify-content: center; background: $scrim;
    padding-top: env(safe-area-inset-top); padding-bottom: env(keyboard-inset-height); transition: opacity 200ms ease-out;
    @starting { opacity: 0; } @leaving { opacity: 0; }
};
const PANEL: Style = css! {
    display: flex; flex-direction: column; align-items: stretch; max-height: 100%; overflow-y: auto; border-radius: $radius-panel;
    background: $surface-high; transition: transform 500ms cubic-bezier(0.38, 1.21, 0.22, 1.0); @starting { transform: scale(0.9); } @leaving { transform: scale(0.9); transition: opacity 150ms ease, transform 200ms cubic-bezier(0.3, 0, 0.8, 0.15); }
};
const DATE_PANEL: Style = css! { width: 328px; align-items: center; };
const HEAD: Style = css! {
    display: flex; flex-direction: column; align-self: stretch; gap: 24px; padding: 16px 24px 12px 24px; border-bottom: 1px solid $outline-variant;
};
const HEAD_TITLE: Style =
    css! { font-family: $sans; font-size: $text-small; font-weight: 500; letter-spacing: 0.5px; color: $text-2; };
const HEADLINE: Style = css! { font-family: $brand; font-size: 32px; line-height: 40px; color: $ink; };
const HEADLINE_RANGE: Style = css! { font-size: $title-size; line-height: 28px; };
const HEADLINE_ROW: Style = css! { display: flex; align-items: center; justify-content: space-between; gap: 8px; };
const TYPED: Style =
    css! { display: flex; flex-direction: column; align-items: center; gap: 12px; padding: 16px 0 4px 0; };
const TO_MODE: Style = css! { margin-right: auto; };
const ACTIONS: Style =
    css! { display: flex; align-self: stretch; justify-content: flex-end; gap: 8px; padding: 8px 12px 12px 12px; };

const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
fn short(date: Option<Date>, otherwise: &str) -> String {
    date.map_or_else(
        || otherwise.to_string(),
        |d| format!("{} {}", MONTHS[usize::from(d.month).saturating_sub(1) % 12], d.day),
    )
}

fn date_dialog(props: Props<DatePickerDialogProps>) -> Template {
    // What is picked, which only OK hands over.
    let now = reactive::untracked(|| props.bind().get());
    let start = Value::new(now);
    let end = props.end().map(|end| Value::new(reactive::untracked(|| end.get())));
    let month = Value::new(now.unwrap_or(props.today()));
    let headline = {
        let (start, end) = (start.clone(), end.clone());
        move || match &end {
            Some(end) => format!("{} – {}", short(start.get(), "Start date"), short(end.get(), "End date")),
            None => start.get().map_or_else(
                || "Selected date".to_string(),
                |d| format!("{}, {}", DAYS[usize::from(d.weekday()) % 7], short(Some(d), "")),
            ),
        }
    };
    let accept = {
        let (props, start, end) = (props.clone(), start.clone(), end.clone());
        Callback::new(move |()| {
            props.bind().set(start.get());
            if let (Some(to), Some(picked)) = (props.end(), end.as_ref()) {
                to.set(picked.get());
            }
            props.open().set(false);
        })
    };
    let cancel = props.open();
    let size = when(props.end().is_some(), &HEADLINE_RANGE);
    let typing = Value::new(false);
    let toggle = {
        let typing = typing.clone();
        move || mode_button(&typing, (pencil_icon, "Type the date"), (calendar_icon, "Show the calendar"), Style::NONE)
    };
    let body = {
        let (props, start, end, month) = (props.clone(), start.clone(), end.clone(), month.clone());
        move || date_body(&props, typing.get(), &start, &end, &month)
    };
    template! {
        <layer modal label={props.title()} style={BACKDROP} on:dismiss={|_| props.open().set(false)}>
            <box style={[PANEL, DATE_PANEL, props.style()]}>
                <box style={HEAD}>
                    <text style={HEAD_TITLE}>{props.title()}</text>
                    <box style={HEADLINE_ROW}>
                        <text role="status" style={[HEADLINE, size.clone()]}>{headline()}</text>
                        {toggle()}
                    </box>
                </box>
                {body()}
                <box style={ACTIONS}>
                    <Button kind={Kind::Plain} on:click={|_| cancel.set(false)}>"Cancel"</Button>
                    <Button kind={Kind::Plain} on_click={accept.clone()}>"OK"</Button>
                </box>
            </box>
        </layer>
    }
}

/// The calendar, or a field for each date.
fn date_body(
    props: &Props<DatePickerDialogProps>,
    typing: bool,
    start: &Value<Option<Date>>,
    end: &Option<Value<Option<Date>>>,
    month: &Value<Date>,
) -> Template {
    let (min, max, today) = (props.min(), props.max(), props.today());
    let (props, start, end, month) = (props.clone(), start.clone(), end.clone(), month.clone());
    if !typing {
        return template! {
            <Calendar
                label={props.title()} month={month.clone()} selected={start.clone()} end={end.clone()} today={today}
                min={min} max={max}
            />
        };
    }
    let name = if end.is_some() { "Start date" } else { "Date" };
    let (end, bounds) = (end.clone(), (min, max, today));
    template! {
        <box style={TYPED}>
            <DateInput label={name} bind={start.clone()} min={min} max={max} today={today} />
            {end.as_ref().map(|end| end_input(end.clone(), bounds))}
        </box>
    }
}

fn end_input(end: Value<Option<Date>>, (min, max, today): (Option<Date>, Option<Date>, Date)) -> Template {
    template! { <DateInput label="End date" bind={end.clone()} min={min} max={max} today={today} /> }
}

component! {
    /// The modal date picker, for one date or a range.
    DatePickerDialog(DatePickerDialogProps) => |props| {
        let dialog = {
            let props = props.clone();
            move || date_dialog(props.clone())
        };
        template! { {props.open().get().then(&dialog)} }
    };
}

// The time picker with a dial.

#[derive(Props)]
pub struct TimePickerDialogProps {
    pub title: Str,
    pub open: Value<bool>,
    /// Set by OK.
    pub bind: Value<Option<Time>>,
    #[prop(default)]
    pub is_24h: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

const TIME_PANEL: Style = css! { align-items: center; gap: 36px; width: 328px; padding: 24px 24px 0 24px; };
const TIME_TITLE: Style = css! { align-self: flex-start; margin-bottom: -16px; font-family: $sans; font-size: $text-small; font-weight: 500; color: $text-2; };
const PARTS: Style = css! { display: flex; align-items: center; justify-content: center; gap: 0; };
const PART: Style = css! {
    width: 96px; height: 80px; border-radius: $radius; background: $surface-highest; &:focus-visible { outline: 3px solid $secondary; }
};
const PART_INPUT: Style = css! {
    width: 96px; height: 72px; padding: 0 12px; border: 2px solid transparent; border-radius: $radius; background: $surface-highest;
    font-family: $brand; font-size: 45px; text-align: center; color: $ink; &:focus { border-color: $primary; background: $primary-container; outline: 0px solid transparent; }
};
const PART_ON: Style = css! { background: $primary-container; };
const PART_TEXT: Style = css! { font-family: $brand; font-size: 57px; line-height: 64px; color: $ink; };
const PART_TEXT_ON: Style = css! { color: $on-primary-container; };
const COLON: Style = css! { width: 24px; text-align: center; font-family: $brand; font-size: 57px; color: $ink; };
const PERIOD: Style = css! {
    display: flex; flex-direction: column; margin-left: 12px; width: 52px; height: 80px; border: 1px solid $outline;
    border-radius: $radius; overflow: hidden;
};
const HALF: Style = css! { flex: 1; &:hover { background: $state-hover; } &:focus-visible { outline: 3px solid $secondary; outline-offset: -3px; } };
const HALF_ON: Style = css! { background: $tertiary-container; &:hover { background: $tertiary-container; } };
const HALF_TEXT: Style = css! { font-family: $sans; font-size: $text-large; font-weight: 500; color: $text-2; };
const HALF_TEXT_ON: Style = css! { color: $on-tertiary-container; };

/// How far across the dial is, and how far from its middle the numbers are.
const DIAL: f32 = 256.0;
const OUTER: f32 = 104.0;
const INNER: f32 = 68.0;
const FACE: Style = css! {
    display: block; position: relative; flex-shrink: 0; width: 256px; height: 256px; border-radius: 128px; background: $surface-highest;
    color: $primary; cursor: pointer; &:focus-visible { outline: 3px solid $secondary; }
};
const HAND: Style = css! { position: absolute; left: 0; top: 0; width: 256px; height: 256px; color: $primary; };
const NUMBER: Style = css! {
    position: absolute; display: flex; align-items: center; justify-content: center; width: 48px; height: 48px; pointer-events: none;
};
const NUMBER_TEXT: Style = css! { font-family: $sans; font-size: $text-large; color: $ink; };
const NUMBER_INNER: Style = css! { font-size: $text-size; color: $text-2; };
const NUMBER_ON: Style = css! { color: $on-primary; };

/// Where on the dial something is: a turn from the top, clockwise, and a radius.
fn on_dial(turn: f32, radius: f32) -> (f32, f32) {
    let angle = turn * std::f32::consts::TAU;
    (DIAL / 2.0 + radius * angle.sin(), DIAL / 2.0 - radius * angle.cos())
}

fn hand(p: &mut Painter, turn: f32, radius: f32) {
    let color = p.foreground();
    let middle = DIAL / 2.0;
    let mut r = 0.0;
    while r < radius - 20.0 {
        let (x, y) = on_dial(turn, r);
        p.rect(Rect::new(x - 1.0, y - 1.0, 2.0, 2.0), color, 1.0);
        r += 1.0;
    }
    p.rect(Rect::new(middle - 4.0, middle - 4.0, 8.0, 8.0), color, 4.0);
    let (x, y) = on_dial(turn, radius);
    p.rect(Rect::new(x - 24.0, y - 24.0, 48.0, 48.0), color, 24.0);
}

/// The numbers of one face: what they stand for, their text, their place and whether inside.
fn face(minutes: bool, is_24h: bool) -> Vec<(u8, String, f32, bool)> {
    let mut all = Vec::new();
    for i in 0..12u8 {
        let turn = f32::from(i) / 12.0;
        if minutes {
            all.push((i * 5, format!("{:02}", i * 5), turn, false));
        } else if is_24h {
            all.push((i, if i == 0 { "00".into() } else { i.to_string() }, turn, false));
            all.push((i + 12, (i + 12).to_string(), turn, true));
        } else {
            all.push((i, if i == 0 { "12".into() } else { i.to_string() }, turn, false));
        }
    }
    all
}

#[derive(Clone)]
struct Clock {
    time: Value<Time>,
    minutes: Value<bool>,
    is_24h: bool,
}
impl Clock {
    /// What the dial stands for: minutes, or the hour within its face.
    fn value(&self) -> u8 {
        let time = self.time.get();
        match (self.minutes.get(), self.is_24h) {
            (true, _) => time.minute,
            (false, true) => time.hour,
            (false, false) => time.hour % 12,
        }
    }
    fn set(&self, value: u8) {
        let mut time = self.time.get();
        match (self.minutes.get(), self.is_24h) {
            (true, _) => time.minute = value % 60,
            (false, true) => time.hour = value % 24,
            (false, false) => time.hour = value % 12 + if time.hour >= 12 { 12 } else { 0 },
        }
        self.time.set(time);
    }
    fn count(&self) -> u8 {
        match (self.minutes.get(), self.is_24h) {
            (true, _) => 60,
            (false, true) => 24,
            (false, false) => 12,
        }
    }
    /// The turn and the radius of the hand.
    fn hand(&self) -> (f32, f32) {
        let value = self.value();
        match (self.minutes.get(), self.is_24h) {
            (true, _) => (f32::from(value) / 60.0, OUTER),
            (false, true) => (f32::from(value % 12) / 12.0, if value >= 12 { INNER } else { OUTER }),
            (false, false) => (f32::from(value) / 12.0, OUTER),
        }
    }
    fn point(&self, at: Point, dial: &ElementRef) {
        let Some(room) = dial.bounds() else { return };
        let (x, y) = (at.x - room.center().x, at.y - room.center().y);
        let turn = (x.atan2(-y) / std::f32::consts::TAU).rem_euclid(1.0);
        if self.minutes.get() {
            self.set((turn * 60.0).round() as u8);
        } else {
            let inside = self.is_24h && x.hypot(y) < (OUTER + INNER) / 2.0;
            self.set((turn * 12.0).round() as u8 % 12 + if inside { 12 } else { 0 });
        }
    }
}

fn dial(clock: Clock) -> Template {
    let at = ElementRef::default();
    let held = Rc::new(std::cell::Cell::new(false));
    let press = {
        let (clock, at, held) = (clock.clone(), at.clone(), held.clone());
        move |event: &Event| {
            event.capture_pointer();
            held.set(true);
            clock.point(event.position, &at);
        }
    };
    let drag = {
        let (clock, at, held) = (clock.clone(), at.clone(), held.clone());
        move |event: &Event| {
            if held.get() {
                clock.point(event.position, &at);
            }
        }
    };
    let release = {
        let clock = clock.clone();
        move |_: &Event| {
            // Hours first, then minutes.
            if held.replace(false) {
                clock.minutes.set(true);
            }
        }
    };
    let keys = {
        let clock = clock.clone();
        move |event: &Event| {
            let (now, count) = (clock.value(), clock.count());
            let to = match &*event.key.key {
                "ArrowUp" | "ArrowRight" => (now + 1) % count,
                "ArrowDown" | "ArrowLeft" => (now + count - 1) % count,
                "Home" => 0,
                "End" => count - 1,
                _ => return,
            };
            event.prevent_default();
            clock.set(to);
        }
    };
    let range = {
        let clock = clock.clone();
        move || Range { now: f32::from(clock.value()), min: 0.0, max: f32::from(clock.count() - 1) }
    };
    let name = {
        let clock = clock.clone();
        move || if clock.minutes.get() { "Minute" } else { "Hour" }
    };
    let draw = {
        let clock = clock.clone();
        move || {
            let (turn, radius) = clock.hand();
            Draw::new(move |p| hand(p, turn, radius))
        }
    };
    let numbers = {
        let clock = clock.clone();
        move || face(clock.minutes.get(), clock.is_24h)
    };
    let number = move |(value, text, turn, inner): (u8, String, f32, bool)| {
        let clock = clock.clone();
        let (x, y) = on_dial(turn, if inner { INNER } else { OUTER });
        let on = move || clock.value() == value;
        template! {
            <box style={[NUMBER, css! { left: {x - 24.0}px; top: {y - 24.0}px; }]}>
                <text decorative style={[NUMBER_TEXT, when(inner, &NUMBER_INNER), when(on(), &NUMBER_ON)]}>{text.clone()}</text>
            </box>
        }
    };
    template! {
        <box
            ref={at} role="slider" label={name()} focusable range={range()} style={FACE} on:pointerdown={|e| press(e)}
            on:pointermove={|e| drag(e)} on:pointerup={|e| release(e)} on:keydown={|e| keys(e)}
        >
            <canvas style={HAND} draw={draw()} />
            {repeat(numbers(), |n| (n.0, n.1.clone()), number.clone())}
        </box>
    }
}

fn time_part(clock: Clock, minutes: bool) -> Template {
    let chosen = clock.minutes.clone();
    let text = {
        let clock = clock.clone();
        move || {
            let time = clock.time.get();
            match (minutes, clock.is_24h) {
                (true, _) => format!("{:02}", time.minute),
                (false, true) => format!("{:02}", time.hour),
                (false, false) => format!("{}", if time.hour.is_multiple_of(12) { 12 } else { time.hour % 12 }),
            }
        }
    };
    let name = {
        let text = text.clone();
        move || format!("{}, {}", if minutes { "Minute" } else { "Hour" }, text())
    };
    let is_on = move || chosen.get() == minutes;
    let (style_on, text_on, checked) = (is_on.clone(), is_on.clone(), is_on);
    let choose = clock.minutes;
    template! {
        <button label={name()} checked={checked()} style={[PART, when(style_on(), &PART_ON)]} on:click={|_| choose.set(minutes)}>
            <text style={[PART_TEXT, when(text_on(), &PART_TEXT_ON)]}>{text()}</text>
        </button>
    }
}

/// The hour or the minute as a field to type in. What is not a time is left out.
fn time_input(clock: Clock, minutes: bool) -> Template {
    let time = reactive::untracked(|| clock.time.get());
    let shown = match (minutes, clock.is_24h) {
        (true, _) => format!("{:02}", time.minute),
        (false, true) => format!("{:02}", time.hour),
        (false, false) => format!("{}", if time.hour.is_multiple_of(12) { 12 } else { time.hour % 12 }),
    };
    let text = Value::new(shown);
    let typed = move |value: String| {
        let Ok(number) = value.trim().parse::<u8>() else { return };
        let mut time = clock.time.get();
        match (minutes, clock.is_24h) {
            (true, _) if number < 60 => time.minute = number,
            (false, true) if number < 24 => time.hour = number,
            (false, false) if (1..=12).contains(&number) => {
                time.hour = number % 12 + if time.hour >= 12 { 12 } else { 0 }
            }
            _ => return,
        }
        clock.time.set(time);
    };
    let name = if minutes { "Minute" } else { "Hour" };
    template! { <input label={name} bind={text.clone()} inputmode={InputMode::Numeric} style={PART_INPUT} on:input={|e| typed(e.value())} /> }
}

fn period(clock: Clock) -> Template {
    let half = |clock: Clock, pm: bool| {
        let is_on = {
            let clock = clock.clone();
            move || (clock.time.get().hour >= 12) == pm
        };
        let (style_on, text_on, checked) = (is_on.clone(), is_on.clone(), is_on);
        let text = if pm { "PM" } else { "AM" };
        template! {
            <button
                role="radio" label={text} checked={checked()} style={[HALF, when(style_on(), &HALF_ON)]}
                on:click={|_| { let mut time = clock.time.get(); time.hour = time.hour % 12 + if pm { 12 } else { 0 }; clock.time.set(time) }}
            >
                <text style={[HALF_TEXT, when(text_on(), &HALF_TEXT_ON)]}>{text}</text>
            </button>
        }
    };
    template! { <box role="radiogroup" label="AM or PM" style={PERIOD}>{half(clock.clone(), false)}{half(clock.clone(), true)}</box> }
}

fn time_dialog(props: Props<TimePickerDialogProps>) -> Template {
    let clock = Clock {
        time: Value::new(reactive::untracked(|| props.bind().get()).unwrap_or(Time { hour: 12, minute: 0 })),
        minutes: Value::new(false),
        is_24h: props.is_24h(),
    };
    let accept = {
        let (props, time) = (props.clone(), clock.time.clone());
        Callback::new(move |()| {
            props.bind().set(Some(time.get()));
            props.open().set(false);
        })
    };
    let cancel = props.open();
    let (hours, minutes) = (clock.clone(), clock.clone());
    let is_24h = clock.is_24h;
    let typing = Value::new(false);
    let toggle = {
        let typing = typing.clone();
        move || mode_button(&typing, (keyboard_icon, "Type the time"), (clock_icon, "Show the dial"), TO_MODE)
    };
    let parts = {
        let typing = typing.clone();
        move || {
            let part: fn(Clock, bool) -> Template = if typing.get() { time_input } else { time_part };
            template! {
                <box style={PARTS}>
                    {part(hours.clone(), false)}
                    <text style={COLON}>":"</text>
                    {part(minutes.clone(), true)}
                    {(!is_24h).then(|| period(hours.clone()))}
                </box>
            }
        }
    };
    let face = {
        let clock = clock.clone();
        move || (!typing.get()).then(|| dial(clock.clone()))
    };
    template! {
        <layer modal label={props.title()} style={BACKDROP} on:dismiss={|_| props.open().set(false)}>
            <box style={[PANEL, TIME_PANEL, props.style()]}>
                <text style={TIME_TITLE}>{props.title()}</text>
                {parts()}
                {face()}
                <box style={[ACTIONS, css! { margin-top: -28px; padding: 0 0 20px 0; }]}>
                    {toggle()}
                    <Button kind={Kind::Plain} on:click={|_| cancel.set(false)}>"Cancel"</Button>
                    <Button kind={Kind::Plain} on_click={accept.clone()}>"OK"</Button>
                </box>
            </box>
        </layer>
    }
}

component! {
    /// Material's time picker: hours and minutes chosen on a dial, or with the arrow keys.
    TimePickerDialog(TimePickerDialogProps) => |props| {
        let dialog = {
            let props = props.clone();
            move || time_dialog(props.clone())
        };
        template! { {props.open().get().then(&dialog)} }
    };
}

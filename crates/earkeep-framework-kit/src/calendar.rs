//! A month grid to pick a date or a range of dates from, with the keyboard of the ARIA date grid.
//!
//! The arrows go by days and weeks, Home and End to the ends of the week, Page Up and Page Down by
//! months, with Shift by years, and Enter or Space choose. Tab goes to one day only.
//!
//! The framework has no roles for a grid yet, so to a screen reader each day is a button with the
//! whole date as its name, and `checked` while it is chosen.

use std::{
    cell::RefCell,
    collections::HashMap,
    time::{SystemTime, UNIX_EPOCH},
};

use earkeep_framework::{prelude::*, reactive, style::Str};

use crate::press::{Touch, touch};

/// A day of the calendar, without a time or a time zone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    /// From 1.
    pub month: u8,
    /// From 1.
    pub day: u8,
}

fn length_of(year: i32, month: u8) -> u8 {
    match month {
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    /// A month or a day out of range is brought back into it.
    pub fn new(year: i32, month: u8, day: u8) -> Self {
        let month = month.clamp(1, 12);
        Self { year, month, day: day.clamp(1, length_of(year, month)) }
    }

    /// Today in UTC. Pass the local one as `today` where the difference matters.
    pub fn today() -> Self {
        let seconds = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        Self::from_days((seconds / 86_400) as i64)
    }

    /// Days since 1 January 1970.
    pub fn days(self) -> i64 {
        let year = i64::from(self.year) - i64::from(self.month <= 2);
        let era = year.div_euclid(400);
        let of_era = year - era * 400;
        let month = (i64::from(self.month) + 9) % 12;
        let of_year = (153 * month + 2) / 5 + i64::from(self.day) - 1;
        era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
    }

    pub fn from_days(days: i64) -> Self {
        let days = days + 719_468;
        let era = days.div_euclid(146_097);
        let of_era = days - era * 146_097;
        let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
        let of_year = of_era - (365 * year + year / 4 - year / 100);
        let shifted = (5 * of_year + 2) / 153;
        let day = (of_year - (153 * shifted + 2) / 5 + 1) as u8;
        let month = if shifted < 10 { shifted + 3 } else { shifted - 9 } as u8;
        Self { year: (year + era * 400 + i64::from(month <= 2)) as i32, month, day }
    }

    /// 0 for Monday to 6 for Sunday.
    pub fn weekday(self) -> u8 {
        (self.days() + 3).rem_euclid(7) as u8
    }
    pub fn add_days(self, days: i64) -> Self {
        Self::from_days(self.days() + days)
    }
    /// The same day of another month, or its last one.
    pub fn add_months(self, months: i32) -> Self {
        let all = self.year * 12 + i32::from(self.month) - 1 + months;
        Self::new(all.div_euclid(12), all.rem_euclid(12) as u8 + 1, self.day)
    }
    pub fn first_of_month(self) -> Self {
        Self { day: 1, ..self }
    }
    pub fn month_length(self) -> u8 {
        length_of(self.year, self.month)
    }
}

/// The words of a calendar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Names {
    pub months: [&'static str; 12],
    /// From Monday.
    pub weekdays: [&'static str; 7],
}
impl Default for Names {
    fn default() -> Self {
        Self {
            months: [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ],
            weekdays: ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"],
        }
    }
}
impl Names {
    /// `Monday 3 March 2025`
    pub fn full(&self, date: Date) -> String {
        let (weekday, month) = (self.weekdays[date.weekday() as usize], self.month(date));
        format!("{weekday} {} {month} {}", date.day, date.year)
    }
    pub fn month(&self, date: Date) -> &'static str {
        self.months[date.month as usize - 1]
    }
}

#[derive(Props)]
pub struct CalendarProps {
    pub label: Str,
    /// Any day of the month on show.
    pub month: Value<Date>,
    /// The chosen day, or the first one of a range.
    pub selected: Value<Option<Date>>,
    /// Given, a range is chosen: this is its last day.
    #[prop(default)]
    pub end: Option<Value<Option<Date>>>,
    #[prop(default = Date::today())]
    pub today: Date,
    #[prop(default)]
    pub min: Option<Date>,
    #[prop(default)]
    pub max: Option<Date>,
    /// Days that cannot be chosen.
    #[prop(default = |_| false)]
    pub unavailable: fn(Date) -> bool,
    /// Which day a week starts with: 0 for Monday to 6 for Sunday.
    #[prop(default = 6)]
    pub first_weekday: u8,
    #[prop(default)]
    pub names: Names,
    /// Without the header, where what is around names the month and changes it.
    #[prop(default)]
    pub bare: bool,
    /// The day that Tab goes to takes the focus, for a calendar that opens over the page.
    #[prop(default)]
    pub autofocus: bool,
    #[prop(default)]
    pub on_select: Callback<Date>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// How a calendar looks. Texts say their own colour, as nothing is inherited.
pub struct CalendarLook {
    pub base: Style,
    pub header: Style,
    /// The button that names the month and opens the years.
    pub title: Style,
    pub title_text: Style,
    pub title_icon: Style,
    pub nav: Style,
    pub nav_icon: Style,
    pub week: Style,
    pub weekday: Style,
    pub weekday_text: Style,
    /// Around a day. The next three are added to it for the band of a range.
    pub cell: Style,
    pub cell_in_range: Style,
    pub cell_start: Style,
    pub cell_end: Style,
    pub day: Style,
    pub day_today: Style,
    pub day_in_range: Style,
    pub day_selected: Style,
    /// Of another month. `None` leaves their places empty.
    pub day_outside: Option<Style>,
    pub text: Style,
    pub text_today: Style,
    pub text_in_range: Style,
    pub text_selected: Style,
    pub text_outside: Style,
    pub years: Style,
    pub year: Style,
    pub year_selected: Style,
    pub year_text: Style,
    pub year_text_selected: Style,
    /// Drawn in it while it is pressed.
    pub press: Option<crate::press::Press>,
}

const BACK: &str = "M15 18l-6-6 6-6";
const FORTH: &str = "M9 18l6-6-6-6";
const DOWN: &str = "M7 10l5 5 5-5";
/// How many years the list has on each side of the one on show.
const YEARS: i32 = 12;

fn when(on: bool, style: &Style) -> Style {
    if on { style.clone() } else { Style::NONE }
}

/// Where a key goes from a day of the grid.
pub fn step(from: Date, key: &str, shift: bool, first_weekday: u8) -> Option<Date> {
    let into_week = i64::from((from.weekday() + 7 - first_weekday % 7) % 7);
    Some(match key {
        "ArrowLeft" => from.add_days(-1),
        "ArrowRight" => from.add_days(1),
        "ArrowUp" => from.add_days(-7),
        "ArrowDown" => from.add_days(7),
        "Home" => from.add_days(-into_week),
        "End" => from.add_days(6 - into_week),
        "PageUp" => from.add_months(if shift { -12 } else { -1 }),
        "PageDown" => from.add_months(if shift { 12 } else { 1 }),
        _ => return None,
    })
}

#[derive(Clone)]
struct Grid {
    props: Props<CalendarProps>,
    look: &'static CalendarLook,
    /// The day the Tab key goes to.
    cursor: Value<Date>,
    refs: Rc<RefCell<HashMap<Date, ElementRef>>>,
}

impl Grid {
    fn allowed(&self, date: Date) -> bool {
        self.props.min().is_none_or(|min| date >= min)
            && self.props.max().is_none_or(|max| date <= max)
            && !(self.props.unavailable())(date)
    }
    fn end(&self) -> Option<Date> {
        self.props.end().and_then(|end| end.get())
    }
    fn is_chosen(&self, date: Date) -> bool {
        self.props.selected().get() == Some(date) || self.end() == Some(date)
    }
    fn is_between(&self, date: Date) -> bool {
        matches!((self.props.selected().get(), self.end()), (Some(a), Some(b)) if date > a && date < b)
    }
    /// The day on show that Tab goes to: the cursor, or the first of the month it is not in.
    fn stop(&self) -> Date {
        let (month, cursor) = (self.props.month().get(), self.cursor.get());
        if (cursor.year, cursor.month) == (month.year, month.month) { cursor } else { month.first_of_month() }
    }
    fn reference(&self, date: Date) -> ElementRef {
        self.refs.borrow_mut().entry(date).or_default().clone()
    }
    fn choose(&self, date: Date) {
        if !self.allowed(date) {
            return;
        }
        self.cursor.set(date);
        let month = self.props.month();
        if (date.year, date.month) != (month.get().year, month.get().month) {
            month.set(date.first_of_month());
        }
        match self.props.end() {
            Some(end) => match (self.props.selected().get(), end.get()) {
                (Some(start), None) if date >= start => end.set(Some(date)),
                _ => {
                    self.props.selected().set(Some(date));
                    end.set(None);
                }
            },
            None => self.props.selected().set(Some(date)),
        }
        self.props.on_select().call(date);
    }
    fn go(&self, to: Date) {
        let to = self.props.min().map_or(to, |min| to.max(min));
        let to = self.props.max().map_or(to, |max| to.min(max));
        self.cursor.set(to);
        let month = self.props.month();
        if (to.year, to.month) != (month.get().year, month.get().month) {
            month.set(to.first_of_month());
        }
        // The day has to be there and take the focus before it can have it.
        reactive::flush();
        self.reference(to).focus();
    }

    fn day(&self, date: Date) -> Template {
        let (grid, look) = (self.clone(), self.look);
        let month = self.props.month();
        let outside = {
            let month = month.clone();
            move || (date.year, date.month) != (month.get().year, month.get().month)
        };
        if look.day_outside.is_none() && outside() {
            return template! { <box role="gridcell" label="" style={look.cell.clone()} /> };
        }
        let reference = self.reference(date);
        let autofocus = self.props.autofocus();
        let out = outside.clone();
        let (a, b, c, d, e) = (grid.clone(), grid.clone(), grid.clone(), grid.clone(), grid.clone());
        let (f, g, h, i, j) = (grid.clone(), grid.clone(), grid.clone(), grid.clone(), grid.clone());
        let today = self.props.today() == date;
        let cell = move || {
            let (start, end) = (a.props.selected().get(), a.end());
            let ranged = end.is_some() && start != end;
            [
                look.cell.clone(),
                when(b.is_between(date), &look.cell_in_range),
                when(ranged && start == Some(date), &look.cell_start),
                when(ranged && end == Some(date), &look.cell_end),
            ]
        };
        let day = move || {
            [
                look.day.clone(),
                when(today, &look.day_today),
                when(c.is_between(date), &look.day_in_range),
                when(d.is_chosen(date), &look.day_selected),
                look.day_outside.clone().filter(|_| out()).unwrap_or(Style::NONE),
            ]
        };
        let text = move || {
            [
                look.text.clone(),
                when(outside(), &look.text_outside),
                when(today, &look.text_today),
                when(e.is_between(date), &look.text_in_range),
                when(f.is_chosen(date), &look.text_selected),
            ]
        };
        let (picked, number) = (grid.clone(), date.day.to_string());
        let Touch { press, release, layer } = touch(look.press);
        let leave = release.clone();
        template! {
            <box role="gridcell" label={number.clone()} chosen={picked.is_chosen(date)} style={cell()}>
                <button
                    ref={reference} label={g.props.names().full(date)} checked={h.is_chosen(date)}
                    focusable={i.stop() == date} autofocus={autofocus && i.stop() == date} disabled={!j.allowed(date)} style={day()}
                    on:click={|_| grid.choose(date)}
                    on:pointerdown={|e| press(e)} on:pointerup={|_| release()} on:pointerleave={|_| leave()}
                >
                    {layer.clone()}
                    <text style={text()}>{date.day.to_string()}</text>
                </button>
            </box>
        }
    }

    fn weeks(&self) -> Vec<Date> {
        let first = self.props.month().get().first_of_month();
        let into = i64::from((first.weekday() + 7 - self.props.first_weekday() % 7) % 7);
        let start = first.add_days(-into);
        let count = (into + i64::from(first.month_length())).div_euclid(7)
            + i64::from((into + i64::from(first.month_length())) % 7 != 0);
        (0..count).map(|week| start.add_days(week * 7)).collect()
    }

    fn keys(&self, event: &Event) {
        let to = step(self.stop(), &event.key.key, event.modifiers.shift, self.props.first_weekday());
        if let Some(to) = to {
            event.prevent_default();
            self.go(to);
        }
    }

    fn weekdays(&self) -> Template {
        let (look, names, first) = (self.look, self.props.names(), self.props.first_weekday() as usize);
        let head = move |i: usize| {
            let letter: String = names.weekdays[(i + first) % 7].chars().take(1).collect();
            template! { <box role="columnheader" style={look.weekday.clone()}><text style={look.weekday_text.clone()}>{letter.clone()}</text></box> }
        };
        Template::Fragment((0..7).map(head).collect())
    }

    fn month_grid(&self) -> Template {
        let (grid, look) = (self.clone(), self.look);
        let (weeks, keys, label) = (self.clone(), self.clone(), self.props.label());
        let heads = self.clone();
        template! {
            <box role="grid" label={label.clone()} on:keydown={|e| keys.keys(e)}>
                <box role="row" style={look.week.clone()}>
                    {heads.weekdays()}
                </box>
                {repeat(weeks.weeks(), |start| *start, |start| {
                    let grid = grid.clone();
                    template! {
                        <box role="row" style={look.week.clone()}>
                            {(0..7).map(|i| grid.day(start.add_days(i))).collect::<Vec<_>>()}
                        </box>
                    }
                })}
            </box>
        }
    }

    fn turn(&self, months: i32) {
        let month = self.props.month();
        month.set(month.get().first_of_month().add_months(months));
    }

    fn header(&self, years: Value<bool>) -> Template {
        let (look, props) = (self.look, self.props.clone());
        let title = move || format!("{} {}", props.names().month(props.month().get()), props.month().get().year);
        let (name, shown) = (title.clone(), title);
        let (back, forth) = (self.clone(), self.clone());
        template! {
            <box style={look.header.clone()}>
                <button label={format!("{}, choose a year", name())} style={look.title.clone()}
                    on:click={|_| years.update(|on| *on = !*on)}
                >
                    <text style={look.title_text.clone()}>{shown()}</text>
                    <icon path={DOWN} stroke={2.0} style={look.title_icon.clone()} />
                </button>
                <button label="Previous month" style={look.nav.clone()} on:click={|_| back.turn(-1)}>
                    <icon path={BACK} stroke={2.0} style={look.nav_icon.clone()} />
                </button>
                <button label="Next month" style={look.nav.clone()} on:click={|_| forth.turn(1)}>
                    <icon path={FORTH} stroke={2.0} style={look.nav_icon.clone()} />
                </button>
            </box>
        }
    }

    fn year_list(&self, open: Value<bool>) -> Template {
        let (grid, look) = (self.clone(), self.look);
        let now = self.props.month().get().year;
        let years: Vec<i32> = (now - YEARS..=now + YEARS)
            .filter(|y| self.props.min().is_none_or(|d| *y >= d.year) && self.props.max().is_none_or(|d| *y <= d.year))
            .collect();
        template! {
            <box role="group" label="Year" style={look.years.clone()}>
                {years.iter().map(|&year| {
                    let (month, open, cursor) = (grid.props.month(), open.clone(), grid.cursor.clone());
                    let chosen = year == now;
                    template! {
                        <button
                            label={year.to_string()} checked={chosen} autofocus={chosen}
                            style={[look.year.clone(), when(chosen, &look.year_selected)]}
                            on:click={|_| {
                                let to = month.get().add_months((year - month.get().year) * 12);
                                month.set(to);
                                cursor.set(to);
                                open.set(false);
                            }}
                        >
                            <text style={[look.year_text.clone(), when(chosen, &look.year_text_selected)]}>{year.to_string()}</text>
                        </button>
                    }
                }).collect::<Vec<_>>()}
            </box>
        }
    }
}

pub fn calendar(props: Props<CalendarProps>, look: &'static CalendarLook) -> Template {
    let start = props.selected().get().unwrap_or_else(|| {
        let (today, month) = (props.today(), props.month().get());
        if (today.year, today.month) == (month.year, month.month) { today } else { month.first_of_month() }
    });
    let grid = Grid { props: props.clone(), look, cursor: Value::new(start), refs: Rc::default() };
    let years = Value::new(false);
    let header = grid.clone();
    let body = {
        let (grid, years) = (grid.clone(), years.clone());
        move || if years.get() { grid.year_list(years.clone()) } else { grid.month_grid() }
    };
    template! {
        <box style={[look.base.clone(), props.style()]}>
            {(!props.bare()).then(|| header.header(years.clone()))}
            {body()}
        </box>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_go_there_and_back() {
        assert_eq!(Date::new(1970, 1, 1).days(), 0);
        assert_eq!(Date::new(2026, 12, 23).weekday(), 2);
        for days in (-800_000..800_000).step_by(997) {
            assert_eq!(Date::from_days(days).days(), days);
        }
        assert_eq!(Date::new(2024, 1, 31).add_months(1), Date::new(2024, 2, 29));
        assert_eq!(Date::new(2024, 1, 15).add_months(-1), Date::new(2023, 12, 15));
    }

    #[test]
    fn keys_move_as_in_a_date_grid() {
        let day = Date::new(2026, 12, 23);
        assert_eq!(step(day, "ArrowUp", false, 6), Some(Date::new(2026, 12, 16)));
        assert_eq!(step(day, "Home", false, 6), Some(Date::new(2026, 12, 20)));
        assert_eq!(step(day, "End", false, 0), Some(Date::new(2026, 12, 27)));
        assert_eq!(step(day, "PageDown", false, 0), Some(Date::new(2027, 1, 23)));
        assert_eq!(step(day, "PageUp", true, 0), Some(Date::new(2025, 12, 23)));
        assert_eq!(step(day, "a", false, 0), None);
    }
}

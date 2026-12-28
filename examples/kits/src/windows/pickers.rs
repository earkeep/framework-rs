use earkeep_framework::{prelude::*, style::Color};
use earkeep_framework_fluent::*;

use crate::page::{Framed, LINE, small};

stories! {
    title: "Windows/Pickers",
    rows: {
        "CalendarView": [calendar_view], "CalendarDatePicker": [calendar_date_picker, calendar_date_picker_open], "DatePicker": [date_picker, date_picker_open],
        "TimePicker": [time_picker, time_picker_open, time_field], "ColorPicker": [color_picker, color_picker_button, color_picker_open]
    }
}

fn day() -> Date {
    Date::new(2026, 3, 14)
}

#[story]
fn calendar_view() -> Story<Framed> {
    small(
        || {
            template! {
                <Calendar label="Day" month={Value::new(day())} selected={Value::new(Some(day()))} today={Date::new(2026, 3, 10)} />
            }
        },
        400.0,
    )
}
#[story]
fn calendar_date_picker() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <CalendarDatePicker label="Arrival" bind={Value::new(None)} />
                    <CalendarDatePicker label="Departure" bind={Value::new(Some(day()))} />
                    <CalendarDatePicker label="Disabled" bind={Value::new(None)} disabled />
                </box>
            }
        },
        110.0,
    )
}
#[story]
fn date_picker() -> Story<Framed> {
    small(
        || {
            template! {
                <DatePicker label="Date" bind={Value::new(Some(day()))} />
                <DatePicker label="Not set" bind={Value::new(None)} />
            }
        },
        180.0,
    )
}
#[story]
fn time_picker() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <TimePicker label="Start" bind={Value::new(Some(Time::new(9, 30)))} />
                    <TimePicker label="24 hours" bind={Value::new(Some(Time::new(17, 5)))} is_24h />
                    <TimePicker label="Not set" bind={Value::new(None)} />
                </box>
            }
        },
        270.0,
    )
}
#[story]
fn time_field() -> Story<Framed> {
    small(|| template! { <TimeField label="Typed time" bind={Value::new(Some(Time::new(8, 15)))} /> }, 110.0)
}
#[story]
fn color_picker() -> Story<Framed> {
    small(|| template! { <ColorPicker label="Colour" bind={Value::new(Color::hex(0x005f_b8ff))} /> }, 420.0)
}
#[story]
fn calendar_date_picker_open() -> Story<Framed> {
    small(
        || {
            super::stage(
                460.0,
                || template! { <box style={super::PANEL}><CalendarDatePicker label="Arrival, open" bind={Value::new(Some(day()))} today={Date::new(2026, 3, 10)} open={Value::new(true)} /></box> },
            )
        },
        460.0,
    )
}
#[story]
fn date_picker_open() -> Story<Framed> {
    small(
        || {
            super::stage(
                460.0,
                || template! { <box style={super::PANEL}><DatePicker label="Date, open" bind={Value::new(Some(day()))} open={Value::new(true)} /></box> },
            )
        },
        460.0,
    )
}
#[story]
fn time_picker_open() -> Story<Framed> {
    small(
        || {
            super::stage(
                480.0,
                || template! { <box style={super::PANEL}><TimePicker label="Time, open" bind={Value::new(Some(Time::new(9, 30)))} open={Value::new(true)} /></box> },
            )
        },
        480.0,
    )
}
#[story]
fn color_picker_button() -> Story<Framed> {
    small(|| template! { <ColorPickerButton label="Ink" bind={Value::new(Color::hex(0x005f_b8ff))} /> }, 100.0)
}
#[story]
fn color_picker_open() -> Story<Framed> {
    small(
        || {
            super::stage(
                460.0,
                || template! { <box style={super::PANEL}><ColorPickerButton label="Ink, open" bind={Value::new(Color::hex(0x005f_b8ff))} open={Value::new(true)} /></box> },
            )
        },
        460.0,
    )
}

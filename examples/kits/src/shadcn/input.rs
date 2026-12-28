use earkeep_framework::prelude::*;
use earkeep_framework_shadcn::*;

use super::{ROW, TOP, texts};
use crate::{
    icons,
    page::{Framed, small},
};

stories! {
    title: "shadcn/Input",
    rows: {
        "Input": [text_field_adorned, password_field, textarea],
        "Input OTP": [input_otp, input_otp_filled],
        "Checkbox": [checkbox_some],
        "Combobox": [combobox, combobox_open],
        "Select": [select_open],
        "Number field": [number_field],
        "Tokens": [token_field],
        "Calendar": [calendar, calendar_range],
        "Date picker": [date_picker, date_picker_open],
        "Time": [time_field, time_picker, time_picker_open],
    }
}

/// InputGroup in shadcn/ui.
#[story]
fn text_field_adorned() -> Story<Framed> {
    small(
        || {
            template! {
                <TextField label="Search" leading={Some(icons::star().into())} placeholder="Starred only" bind={Value::default()} />
                <TextField label="Price" prefix="EUR" suffix="per month" bind={Value::new("12".to_owned())} />
                <TextField label="Title" counter={Some(20usize)} bind={Value::new("Weekly planning".to_owned())} />
            }
        },
        280.0,
    )
}
#[story]
fn password_field() -> Story<Framed> {
    small(|| template! { <TextField label="Password" password bind={Value::new("correct horse".to_owned())} /> }, 100.0)
}
#[story]
fn textarea() -> Story<Framed> {
    small(
        || template! { <TextField label="Message" multiline placeholder="Type your message here." hint="Support reads it." bind={Value::default()} /> },
        190.0,
    )
}
/// Paste a code, and what is not part of it is left out.
#[story]
fn input_otp() -> Story<Framed> {
    small(|| template! { <InputOtp label="Code" bind={Value::new("12".to_owned())} /> }, 100.0)
}
#[story]
fn input_otp_filled() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={TOP}>
                    <InputOtp label="Code" bind={Value::new("123456".to_owned())} disabled />
                    <InputOtp label="PIN" length={4usize} group={0usize} bind={Value::new("2580".to_owned())} />
                </box>
            }
        },
        100.0,
    )
}
#[story]
fn checkbox_some() -> Story<Framed> {
    small(
        || template! { <box style={ROW}><Checkbox label="Some of them" bind={Value::new(false)} indeterminate={Value::new(true)} /></box> },
        70.0,
    )
}
#[story]
fn combobox() -> Story<Framed> {
    small(
        || {
            template! {
                <ComboBox
                    label="Framework" placeholder="Select a framework" none="Nothing found." bind={Value::default()}
                    options={texts(["Next.js", "SvelteKit", "Remix", "Astro"])}
                />
            }
        },
        260.0,
    )
}
#[story]
fn combobox_open() -> Story<Framed> {
    small(
        || template! { <ComboBox label="Framework" bind={Value::new("Remix".to_owned())} options={texts(["Next.js", "SvelteKit", "Remix", "Astro"])} open={Value::new(true)} /> },
        260.0,
    )
}
#[story]
fn select_open() -> Story<Framed> {
    small(
        || template! { <Select label="Fruit" options={texts(["Apple", "Banana", "Grapes"])} bind={Value::new(1)} open /> },
        220.0,
    )
}
#[story]
fn number_field() -> Story<Framed> {
    small(
        || {
            template! {
                <NumberField label="Seats" bind={Value::new(Some(4.0))} min={1.0} max={20.0} hint="Up to 20" />
                <NumberField label="Budget" bind={Value::new(Some(-5.0))} error={Some("It cannot be negative".to_owned())} />
            }
        },
        220.0,
    )
}
#[story]
fn token_field() -> Story<Framed> {
    small(
        || template! { <TokenField label="Labels" bind={Value::new(texts(["design", "urgent"]))} placeholder="Add one" /> },
        100.0,
    )
}

fn day() -> Date {
    Date::new(2026, 3, 12)
}
#[story]
fn calendar() -> Story<Framed> {
    small(
        || template! { <Calendar label="Due" month={Value::new(day())} selected={Value::new(Some(day()))} today={Date::new(2026, 3, 10)} /> },
        330.0,
    )
}
#[story]
fn calendar_range() -> Story<Framed> {
    small(
        || {
            template! {
                <Calendar
                    label="Stay" month={Value::new(day())} selected={Value::new(Some(day()))} end={Some(Value::new(Some(Date::new(2026, 3, 19))))}
                    today={Date::new(2026, 3, 10)}
                />
            }
        },
        330.0,
    )
}
#[story]
fn date_picker() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={TOP}>
                    <DatePicker label="Date of birth" bind={Value::new(None)} today={day()} />
                    <DatePicker label="Due" bind={Value::new(Some(day()))} today={day()} />
                </box>
            }
        },
        420.0,
    )
}
#[story]
fn date_picker_open() -> Story<Framed> {
    small(
        || template! { <DatePicker label="Due" bind={Value::new(Some(day()))} today={day()} open={Value::new(true)} /> },
        420.0,
    )
}
#[story]
fn time_field() -> Story<Framed> {
    small(|| template! { <TimeField label="Starts" is_24h bind={Value::new(Some(Time::new(9, 30)))} /> }, 100.0)
}
#[story]
fn time_picker() -> Story<Framed> {
    small(|| template! { <TimePicker label="Ends" bind={Value::new(Some(Time::new(17, 0)))} /> }, 320.0)
}
#[story]
fn time_picker_open() -> Story<Framed> {
    small(
        || template! { <TimePicker label="Ends" bind={Value::new(Some(Time::new(17, 0)))} open={Value::new(true)} /> },
        320.0,
    )
}

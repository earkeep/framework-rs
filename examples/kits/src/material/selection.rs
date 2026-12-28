use earkeep_framework::prelude::*;
use earkeep_framework_material::*;

use super::{COLUMN, ROW, TOP, texts};
use crate::{
    icons,
    page::{Framed, small},
};

fn day(day: u8) -> Date {
    Date::new(2026, 12, day)
}

fn commands() -> Vec<MenuItem> {
    vec![
        MenuItem::new("Copy", || {}).icon(icons::form()).keys("Ctrl+C"),
        MenuItem::new("Paste", || {}).keys("Ctrl+V").disabled(true),
        MenuItem::new("Delete", || {}).danger(),
    ]
}

stories! {
    title: "Material/Selection",
    rows: {
        "Checkbox": [checkboxes],
        "Radio button": [radio_buttons],
        "Switch": [switches, switch_icons],
        "Sliders": [sliders, range_slider, slider_sizes, slider_centered, slider_vertical],
        "Chips": [filter_chips, assist_and_suggestion_chips, input_chips],
        "Menus": [menu, menu_open, menu_vibrant, menu_vibrant_open, context_menu, context_menu_open, menu_bar, menu_bar_open],
        "Date pickers": [date_picker_docked, date_picker_docked_open, date_input, calendar, date_range, date_picker_modal],
        "Time pickers": [time_picker_dial, time_picker_24_hours, time_input],
    }
}

#[story]
fn checkboxes() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Checkbox label="Unchecked" bind={Value::new(false)} />
                    <Checkbox label="Checked" bind={Value::new(true)} />
                <Checkbox label="Some" bind={Value::new(false)} indeterminate={Value::new(true)} />
                    <Checkbox label="Off" bind={Value::new(true)} disabled />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn radio_buttons() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={TOP}>
                    <RadioGroup label="Size" options={texts(["Small", "Medium", "Large"])} bind={Value::new(1)} />
                    <RadioGroup label="Off" options={texts(["One", "Two"])} bind={Value::new(0)} disabled />
                </box>
            }
        },
        180.0,
    )
}

#[story]
fn switches() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Switch label="Off" bind={Value::new(false)} />
                    <Switch label="On" bind={Value::new(true)} />
                    <Switch label="Disabled off" bind={Value::new(false)} disabled />
                    <Switch label="Disabled on" bind={Value::new(true)} disabled />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn switch_icons() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Switch label="Off" icons bind={Value::new(false)} />
                    <Switch label="On" icons bind={Value::new(true)} />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn slider_sizes() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={COLUMN}>
                    <Slider label="Small" size={Some(ControlSize::Small)} bind={Value::new(0.4)} />
                    <Slider label="Medium" size={Some(ControlSize::Medium)} icon={icons::sliders()} bind={Value::new(0.5)} />
                    <Slider label="Large" size={Some(ControlSize::Large)} icon={icons::plus()} bind={Value::new(0.6)} />
                    <Slider label="Extra large" size={Some(ControlSize::ExtraLarge)} icon={icons::form()} bind={Value::new(0.7)} />
                </box>
            }
        },
        340.0,
    )
}

#[story]
fn slider_centered() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={COLUMN}>
                    <Slider label="Balance" centered min={-1.0_f32} bind={Value::new(-0.4)} />
                    <Slider label="Tilt" centered min={-5.0_f32} max={5.0} step={1.0} bind={Value::new(3.0)} />
                </box>
            }
        },
        160.0,
    )
}

#[story]
fn slider_vertical() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Slider label="Volume" vertical bind={Value::new(0.6)} />
                    <Slider label="Bass" vertical size={Some(ControlSize::Medium)} icon={icons::sliders()} bind={Value::new(0.4)} />
                    <Slider label="Pan" vertical centered min={-1.0_f32} bind={Value::new(0.5)} />
                </box>
            }
        },
        260.0,
    )
}

#[story]
fn sliders() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={COLUMN}>
                    <Slider label="Volume" bind={Value::new(0.4)} />
                    <Slider label="Rating" bind={Value::new(3.0)} max={5.0} step={1.0} />
                    <Slider label="Off" bind={Value::new(0.7)} disabled />
                </box>
            }
        },
        200.0,
    )
}

#[story]
fn range_slider() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={COLUMN}>
                    <RangeSlider label="Price" low={Value::new(20.0)} high={Value::new(70.0)} max={100.0} />
                    <RangeSlider label="Hours" low={Value::new(2.0)} high={Value::new(6.0)} max={8.0} step={1.0} />
                </box>
            }
        },
        140.0,
    )
}

#[story]
fn filter_chips() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Chip label="Unread" bind={Value::new(false)} />
                    <Chip label="With files" bind={Value::new(true)} />
                    <Chip label="Mine" icon={icons::form()} bind={Value::new(false)} />
                    <Chip label="Elevated" bind={Value::new(false)} elevated />
                    <Chip label="Off" bind={Value::new(false)} disabled />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn assist_and_suggestion_chips() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <AssistChip label="Add to calendar" icon={icons::plus()} />
                    <AssistChip label="Share" elevated />
                    <SuggestionChip label="Sounds good" />
                    <SuggestionChip label="Off" disabled />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn input_chips() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <InputChip label="Alex Doe" on_remove={Callback::new(|()| {})} />
                    <InputChip label="Sam Roe" selected on_remove={Callback::new(|()| {})} />
                    <InputChip label="Kim Poe" />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn menu() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <MenuButton text="More" items={commands()} />
                </box>
            }
        },
        320.0,
    )
}

#[story]
fn menu_vibrant() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <VibrantMenuButton text="Format" items={grouped()} />
                </box>
            }
        },
        320.0,
    )
}

fn grouped() -> Vec<MenuItem> {
    vec![
        MenuItem::new("Bold", || {}).chosen(true),
        MenuItem::new("Italic", || {}),
        MenuItem::new("Cut", || {}).group().icon(icons::form()),
        MenuItem::new("Paste", || {}).icon(icons::plus()),
    ]
}

#[story]
fn context_menu() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <ContextMenu label="File" entries={vec![Entry::Item(MenuItem::new("Copy", || {})), Entry::Separator, Entry::Item(MenuItem::new("Delete", || {}).danger())]}>
                        <Card><text>"Press the second button"</text></Card>
                    </ContextMenu>
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn menu_bar() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <MenuBar label="Main" menus={vec![("File".to_owned(), vec![Entry::Item(MenuItem::new("New", || {}))]), ("Edit".to_owned(), vec![Entry::Item(MenuItem::new("Undo", || {}))])]} />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn date_picker_docked() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <DatePicker label="Start" bind={Value::new(Some(day(23)))} today={day(23)} />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn menu_open() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <MenuButton text="More" items={commands()} open={Some(Value::new(true))} />
                </box>
            }
        },
        320.0,
    )
}

#[story]
fn menu_vibrant_open() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <VibrantMenuButton text="Format" items={grouped()} open={Some(Value::new(true))} />
                </box>
            }
        },
        320.0,
    )
}

#[story]
fn context_menu_open() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <ContextMenu label="File" open entries={vec![Entry::Item(MenuItem::new("Copy", || {})), Entry::Separator, Entry::Item(MenuItem::new("Delete", || {}).danger())]}>
                        <Card><text>"Press the second button"</text></Card>
                    </ContextMenu>
                </box>
            }
        },
        260.0,
    )
}

#[story]
fn menu_bar_open() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <MenuBar label="Main" open={Some(0usize)} menus={vec![("File".to_owned(), vec![Entry::Item(MenuItem::new("New", || {})), Entry::Item(MenuItem::new("Save", || {}))]), ("Edit".to_owned(), vec![Entry::Item(MenuItem::new("Undo", || {}))])]} />
                </box>
            }
        },
        260.0,
    )
}

#[story]
fn date_picker_docked_open() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <DatePicker label="Start" open bind={Value::new(Some(day(23)))} today={day(23)} />
                </box>
            }
        },
        520.0,
    )
}

#[story]
fn date_input() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <DateInput label="Born" bind={Value::new(None)} />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn calendar() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Calendar label="Date" month={Value::new(day(1))} selected={Value::new(Some(day(17)))} today={day(23)} />
                </box>
            }
        },
        400.0,
    )
}

#[story]
fn date_range() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Calendar label="Stay" month={Value::new(day(1))} selected={Value::new(Some(day(9)))} end={Some(Value::new(Some(day(15))))} today={day(23)} />
                </box>
            }
        },
        400.0,
    )
}

#[story]
fn date_picker_modal() -> Story<Framed> {
    small(
        || template! { <DatePickerDialog title="Select date" open={Value::new(true)} bind={Value::new(Some(day(17)))} today={day(23)} /> },
        620.0,
    )
}

#[story]
fn time_picker_dial() -> Story<Framed> {
    small(
        || template! { <TimePickerDialog title="Select time" open={Value::new(true)} bind={Value::new(Some(Time { hour: 7, minute: 15 }))} /> },
        640.0,
    )
}

#[story]
fn time_picker_24_hours() -> Story<Framed> {
    small(
        || template! { <TimePickerDialog title="Select time" open={Value::new(true)} bind={Value::new(Some(Time { hour: 19, minute: 0 }))} is_24h /> },
        640.0,
    )
}

#[story]
fn time_input() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={TOP}>
                    <TimeField label="Starts" bind={Value::new(Some(Time { hour: 9, minute: 30 }))} />
                    <TimePicker label="Ends" bind={Value::new(Some(Time { hour: 10, minute: 0 }))} />
                </box>
            }
        },
        130.0,
    )
}

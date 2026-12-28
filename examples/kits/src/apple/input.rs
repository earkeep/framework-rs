use earkeep_framework::prelude::*;
use earkeep_framework_apple::*;

use super::{ROW, TOP, WIDE, texts};
use crate::{
    icons,
    page::{Framed, small},
};

stories! {
    title: "Apple/Selection and input",
    rows: {
        "Color wells": [color_well],
        "Combo boxes": [combo_box, combo_box_open],
        "Image wells": [image_well_empty, image_well_filled],
        "Pickers": [date_picker, calendar, time_field, time_picker],
        "Segmented controls": [segmented, segmented_disabled, segmented_many, segmented_icons],
        "Sliders": [slider, slider_disabled, tick_slider, vertical_slider, circular_slider, slider_sizes, slider_centered_and_icon],
        "Steppers": [stepper, stepper_at_the_end, number_field],
        "Text fields": [text_field, text_field_error, text_field_disabled, password_field, text_field_adorned],
        "Toggles": [switch, mini_switch, checkbox, radio_group],
    }
}

#[story]
fn color_well() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={TOP}>
                    <ColorWell label="Highlight" bind={Value::new(0xff8d28ff)} />
                    <ColorWell label="Ink" bind={Value::new(0x0088ffff)} disabled />
                </box>
            }
        },
        70.0,
    )
}
#[story]
fn combo_box() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={TOP}>
                    <ComboBox label="Font" bind={Value::new("Menlo".to_owned())} options={texts(["Menlo", "Monaco", "Courier"])} style={WIDE} />
                </box>
            }
        },
        100.0,
    )
}
#[story]
fn image_well_empty() -> Story<Framed> {
    small(|| template! { <box style={TOP}><ImageWell label="Cover" bind={Value::new(None)} /></box> }, 120.0)
}
#[story]
fn image_well_filled() -> Story<Framed> {
    small(
        || template! { <box style={TOP}><ImageWell label="Cover" bind={Value::new(Some(icons::star().into()))} /></box> },
        120.0,
    )
}

fn day() -> Date {
    Date::new(2026, 3, 12)
}
#[story]
fn date_picker() -> Story<Framed> {
    small(
        || template! { <box style={TOP}><DatePicker label="Due" bind={Value::new(Some(day()))} today={day()} /></box> },
        70.0,
    )
}
#[story]
fn calendar() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={TOP}>
                    <Calendar label="Due" month={Value::new(day())} selected={Value::new(Some(day()))} today={Date::new(2026, 3, 10)} />
                </box>
            }
        },
        320.0,
    )
}
#[story]
fn time_field() -> Story<Framed> {
    small(|| template! { <TimeField label="Starts" is_24h bind={Value::new(Some(Time::new(9, 30)))} /> }, 90.0)
}
#[story]
fn time_picker() -> Story<Framed> {
    small(
        || template! { <box style={TOP}><TimePicker label="Ends" bind={Value::new(Some(Time::new(17, 0)))} /></box> },
        90.0,
    )
}

#[story]
fn segmented() -> Story<Framed> {
    small(
        || template! { <box style={ROW}><Segmented label="View" options={texts(["Day", "Week", "Month"])} bind={Value::new(0)} /></box> },
        70.0,
    )
}
#[story]
fn segmented_disabled() -> Story<Framed> {
    small(
        || template! { <box style={ROW}><Segmented label="View" disabled options={texts(["Day", "Week", "Month"])} bind={Value::new(1)} /></box> },
        70.0,
    )
}
#[story]
fn segmented_many() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}><SegmentedMany label="Text style" options={texts(["Bold", "Italic", "Underline"])} bind={Value::new(vec![0, 2])} /></box>
            }
        },
        70.0,
    )
}

#[story]
fn slider() -> Story<Framed> {
    small(|| template! { <Slider label="Volume" bind={Value::new(0.6)} /> }, 70.0)
}
#[story]
fn slider_disabled() -> Story<Framed> {
    small(|| template! { <Slider label="Volume" bind={Value::new(0.3)} disabled /> }, 70.0)
}
#[story]
fn tick_slider() -> Story<Framed> {
    small(
        || {
            template! {
                <TickSlider label="Speed" max={4.0} bind={Value::new(2.0)} labels={texts(["Slow", "Normal", "Fast"])} />
            }
        },
        80.0,
    )
}
#[story]
fn vertical_slider() -> Story<Framed> {
    small(|| template! { <box style={ROW}><VerticalSlider label="Gain" bind={Value::new(0.7)} /></box> }, 170.0)
}
#[story]
fn circular_slider() -> Story<Framed> {
    small(
        || template! { <box style={ROW}><CircularSlider label="Angle" max={360.0} bind={Value::new(90.0)} /></box> },
        90.0,
    )
}

#[story]
fn stepper() -> Story<Framed> {
    small(|| template! { <box style={ROW}><Stepper label="Copies" bind={Value::new(2)} max={9} /></box> }, 70.0)
}
#[story]
fn stepper_at_the_end() -> Story<Framed> {
    small(|| template! { <box style={ROW}><Stepper label="Copies" bind={Value::new(9)} max={9} /></box> }, 70.0)
}
#[story]
fn number_field() -> Story<Framed> {
    small(
        || template! { <box style={TOP}><NumberField label="Pages" bind={Value::new(Some(12.0))} min={1.0} /></box> },
        90.0,
    )
}

#[story]
fn text_field() -> Story<Framed> {
    small(
        || template! { <TextField label="Name" placeholder="Your name" bind={Value::default()} hint="As on the invoice." /> },
        110.0,
    )
}
#[story]
fn text_field_error() -> Story<Framed> {
    small(
        || template! { <TextField label="Email" bind={Value::new("sam@".to_owned())} error={Some("This is not a whole address".to_owned())} /> },
        110.0,
    )
}
#[story]
fn text_field_disabled() -> Story<Framed> {
    small(|| template! { <TextField label="Server" bind={Value::new("example.com".to_owned())} disabled /> }, 90.0)
}

#[story]
fn password_field() -> Story<Framed> {
    small(|| template! { <TextField label="Password" password bind={Value::new("hunter2".to_owned())} /> }, 90.0)
}

#[story]
fn switch() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Switch label="On" bind={Value::new(true)} />
                    <Switch label="Off" bind={Value::new(false)} />
                    <Switch label="On, disabled" bind={Value::new(true)} disabled />
                    <Switch label="Off, disabled" bind={Value::new(false)} disabled />
                </box>
            }
        },
        70.0,
    )
}
#[story]
fn mini_switch() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <MiniSwitch label="On" bind={Value::new(true)} />
                    <MiniSwitch label="Off" bind={Value::new(false)} />
                </box>
            }
        },
        70.0,
    )
}
#[story]
fn checkbox() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Checkbox label="Send a copy" bind={Value::new(true)} />
                    <Checkbox label="Keep it" bind={Value::new(false)} />
                    <Checkbox label="Some of them" bind={Value::new(false)} indeterminate={Value::new(true)} />
                    <Checkbox label="Not now" bind={Value::new(true)} disabled />
                </box>
            }
        },
        70.0,
    )
}
#[story]
fn radio_group() -> Story<Framed> {
    small(
        || template! { <RadioGroup label="Size" options={texts(["Small", "Medium", "Large"])} bind={Value::new(1)} /> },
        130.0,
    )
}

#[story]
fn combo_box_open() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={TOP}>
                    <ComboBox label="Font" bind={Value::new("Menlo".to_owned())} options={texts(["Menlo", "Monaco", "Courier"])} style={WIDE} open={Value::new(true)} />
                </box>
            }
        },
        200.0,
    )
}

#[story]
fn segmented_icons() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={TOP}>
                    <Segmented label="View" options={texts(["List", "Starred"])} icons={vec![icons::rows().into(), icons::star().into()]} bind={Value::new(0)} />
                </box>
            }
        },
        70.0,
    )
}

#[story]
fn slider_sizes() -> Story<Framed> {
    small(
        || {
            template! {
                <Slider label="Mini" size={Some(ControlSize::ExtraSmall)} bind={Value::new(0.3)} />
                <Slider label="Small" size={Some(ControlSize::Small)} bind={Value::new(0.45)} />
                <Slider label="Regular" bind={Value::new(0.6)} />
                <Slider label="Large" size={Some(ControlSize::Large)} bind={Value::new(0.75)} />
            }
        },
        170.0,
    )
}

#[story]
fn slider_centered_and_icon() -> Story<Framed> {
    small(
        || {
            template! {
                <Slider label="Balance" centered min={-1.0f32} bind={Value::new(-0.5)} />
                <Slider label="Volume" icon={Some(icons::bell().into())} bind={Value::new(0.6)} />
                <box style={TOP}>
                    <Slider label="Tilt" vertical centered bind={Value::new(0.8)} />
                    <Slider label="Level" vertical icon={Some(icons::star().into())} bind={Value::new(0.4)} />
                </box>
            }
        },
        260.0,
    )
}

#[story]
fn text_field_adorned() -> Story<Framed> {
    small(
        || {
            let clear = Children::new(
                || template! { <IconButton icon={icons::trash()} label="Clear" size={Some(ControlSize::Small)} /> },
            );
            template! {
                <TextField label="Find" leading={Some(icons::star().into())} placeholder="Name" bind={Value::default()} />
                <TextField label="Price" prefix="EUR" suffix="per month" bind={Value::new("12".to_owned())} />
                <TextField label="Title" trailing={Some(clear.clone())} counter={Some(20usize)} bind={Value::new("Weekly planning".to_owned())} />
            }
        },
        240.0,
    )
}

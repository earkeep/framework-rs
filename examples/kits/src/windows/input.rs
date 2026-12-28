use earkeep_framework::prelude::*;
use earkeep_framework_fluent::*;

use crate::{
    icons,
    page::{Framed, LINE, small},
};

stories! {
    title: "Windows/Basic input",
    rows: {
        "CheckBox": [check_box_three_states], "DropDownButton": [drop_down_button, drop_down_button_open], "SplitButton": [split_button, split_button_open], "ToggleButton": [toggle_button],
        "RepeatButton": [repeat_button], "HyperlinkButton": [hyperlink_button], "ToggleSwitch": [toggle_switch],
        "RatingControl": [rating, rating_read_only], "Slider": [slider_ticks, slider_vertical], "RadioButtons": [radio_columns], "NumberBox": [number_box, number_box_states, number_box_compact],
        "ComboBox": [combo_box, combo_box_open, select_open], "AutoSuggestBox": [auto_suggest_box, auto_suggest_box_open, token_field], "PasswordBox": [password_box]
    }
}

fn entries() -> Vec<Entry> {
    vec![Entry::item("Reply", || {}), Entry::item("Reply all", || {}), Entry::item("Forward", || {})]
}

fn fruit() -> Vec<String> {
    ["Apple", "Apricot", "Banana", "Cherry"].map(str::to_owned).to_vec()
}

#[story]
fn drop_down_button() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <DropDownButton text="Email" entries={entries()} />
                    <DropDownButton text="Email" entries={entries()} icon={icons::message()} />
                    <DropDownButton text="Email" entries={entries()} disabled />
                </box>
            }
        },
        220.0,
    )
}
#[story]
fn split_button() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <SplitButton text="Reply" entries={entries()} />
                    <SplitButton text="Numbering" entries={entries()} checked={Some(Value::new(true))} />
                    <SplitButton text="Disabled" entries={entries()} disabled />
                </box>
            }
        },
        220.0,
    )
}
#[story]
fn toggle_button() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <ToggleButton bind={Value::new(false)}>"Off"</ToggleButton>
                    <ToggleButton bind={Value::new(true)}>"On"</ToggleButton>
                    <ToggleButton bind={Value::new(true)} label="Starred" icon={icons::star()} />
                    <ToggleButton bind={Value::new(true)} disabled>"Disabled"</ToggleButton>
                </box>
            }
        },
        90.0,
    )
}
#[story]
fn repeat_button() -> Story<Framed> {
    small(
        || {
            let count = Value::new(0);
            let add = count.clone();
            template! {
                <box style={LINE}>
                    <RepeatButton on:click={|_| add.update(|c| *c += 1)}>"Hold to count"</RepeatButton>
                    <text>{format!("{} times", count.get())}</text>
                </box>
            }
        },
        90.0,
    )
}
#[story]
fn hyperlink_button() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <HyperlinkButton text="Privacy statement" />
                    <HyperlinkButton text="Disabled" disabled />
                </box>
            }
        },
        90.0,
    )
}
#[story]
fn toggle_switch() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <ToggleSwitch header="Wi-Fi" bind={Value::new(true)} />
                    <ToggleSwitch header="Bluetooth" bind={Value::new(false)} />
                    <ToggleSwitch header="Airplane mode" bind={Value::new(false)} on="Working" off="Do work" />
                    <ToggleSwitch header="Disabled" bind={Value::new(true)} disabled />
                </box>
            }
        },
        100.0,
    )
}
#[story]
fn rating() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <RatingControl label="Your rating" bind={Value::new(0)} caption="Not rated" />
                    <RatingControl label="Your rating" bind={Value::new(3)} />
                </box>
            }
        },
        90.0,
    )
}
#[story]
fn rating_read_only() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <RatingControl label="Average" bind={Value::new(4)} read_only caption="312 ratings" />
                    <RatingControl label="What others gave" bind={Value::new(0)} average={3.5} caption="3.5, 312 ratings" />
                    <RatingControl label="Disabled" bind={Value::new(2)} disabled />
                </box>
            }
        },
        130.0,
    )
}
#[story]
fn number_box() -> Story<Framed> {
    small(|| template! { <NumberField label="Copies" bind={Value::new(Some(2.0))} min={0.0} max={99.0} /> }, 120.0)
}
#[story]
fn number_box_states() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <NumberField label="Empty" bind={Value::new(None)} placeholder="Type a sum" />
                    <NumberField label="Wrong" bind={Value::new(Some(120.0))} error={Some("At most 100".to_owned())} />
                    <NumberField label="Disabled" bind={Value::new(Some(5.0))} disabled />
                </box>
            }
        },
        270.0,
    )
}
#[story]
fn combo_box() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <ComboBox label="Fruit" bind={Value::new("Banana".to_owned())} options={fruit()} />
                    <ComboBox label="Disabled" bind={Value::new(String::new())} options={fruit()} placeholder="Pick one" disabled />
                </box>
            }
        },
        250.0,
    )
}
#[story]
fn auto_suggest_box() -> Story<Framed> {
    small(
        || {
            template! {
                <AutoSuggestBox label="Search fruit" bind={Value::new("Ap".to_owned())} options={fruit()} none="No results found" />
            }
        },
        250.0,
    )
}
#[story]
fn token_field() -> Story<Framed> {
    small(
        || {
            template! {
                <TokenField label="Fruit" bind={Value::new(vec!["Apple".to_owned(), "Cherry".to_owned()])} options={fruit()} />
            }
        },
        250.0,
    )
}
#[story]
fn password_box() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <TextField label="Password" bind={Value::new("correct horse".to_owned())} password />
                    <TextField label="Shown" bind={Value::new("correct horse".to_owned())} password shown={Value::new(true)} />
                </box>
            }
        },
        210.0,
    )
}
#[story]
fn check_box_three_states() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <Checkbox label="Unchecked" bind={Value::new(false)} />
                    <Checkbox label="Checked" bind={Value::new(true)} />
                    <Checkbox label="Some of them" bind={Value::new(false)} indeterminate={Value::new(true)} />
                </box>
            }
        },
        90.0,
    )
}
#[story]
fn slider_ticks() -> Story<Framed> {
    small(
        || {
            template! {
                <TickSlider label="Volume" bind={Value::new(40.0)} max={100.0} step={10.0} ticks={10.0} />
                <Slider label="Brightness" bind={Value::new(0.7)} />
            }
        },
        130.0,
    )
}
#[story]
fn radio_columns() -> Story<Framed> {
    small(
        || {
            let colours = ["Red", "Green", "Blue", "Yellow", "Violet", "Orange"].map(str::to_owned).to_vec();
            template! { <RadioButtons label="Colour" options={colours.clone()} bind={Value::new(1usize)} columns={3usize} /> }
        },
        140.0,
    )
}
#[story]
fn drop_down_button_open() -> Story<Framed> {
    small(
        || {
            super::stage(
                260.0,
                || template! { <box style={super::PANEL}><DropDownButton text="Email" entries={entries()} open={Value::new(true)} /></box> },
            )
        },
        260.0,
    )
}
#[story]
fn split_button_open() -> Story<Framed> {
    small(
        || {
            super::stage(
                260.0,
                || template! { <box style={super::PANEL}><SplitButton text="Reply" entries={entries()} open={Value::new(true)} /></box> },
            )
        },
        260.0,
    )
}
#[story]
fn combo_box_open() -> Story<Framed> {
    small(
        || {
            super::stage(
                260.0,
                || template! { <box style={super::PANEL}><ComboBox label="Fruit, open" bind={Value::new(String::new())} options={fruit()} open={Value::new(true)} /></box> },
            )
        },
        260.0,
    )
}
/// The list opens over the box.
#[story]
fn select_open() -> Story<Framed> {
    small(
        || {
            super::stage(
                260.0,
                || template! { <box style={ABOVE} /> <box style={super::PANEL}><Select label="Chosen item in place" options={fruit()} bind={Value::new(2usize)} open /></box> },
            )
        },
        260.0,
    )
}
const ABOVE: Style = css! { height: 60px; };
#[story]
fn auto_suggest_box_open() -> Story<Framed> {
    small(
        || {
            super::stage(
                260.0,
                || template! { <box style={super::PANEL}><AutoSuggestBox label="Search, open" bind={Value::new("Ap".to_owned())} options={fruit()} open={Value::new(true)} /></box> },
            )
        },
        260.0,
    )
}
/// The buttons come in a flyout while the field has the focus.
#[story]
fn number_box_compact() -> Story<Framed> {
    small(
        || template! { <NumberField label="Narrow" bind={Value::new(Some(8.0))} compact style={NARROW_BOX} /> },
        150.0,
    )
}
const NARROW_BOX: Style = css! { width: 120px; align-self: flex-start; };
#[story]
fn slider_vertical() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <Slider label="Bass" bind={Value::new(0.3)} vertical />
                    <Slider label="Middle" bind={Value::new(0.6)} vertical />
                    <Slider label="Disabled" bind={Value::new(0.5)} vertical disabled />
                </box>
            }
        },
        210.0,
    )
}

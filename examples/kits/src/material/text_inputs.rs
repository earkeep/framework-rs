use earkeep_framework::prelude::*;
use earkeep_framework_material::*;

use super::{ROW, TOP, WIDE, texts};
use crate::{
    icons,
    page::{Framed, framed, small},
};

fn clear() -> Template {
    template! { <IconButton label="Clear" icon={icons::plus()} /> }
}

#[story]
fn text_field_icons() -> Story<Framed> {
    framed(
        || {
            template! {
                <box style={TOP}>
                    <TextField label="Search" leading={icons::sliders()} bind={Value::new(String::new())} style={WIDE} />
                    <TextField label="Title" leading={icons::form()} trailing={Children::new(clear)} bind={Value::new("Notes".to_owned())} style={WIDE} />
                    <OutlinedTextField label="Search" leading={icons::sliders()} bind={Value::new(String::new())} style={WIDE} />
                    <OutlinedTextField label="Title" trailing={Children::new(clear)} bind={Value::new("Notes".to_owned())} style={WIDE} />
                </box>
            }
        },
        200.0,
    )
}

#[story]
fn text_field_affixes() -> Story<Framed> {
    framed(
        || {
            template! {
                <box style={TOP}>
                    <TextField label="Price" prefix="$" suffix="USD" bind={Value::new("120".to_owned())} style={WIDE} />
                    <OutlinedTextField label="Weight" suffix="kg" bind={Value::new("12".to_owned())} style={WIDE} />
                    <TextField label="Name" counter={20} hint="As on the card" bind={Value::new("Alex".to_owned())} style={WIDE} />
                    <OutlinedTextField label="Code" counter={4} bind={Value::new("123456".to_owned())} style={WIDE} />
                </box>
            }
        },
        220.0,
    )
}

stories! {
    title: "Material/Text inputs",
    rows: {
        "Text fields": [text_field_filled, text_field_outlined, text_field_icons, text_field_affixes, password_fields, other_fields, select_open, combo_box_open],
        "Search": [search_bar, search_view],
    }
}

#[story]
fn text_field_filled() -> Story<Framed> {
    framed(
        || {
            template! {
                <box style={TOP}>
                    <TextField label="Name" bind={Value::new(String::new())} style={WIDE} />
                    <TextField label="Email" bind={Value::new("alex@example.com".to_owned())} hint="We do not share it" style={WIDE} />
                    <TextField label="Password" bind={Value::new("x".to_owned())} error={Some("Too short".to_owned())} style={WIDE} />
                    <TextField label="Off" bind={Value::new(String::new())} disabled style={WIDE} />
                </box>
            }
        },
        200.0,
    )
}

#[story]
fn text_field_outlined() -> Story<Framed> {
    framed(
        || {
            template! {
                <box style={TOP}>
                    <OutlinedTextField label="Name" bind={Value::new(String::new())} style={WIDE} />
                    <OutlinedTextField label="Email" bind={Value::new("alex@example.com".to_owned())} hint="We do not share it" style={WIDE} />
                    <OutlinedTextField label="Password" bind={Value::new("x".to_owned())} error={Some("Too short".to_owned())} style={WIDE} />
                </box>
            }
        },
        200.0,
    )
}

#[story]
fn other_fields() -> Story<Framed> {
    framed(
        || {
            template! {
                <box style={TOP}>
                    <Select label="Brand" options={texts(["Plain", "Teal", "Plum"])} bind={Value::new(0)} style={WIDE} />
                    <ComboBox label="City" options={texts(["Brno", "Prague"])} bind={Value::new(String::new())} />
                    <NumberField label="Copies" bind={Value::new(Some(2.0))} />
                    <TokenField label="To" bind={Value::new(texts(["Alex", "Sam"]))} />
                </box>
            }
        },
        340.0,
    )
}

#[story]
fn select_open() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Select label="Brand" options={texts(["Plain", "Teal", "Plum"])} bind={Value::new(1)} open style={WIDE} />
                </box>
            }
        },
        300.0,
    )
}

#[story]
fn combo_box_open() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <ComboBox label="City" options={texts(["Brno", "Prague"])} bind={Value::new(String::new())} open={Value::new(true)} />
                </box>
            }
        },
        300.0,
    )
}

#[story]
fn search_view() -> Story<Framed> {
    small(
        || {
            template! {
                <SearchView label="Search mail" open={Value::new(true)} bind={Value::new("a".to_owned())}
                    options={texts(["Agenda", "Alex Doe", "Invoices", "Sam Roe"])} />
            }
        },
        340.0,
    )
}

#[story]
fn search_bar() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <SearchBar label="Search mail" bind={Value::new(String::new())} style={WIDE} />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn password_fields() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={TOP}>
                    <TextField label="Password" password bind={Value::new("secret".to_owned())} style={WIDE} />
                    <OutlinedTextField label="Shown" password shown={Value::new(true)} bind={Value::new("secret".to_owned())} style={WIDE} />
                </box>
            }
        },
        210.0,
    )
}

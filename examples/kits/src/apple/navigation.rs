use earkeep_framework::prelude::*;
use earkeep_framework_apple::*;

use super::{TOP, texts};
use crate::{
    icons,
    page::{Framed, framed, small},
};

stories! {
    title: "Apple/Navigation and search",
    rows: {
        "Path controls": [path_control],
        "Search fields": [search_field, search_field_filled, search_field_with_scopes],
        "Sidebars": [sidebar, sidebar_section_closed],
        "Tab bars": [tab_bar],
        "Token fields": [token_field],
    }
}

#[story]
fn path_control() -> Story<Framed> {
    small(
        || template! { <PathControl label="Path" path={texts(["Macintosh HD", "Users", "sam", "Notes.md"])} icon={Some(icons::form().into())} /> },
        60.0,
    )
}

#[story]
fn search_field() -> Story<Framed> {
    small(|| template! { <SearchField bind={Value::default()} /> }, 70.0)
}
#[story]
fn search_field_filled() -> Story<Framed> {
    small(|| template! { <SearchField bind={Value::new("invoices".to_owned())} /> }, 70.0)
}
#[story]
fn search_field_with_scopes() -> Story<Framed> {
    small(
        || template! { <SearchField bind={Value::new("march".to_owned())} scopes={texts(["This folder", "Everywhere"])} /> },
        100.0,
    )
}

fn sections() -> Vec<SidebarSection> {
    vec![
        SidebarSection::new(
            "",
            vec![Place::new("Inbox", icons::message()).count(3), Place::new("Today", icons::star())],
        ),
        SidebarSection::new("Folders", vec![Place::new("Work", icons::form()), Place::new("Home", icons::rows())]),
    ]
}
#[story]
fn sidebar() -> Story<Framed> {
    framed(
        || template! { <box style={TOP}><Sidebar label="Mailboxes" sections={sections()} bind={Value::new(0)} style={SIDE} /></box> },
        300.0,
    )
}
#[story]
fn sidebar_section_closed() -> Story<Framed> {
    framed(
        || {
            template! {
                <box style={TOP}>
                    <Sidebar label="Mailboxes" sections={sections()} bind={Value::new(1)} closed={Value::new(texts(["Folders"]))} style={SIDE} />
                </box>
            }
        },
        300.0,
    )
}
const SIDE: Style = css! { width: 210px; height: 260px; };

#[story]
fn tab_bar() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={BOTTOM}>
                    <TabBar label="Sections" bind={Value::new(0)} places={vec![
                        Place::new("Today", icons::star()), Place::new("Inbox", icons::message()).count(2),
                        Place::new("Settings", icons::sliders()),
                    ]} />
                </box>
            }
        },
        120.0,
    )
}
const BOTTOM: Style = css! { display: flex; justify-content: center; };

#[story]
fn token_field() -> Story<Framed> {
    small(
        || {
            template! {
                <TokenField
                    label="To" bind={Value::new(texts(["Sam", "Alex"]))} options={texts(["Sam", "Alex", "Robin"])}
                    placeholder="Add a person"
                />
            }
        },
        110.0,
    )
}

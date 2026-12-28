use earkeep_framework::prelude::*;
use earkeep_framework_material::{token, *};

use super::{COLUMN, ROW, texts};
use crate::{
    icons,
    page::{Framed, framed, small},
};

const TALL: Style = css! { display: flex; height: 280px; };

fn places() -> Vec<Place> {
    vec![
        Place::new("Inbox", icons::form()),
        Place::new("Sent", icons::plus()),
        Place::new("Settings", icons::sliders()),
    ]
}
fn back() -> Template {
    template! { <IconButton label="Back" icon={icons::form()} /> }
}
fn more() -> Template {
    template! { <IconButton label="Settings" icon={icons::sliders()} /> }
}
fn add() -> Template {
    template! { <Fab label="Add" icon={icons::plus()} /> }
}
fn actions() -> Template {
    template! {
        <IconButton label="Write" icon={icons::form()} />
        <IconButton label="Add" icon={icons::plus()} chosen />
        <IconButton label="Settings" icon={icons::sliders()} />
    }
}

fn vibrant_actions() -> Template {
    template! {
        <VibrantIconButton label="Write" icon={icons::form()} />
        <VibrantIconButton label="Add" icon={icons::plus()} chosen />
        <VibrantIconButton label="Settings" icon={icons::sliders()} />
    }
}

stories! {
    title: "Material/Navigation",
    rows: {
        "App bars": [app_bar_small, app_bar_centered, app_bar_medium, app_bar_large, app_bar_collapsing],
        "Toolbars": [toolbar_docked, toolbar_floating, toolbar_vertical, bottom_app_bar],
        "Navigation": [navigation_rail, navigation_bar, navigation_bar_horizontal, navigation_badges, navigation_drawer, navigation_drawer_standard],
        "Tabs": [tabs_primary, tabs_with_icons, tabs_scrollable, tabs_secondary, tabs_secondary_with_icons],
    }
}

#[story]
fn app_bar_small() -> Story<Framed> {
    framed(|| template! { <AppBar title="Inbox" leading={Children::new(back)} actions={Children::new(more)} /> }, 100.0)
}

#[story]
fn app_bar_centered() -> Story<Framed> {
    framed(
        || template! { <AppBar title="Inbox" subtitle="3 unread" centered scrolled leading={Children::new(back)} actions={Children::new(more)} /> },
        100.0,
    )
}

#[story]
fn app_bar_medium() -> Story<Framed> {
    framed(
        || template! { <AppBar title="Inbox" subtitle="3 unread" size={AppBarSize::Medium} leading={Children::new(back)} actions={Children::new(more)} /> },
        160.0,
    )
}

#[story]
fn app_bar_large() -> Story<Framed> {
    framed(
        || template! { <AppBar title="Inbox" size={AppBarSize::Large} leading={Children::new(back)} actions={Children::new(more)} /> },
        180.0,
    )
}

#[story]
fn toolbar_docked() -> Story<Framed> {
    framed(|| template! { <Toolbar label="Format">{actions()}</Toolbar> }, 100.0)
}

#[story]
fn toolbar_floating() -> Story<Framed> {
    framed(
        || template! { <box style={COLUMN}><Toolbar label="Format" floating>{actions()}</Toolbar><Toolbar label="Vibrant" floating vibrant>{vibrant_actions()}</Toolbar></box> },
        180.0,
    )
}

#[story]
fn toolbar_vertical() -> Story<Framed> {
    small(
        || template! { <box style={ROW}><Toolbar label="Format" floating vertical>{actions()}</Toolbar></box> },
        220.0,
    )
}

#[story]
fn bottom_app_bar() -> Story<Framed> {
    framed(|| template! { <BottomAppBar label="Actions" action={Children::new(add)}>{actions()}</BottomAppBar> }, 120.0)
}

#[story]
fn navigation_rail() -> Story<Framed> {
    small(
        || template! { <box style={TALL}><Navigation label="Main" places={places()} bind={Value::new(0)} /></box> },
        320.0,
    )
}

#[story]
fn navigation_bar() -> Story<Framed> {
    small(|| template! { <NavigationBar label="Main" places={places()} bind={Value::new(1)} /> }, 100.0)
}

const LINE: Style = css! { flex-shrink: 0; padding: 12px 16px; font-family: $sans; color: $ink; };

fn lines() -> Template {
    let lines = (1..=20).map(|n| template! { <text style={LINE}>{format!("Message {n}")}</text> }).collect();
    Template::Fragment(lines)
}

#[story]
fn app_bar_collapsing() -> Story<Framed> {
    small(
        || {
            template! {
                <CollapsingAppBar title="Inbox" leading={Children::new(back)} style={TALL}>{lines()}</CollapsingAppBar>
            }
        },
        340.0,
    )
}

#[story]
fn navigation_bar_horizontal() -> Story<Framed> {
    framed(|| template! { <HorizontalNavigationBar label="Places" places={places()} bind={Value::new(0)} /> }, 100.0)
}

fn counted() -> Vec<Place> {
    vec![
        Place::new("Inbox", icons::form()).count(3),
        Place::new("Sent", icons::plus()).count(0),
        Place::new("Settings", icons::sliders()).count(1200),
    ]
}

#[story]
fn navigation_badges() -> Story<Framed> {
    small(
        || {
            template! {
                <NavigationBar label="Places" places={counted()} bind={Value::new(0)} />
                <box style={ROW}>
                    <Badged count={Some(3)}><IconButton label="Inbox, 3" icon={icons::form()} /></Badged>
                    <Badged count={Some(0)}><IconButton label="Sent, new" icon={icons::plus()} /></Badged>
                </box>
            }
        },
        150.0,
    )
}

#[story]
fn navigation_drawer() -> Story<Framed> {
    small(
        || {
            template! {
                <NavigationDrawer label="Main" open={Value::new(true)}>
                    <NavigationList label="Places" places={places()} bind={Value::new(0)} />
                </NavigationDrawer>
            }
        },
        360.0,
    )
}

#[story]
fn navigation_drawer_standard() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={TALL}>
                    <NavigationDrawer label="Main" open={Value::new(true)} standard>
                        <NavigationList label="Places" places={places()} bind={Value::new(2)} />
                    </NavigationDrawer>
                </box>
            }
        },
        320.0,
    )
}

#[story]
fn tabs_primary() -> Story<Framed> {
    small(|| template! { <Tabs label="Period" options={texts(["Day", "Week", "Month"])} bind={Value::new(1)} /> }, 90.0)
}

fn tab_icons() -> Vec<Picture> {
    vec![icons::form().into(), icons::plus().into(), icons::sliders().into()]
}

#[story]
fn tabs_with_icons() -> Story<Framed> {
    small(
        || template! { <Tabs label="Trip" options={texts(["Flights", "Trips", "Explore"])} icons={tab_icons()} bind={Value::new(0)} /> },
        100.0,
    )
}

#[story]
fn tabs_scrollable() -> Story<Framed> {
    small(
        || {
            template! {
                <Tabs label="Topic" scrollable options={texts(["All", "Shopping", "News", "Maps", "Images", "Updates", "Videos"])}
                    bind={Value::new(1)} />
            }
        },
        90.0,
    )
}

#[story]
fn tabs_secondary_with_icons() -> Story<Framed> {
    small(
        || template! { <SecondaryTabs label="Part" options={texts(["Overview", "Files", "People"])} icons={tab_icons()} bind={Value::new(1)} /> },
        90.0,
    )
}

#[story]
fn tabs_secondary() -> Story<Framed> {
    small(
        || template! { <SecondaryTabs label="Part" options={texts(["Overview", "Files", "People"])} bind={Value::new(0)} /> },
        90.0,
    )
}

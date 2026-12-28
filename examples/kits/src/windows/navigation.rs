use earkeep_framework::prelude::*;
use earkeep_framework_fluent::*;

use crate::{
    icons,
    page::{BODY, Framed, framed},
};

stories! {
    title: "Windows/Navigation",
    rows: {
        "NavigationView": [left, left_nested, left_compact, left_minimal, top], "BreadcrumbBar": [breadcrumb_bar],
        "SelectorBar": [selector_bar], "Pivot": [pivot], "TabView": [tab_view], "SplitView": [split_view, split_view_compact],
        "TwoPaneView": [two_pane_view], "TitleBar": [title_bar, title_bar_with_content]
    }
}

fn places() -> Vec<Place> {
    vec![
        Place::new("Home", icons::rows()),
        Place::new("Messages", icons::message()),
        Place::new("Alerts", icons::bell()),
    ]
}

// A story is as tall as what is in it, so what fills a window is told how tall to be.
const WINDOW_HIGH: Style = css! { height: 280px; };
const TOP_HIGH: Style = css! { height: 200px; };
const PANES: Style = css! { height: 140px; };

fn navigation(mode: PaneMode) -> Template {
    let tall = if mode == PaneMode::Top { TOP_HIGH } else { WINDOW_HIGH };
    template! {
        <NavigationView label="Places" places={places()} bind={Value::new(0usize)} mode={mode} header="Home" on:settings={|_| {}} style={tall.clone()}>
            <text style={BODY}>"The content of the chosen place."</text>
        </NavigationView>
    }
}
#[story]
fn left() -> Story<Framed> {
    framed(|| navigation(PaneMode::Left), 320.0)
}
#[story]
fn left_compact() -> Story<Framed> {
    framed(|| navigation(PaneMode::LeftCompact), 320.0)
}
#[story]
fn left_minimal() -> Story<Framed> {
    framed(|| navigation(PaneMode::LeftMinimal), 320.0)
}
#[story]
fn top() -> Story<Framed> {
    framed(|| navigation(PaneMode::Top), 240.0)
}
#[story]
fn breadcrumb_bar() -> Story<Framed> {
    framed(
        || {
            let crumbs = ["Home", "Documents", "Design", "Northwind", "Images"].map(str::to_owned).to_vec();
            template! {
                <BreadcrumbBar label="Path" crumbs={crumbs.clone()} />
                <BreadcrumbBar label="Short of room" crumbs={crumbs.clone()} max={3usize} />
            }
        },
        120.0,
    )
}
#[story]
fn selector_bar() -> Story<Framed> {
    framed(|| template! { <SelectorBar label="Show" items={places()} bind={Value::new(1usize)} /> }, 100.0)
}
#[story]
fn tab_view() -> Story<Framed> {
    framed(
        || {
            let tabs = Value::new(vec!["Notes.txt".to_owned(), "Plan.md".to_owned(), "Report.docx".to_owned()]);
            let add = tabs.clone();
            template! {
                <TabView label="Documents" tabs={tabs.clone()} bind={Value::new(0usize)} on:add={|_| add.update(|t| t.push("Untitled".into()))}>
                    <text style={BODY}>"The chosen document."</text>
                </TabView>
            }
        },
        220.0,
    )
}
fn split(mode: SplitViewMode, open: bool) -> Template {
    template! {
        <SplitView label="Folders" mode={mode} open={Value::new(open)} length={200.0} style={PANES} pane={Children::new(|| template! {
            <text style={BODY}>"Pane"</text>
        })}>
            <text style={BODY}>"Content"</text>
        </SplitView>
    }
}
#[story]
fn split_view() -> Story<Framed> {
    framed(|| split(SplitViewMode::Overlay, true), 180.0)
}
#[story]
fn split_view_compact() -> Story<Framed> {
    framed(|| split(SplitViewMode::CompactInline, false), 180.0)
}
#[story]
fn two_pane_view() -> Story<Framed> {
    framed(
        || {
            template! {
                <TwoPaneView
                    label="Divider" bind={Value::new(220.0)} min={120.0} max={400.0} style={PANES}
                    first={Children::new(|| template! { <text style={BODY}>"List"</text> })}
                    second={Children::new(|| template! { <text style={BODY}>"Details"</text> })}
                />
            }
        },
        180.0,
    )
}
#[story]
fn title_bar() -> Story<Framed> {
    framed(|| template! { <TitleBar title="Notes" subtitle="Preview" icon={icons::form()} on:back={|_| {}} /> }, 80.0)
}
#[story]
fn title_bar_with_content() -> Story<Framed> {
    framed(
        || {
            template! {
                <TitleBar title="Notes" icon={icons::form()} on:toggle_pane={|_| {}} tall footer={Children::new(|| template! {
                    <PersonPicture name="Ada Lovelace" size={24.0} />
                })}>
                    <TextField label="Search" placeholder="Search" bind={Value::new(String::new())} bare />
                </TitleBar>
            }
        },
        110.0,
    )
}
/// Messages holds places of its own.
#[story]
fn left_nested() -> Story<Framed> {
    framed(
        || {
            let nested =
                vec![(1usize, Place::new("Inbox", icons::form())), (1usize, Place::new("Sent", icons::form()))];
            template! {
                <NavigationView
                    label="Places" places={places()} nested={nested.clone()} expanded={Value::new(vec![1usize])}
                    bind={Value::new(3usize)} mode={PaneMode::Left} header="Inbox" style={WINDOW_HIGH}
                >
                    <text style={BODY}>"The content of the chosen place."</text>
                </NavigationView>
            }
        },
        320.0,
    )
}
#[story]
fn pivot() -> Story<Framed> {
    framed(
        || {
            let sections = ["Overview", "Activity", "Members", "Settings", "Billing", "Audit log", "Integrations"]
                .map(str::to_owned)
                .to_vec();
            template! {
                <Tabs label="Parts" options={vec!["Mail".to_owned(), "Calendar".to_owned()]} bind={Value::new(0usize)}
                    icons={vec![icons::message().into(), icons::form().into()]} />
                <box style={NARROW}>
                    <Tabs label="Many" options={sections.clone()} bind={Value::new(0usize)} scrollable />
                </box>
            }
        },
        150.0,
    )
}
const NARROW: Style = css! { display: flex; flex-direction: column; width: 320px; };

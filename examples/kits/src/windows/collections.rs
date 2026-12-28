use earkeep_framework::prelude::*;
use earkeep_framework_fluent::*;

use crate::{
    icons,
    page::{BODY, Framed, small},
};

stories! {
    title: "Windows/Collections",
    rows: {
        "ListView": [list_view, list_view_multiple, list_view_groups], "GridView": [grid_view], "FlipView": [flip_view],
        "SwipeControl": [swipe_control, swipe_execute], "SemanticZoom": [semantic_zoom, semantic_zoom_out],
        "TreeView": [tree_view], "TableView": [table_view]
    }
}

fn people() -> Vec<Item> {
    vec![
        Item::new("Ada Lovelace").detail("ada@example.com"),
        Item::new("Grace Hopper").detail("grace@example.com"),
        Item::new("Alan Turing").detail("alan@example.com"),
    ]
}

#[story]
fn list_view() -> Story<Framed> {
    small(|| template! { <ListView label="People" items={people()} selected={Value::new(vec![1])} /> }, 200.0)
}
#[story]
fn list_view_multiple() -> Story<Framed> {
    small(
        || {
            template! {
                <ListView label="People" items={people()} selected={Value::new(vec![0, 2])} mode={SelectionMode::Multiple} />
            }
        },
        200.0,
    )
}
#[story]
fn grid_view() -> Story<Framed> {
    small(
        || {
            let items =
                ["Photos", "Music", "Notes", "Videos", "Mail"].map(|n| Item::new(n).icon(icons::rows())).to_vec();
            template! { <GridView label="Libraries" items={items.clone()} selected={Value::new(vec![0])} mode={SelectionMode::Multiple} /> }
        },
        280.0,
    )
}
#[story]
fn flip_view() -> Story<Framed> {
    small(
        || {
            let pages = (1..=3)
                .map(|i| Children::new(move || template! { <text style={BODY}>{format!("Page {i}")}</text> }))
                .collect::<Vec<_>>();
            template! { <FlipView label="Pages" pages={pages.clone()} bind={Value::new(1)} /> }
        },
        180.0,
    )
}
/// Drag the row aside, or press Left or Right on it.
#[story]
fn swipe_control() -> Story<Framed> {
    small(
        || {
            template! {
                <SwipeControl
                    label="Message from Ada" left={vec![SwipeItem::new("Flag", icons::star(), || {})]}
                    right={vec![SwipeItem::new("Delete", icons::trash(), || {}).danger()]}
                >
                    <text style={BODY}>"Ada: see you at ten"</text>
                </SwipeControl>
            }
        },
        100.0,
    )
}
/// A swipe far enough runs the action.
#[story]
fn swipe_execute() -> Story<Framed> {
    small(
        || {
            let done = Value::new(false);
            let archive = done.clone();
            template! {
                <SwipeControl
                    label="Message from Grace" execute
                    right={vec![SwipeItem::new("Archive", icons::trash(), {
                        let archive = archive.clone();
                        move || archive.set(true)
                    })]}
                >
                    <text style={BODY}>"Grace: the report is in"</text>
                </SwipeControl>
                <text style={BODY}>{if done.get() { "Archived" } else { "Not archived yet" }}</text>
            }
        },
        130.0,
    )
}
fn zoom(out: bool) -> Template {
    template! {
        <SemanticZoom
            label="Names" zoomed_out={Value::new(out)} zoomed_in={Children::new(|| template! {
                <ListView label="Everyone" items={people()} />
            })}
            overview={Children::new(|| template! {
                <GridView label="Letters" items={vec![Item::new("A"), Item::new("G")]} mode={SelectionMode::None} />
            })}
        />
    }
}
#[story]
fn semantic_zoom() -> Story<Framed> {
    small(|| zoom(false), 220.0)
}
#[story]
fn semantic_zoom_out() -> Story<Framed> {
    small(|| zoom(true), 220.0)
}
fn rows() -> Vec<OutlineRow> {
    vec![
        OutlineRow::new("work", ["Work", "Folder"]).children([OutlineRow::new("plan", ["Plan.docx", "Document"])]),
        OutlineRow::new("home", ["Home", "Folder"]).children([OutlineRow::new("photo", ["Photo.png", "Picture"])]),
    ]
}
#[story]
fn tree_view() -> Story<Framed> {
    small(
        || {
            template! {
                <TreeView label="Folders" columns={vec![Column::new("Name")]} header={false} rows={rows()} expanded={Value::new(vec!["work".to_owned()])} selected={Value::new(vec!["plan".to_owned()])} />
            }
        },
        220.0,
    )
}
#[story]
fn table_view() -> Story<Framed> {
    small(
        || {
            template! {
                <TableView
                    label="Files" rows={rows()} columns={vec![Column::new("Name"), Column::new("Kind")]}
                    expanded={Value::new(vec!["work".to_owned()])}
                />
            }
        },
        220.0,
    )
}
/// Drag an item to another place, or move it with Alt+Shift and the arrows.
#[story]
fn list_view_groups() -> Story<Framed> {
    small(
        || {
            let items = vec![
                Item::new("Ada Lovelace").group("Authors"),
                Item::new("Grace Hopper").group("Authors"),
                Item::new("Alan Turing").group("Reviewers"),
            ];
            template! { <ListView label="Team" items={items.clone()} can_reorder /> }
        },
        240.0,
    )
}

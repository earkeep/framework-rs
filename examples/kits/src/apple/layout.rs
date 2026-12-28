use earkeep_framework::prelude::*;
use earkeep_framework_apple::*;

use super::{ROW, TOP, folders, texts};
use crate::{
    icons,
    page::{Framed, framed, small},
};

stories! {
    title: "Apple/Layout and organization",
    rows: {
        "Boxes": [group_box],
        "Collections": [collection],
        "Column views": [column_view],
        "Disclosure controls": [disclosure_closed, disclosure_open, disclosure_button],
        "Labels": [label],
        "Lists and tables": [list, table, table_sorted_and_selected],
        "Outline views": [outline],
        "Split views": [split_view, split_view_stacked],
        "Tab views": [tab_view],
    }
}

#[story]
fn group_box() -> Story<Framed> {
    small(
        || {
            template! {
                <GroupBox title="Backups">
                    <Checkbox label="Every hour" bind={Value::new(true)} />
                    <Checkbox label="Only on power" bind={Value::new(false)} />
                </GroupBox>
            }
        },
        150.0,
    )
}

#[story]
fn collection() -> Story<Framed> {
    small(
        || {
            let items = vec![
                CollectionItem::new("Inbox", icons::message()).detail("12 items"),
                CollectionItem::new("Starred", icons::star()).detail("3 items"),
                CollectionItem::new("Forms", icons::form()).detail("1 item"),
                CollectionItem::new("Trash", icons::trash()),
            ];
            template! { <Collection label="Folders" items={items.clone()} selected={Value::new(Some(1))} /> }
        },
        170.0,
    )
}

#[story]
fn column_view() -> Story<Framed> {
    framed(
        || {
            template! {
                <ColumnView label="Files" rows={folders()} path={Value::new(texts(["Documents", "Invoices"]))} style={COLUMNS} />
            }
        },
        220.0,
    )
}
const COLUMNS: Style = css! { height: 180px; };

#[story]
fn disclosure_closed() -> Story<Framed> {
    small(
        || template! { <Disclosure title="Advanced" open={Value::new(false)}><Label text="Hidden" /></Disclosure> },
        70.0,
    )
}
#[story]
fn disclosure_open() -> Story<Framed> {
    small(
        || {
            template! {
                <Disclosure title="Advanced" open={Value::new(true)}>
                    <Checkbox label="Keep the originals" bind={Value::new(true)} />
                    <Checkbox label="Ask before replacing" bind={Value::new(false)} />
                </Disclosure>
            }
        },
        120.0,
    )
}
#[story]
fn disclosure_button() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <DisclosureButton label="More places" open={Value::new(false)} />
                    <DisclosureButton label="Fewer places" open={Value::new(true)} />
                </box>
            }
        },
        70.0,
    )
}

#[story]
fn label() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={TOP}>
                    <Label text="Primary" icon={Some(icons::star().into())} />
                    <Label text="Secondary" prominence={Prominence::Secondary} />
                    <Label text="Tertiary" prominence={Prominence::Tertiary} />
                    <Label text="Quaternary" prominence={Prominence::Quaternary} />
                </box>
            }
        },
        70.0,
    )
}

#[story]
fn list() -> Story<Framed> {
    small(
        || {
            template! {
                <Rows label="Accounts">
                    <Row title="Work" detail="sam@example.com" on_click={Callback::new(|_| ())} />
                    <Row title="Home" detail="Signed out"><Switch label="Sync Home" bind={Value::new(false)} /></Row>
                </Rows>
            }
        },
        150.0,
    )
}

fn files() -> Vec<Column> {
    vec![Column::new("Name"), Column::new("Size").width(90.0).end()]
}
fn flat() -> Vec<OutlineRow> {
    [
        ("Minutes.md", "12 KB", 12.0),
        ("Harbour.jpg", "2 MB", 2000.0),
        ("Readme.md", "1 KB", 1.0),
        ("Call.m4a", "9 MB", 9000.0),
    ]
    .map(|(name, size, bytes)| OutlineRow::new(name, [name, size]).order([f64::NAN, bytes]))
    .to_vec()
}
#[story]
fn table() -> Story<Framed> {
    framed(|| template! { <Table label="Files" columns={files()} rows={flat()} style={TALL} /> }, 170.0)
}
#[story]
fn table_sorted_and_selected() -> Story<Framed> {
    framed(
        || {
            template! {
                <Table
                    label="Files" columns={files()} rows={flat()} style={TALL} multiple
                    selected={Value::new(texts(["Harbour.jpg", "Readme.md"]))}
                    sort={Value::new(Some(Sort { column: 1, descending: true }))}
                />
            }
        },
        170.0,
    )
}
const TALL: Style = css! { height: 130px; };

#[story]
fn outline() -> Story<Framed> {
    framed(
        || {
            template! {
                <Outline
                    label="Folders" columns={files()} rows={folders()} style={OUTLINE}
                    expanded={Value::new(texts(["Documents", "Invoices"]))} selected={Value::new(texts(["March.pdf"]))}
                />
            }
        },
        260.0,
    )
}
const OUTLINE: Style = css! { height: 220px; };

fn pane(text: &'static str) -> Children {
    Children::new(
        move || template! { <box style={PANE}><Label text={text} prominence={Prominence::Secondary} /></box> },
    )
}
const PANE: Style = css! { display: flex; flex: 1; align-items: center; justify-content: center; };
#[story]
fn split_view() -> Story<Framed> {
    framed(
        || {
            template! {
                <SplitView label="Sidebar width" bind={Value::new(180.0)} first={pane("Folders")} second={pane("Files")} style={SPLIT} />
            }
        },
        180.0,
    )
}
#[story]
fn split_view_stacked() -> Story<Framed> {
    framed(
        || {
            template! {
                <SplitView
                    label="Preview height" stacked min={40.0} bind={Value::new(70.0)} first={pane("Files")}
                    second={pane("Preview")} style={SPLIT}
                />
            }
        },
        180.0,
    )
}
const SPLIT: Style = css! { height: 140px; };

#[story]
fn tab_view() -> Story<Framed> {
    small(
        || {
            template! {
                <TabView label="Settings" options={texts(["General", "Accounts", "Privacy"])} bind={Value::new(0)}>
                    <Checkbox label="Open at login" bind={Value::new(true)} />
                </TabView>
            }
        },
        150.0,
    )
}

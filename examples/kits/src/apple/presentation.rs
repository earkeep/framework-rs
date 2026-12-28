use earkeep_framework::prelude::*;
use earkeep_framework_apple::*;

use super::{TOP, texts};
use crate::{
    icons,
    page::{Framed, framed, small},
};

stories! {
    title: "Apple/Presentation",
    rows: {
        "Alerts": [alert, alert_destructive, dialog],
        "Action sheets": [action_sheet],
        "Sheets": [sheet],
        "Popovers": [popover],
        "Panels": [panel, panel_hud],
        "Page controls": [page_control],
        "Scroll views": [scroll_view],
    }
}

fn buttons(labels: [(&'static str, Kind); 2]) -> Children {
    Children::new(move || {
        let [a, b] = labels;
        template! {
            <Button kind={a.1} style={size::LARGE}>{a.0}</Button>
            <Button kind={b.1} style={size::LARGE}>{b.0}</Button>
        }
    })
}

#[story]
fn alert() -> Story<Framed> {
    framed(
        || {
            template! {
                <Alert
                    title="Install the update?" message="The app restarts when it is done." open={Value::new(true)}
                    icon={Some(icons::bell().into())} suppression={Some(Value::new(false))}
                    actions={buttons([("Later", Kind::Normal), ("Install", Kind::Primary)])}
                />
            }
        },
        360.0,
    )
}
#[story]
fn alert_destructive() -> Story<Framed> {
    framed(
        || {
            template! {
                <Alert
                    title="Delete 3 recordings?" message="This cannot be undone." open={Value::new(true)}
                    actions={buttons([("Cancel", Kind::Normal), ("Delete", Kind::Danger)])}
                />
            }
        },
        300.0,
    )
}
#[story]
fn dialog() -> Story<Framed> {
    framed(
        || {
            template! {
                <Dialog title="Save the changes?" open={Value::new(true)} actions={buttons([("Cancel", Kind::Normal), ("Save", Kind::Primary)])}>
                    <Label text="There are 2 changed files." />
                </Dialog>
            }
        },
        300.0,
    )
}

#[story]
fn action_sheet() -> Story<Framed> {
    small(
        || {
            let trigger = Children::new(|| template! { <Button>"Close the draft"</Button> });
            template! {
                <box style={TOP}>
                    <ActionSheet
                        title="Keep this draft?" open={Value::new(true)} trigger={trigger.clone()}
                        actions={vec![MenuItem::new("Delete draft", || {}).danger(), MenuItem::new("Save draft", || {})]}
                    />
                </box>
            }
        },
        260.0,
    )
}

#[story]
fn sheet() -> Story<Framed> {
    framed(
        || {
            template! {
                <Sheet title="New folder" open={Value::new(true)} actions={buttons([("Cancel", Kind::Normal), ("Create", Kind::Primary)])}>
                    <TextField label="Name" bind={Value::new("Invoices".to_owned())} />
                </Sheet>
            }
        },
        320.0,
    )
}

#[story]
fn popover() -> Story<Framed> {
    small(
        || {
            let trigger = Children::new(|| template! { <Button>"Format"</Button> });
            template! {
                <box style={TOP}>
                    <Popover label="Format" open={Value::new(true)} trigger={trigger.clone()}>
                        <Segmented label="Align" options={texts(["Left", "Centre", "Right"])} bind={Value::new(0)} />
                        <Checkbox label="Wrap lines" bind={Value::new(true)} />
                    </Popover>
                </box>
            }
        },
        220.0,
    )
}

fn inspector(hud: bool) -> Story<Framed> {
    framed(
        move || {
            template! {
                <Panel title="Inspector" hud={hud} open={Value::new(true)} at={Value::new((30.0, 20.0))}>
                    <box style={if hud { INK } else { Style::NONE }}><Slider label="Opacity" bind={Value::new(0.7)} /></box>
                </Panel>
            }
        },
        180.0,
    )
}
const INK: Style = css! { display: flex; flex-direction: column; };
#[story]
fn panel() -> Story<Framed> {
    inspector(false)
}
#[story]
fn panel_hud() -> Story<Framed> {
    inspector(true)
}

#[story]
fn page_control() -> Story<Framed> {
    small(|| template! { <PageControl label="Pages" count={5usize} bind={Value::new(1)} /> }, 60.0)
}

#[story]
fn scroll_view() -> Story<Framed> {
    small(
        || {
            template! {
                <ScrollView label="Terms" style={SCROLL}>
                    {["One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight"]
                        .map(|n| template! { <Label text={format!("Paragraph {n}")} /> })
                        .into_iter()
                        .collect::<Vec<_>>()}
                </ScrollView>
            }
        },
        170.0,
    )
}
const SCROLL: Style = css! { height: 130px; };

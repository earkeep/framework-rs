use earkeep_framework::prelude::*;
use earkeep_framework_shadcn::{Breadcrumb, LineTabs, Pagination, Resizable, token};

use super::texts;
use crate::page::{BODY, Framed, small};

stories! {
    title: "shadcn/Navigation",
    rows: {
        "Breadcrumb": [breadcrumb],
        "Pagination": [pagination, pagination_first_page],
        "Resizable": [resizable, resizable_stacked],
        "Tabs": [line_tabs],
    }
}

#[story]
fn breadcrumb() -> Story<Framed> {
    small(|| template! { <Breadcrumb places={texts(["Home", "Components", "Breadcrumb"])} /> }, 70.0)
}
#[story]
fn pagination() -> Story<Framed> {
    small(|| template! { <Pagination pages={10usize} bind={Value::new(4)} /> }, 120.0)
}
#[story]
fn pagination_first_page() -> Story<Framed> {
    small(|| template! { <Pagination pages={3usize} bind={Value::new(0)} /> }, 120.0)
}

const PANES: Style = css! { height: 160px; border: 1px solid $border; border-radius: 10px; };
const PANE: Style = css! { display: flex; flex: 1; align-items: center; justify-content: center; padding: 12px; };
/// Drag the line, or use the arrow keys on it.
#[story]
fn resizable() -> Story<Framed> {
    small(
        || {
            template! {
                <Resizable
                    label="Sidebar" bind={Value::new(150.0)} min={100.0} max={300.0} style={PANES}
                    first={Children::new(|| template! { <box style={PANE}><text style={BODY}>"Sidebar"</text></box> })}
                    second={Children::new(|| template! { <box style={PANE}><text style={BODY}>"Content"</text></box> })}
                />
            }
        },
        200.0,
    )
}
#[story]
fn resizable_stacked() -> Story<Framed> {
    small(
        || {
            template! {
                <Resizable
                    label="Header" stacked bind={Value::new(50.0)} min={40.0} max={120.0} style={PANES}
                    first={Children::new(|| template! { <box style={PANE}><text style={BODY}>"Header"</text></box> })}
                    second={Children::new(|| template! { <box style={PANE}><text style={BODY}>"Content"</text></box> })}
                />
            }
        },
        200.0,
    )
}
#[story]
fn line_tabs() -> Story<Framed> {
    small(
        || template! { <LineTabs label="Report" options={texts(["Overview", "Analytics", "Reports"])} bind={Value::new(0)} /> },
        80.0,
    )
}

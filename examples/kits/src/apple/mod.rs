//! Each component of the Apple kit in each of its states, grouped as the Human Interface Guidelines
//! group them.

mod content;
mod input;
mod layout;
mod liquid;
mod menus;
mod navigation;
mod presentation;
mod status;

use earkeep_framework::prelude::*;
use earkeep_framework_apple::OutlineRow;

fn texts<const N: usize>(all: [&str; N]) -> Vec<String> {
    all.map(str::to_owned).to_vec()
}

fn folders() -> Vec<OutlineRow> {
    let file = |key: &str, size: &str, bytes: f64| OutlineRow::new(key, [key, size]).order([f64::NAN, bytes]);
    vec![
        file("Documents", "3 items", 3.0).children(vec![
            file("Invoices", "1 item", 1.0).children(vec![file("March.pdf", "240 KB", 240.0)]),
            file("Notes.md", "4 KB", 4.0),
            file("Plan.md", "12 KB", 12.0),
        ]),
        file("Pictures", "1 item", 1.0).children(vec![file("Harbour.jpg", "2 MB", 2000.0)]),
        file("Readme.md", "1 KB", 1.0),
    ]
}

const ROW: Style = css! { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 16px; };
const TOP: Style = css! { display: flex; flex-wrap: wrap; align-items: flex-start; gap: 16px; };
const WIDE: Style = css! { width: 220px; };

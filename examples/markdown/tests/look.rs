//! What was found by looking at the app.

mod desk;

use desk::{Desk, edit, suggest};
use earkeep_framework::{prelude::*, tree::Modifiers};
use markdown::editor::Mode;

/// What the pointer hits where it is, from the inside out.
fn hit(d: &Desk, x: f32, y: f32) -> Vec<String> {
    let tree = d.ui.tree();
    let id = tree.hit_test(earkeep_framework::scene::Point::new(x, y));
    let around = std::iter::successors(id, |id| tree.parent(*id));
    around.filter_map(|id| tree.label_of(id).map(|l| l.to_string())).collect()
}

#[test]
fn the_menus_of_the_bar_are_above_the_page_and_its_comments() {
    let sample = include_str!("../sample.md");
    for (button, menu, count) in [("Mode: Suggesting", "Mode: Suggesting", 3), ("Block: Text", "Block: Text", 7)] {
        let d = suggest(sample);
        d.caret_after("We ship ");
        d.ui.by_role(Role::Button, button).click();
        let rows = d.ui.all_by_role(Role::MenuItem);
        assert!(rows.len() >= count, "{}", rows.len());
        for row in rows {
            let r = row.semantics().bounds;
            for x in [r.x + 3.0, r.right() - 3.0] {
                for y in [r.y + 2.0, r.bottom() - 2.0] {
                    let found = hit(&d, x, y);
                    assert_eq!(&found[..2], [row.name(), menu], "at {x}, {y}");
                }
            }
        }
    }
    // The edge of a row, over the comment.
    let d = suggest(sample);
    d.ui.by_role(Role::Button, "Mode: Suggesting").click();
    let r = d.ui.by_role(Role::MenuItem, "Viewing").semantics().bounds;
    d.click_at(r.right() - 4.0, r.bottom() - 4.0, Modifiers::NONE);
    assert_eq!(d.read(|e| e.mode()), Mode::View);
}

#[test]
fn the_caret_of_an_empty_line_is_where_that_of_a_letter_would_be() {
    for (name, prefix) in
        [("text", ""), ("h1", "/h1"), ("h2", "/h2"), ("h3", "/h3"), ("item", "- "), ("quote", "/quote")]
    {
        let d = edit("One.\n\nTwo.\n");
        d.caret_after("One.");
        d.press("Enter");
        d.keys(prefix);
        if prefix.starts_with('/') {
            d.press("Enter");
        }
        d.ui.advance(Duration::from_millis(300));
        if let Some(folder) = std::env::var_os("SCREENSHOTS") {
            let file = std::path::Path::new(&folder).join(format!("empty-{name}.png"));
            std::fs::write(file, d.ui.screenshot().to_png()).unwrap();
        }
        let empty = d.ui.tree().caret_area().unwrap();
        let next = d.point_of("Two.", 1).y;
        d.keys("x");
        d.press("ArrowLeft");
        let full = d.ui.tree().caret_area().unwrap();
        assert_eq!(empty, full, "{name}");
        assert_eq!(next, d.point_of("Two.", 1).y, "what follows does not jump: {name}");
    }
}

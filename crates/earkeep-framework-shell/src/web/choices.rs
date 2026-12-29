//! The list of a `<select>` in a page of the web, where the system would open it beside a window that nobody sees.

use std::rc::Rc;

use earkeep_framework_reactive::Value;
use earkeep_framework_scene::Rect;
use earkeep_framework_style::Style;
use earkeep_framework_tree::{EventKind, On, Role, Tag};
use earkeep_framework_view::{IntoTemplate, Template, dynamic, el, handler, styles};

use super::Entry;

#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub page: u64,
    /// The `<select>`, in the page of the window.
    pub at: Rect,
    pub entries: Vec<Entry>,
}

impl Choice {
    /// What a key does to the list. `Err` has the list as it is then, and `Ok` what was chosen, if anything was.
    pub fn key(mut self, key: &str) -> Result<Option<usize>, Self> {
        let now = self.entries.iter().position(|e| e.is_chosen);
        let can = |i: &usize| self.entries[*i].is_enabled;
        let to = match key {
            "Escape" | "Tab" => return Ok(None),
            "Enter" | " " => return Ok(now.filter(can)),
            "ArrowDown" => (now.map_or(0, |i| i + 1)..self.entries.len()).find(can),
            "ArrowUp" => (0..now.unwrap_or(0)).rev().find(can),
            "Home" => (0..self.entries.len()).find(can),
            "End" => (0..self.entries.len()).rev().find(can),
            _ => None,
        };
        if to.is_some() {
            for (i, entry) in self.entries.iter_mut().enumerate() {
                entry.is_chosen = Some(i) == to;
            }
        }
        Err(self)
    }
}

/// A row of it, and what is around all of them.
const ROW: f32 = 28.0;
const AROUND: f32 = 10.0;

/// Above or below the `<select>`, where there is more room, and no higher than that.
fn place(at: Rect, rows: usize, height: f32) -> (f32, f32) {
    let wanted = rows as f32 * ROW + AROUND;
    let (above, below) = (at.y - 8.0, height - at.bottom() - 8.0);
    if wanted <= below || below >= above {
        (at.bottom() + 2.0, wanted.min(below).max(ROW))
    } else {
        let tall = wanted.min(above).max(ROW);
        (at.y - 2.0 - tall, tall)
    }
}

/// `act` hears what was chosen, or that the list was closed. `height` is that of the page of the window.
pub fn choices(
    shown: Value<Option<Choice>>,
    height: impl Fn() -> f32 + 'static,
    act: Rc<dyn Fn(u64, Option<usize>)>,
) -> Template {
    let css = |css: &str| Style::parse(css).expect("valid");
    let list = css("position: absolute; padding: 4px; overflow-y: auto; width: max-content;
        display: flex; flex-direction: column; background: $card; border: 1px solid color-mix(in srgb, $ink 15%, transparent);
        border-radius: 6px; box-shadow: 0 6px 20px #00000033");
    let over = css("z-index: 999");
    let row = css(&format!(
        "height: {ROW}px; flex-shrink: 0; padding: 0 10px; display: flex; align-items: center; justify-content: flex-start; border-radius: 4px;
        background: transparent; color: $ink; white-space: nowrap;
        &:hover {{ background: color-mix(in srgb, $ink 10%, transparent); }}
        &:disabled {{ opacity: 0.5; }}"
    ));
    let chosen = css("background: color-mix(in srgb, $ink 6%, transparent)");
    dynamic(move || {
        let Some(Choice { page, at, entries }) = shown.get() else { return Template::Empty };
        let (top, tall) = place(at, entries.len(), height());
        let where_to = css(&format!("left: {}px; top: {top}px; min-width: {}px; max-height: {tall}px", at.x, at.w));
        let close = act.clone();
        let list = el(Tag::Box).role(Role::ListBox).label("Choices").style(styles(vec![list.clone(), where_to]));
        let list = entries.into_iter().enumerate().fold(list, |list, (i, entry)| {
            let act = act.clone();
            let mut style = vec![row.clone()];
            style.extend(entry.is_chosen.then(|| chosen.clone()));
            list.child(
                el(Tag::Button)
                    .role(Role::Option)
                    .focusable(false)
                    .disabled(!entry.is_enabled)
                    .style(styles(style))
                    .on(On::new(EventKind::Click), handler(move |_| act(page, Some(i))))
                    .child(entry.label),
            )
        });
        // The page keeps the focus.
        let press = On { prevent: true, ..On::new(EventKind::PointerDown) };
        el(Tag::Layer)
            .style(styles(vec![over.clone()]))
            .on(press, handler(|_| ()))
            .on(On::new(EventKind::Dismiss), handler(move |_| close(page, None)))
            .child(list)
            .into_template()
    })
}

#[cfg(test)]
mod tests {
    use earkeep_framework_container::Store;
    use earkeep_framework_tree::Tree;
    use earkeep_framework_view::Root;

    use super::*;

    #[test]
    fn a_list_shows_its_entries() {
        let entry = |label: &str, is_chosen| Entry { label: label.into(), is_enabled: true, is_chosen };
        let entries = vec![entry("One", false), entry("Two", true)];
        let shown = Value::new(Some(Choice { page: 1, at: Rect::new(5.0, 5.0, 80.0, 20.0), entries }));
        let (tree, store) = (Tree::new((300.0, 400.0), 1.0), Store::root("app", |_| ()));
        let _root = Root::new(&tree, &store, choices(shown.clone(), || 400.0, Rc::new(|_, _| ())));
        assert_eq!(tree.text_of(tree.root()), "One Two");
        shown.set(None);
        earkeep_framework_reactive::flush();
        assert_eq!(tree.text_of(tree.root()), "");
    }

    #[test]
    fn keys_go_through_a_list() {
        let entry = |is_enabled, is_chosen| Entry { label: String::new(), is_enabled, is_chosen };
        let entries = vec![entry(true, true), entry(false, false), entry(true, false)];
        let list = Choice { page: 1, at: Rect::new(0.0, 0.0, 1.0, 1.0), entries };
        assert_eq!(list.clone().key("Enter"), Ok(Some(0)));
        assert_eq!(list.clone().key("Escape"), Ok(None));
        let below = list.clone().key("ArrowDown").unwrap_err();
        assert_eq!(below.clone().key("Enter"), Ok(Some(2)), "past the one that cannot be chosen");
        assert_eq!(below.key("ArrowDown").unwrap_err().key("ArrowUp"), Err(list));
    }

    #[test]
    fn a_list_opens_where_there_is_room() {
        let at = |y| Rect::new(0.0, y, 100.0, 20.0);
        assert_eq!(place(at(10.0), 3, 400.0), (32.0, 94.0));
        assert_eq!(place(at(370.0), 3, 400.0), (274.0, 94.0), "above, near the bottom");
        assert_eq!(place(at(100.0), 100, 400.0), (122.0, 272.0), "as high as there is room");
    }
}

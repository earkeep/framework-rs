//! A canvas as a grid: a row for each of `rows` in `stories!`, from top to bottom, with its
//! stories from left to right. A row never wraps, so that a component reads as a table of its
//! states. A story and its variants are one unit, side by side.
use earkeep_framework::{scene::Rect, stories::Entry};

use crate::vm::StoryRef;

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// `None` for the only row of stories that are in no rows.
    pub label: Option<&'static str>,
    /// Each a story and its variants.
    pub units: Vec<Vec<StoryRef>>,
}

/// The rows, and the names in them that no story has.
pub fn rows(
    stories: &[&'static Entry],
    declared: &[(&'static str, &'static [&'static str])],
) -> (Vec<Row>, Vec<&'static str>) {
    let base_of = |s: &Entry| s.variant_of.filter(|of| stories.iter().any(|o| o.name == *of));
    let mut units: Vec<Vec<StoryRef>> =
        stories.iter().filter(|s| base_of(s).is_none()).map(|s| vec![StoryRef(s)]).collect();
    for story in stories {
        let base = base_of(story).and_then(|of| units.iter_mut().find(|u| u[0].0.name == of));
        if let Some(unit) = base {
            unit.push(StoryRef(story));
        }
    }
    let row = |label, units: Vec<_>| (!units.is_empty()).then_some(Row { label, units });
    if declared.is_empty() {
        return (row(None, units).into_iter().collect(), vec![]);
    }
    let (mut made, mut unknown) = (Vec::new(), Vec::new());
    for (label, names) in declared {
        let mut taken = Vec::new();
        for name in *names {
            match units.iter().position(|u| u[0].0.name == *name) {
                Some(at) => taken.push(units.remove(at)),
                // One that is placed already, or a variant, which is beside its base anyway.
                None if stories.iter().any(|s| s.name == *name) => {}
                None => unknown.push(*name),
            }
        }
        made.extend(row(Some(*label), taken));
    }
    made.extend(row(Some("Other"), units));
    (made, unknown)
}

#[derive(Clone, Copy, Debug)]
pub struct Gaps {
    pub frame: f32,
    pub row: f32,
    /// Left of the frames, for the names of the rows.
    pub label: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub frames: Vec<(StoryRef, Rect)>,
    pub labels: Vec<(&'static str, f32, f32)>,
    /// Around each story that has variants.
    pub sets: Vec<(&'static str, Rect)>,
    pub size: (f32, f32),
}

pub fn layout(rows: &[Row], size_of: impl Fn(StoryRef) -> (f32, f32), gaps: Gaps) -> Layout {
    let left = if rows.iter().any(|r| r.label.is_some()) { gaps.label } else { 0.0 };
    let (mut out, mut y) = (Layout::default(), 0.0);
    for row in rows {
        out.labels.extend(row.label.map(|text| (text, 0.0, y)));
        let (mut x, mut bottom) = (left, y);
        for unit in &row.units {
            let (start, mut low) = (x, y);
            for story in unit {
                let (w, h) = size_of(*story);
                out.frames.push((*story, Rect::new(x, y, w, h)));
                x += w + gaps.frame;
                low = f32::max(low, y + h);
            }
            if unit.len() > 1 {
                out.sets.push((unit[0].0.label, Rect::new(start, y, x - gaps.frame - start, low - y)));
            }
            bottom = bottom.max(low);
        }
        out.size = (out.size.0.max(x - gaps.frame), bottom);
        y = bottom + gaps.row;
    }
    out
}

/// After `grid.test.ts`.
#[cfg(test)]
mod tests {
    use super::*;

    type Declared = &'static [(&'static str, &'static [&'static str])];
    const GAPS: Gaps = Gaps { frame: 10.0, row: 20.0, label: 30.0 };

    fn stories(names: &[(&'static str, Option<&'static str>)]) -> Vec<&'static Entry> {
        let entry = |(name, variant_of): &(&'static str, Option<&'static str>)| -> &'static Entry {
            Box::leak(Box::new(Entry {
                module: "tests",
                name,
                label: name,
                variant_of: *variant_of,
                file: "",
                line: 0,
                make: || unreachable!("only names and sizes matter here"),
            }))
        };
        names.iter().map(entry).collect()
    }
    fn plain(names: &[&'static str]) -> Vec<&'static Entry> {
        stories(&names.iter().map(|n| (*n, None)).collect::<Vec<_>>())
    }
    /// `General: A, B+B2`
    fn text(rows: &[Row]) -> Vec<String> {
        let unit = |u: &Vec<StoryRef>| u.iter().map(|s| s.0.name).collect::<Vec<_>>().join("+");
        let all = |r: &Row| r.units.iter().map(unit).collect::<Vec<_>>().join(", ");
        rows.iter().map(|r| format!("{}: {}", r.label.unwrap_or("-"), all(r))).collect()
    }

    #[test]
    fn without_rows_there_is_one_without_a_name() {
        let (rows, unknown) = rows(&plain(&["a", "b", "c"]), &[]);
        assert_eq!((text(&rows), unknown), (vec!["-: a, b, c".to_owned()], vec![]));
        assert!(super::rows(&[], &[]).0.is_empty());
    }

    #[test]
    fn rows_come_in_their_order_and_what_is_left_after_them() {
        let declared: Declared = &[("General", &["b", "a"]), ("Gone", &["nobody"]), ("Recording", &["c"])];
        let (rows, unknown) = rows(&plain(&["a", "b", "c", "stray"]), declared);
        assert_eq!(text(&rows), ["General: b, a", "Recording: c", "Other: stray"]);
        assert_eq!(unknown, ["nobody"]);
    }

    #[test]
    fn a_variant_is_beside_its_base() {
        let all = stories(&[("popover_below", Some("popover")), ("popover", None), ("alone", Some("nobody"))]);
        let declared: Declared = &[("Overlays", &["popover", "popover_below"])];
        let (rows, unknown) = rows(&all, declared);
        assert_eq!(text(&rows), ["Overlays: popover+popover_below", "Other: alone"]);
        assert!(unknown.is_empty());
    }

    fn rect(layout: &Layout, name: &str) -> [f32; 4] {
        let r = layout.frames.iter().find(|(s, _)| s.0.name == name).unwrap().1;
        [r.x, r.y, r.w, r.h]
    }

    #[test]
    fn rows_go_right_and_never_wrap() {
        let declared: Declared = &[("R1", &["a", "b", "c"]), ("R2", &["d"])];
        let (rows, _) = rows(&plain(&["a", "b", "c", "d"]), declared);
        let out = layout(&rows, |_| (100.0, 50.0), GAPS);
        assert_eq!(rect(&out, "a"), [30.0, 0.0, 100.0, 50.0]);
        assert_eq!(rect(&out, "c"), [250.0, 0.0, 100.0, 50.0]);
        assert_eq!(rect(&out, "d"), [30.0, 70.0, 100.0, 50.0]);
        assert_eq!((out.labels, out.size), (vec![("R1", 0.0, 0.0), ("R2", 0.0, 70.0)], (350.0, 120.0)));
        let tall = layout(&rows, |s| if s.0.name == "b" { (100.0, 200.0) } else { (100.0, 50.0) }, GAPS);
        assert_eq!(rect(&tall, "d")[1], 220.0, "below the tallest");
    }

    #[test]
    fn without_names_there_is_no_room_for_them_and_variants_are_a_set() {
        let (rows, _) = rows(&stories(&[("a", None), ("a2", Some("a")), ("b", None)]), &[]);
        let out = layout(&rows, |_| (100.0, 50.0), GAPS);
        assert_eq!(rect(&out, "a")[0], 0.0);
        assert_eq!(out.sets, [("a", Rect::new(0.0, 0.0, 210.0, 50.0))]);
    }
}

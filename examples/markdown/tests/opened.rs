//! Undo and redo of the empty lines that Enter opens.

mod desk;

use desk::{Desk, edit};

/// The lines that are shown, and the text of the one with the caret and how far into it that is.
fn shown(d: &Desk) -> (Vec<String>, String, usize) {
    let (line, at) = d
        .read(|e| e.caret_line().map(|(line, at)| (desk::text_in(e.doc(), line), at)))
        .unwrap_or_else(|| panic!("no caret in {:?}", d.lines()));
    (d.lines(), line, at)
}

#[test]
fn a_line_that_enter_opened_is_a_step() {
    // The file, the line with the caret, how far into it that is, and how often Enter is pressed.
    for (file, at, offset) in [
        ("Top\n\nMiddle\n", 0, 3),
        ("Top\n\nMiddle\n", 1, 6),
        ("Top\n\nMiddle\n", 1, 0),
        ("Top\n\nMiddle\n", 0, 0),
        ("Top\n\nMiddle\n", 0, 1),
        ("# Top\n\nMiddle\n", 0, 3),
        ("- a\n- b\n", 0, 1),
        ("- a\n- b\n", 1, 1),
        ("- a\n  - b\n", 1, 1),
        ("- [ ] a\n\nEnd\n", 0, 1),
        ("1. a\n\nEnd\n", 0, 1),
        ("> a\n\nEnd\n", 0, 1),
        ("Top\n\n![a](a.png)\n", 0, 3),
    ] {
        for (count, saves) in [(1, false), (1, true), (2, false), (2, true), (3, false), (3, true)] {
            let what = format!("{file:?} at {at}, {offset}, {count} times, saves: {saves}");
            let d = edit(file);
            d.caret_in_line(at, offset);
            let settle = || {
                if saves {
                    d.settle()
                }
            };
            let mut seen = vec![shown(&d)];
            for _ in 0..count {
                d.press("Enter");
                settle();
                seen.push(shown(&d));
            }
            for round in 0..2 {
                for before in seen[..count].iter().rev() {
                    d.press("cmd+z");
                    settle();
                    assert_eq!(&shown(&d), before, "undo {round}, {what}");
                }
                assert!(!d.read(|e| e.can_undo()), "{what}");
                assert_eq!(d.now(), file, "{what}");
                for after in &seen[1..] {
                    d.press("cmd+shift+z");
                    settle();
                    assert_eq!(&shown(&d), after, "redo {round}, {what}");
                }
                assert!(!d.read(|e| e.can_redo()), "{what}");
            }
        }
    }
}

#[test]
fn what_was_typed_before_and_after_an_opened_line_are_other_steps() {
    for saves in [false, true] {
        let d = edit("Top\n\nMiddle\n");
        let settle = || {
            if saves {
                d.settle()
            }
        };
        d.caret_in_line(0, 3);
        d.keys("s");
        settle();
        d.press("Enter");
        settle();
        d.keys("New");
        settle();
        let steps =
            [vec!["Tops", "New", "Middle"], vec!["Tops", "", "Middle"], vec!["Tops", "Middle"], vec!["Top", "Middle"]];
        for step in &steps[1..] {
            d.press("cmd+z");
            settle();
            assert_eq!(d.lines(), *step, "saves: {saves}");
        }
        for step in steps[..3].iter().rev() {
            d.press("cmd+shift+z");
            settle();
            assert_eq!(d.lines(), *step, "saves: {saves}");
        }
        assert_eq!(shown(&d).1, "New");
    }
}

#[test]
fn an_opened_line_that_is_left_or_closed_can_be_undone() {
    // Typed elsewhere, the caret goes back to there, and the line stays until its own step.
    let d = edit("Top\n\nMiddle\n");
    d.caret_in_line(0, 3);
    d.press("Enter");
    d.caret_in_line(2, 6);
    d.keys("s");
    d.press("cmd+z");
    assert_eq!(shown(&d), (vec!["Top".into(), String::new(), "Middle".into()], "Middle".into(), 6));
    d.press("cmd+z");
    assert_eq!(shown(&d), (vec!["Top".into(), "Middle".into()], "Top".into(), 3));

    // Backspace closes it, which is a step as well.
    d.press("cmd+shift+z");
    d.caret_in_line(1, 0);
    d.press("Backspace");
    assert_eq!(shown(&d), (vec!["Top".into(), "Middle".into()], "Top".into(), 3));
    d.press("cmd+z");
    assert_eq!(shown(&d), (vec!["Top".into(), String::new(), "Middle".into()], String::new(), 0));
    d.keys("x");
    assert_eq!(d.now(), "Top\n\nx\n\nMiddle\n");
}

#[test]
fn a_finger_after_a_new_line_and_a_word_finds_its_line() {
    let d = edit("Top\n\nMiddle\n\nLower\n\nLast\n");
    d.caret_in_line(0, 3);
    d.press("Enter");
    d.keys("word");
    d.ui.advance(std::time::Duration::from_millis(3000));
    let at = d.point_of("Lower", 2);
    d.ui.tree().finger_pressed(at);
    d.ui.settle();
    d.ui.tree().pointer_released(at, earkeep_framework::tree::Button::Left, Default::default());
    d.ui.tree().pointer_left();
    d.ui.settle();
    assert_eq!(shown(&d).1, "Lower");
    assert_eq!(d.now(), "Top\n\nword\n\nMiddle\n\nLower\n\nLast\n");
}

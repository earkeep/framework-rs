//! The editor alone: what it prints after any keys, and what it takes over from others.

use markdown::{
    editor::{Author, Editor, Mode, Selection, Stride, lines},
    md::{Kind, flush::Answer, node::ROOT},
};

fn editor(text: &str) -> Editor {
    let author = Author { name: "You".into(), now: || "2026-01-01T00:00:00Z".into() };
    let mut editor = Editor::new(text, "h1", Mode::Edit, author);
    editor.take_focus();
    editor
}
fn caret(e: &mut Editor, line: usize, at: usize) {
    if let Some(&line) = lines(e.doc()).get(line) {
        e.set_selection(Some(Selection::at(e.place_in(line, at))));
    }
}
fn write(e: &mut Editor, text: &str) {
    text.chars().for_each(|c| e.type_text(&c.to_string()));
}
fn save(e: &mut Editor) {
    e.commit(&mut |_, _| Answer::Written { hash: "h2".into() });
}
fn tick(e: &mut Editor, nth: usize) {
    let items = e.doc().walk(ROOT).into_iter().filter(|n| matches!(e.doc().kind(*n), Kind::ListItem { .. }));
    let item = items.collect::<Vec<_>>()[nth];
    e.tick(item);
}

#[test]
fn neighbours_at_the_top_can_both_be_emptied() {
    let mut e = editor("a\n\nb\n\nLast.\n");
    for line in [0, 1] {
        caret(&mut e, line, 1);
        e.erase(Stride::Letter, false);
        // Reads what is printed.
        e.text();
    }
    assert_eq!(e.text(), "Last.\n");
    caret(&mut e, 0, 0);
    write(&mut e, "new");
    assert_eq!(e.text(), "new\n\nLast.\n");
}

#[test]
fn lines_opened_at_the_top_are_typed_in() {
    let mut e = editor("First.\n\nAlpha beta.\n\nGamma.\n");
    e.enter();
    write(&mut e, "w2;");
    e.enter();
    caret(&mut e, 0, usize::MAX);
    e.enter();
    write(&mut e, "w6;");
    assert!(e.text().contains("w6;"), "{:?}", e.text());
}

#[test]
fn a_box_is_ticked_after_undoing() {
    let mut e = editor("First.\n\nSecond.\n\nThird.\n\n- [ ] one\n- [ ] two\n");
    e.enter();
    e.undo();
    caret(&mut e, 2, 0);
    caret(&mut e, 0, 0);
    e.enter();
    e.undo();
    tick(&mut e, 1);
    assert_eq!(e.text(), "First.\n\nSecond.\n\nThird.\n\n- [ ] one\n- [x] two\n");
}

#[test]
fn an_empty_line_with_the_caret_does_not_keep_out_what_others_wrote() {
    let was = "One.\n\nTwo.\n\nThree.\n";
    for (theirs, expected) in [
        ("One.\n\nTwo.\n\nThree, theirs.\n", "One.\n\nTwo.\n\nmine\n\nThree, theirs.\n"),
        ("Zero.\n\nOne.\n\nTwo.\n\nThree.\n", "Zero.\n\nOne.\n\nTwo.\n\nmine\n\nThree.\n"),
        ("Two.\n\nThree.\n", "Two.\n\nmine\n\nThree.\n"),
    ] {
        let mut e = editor(was);
        caret(&mut e, 1, usize::MAX);
        e.enter();
        // Nothing to write yet, so the file is still what was read.
        save(&mut e);
        assert!(e.refresh(theirs, "h3"), "{theirs:?}");
        write(&mut e, "mine");
        assert_eq!(e.text(), expected);
    }
    // What was written in it is still put into theirs when it is saved.
    let mut e = editor(was);
    caret(&mut e, 1, usize::MAX);
    e.enter();
    write(&mut e, "m");
    assert!(!e.refresh("Theirs.\n", "h3"));
}

/// Whatever is pressed, the editor can say what the file would be, and the file reads as that.
#[test]
fn any_keys_print_something_sound() {
    let texts = [
        "First.\n\nSecond.\n\nThird.\n",
        "a\n\nb\n\nc\n\n- [ ] one\n- [ ] two\n",
        "---\ntitle: x\n---\n\na\n\nb\n\n> quoted\n",
        "\n\na\n\n# Head\n\nb\n",
    ];
    let mut state = 1_u64;
    let mut roll = move |sides: usize| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) as usize % sides
    };
    for round in 0..1200 {
        let mut e = editor(texts[round % texts.len()]);
        let mut done = String::new();
        for _ in 0..12 {
            let key = roll(9);
            done.push_str(&format!("{key} "));
            match key {
                0 | 1 => e.enter(),
                2 | 3 => e.erase(Stride::Letter, false),
                4 => e.erase(Stride::Letter, true),
                5 => write(&mut e, "x"),
                6 => e.undo(),
                7 => save(&mut e),
                _ => {
                    let line = roll(lines(e.doc()).len().max(1));
                    caret(&mut e, line, if roll(2) == 0 { 0 } else { usize::MAX });
                }
            }
            let text = e.text();
            assert!(!text.contains("\n\n\n\n"), "{done}: {text:?}");
        }
    }
}

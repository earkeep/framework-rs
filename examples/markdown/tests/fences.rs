//! Enter after a fence: it starts a block of code, and it ends one.

mod desk;

use desk::{Desk, edit};
use markdown::editor::Mode;

/// What may stand right below the code, all of it without a blank line in between.
const BELOW: [&str; 9] = [
    "",
    "Below.\n",
    "![a](a.png)\n",
    "![a](a.png)\n\n![b](b.png)\n",
    "---\n",
    "<div>\n",
    "# Below\n",
    "- one\n",
    "> one\n",
];
const FRONT: &str = "---\ntitle: Plan\n---\n\n";
const NOTES: &str = "\n\n---\ncomments:\n  c1:\n    by: You\n    at: 2026-12-30T04:45:12Z\n";

/// Presses keys, and has the file read after each of them as an app does that saves often.
fn type_read(d: &Desk, keys: &str) {
    for key in keys.chars() {
        d.keys(&key.to_string());
        d.now();
    }
}
/// The text of the line with the caret, and how far into it that is.
fn line(d: &Desk) -> (String, usize) {
    d.read(|e| {
        let (line, at) = e.caret_line().expect("there is a caret");
        (desk::text_in(e.doc(), line), at)
    })
}

#[test]
fn enter_after_an_opening_fence_starts_code() {
    for below in BELOW {
        for (fence, end) in [("```", "```"), ("```rust", "```"), ("~~~~ts", "~~~~"), ("~~~a`b", "~~~")] {
            let after = if below.is_empty() { String::new() } else { format!("\n{below}") };
            let start = format!("One.\n{after}");
            let d = edit(&start);
            d.caret_after("One.");
            type_read(&d, &format!("\n{fence}"));
            let typed = d.now();
            type_read(&d, "\n");
            assert_eq!(d.now(), format!("One.\n\n{fence}\n{end}\n{after}"));
            assert_eq!(line(&d), (String::new(), 0));
            d.settle();
            type_read(&d, "a\nb");
            d.settle();
            assert_eq!(d.now(), format!("One.\n\n{fence}\na\nb\n{end}\n{after}"));

            // Undone, it is the line that was typed, and what is below it is no code.
            let d = edit(&start);
            d.caret_after("One.");
            type_read(&d, &format!("\n{fence}\n"));
            d.press("cmd+z");
            assert_eq!(d.now(), typed);
            assert_eq!(line(&d), (fence.to_owned(), fence.len()));
            assert!(!d.blocks().contains(&"code"), "{:?}", d.blocks());
            d.keys("x");
            assert_eq!(d.now(), typed.replace(fence, &format!("{fence}x")));
            d.press("Backspace");
            type_read(&d, "\n");
            assert_eq!(d.now(), format!("One.\n\n{fence}\n{end}\n{after}"));

            // And done again.
            d.press("cmd+z");
            d.press("cmd+shift+z");
            assert_eq!(d.now(), format!("One.\n\n{fence}\n{end}\n{after}"));
            type_read(&d, "c");
            assert_eq!(d.now(), format!("One.\n\n{fence}\nc\n{end}\n{after}"));
        }
    }
}

#[test]
fn only_a_fence_alone_at_the_top_starts_code() {
    for typed in ["``", "```a`", "a```", "\\```"] {
        let d = edit("One.\n");
        d.caret_after("One.");
        type_read(&d, &format!("\n{typed}\nx"));
        assert_eq!(d.now(), format!("One.\n\n{typed}\n\nx\n"));
    }
    let d = edit("- one\n");
    d.caret_after("one");
    type_read(&d, "\n```\n");
    assert!(!d.now().contains("```\n  ```"), "{:?}", d.now());
}

#[test]
fn enter_after_a_closing_fence_leaves_the_code() {
    for below in BELOW {
        for (file, typed) in [("```rust\na\n```\n", "```"), ("~~~\na\n~~~\n", "~~~~"), ("````\na\n````\n", "````")] {
            for saves in [false, true] {
                let start = format!("{file}{below}");
                let d = edit(&start);
                d.caret_after("a");
                type_read(&d, "\n");
                if saves {
                    d.settle();
                }
                type_read(&d, typed);
                type_read(&d, "\n");
                assert_eq!(d.now(), start, "no trace of it");
                assert_eq!(line(&d), (String::new(), 0));
                if saves {
                    d.settle();
                }
                type_read(&d, "New");
                let after = if below.is_empty() { String::new() } else { format!("\n{below}") };
                assert_eq!(d.now(), format!("{file}\nNew\n{after}"));
                d.settle();
                assert_eq!(d.now(), format!("{file}\nNew\n{after}"));
                assert_eq!(line(&d), ("New".to_owned(), 3));
            }
        }
    }
}

#[test]
fn leaving_code_is_one_step() {
    let d = edit("```\na\n```\nBelow.\n");
    d.caret_after("a");
    type_read(&d, "\n```");
    let shown = d.text();
    type_read(&d, "\n");
    assert_eq!(d.now(), "```\na\n```\nBelow.\n");
    d.press("cmd+z");
    assert_eq!(d.text(), shown);
    assert_eq!(line(&d).1, "a\n```".len());
    d.press("cmd+shift+z");
    assert_eq!(d.now(), "```\na\n```\nBelow.\n");
    line(&d);
}

#[test]
fn both_in_a_row_leave_an_empty_block() {
    for (start, whole) in [("", "```\n```\n"), (FRONT, "---\ntitle: Plan\n---\n```\n```\n")] {
        let d = edit(start);
        d.focus();
        d.change(|e| e.caret_to_end());
        type_read(&d, "```\n```\n");
        assert_eq!(d.now().trim_end(), whole.trim_end(), "from {start:?}");
        assert_eq!(line(&d), (String::new(), 0));
        type_read(&d, "End");
        assert_eq!(d.now().trim_end(), format!("{whole}\nEnd"));
        // All of it back, and forward again.
        d.times(12, "cmd+z");
        assert_eq!(d.now().trim_end(), start.trim_end());
        d.times(12, "cmd+shift+z");
        assert_eq!(d.now().trim_end(), format!("{whole}\nEnd"));
    }
}

#[test]
fn a_file_may_have_anything_else_in_it() {
    let start = format!("{FRONT}One \u{e001}\u{e000}.\r\n\r\n{{==Two==}}{{>>hm<<}}{{#c1}}.{NOTES}");
    let d = edit(&start);
    let clean = start.replace("\r\n", "\n");
    d.caret_after("One \u{e001}\u{e000}.");
    type_read(&d, "\n```js\na\n```\nEnd");
    d.settle();
    let whole = clean.replace("\n\n{==", "\n\n```js\na\n```\n\nEnd\n\n{==");
    assert_eq!(d.read(|e| e.text()), whole);
    assert_eq!(d.read(|e| e.notes()).len(), 1);
}

#[test]
fn code_that_goes_on_to_the_end_of_the_file_is_closed() {
    for (file, whole) in [("One.\n\n```\na\nb\n", "One.\n\n```\na\nb\n```\n"), ("```\nb", "```\nb\n```\n")] {
        let d = edit(file);
        d.caret_after("b");
        type_read(&d, "\n```\n");
        assert_eq!(d.now(), whole);
        type_read(&d, "New");
        assert_eq!(d.now().trim_end(), format!("{}\n\nNew", whole.trim_end()));
    }
}

#[test]
fn elsewhere_enter_is_a_new_line_of_code() {
    // Another character, a shorter fence, one that is not at the end, and Shift+Enter.
    for (file, typed) in [("```\na\n```\n", "~~~"), ("````\na\n````\n", "```"), ("```\na\n```\n", "```b")] {
        let d = edit(file);
        d.caret_after("a");
        type_read(&d, &format!("\n{typed}\nc"));
        assert_eq!(d.now(), file.replace("a\n", &format!("a\n{typed}\nc\n")));
    }
    let d = edit("```\na\n```\n");
    d.caret_after("a");
    type_read(&d, "\n```");
    d.press("shift+Enter");
    d.keys("c");
    assert_eq!(d.now(), "````\na\n```\nc\n````\n");

    // Suggestions are not made of code.
    let d = desk::open("One.\n", Mode::Suggest);
    d.caret_after("One.");
    type_read(&d, "\n```\n");
    assert!(!d.blocks().contains(&"code"));
}

/// Fences, lines and words in any order. All of it undone is the file as it was, and all of it done again what it became.
#[test]
fn undo_and_redo_go_all_the_way_across_fences() {
    let keys =
        ["`", "```", "```", "~~~", "Enter", "Enter", "Enter", "Enter", "a", "b", "Backspace", "ArrowUp", "ArrowLeft"];
    for file in ["One.\n", "One.\n\nTwo.\n\n```\nx\n```\nBelow.\n"] {
        for seed in 1..=30_u32 {
            let d = edit(file);
            d.caret_after("One.");
            let mut state = seed.wrapping_mul(2_654_435_761);
            let mut pressed = vec![];
            for _ in 0..14 {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                let key = keys[(state >> 7) as usize % keys.len()];
                if key.len() == 3 {
                    d.keys(key)
                } else {
                    d.press(key)
                }
                pressed.push(key);
                d.now();
                assert!(d.read(|e| e.caret_line().is_some()), "no caret in {file:?} after {pressed:?}");
            }
            let last = d.now();
            d.times(20, "cmd+z");
            assert_eq!(d.now(), file, "{pressed:?} undone");
            d.times(20, "cmd+shift+z");
            assert_eq!(d.now(), last, "{pressed:?} done again");
        }
    }
}

#[test]
fn code_that_is_only_its_opening_fence_can_be_typed_into() {
    // The file, the line of its code, and the file with `x` in it, with an empty line, and with two pasted ones.
    let cases = [
        ("One.\n\n```\n", 1, "One.\n\n```\nx\n", "One.\n\n```\n\n", "One.\n\n```\np\nq\n"),
        ("```js", 0, "```js\nx", "```js\n\n", "```js\np\nq"),
        ("~~~\n", 0, "~~~\nx\n", "~~~\n\n", "~~~\np\nq\n"),
        ("- one\n\n  ```\n", 1, "- one\n\n  ```\n  x\n", "- one\n\n  ```\n\n", "- one\n\n  ```\n  p\n  q\n"),
        ("- ```\n- two\n", 0, "- ```\n  x\n- two\n", "- ```\n\n- two\n", "- ```\n  p\n  q\n- two\n"),
        ("> ```\n", 0, "> ```\n> x\n", "> ```\n>\n", "> ```\n> p\n> q\n"),
        ("> ```\n\nBelow.\n", 0, "> ```\n> x\n\nBelow.\n", "> ```\n>\n\nBelow.\n", "> ```\n> p\n> q\n\nBelow.\n"),
    ];
    for (file, code, typed, entered, pasted) in cases {
        for saves in [false, true] {
            let open = || {
                let d = edit(file);
                d.caret_in_line(code, 0);
                d
            };
            let undone = |d: &Desk| {
                d.press("cmd+z");
                assert_eq!(d.now(), file, "one step");
                // The caret is in the code again.
                d.keys("x");
                assert_eq!(d.now(), typed);
            };
            let save = |d: &Desk| {
                if saves {
                    d.settle()
                }
            };
            let d = open();
            type_read(&d, "x");
            save(&d);
            assert_eq!(d.now(), typed);
            type_read(&d, "y");
            assert_eq!(d.now(), typed.replace('x', "xy"));
            d.times(2, "Backspace");
            if !saves {
                assert_eq!(d.now(), file, "all of it taken back");
            }

            let d = open();
            type_read(&d, "\n");
            save(&d);
            assert_eq!(d.now(), entered);
            undone(&d);
            let d = open();
            type_read(&d, "\n");
            save(&d);
            type_read(&d, "x");
            assert_eq!(d.now().trim_end(), typed.trim_end(), "in the line that Enter opened");

            let d = open();
            d.paste("p\nq");
            save(&d);
            assert_eq!(d.now(), pasted);
            undone(&d);
        }
    }
    let d = edit("One.\n\n```\n");
    d.caret_in_line(1, 0);
    type_read(&d, "x");
    d.press("cmd+z");
    assert_eq!(d.now(), "One.\n\n```\n");
    d.keys("y");
    assert_eq!(d.now(), "One.\n\n```\ny\n");
}

#[test]
fn a_fence_below_the_opening_one_leaves_the_code() {
    for (file, whole) in [("One.\n\n```\n", "One.\n\n```\n```\n"), ("```js", "```js\n```\n"), ("~~~\n\n", "~~~\n~~~\n")]
    {
        let d = edit(file);
        d.focus();
        d.change(|e| e.caret_to_end());
        type_read(&d, &format!("{}\n", if file.starts_with('~') { "~~~" } else { "```" }));
        assert_eq!(d.now(), whole);
        type_read(&d, "z");
        assert_eq!(d.now(), format!("{whole}\nz\n"));
        // Undone and done again, the caret is after what comes back.
        d.press("cmd+z");
        d.press("cmd+shift+z");
        d.keys("q");
        assert_eq!(d.now(), format!("{whole}\nzq\n"));
    }
}

#[test]
fn a_comment_stays_beside_code_that_is_only_a_fence() {
    let start = format!("{{==Two==}}{{>>hm<<}}{{#c1}}.\n\n```{NOTES}");
    let d = edit(&start);
    d.caret_in_line(1, 0);
    type_read(&d, "x");
    d.settle();
    assert_eq!(d.read(|e| e.notes()).len(), 1);
    assert!(d.read(|e| e.text()).contains("\n```\nx\n\n---\ncomments:"), "{:?}", d.read(|e| e.text()));
}

#[test]
fn the_fourth_enter_leaves_the_code() {
    // The file, and what is left of it.
    let closed = |file: &str| (file.to_owned(), file.to_owned());
    let mut cases = vec![
        closed("```rust\na\n```\n"),
        closed("~~~\nx\n\n\na\n~~~\n"),
        closed("One.\n\n```\n  a\n```\n"),
        closed("> ```\n> a\n> ```\n"),
        closed("> One.\n>\n> ```\n> a\n> ```\n>\n> Two.\n"),
        ("```\na\n".into(), "```\na\n```\n".into()),
        ("~~~~js\na".into(), "~~~~js\na\n~~~~\n".into()),
        ("> ```\n> a\n".into(), "> ```\n> a\n> ```\n".into()),
        ("> ```\n> a\n\nEnd.\n".into(), "> ```\n> a\n> ```\n\nEnd.\n".into()),
    ];
    cases.extend(BELOW.map(|below| closed(&format!("```\na\n```\n{below}"))));
    for (file, whole) in cases {
        for (saves, spaces) in [(false, ""), (true, ""), (false, " "), (true, "  ")] {
            let d = edit(&file);
            d.caret_after("a");
            for _ in 0..3 {
                type_read(&d, &format!("\n{spaces}"));
                if saves {
                    d.settle();
                }
            }
            let (three, at) = (d.now(), line(&d));
            assert_ne!(three, whole);
            type_read(&d, "\n");
            assert_eq!(d.now(), whole, "{file:?}, saves: {saves}, {spaces:?}");
            assert_eq!(line(&d), (String::new(), 0));

            // One step brings the empty lines back, and one takes them again.
            d.press("cmd+z");
            assert_eq!((d.now(), line(&d)), (three, at), "{file:?}, saves: {saves}, {spaces:?}");
            d.press("cmd+shift+z");
            assert_eq!((d.now(), line(&d)), (whole.clone(), (String::new(), 0)));
            if saves {
                d.settle();
            }
            type_read(&d, "New");
            let quoted = file.starts_with('>');
            let new = if quoted { "> ```\n>\n> New\n" } else { "\n\nNew\n" };
            assert!(d.now().contains(new), "{:?}", d.now());
            let without = d.now().replacen(if quoted { ">\n> New\n" } else { "\nNew\n" }, "", 1);
            assert!(without == whole || without.replacen("\n\n", "\n", 1) == whole, "{without:?} of {whole:?}");
            d.settle();
            assert_eq!(line(&d), ("New".to_owned(), 3));
        }
    }
}

#[test]
fn four_enters_in_empty_code_leave_it_empty() {
    for (file, whole) in [
        ("```\n```\n", "```\n```\n"),
        ("```\n", "```\n```\n"),
        ("~~~js", "~~~js\n~~~\n"),
        ("> ```\n> ```\n", "> ```\n> ```\n"),
        ("> ```\n", "> ```\n> ```\n"),
    ] {
        for saves in [false, true] {
            let d = edit(file);
            d.caret_in_line(0, 0);
            for i in 0..4 {
                assert!(d.read(|e| e.is_in_code()), "before press {i} in {file:?}");
                type_read(&d, "\n");
                if saves {
                    d.settle();
                }
            }
            assert_eq!(d.now(), whole, "{file:?}, saves: {saves}");
            type_read(&d, "z");
            assert!(d.now().ends_with("z\n") && !d.now().contains("```z"), "{:?}", d.now());
        }
    }
}

#[test]
fn enter_goes_on_with_code_elsewhere() {
    // Not at its end, in a list, and with Shift.
    let d = edit("```\na\n\n\n\nb\n```\n");
    d.caret_after("a\n\n\n");
    type_read(&d, "\n");
    assert_eq!(d.now(), "```\na\n\n\n\n\nb\n```\n");
    let d = edit("- ```\n  a\n  ```\n");
    d.caret_after("a");
    type_read(&d, "\n\n\n\nb");
    assert_eq!(d.now(), "- ```\n  a\n\n\n\n  b\n  ```\n");
    let d = edit("```\na\n```\n");
    d.caret_after("a");
    d.times(5, "shift+Enter");
    d.keys("b");
    assert_eq!(d.now(), "```\na\n\n\n\n\nb\n```\n");
}

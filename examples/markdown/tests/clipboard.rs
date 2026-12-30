//! Copying and pasting between files. After `clipboard.browser.test.ts`; what comes as HTML from
//! other programs is not read here, only its plain text.

mod desk;

use desk::{Desk, edit, open};
use markdown::editor::Mode;

const FROM: &str =
    "# From\n\n## Steps\n\n- [ ] Write the *plan*\n  - Ask **Ann**\n- Ship\n\n> Quoted `code`\n\nAfter\n";
const INTO: &str = "# Into\n\nFirst.\n";

fn copied(from: &str, to: &str, until: usize) -> String {
    let d = edit(FROM);
    d.select_across(from, 0, to, until);
    d.press("cmd+c");
    d.clipboard().unwrap()
}
fn paste_after(d: &Desk, phrase: &str, text: &str) {
    d.caret_after(phrase);
    d.paste(text);
}

#[test]
fn blocks_are_pasted_as_they_were_written() {
    let blocks = {
        let d = edit(FROM);
        let (steps, start) = d.run_with("Steps");
        let last = *d.read(|e| markdown::editor::lines(e.doc())).get(5).unwrap();
        let end = d.read(|e| e.place_in(last, "Quoted code".len()));
        d.select_nodes((steps, start), (end.node, end.offset));
        d.press("cmd+c");
        d.clipboard().unwrap()
    };
    for mode in [Mode::Edit, Mode::Suggest] {
        let d = open(INTO, mode);
        paste_after(&d, "First.", &blocks);
        d.settle();
        let wanted =
            "# Into\n\nFirst.\n\n## Steps\n\n- [ ] Write the *plan*\n  - Ask **Ann**\n- Ship\n\n> Quoted `code`\n";
        assert_eq!(d.plain(), wanted, "{mode:?}");
        if mode == Mode::Suggest {
            assert!(d.last().contains("## {++Steps++}{#s1}"), "{}", d.last());
            assert!(!d.last().contains("#s2"), "it is one suggestion");
        }
    }
}
#[test]
fn items_go_into_a_list() {
    let items = copied("Write the ", "Ship", 4);
    let d = edit("# Into\n\n- One\n- Two\n");
    paste_after(&d, "One", &items);
    d.settle();
    assert_eq!(d.last(), "# Into\n\n- One\n- [ ] Write the *plan*\n  - Ask **Ann**\n- Ship\n- Two\n");
}
#[test]
fn words_typed_after_go_into_the_last_block() {
    let blocks = copied("Steps", "Ship", 4);
    let d = edit(INTO);
    paste_after(&d, "First.", &blocks);
    d.keys(" now");
    d.settle();
    assert!(d.last().contains("- Ship now\n"), "{}", d.last());
}
#[test]
fn words_from_elsewhere_are_words() {
    let d = edit(INTO);
    paste_after(&d, "First.", "2 * 3");
    assert!(d.text().contains("First.2 * 3"));
    d.settle();
    assert!(d.text().contains("First.2 * 3"), "{}", d.last());
}
#[test]
fn cut_takes_the_words_out() {
    let d = edit(INTO);
    d.select("First");
    d.press("cmd+x");
    assert_eq!(d.clipboard().as_deref(), Some("First"));
    assert_eq!(d.lines(), ["Into", "."]);
    d.press("cmd+v");
    d.settle();
    assert_eq!(d.now(), INTO);
    let d = desk::suggest(INTO);
    d.select("First");
    d.press("cmd+x");
    assert_eq!(d.del(), ["First"], "which is a suggestion while suggesting");
}

#[test]
fn what_is_deleted_or_pasted_over_several_blocks_is_one_step() {
    for settle in [false, true] {
        let d = edit(FROM);
        d.caret_after("After");
        d.press("cmd+a");
        d.press("Backspace");
        if settle {
            d.settle();
        }
        assert_eq!(d.now(), "# \n");
        d.press("cmd+z");
        assert_eq!(d.now(), FROM);
        d.press("cmd+shift+z");
        assert_eq!(d.now(), "# \n");
        d.press("cmd+z");
        d.select_across("Steps", 2, "Ship", 2);
        d.paste("X\n\nY");
        d.press("cmd+z");
        assert_eq!(d.now(), FROM);
    }
}
#[test]
fn blocks_take_the_place_of_several() {
    let d = edit(FROM);
    d.select_across("Steps", 2, "Ship", 2);
    d.paste("X\n\nY");
    d.settle();
    assert_eq!(d.now(), "# From\n\n## St\n\nX\n\nY\n\nip\n\n> Quoted `code`\n\nAfter\n");
    // All of it, with a heading at the start that goes as well.
    for text in ["X\n\nY", "# X\n\n- Y"] {
        let d = edit(FROM);
        d.caret_after("After");
        d.press("cmd+a");
        d.paste(text);
        d.settle();
        assert_eq!(d.now(), format!("{text}\n"));
    }
}
#[test]
fn lines_pasted_into_code_stay_lines() {
    let d = edit("A\n\n```\ncode here\n```\n\nB\n");
    d.caret_after("code");
    d.paste(" one\n\n    two\n  three");
    d.settle();
    assert_eq!(d.now(), "A\n\n```\ncode one\n\n    two\n  three here\n```\n\nB\n");
}
#[test]
fn a_fence_pasted_into_code_does_not_end_it() {
    let d = edit("A\n\n```rust\ncode here\n```\n\nB\n");
    d.caret_after("code");
    d.paste("\n```\nfn a() {}\n````\n");
    d.settle();
    let text = "A\n\n`````rust\ncode\n```\nfn a() {}\n````\n here\n`````\n\nB\n";
    assert_eq!(d.now(), text);
    // It is read as it was written, and goes on so.
    let d = edit(text);
    d.caret_after("fn a()");
    d.keys("b");
    d.settle();
    assert_eq!(d.now(), text.replace("a()", "a()b"));
    // What cannot end it leaves the fence as it is.
    let d = edit("~~~\ncode here\n~~~\n");
    d.caret_after("code");
    d.paste("\n```\n~~~ no end\n    ~~~\n");
    d.settle();
    assert_eq!(d.now(), "~~~\ncode\n```\n~~~ no end\n    ~~~\n here\n~~~\n");
}
#[test]
fn what_is_pasted_after_all_was_deleted_starts_the_file() {
    for before in ["One.\n", "One.\n\nTwo.\n", "- a\n- b\n"] {
        for settle in [false, true] {
            for (text, wanted) in [("Teams", "TeamsTeams\n"), ("A\n\nB", "A\n\nB\n\nA\n\nB\n")] {
                let d = edit(before);
                d.focus();
                d.press("cmd+a");
                d.press("cmd+a");
                d.press("Backspace");
                if settle {
                    d.settle();
                }
                d.paste(text);
                d.paste(text);
                d.settle();
                assert_eq!(d.now(), wanted, "{before:?}, {settle}");
            }
        }
    }
}

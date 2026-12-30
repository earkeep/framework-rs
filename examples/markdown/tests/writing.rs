//! Blocks: Enter, Backspace, Tab, lists, rules, tables, and the toolbar. After
//! `format.browser.test.ts`.

mod desk;

use desk::{Desk, edit, ids, open, suggest};
use earkeep_framework::{prelude::*, tree::Modifiers};
use markdown::{
    editor::Mode,
    md::{Kind, format::Block, node::Alert, node::ROOT, parse},
};

const NOTE: &str = "# Plan\n\nWe ship on Thursday.\n";
const END: &str = "We ship on Thursday.";
const THREE: &str = "# Plan\n\nOne.\n\nTwo.\n\nThree.\n";
const BOTH: [Mode; 2] = [Mode::Edit, Mode::Suggest];

fn at_end(mode: Mode, keys: &str) -> Desk {
    let d = open(NOTE, mode);
    d.caret_after(END);
    d.keys(keys);
    d
}
fn at(line: usize, before: &str) -> Option<(usize, String)> {
    Some((line, before.to_owned()))
}
/// The lines under the title.
fn below(d: &Desk) -> Vec<String> {
    d.outline().split_off(1)
}

mod enter_at_the_end {
    use super::*;

    #[test]
    fn opens_a_line_that_is_in_the_file_once_it_has_words() {
        let d = at_end(Mode::Edit, "\n");
        assert_eq!(below(&d), [END, ""]);
        d.keys("Next");
        d.settle();
        assert_eq!(d.last(), NOTE.replace("Thursday.\n", "Thursday.\n\nNext\n"));

        let d = at_end(Mode::Suggest, "\nNext");
        assert_eq!(d.ins(), ["Next"]);
        d.settle();
        assert!(d.last().contains("Thursday.\n\n{++Next++}{#s1}\n"));
    }
    #[test]
    fn a_line_with_nothing_in_it_stays_with_the_caret() {
        let d = at_end(Mode::Edit, "\nx");
        d.press("Backspace");
        d.settle();
        assert_eq!((below(&d), d.caret()), (vec![END.into(), "".into()], at(2, "")));
        for mode in BOTH {
            let d = at_end(mode, "\nab");
            d.settle();
            d.times(2, "Backspace");
            for _ in 0..2 {
                assert_eq!((below(&d), d.caret()), (vec![END.into(), "".into()], at(2, "")), "{mode:?}");
                assert!(d.ui.tree().bounds(d.element_of("")).unwrap().h > 10.0);
                d.settle();
            }
            d.keys("cd");
            assert_eq!(below(&d), [END, "cd"], "{mode:?}");
        }
    }
    #[test]
    fn a_space_at_the_end_moves_the_caret() {
        for (text, words) in [(NOTE, END), ("# Plan\n", "Plan")] {
            let d = edit(text);
            d.caret_after(words);
            let x = || d.ui.tree().caret_area().unwrap().x;
            let before = x();
            d.keys(" ");
            assert!(x() > before + 1.0);
            d.keys("x");
            d.settle();
            assert!(d.last().contains(&format!("{words} x")));
        }
    }
    #[test]
    fn opens_another_line_after_an_empty_one() {
        for mode in BOTH {
            let d = at_end(mode, "\n\n");
            assert_eq!((below(&d).len(), d.caret()), (3, at(3, "")));
            d.keys("x");
            assert_eq!(below(&d), [END, "", "x"]);
            d.settle();
            assert_eq!(below(&d), [END, "", "x"], "{mode:?}");
            assert_eq!(d.plain().trim_end(), format!("{}\nx", NOTE));
        }
        let d = edit("# Plan\n\n##\n");
        d.caret_in_line(1, 0);
        d.keys("\nx");
        assert_eq!(d.outline(), ["# Plan", "## ", "x"]);
    }
    #[test]
    fn spaces_stay_as_many_as_were_typed() {
        for mode in BOTH {
            let d = at_end(mode, "   x");
            assert_eq!(below(&d), ["We ship on Thursday.   x"]);
            d.settle();
            assert_eq!(d.plain(), "# Plan\n\nWe ship on Thursday.   x\n");
        }
    }
    #[test]
    fn backspace_takes_the_empty_line_out_again() {
        let d = at_end(Mode::Edit, "\n");
        d.press("Backspace");
        d.keys("!");
        assert_eq!(below(&d), ["We ship on Thursday.!"]);
        d.settle();
        assert_eq!(d.last(), NOTE.replace("Thursday.", "Thursday.!"));
    }
    #[test]
    fn opens_the_next_item_and_leaves_the_list_from_an_empty_one() {
        for (text, keys, written) in [
            ("- one\n", "\ntwo\n\nafter", "- one\n- two\n\nafter\n"),
            ("- [x] one\n", "\ntwo", "- [x] one\n- [ ] two\n"),
        ] {
            let d = edit(text);
            d.caret_after("one");
            d.keys(keys);
            d.settle();
            assert_eq!(d.last(), written);
        }
    }
    #[test]
    fn a_new_task_has_a_line_beside_its_box() {
        let d = edit("- [ ] one\n");
        d.caret_after("one");
        d.press("Enter");
        assert_eq!((d.outline(), d.caret()), (vec!["[ ] one".into(), "[ ] ".into()], at(1, "")));
        let row = d.ui.tree().bounds(d.element_of("")).unwrap();
        let above = d.ui.tree().bounds(d.element_of("one")).unwrap();
        assert!(row.h > 10.0 && row.x == above.x, "{row:?} {above:?}");
        d.keys("x");
        assert_eq!(d.outline(), ["[ ] one", "[ ] x"]);
    }
}

mod enter_inside {
    use super::*;

    #[test]
    fn splits_a_paragraph() {
        for mode in BOTH {
            let d = open(NOTE, mode);
            d.caret_after("We ship");
            d.press("Enter");
            assert_eq!(below(&d), ["We ship", "on Thursday."]);
            d.keys("X");
            assert_eq!(below(&d), ["We ship", "Xon Thursday."]);
            d.settle();
            assert_eq!(d.plain(), "# Plan\n\nWe ship\n\nXon Thursday.\n");
        }
    }
    #[test]
    fn the_caret_stays_at_the_start_of_the_second_half() {
        for mode in BOTH {
            for (index, before, after) in [
                (2, ["One.", "Tw", "o.", "Three."], ["One.", "Tw", "Xo.", "Three."]),
                (0, ["One.", "", "Two.", "Three."], ["One.", "", "XTwo.", "Three."]),
            ] {
                let d = open(THREE, mode);
                d.caret_at("Two.", index);
                d.press("Enter");
                d.settle();
                assert_eq!((below(&d), d.caret()), (before.map(str::to_owned).to_vec(), at(3, "")), "{mode:?}");
                d.keys("X");
                assert_eq!(below(&d), after, "{mode:?}");
            }
        }
    }
    #[test]
    fn splits_a_heading_and_an_item() {
        for mode in BOTH {
            let d = open("# Release plan\n", mode);
            d.caret_after("Release");
            d.press("Enter");
            assert_eq!(d.outline(), ["# Release", "plan"]);

            let d = open("1. one two\n", mode);
            d.caret_after("one");
            d.press("Enter");
            assert_eq!(d.outline(), ["1. one", "2. two"]);
            d.settle();
            assert_eq!(d.last(), "1. one\n2. two\n");
        }
    }
    #[test]
    fn at_the_start_leaves_an_empty_line_before() {
        for mode in BOTH {
            let d = open(NOTE, mode);
            d.caret_at("We ship", 0);
            d.keys("\nX");
            assert_eq!(below(&d), ["", "XWe ship on Thursday."]);
            d.settle();
            assert_eq!(below(&d), ["", "XWe ship on Thursday."]);
            assert_eq!(d.plain(), "# Plan\n\nXWe ship on Thursday.\n");
        }
        let d = edit("# Plan\n");
        d.caret_at("Plan", 0);
        d.press("Enter");
        assert_eq!(d.outline(), ["", "# Plan"]);
    }
}

mod the_toolbar {
    use super::*;

    fn button<'a>(d: &'a Desk, name: &str) -> earkeep_framework::testing::Found<'a> {
        d.ui.by_role(Role::Button, name)
    }

    #[test]
    fn formats_only_while_words_are_selected() {
        let d = suggest(NOTE);
        assert!(button(&d, "Bold").is_disabled());
        d.select("Thursday");
        assert!(!button(&d, "Bold").is_disabled() && !button(&d, "Comment").is_disabled());
        d.press("ArrowRight");
        assert!(button(&d, "Bold").is_disabled());
        let d = open(NOTE, Mode::View);
        d.select("Thursday");
        assert!(!d.ui.has_role(Role::Button, "Bold"));
    }
    #[test]
    fn formats_directly_also_while_suggesting() {
        let d = suggest(NOTE);
        d.select("Thursday");
        button(&d, "Bold").click();
        assert_eq!(d.strong(), ["Thursday"]);
        assert_eq!(d.selected(), "Thursday", "it stays selected");
        d.settle();
        assert_eq!(d.last(), NOTE.replace("Thursday", "**Thursday**"));
        button(&d, "Bold").click();
        d.settle();
        assert_eq!(d.last(), NOTE);
    }
    #[test]
    fn takes_a_format_off() {
        let d = suggest("# Plan\n\nWe ship on *Thursday*.\n");
        d.select("Thursday");
        button(&d, "Italic").click();
        d.settle();
        assert_eq!(d.last(), NOTE);
    }
    #[test]
    fn changes_the_block() {
        let d = suggest(NOTE);
        d.select("Thursday");
        button(&d, "Block: Text").click();
        d.ui.by_role(Role::MenuItem, "Heading 2").click();
        assert_eq!(d.outline(), ["# Plan", "## We ship on Thursday."]);
        d.settle();
        assert_eq!(d.last(), "# Plan\n\n## We ship on Thursday.\n");
        assert!(d.ui.has_role(Role::Button, "Block: Heading 2"));
    }
    #[test]
    fn links_the_words() {
        let d = suggest(NOTE);
        d.select("Thursday");
        button(&d, "Link").click();
        d.keys("https://x.test/\n");
        d.settle();
        assert_eq!(d.last(), NOTE.replace("Thursday", "[Thursday](https://x.test/)"));
        // The page has the keyboard again.
        assert_eq!(d.selected(), "Thursday");
        d.press("cmd+k");
        assert_eq!(d.ui.by_role(Role::TextBox, "Link").value(), "https://x.test/");
        button(&d, "Remove").click();
        d.settle();
        assert_eq!(d.last(), NOTE);
    }
    #[test]
    fn has_keys() {
        let d = suggest(NOTE);
        d.select("ship");
        d.press("cmd+i");
        d.select("Thursday");
        d.press("cmd+shift+x");
        d.settle();
        assert_eq!(d.last(), "# Plan\n\nWe *ship* on ~~Thursday~~.\n");
    }
}

mod what_is_drawn {
    use super::*;

    #[test]
    fn a_box_is_ticked_with_a_click_in_every_mode() {
        for mode in [Mode::View, Mode::Suggest, Mode::Edit] {
            let d = open("- [ ] one\n- [x] two\n", mode);
            assert_eq!(d.outline(), ["[ ] one", "[x] two"]);
            d.ui.all_by_role(Role::Checkbox)[0].click();
            d.settle();
            assert_eq!(d.last(), "- [x] one\n- [x] two\n", "{mode:?}");
            d.ui.all_by_role(Role::Checkbox)[1].click();
            d.settle();
            assert_eq!(d.last(), "- [x] one\n- [ ] two\n", "{mode:?}");
            assert_eq!(d.text_rows().iter().map(|r| r.done).collect::<Vec<_>>(), [true, false]);
        }
    }
    #[test]
    fn a_hint_has_no_marker() {
        let d = suggest("> [!WARNING]\n> Mind the gap\n");
        assert_eq!(d.outline(), ["! Mind the gap"]);
        assert_eq!(d.count(|k| matches!(k, Kind::Blockquote { alert: Some(Alert::Warning) })), 1);
    }
    #[test]
    fn code_takes_words_only_while_editing() {
        let text = "```\nlet a = 1;\n```\n";
        let d = suggest(text);
        d.caret_after("let a = 1;");
        d.keys("x");
        assert_eq!(d.outline(), ["`let a = 1;`"]);
        let d = edit(text);
        d.caret_after("let a = 1;");
        d.keys("\nlet b = 2;");
        assert_eq!(d.outline(), ["`let a = 1;\nlet b = 2;`"]);
        d.settle();
        assert_eq!(d.last(), "```\nlet a = 1;\nlet b = 2;\n```\n");
    }
}

mod empty_blocks {
    use super::*;

    #[test]
    fn go_with_backspace_to_the_end_of_the_block_above() {
        let d = edit(THREE);
        d.caret_after("Two.");
        d.times(4, "Backspace");
        assert_eq!(below(&d), ["One.", "", "Three."]);
        d.press("Backspace");
        d.keys("!");
        assert_eq!(below(&d), ["One.!", "Three."]);
        d.settle();
        assert_eq!(d.last(), "# Plan\n\nOne.!\n\nThree.\n");
    }
    #[test]
    fn go_when_the_file_has_them_empty() {
        for mode in BOTH {
            let d = open("# Plan\n\n##\n\nAfter.\n", mode);
            d.caret_in_line(1, 0);
            d.press("Backspace");
            assert_eq!((d.outline(), d.caret()), (vec!["# Plan".into(), "After.".into()], at(0, "Plan")));
            d.settle();
            assert_eq!(d.last(), "# Plan\n\nAfter.\n");
        }
        let d = edit("# Plan\n\n##\n\nAfter.\n");
        d.caret_in_line(1, 0);
        d.press("Delete");
        d.keys("X");
        d.settle();
        assert_eq!(d.last(), "# Plan\n\nXAfter.\n");
    }
    #[test]
    fn stay_when_the_caret_goes_elsewhere() {
        let d = edit(THREE);
        d.select("Two.");
        d.press("Backspace");
        d.caret_after("One.");
        d.settle();
        assert_eq!(below(&d), ["One.", "", "Three."]);
        assert_eq!(d.last(), "# Plan\n\nOne.\n\nThree.\n");
        d.caret_in_line(2, 0);
        d.keys("New");
        d.settle();
        assert_eq!(d.last(), THREE.replace("Two.", "New"));

        let d = edit(THREE);
        d.caret_after("One.");
        d.press("Enter");
        d.caret_after("Three.");
        d.settle();
        assert_eq!(below(&d), ["One.", "", "Two.", "Three."]);
    }
    #[test]
    fn an_item_becomes_text_first() {
        for text in ["- one\n", "1. one\n"] {
            let d = edit(text);
            d.caret_after("one");
            d.press("Enter");
            assert_eq!(d.items().len(), 2);
            d.press("Backspace");
            assert_eq!((d.items().len(), d.outline()[1].as_str()), (1, ""));
            d.press("Backspace");
            d.keys("!");
            d.settle();
            assert_eq!(d.last(), text.replace("one", "one!"));
        }
        let d = edit("- one\n-\n");
        d.caret_in_line(1, 0);
        d.press("Backspace");
        d.keys("two");
        d.settle();
        assert_eq!(d.last(), "- one\n\ntwo\n");
    }
    #[test]
    fn backspace_goes_through_them_one_by_one() {
        let d = edit("# Plan\n\n##\n\n-\n");
        d.caret_in_line(2, 0);
        d.press("Backspace");
        assert!(d.items().is_empty());
        d.press("Backspace");
        assert_eq!(d.caret(), at(1, ""));
        d.keys("x");
        assert_eq!(d.outline(), ["# Plan", "## x"]);

        let d = edit("# Plan\n\n##\n");
        d.caret_in_line(1, 0);
        d.press("Enter");
        d.press("Backspace");
        d.keys("x");
        assert_eq!(d.outline(), ["# Plan", "## x"]);
    }
}

mod a_selection_across_blocks {
    use super::*;

    #[test]
    fn of_whole_blocks_leaves_the_first_one_empty() {
        let d = edit(THREE);
        d.select_across("One.", 0, "Three.", 6);
        d.press("Backspace");
        assert_eq!((below(&d), d.caret()), (vec![String::new()], at(1, "")));
        d.keys("x");
        d.settle();
        assert_eq!(d.last(), "# Plan\n\nx\n");

        let d = at_end(Mode::Suggest, "\nOne.\nTwo.\nThree.\nFour.");
        d.select_across("One.", 0, "Four.", 5);
        d.press("Backspace");
        assert_eq!((below(&d), d.caret()), (vec![END.into(), String::new()], at(2, "")));
        d.keys("x");
        d.settle();
        let id = desk::without_ids(&d.last());
        assert!(id.starts_with("# Plan\n\nWe ship on Thursday.\n\n{++x++}\n"), "{id}");
    }
    #[test]
    fn made_with_the_keyboard() {
        let d = edit(THREE);
        d.caret_at("One.", 0);
        d.times(2, "shift+ArrowDown");
        d.press("Backspace");
        assert_eq!(below(&d), ["", "Three."]);
        d.settle();
        assert_eq!(d.last(), "# Plan\n\nThree.\n");
    }
    #[test]
    fn of_suggestions_with_bold_words_leaves_no_markup() {
        for saved in [false, true] {
            let d = at_end(Mode::Suggest, "\nAaaa\nabcd /bold\nbold/clear\n tail\nCccc\n/h1\nHead\nLast");
            assert_eq!(d.strong(), ["bold"]);
            if saved {
                d.settle();
            }
            d.select_across("Aaaa", 0, "Last", 4);
            d.press("Backspace");
            assert_eq!((d.outline(), d.caret()), (vec!["# Plan".into(), END.into(), "".into()], at(2, "")), "{saved}");
            d.settle();
            assert_eq!(*d.files.text.borrow(), NOTE, "{saved}");
        }
    }
    #[test]
    fn no_empty_bold_is_left() {
        let d = at_end(Mode::Suggest, " /bold\nxy");
        d.times(2, "Backspace");
        assert!(d.strong().is_empty());
        d.settle();
        assert!(!d.now().contains("**") && !d.blocks().contains(&"hr"));
    }
    #[test]
    fn joins_what_is_left_unless_words_were_struck() {
        let d = at_end(Mode::Suggest, "\nAaaa\nBbbb\nCccc\nDddd");
        d.select_across("Aaaa", 2, "Dddd", 2);
        d.press("Backspace");
        assert_eq!(below(&d), [END, "Aadd"]);
        d.keys("X");
        assert_eq!(below(&d), [END, "AaXdd"]);

        let d = suggest(THREE);
        d.select_across("One.", 2, "Three.", 2);
        d.press("Backspace");
        assert_eq!(below(&d), ["One.", "Two.", "Three."]);
        assert_eq!(d.del(), ["e.", "Two.", "Th"]);

        let d = edit(THREE);
        d.select_across("One.", 2, "Three.", 2);
        d.press("Backspace");
        d.keys("X");
        assert_eq!(below(&d), ["OnXree."]);
        d.settle();
        assert_eq!(d.last(), "# Plan\n\nOnXree.\n");

        let d = edit("# Plan\n\n- one\n- two\n");
        d.select_across("Plan", 2, "two", 1);
        d.press("Delete");
        d.settle();
        assert_eq!(d.last(), "# Plwo\n");
    }
    #[test]
    fn takes_every_kind_of_block_out() {
        for saved in [false, true] {
            let d = at_end(Mode::Suggest, "\n/h1\nAa\nDd\n- Ee\nFf\n\n1. Xx\nYy\n\n");
            d.keys("/check\nTt\nUu\n\nLast");
            assert_eq!(d.items().len(), 6, "{:?}", d.outline());
            if saved {
                d.settle();
            }
            d.select_across("Aa", 0, "Last", 4);
            d.press("Backspace");
            assert_eq!(
                (d.outline(), d.caret()),
                (vec!["# Plan".into(), END.into(), "# ".into()], at(2, "")),
                "{saved}"
            );
            d.settle();
            let text = d.last();
            assert!(
                ["# Plan\n\nWe ship on Thursday.\n\n#\n", "# Plan\n\nWe ship on Thursday.\n\n# \n"].contains(&&*text),
                "{text}"
            );
        }
    }
    #[test]
    fn takes_out_the_readers_own_blocks_among_others() {
        let d = suggest(THREE);
        d.caret_after("Three.");
        d.keys("\nFour\nFive");
        assert_eq!(below(&d), ["One.", "Two.", "Three.", "Four", "Five"]);
        d.select_across("Four", 0, "Five", 4);
        d.press("Backspace");
        assert_eq!(below(&d), ["One.", "Two.", "Three.", ""]);
    }
}

#[test]
fn a_suggestion_taken_back_takes_its_entry_with_it() {
    let written = |d: &Desk| d.files.text.borrow().clone();
    let d = at_end(Mode::Suggest, " soon");
    d.settle();
    assert!(written(&d).contains("s1:"));
    d.times(5, "Backspace");
    d.settle();
    assert_eq!(written(&d), NOTE);

    let d = at_end(Mode::Suggest, " soon");
    d.settle();
    d.select(" soon");
    d.press("Backspace");
    d.settle();
    assert_eq!(written(&d), NOTE);

    for saved in [false, true] {
        let d = at_end(Mode::Suggest, "\nNext\nMore");
        if saved {
            d.settle();
        }
        d.select_across("Next", 0, "More", 4);
        d.press("Backspace");
        d.settle();
        assert_eq!(written(&d), NOTE, "{saved}");
    }
}

mod what_is_held_whole {
    use super::*;

    const RULE: &str = "A\n\n---\n\nB\n";
    const TABLE: &str = "A\n\n| a | b |\n|---|---|\n| c | d |\n\nB\n";
    const IMAGE: &str = "A\n\n![Chart](chart.png)\n\nB\n";

    #[test]
    fn a_rule_is_made_by_three_dashes() {
        for mode in BOTH {
            let d = at_end(mode, "\n---\n");
            assert_eq!((below(&d), d.caret()), (vec![END.into(), "---".into(), "".into()], at(2, "")));
            d.keys("x");
            d.settle();
            assert_eq!(d.plain(), "# Plan\n\nWe ship on Thursday.\n\n---\n\nx\n");
            assert!(!d.last().contains("{++---"));
        }
    }
    #[test]
    fn a_rule_is_held_first_and_taken_out_next() {
        let d = edit(RULE);
        d.caret_at("B", 0);
        d.press("Backspace");
        assert_eq!((d.outline(), d.caret()), (vec!["A".into(), "*---".into(), "B".into()], None));
        d.press("Backspace");
        assert_eq!(d.outline(), ["A", "B"]);
        d.keys("!");
        d.settle();
        assert_eq!(d.last(), "A!\n\nB\n");
    }
    #[test]
    fn a_rule_opens_a_line_with_enter() {
        let d = edit("A\n\n---\n");
        d.caret_after("A");
        d.press("ArrowDown");
        assert_eq!(d.outline(), ["A", "*---"]);
        d.press("Enter");
        assert_eq!((d.outline(), d.caret()), (vec!["A".into(), "---".into(), "".into()], at(1, "")));
        d.press("Backspace");
        assert_eq!(d.outline(), ["A", "*---"]);
        d.press("Backspace");
        d.settle();
        assert_eq!(d.last(), "A\n");
    }
    #[test]
    fn the_arrows_step_onto_and_off() {
        for (text, held) in [(RULE, "*---"), (TABLE, "*table"), (IMAGE, "*image Chart")] {
            let d = edit(text);
            d.caret_after("A");
            for (key, line) in [("ArrowDown", 'B'), ("ArrowUp", 'A')] {
                d.press(key);
                assert_eq!((d.outline()[1].as_str(), d.caret()), (held, None));
                d.press(key);
                assert!(!d.outline()[1].starts_with('*'));
                let (at, _) = d.caret().unwrap();
                assert_eq!(d.lines()[at], line.to_string());
            }
        }
    }
    #[test]
    fn a_click_holds_a_rule_and_a_picture_but_goes_into_a_cell() {
        for text in [RULE, IMAGE] {
            let d = suggest(text);
            let (a, b) = (d.point_of("A", 0), d.point_of("B", 0));
            d.click_at(a.x + 20.0, (a.y + b.y) / 2.0, Modifiers::NONE);
            assert!(d.outline()[1].starts_with('*'), "{:?}", d.outline());
        }
        let d = edit(TABLE);
        let p = d.point_of("c", 0);
        d.click_at(p.x, p.y, Modifiers::NONE);
        assert_eq!((d.outline()[1].as_str(), d.caret().map(|c| c.0)), ("table", Some(3)));
    }
    #[test]
    fn stays_held_while_the_file_is_written() {
        let d = edit(RULE);
        d.caret_after("A");
        d.keys("x");
        d.press("ArrowDown");
        d.settle();
        assert_eq!(d.outline(), ["Ax", "*---", "B"]);
    }
    #[test]
    fn a_table_and_a_picture_are_taken_out_like_a_rule() {
        for mode in BOTH {
            for (text, before, key) in [(TABLE, ("B", 0), "Backspace"), (IMAGE, ("A", 1), "Delete")] {
                let d = open(text, mode);
                d.caret_at(before.0, before.1);
                d.press(key);
                assert!(d.outline()[1].starts_with('*') && d.caret().is_none());
                d.press(key);
                d.settle();
                assert_eq!(d.last(), "A\n\nB\n");
            }
        }
    }
    #[test]
    fn enter_opens_a_line_before_a_table_and_a_picture() {
        for text in [TABLE, IMAGE] {
            let d = edit(text);
            d.caret_after("A");
            d.keys("");
            d.press("ArrowDown");
            d.press("Enter");
            assert_eq!((d.outline()[1].as_str(), d.caret()), ("", at(1, "")));
            d.keys("x");
            d.settle();
            assert_eq!(d.last(), text.replace("A\n\n", "A\n\nx\n\n"));
        }
    }
    #[test]
    fn a_click_below_all_words_goes_to_the_end() {
        let d = edit(NOTE);
        d.click_at(300.0, 700.0, Modifiers::NONE);
        d.keys("!");
        d.settle();
        assert!(d.last().contains("We ship on Thursday.!"));
        let d = edit("A\n\n---\n");
        d.click_at(300.0, 700.0, Modifiers::NONE);
        assert_eq!(d.outline(), ["A", "*---"]);
    }
}

mod lists {
    use super::*;

    #[test]
    fn are_made_by_typing_a_marker() {
        for mode in BOTH {
            for marker in ["-", "*", "1.", "3)"] {
                let d = at_end(mode, &format!("\n{marker} "));
                assert_eq!((d.items().len(), d.caret()), (1, at(2, "")), "{marker}");
                d.keys("x");
                d.settle();
                assert_eq!(d.plain(), format!("{NOTE}\n{marker} x\n"));
            }
            let d = at_end(mode, "\n- ");
            d.press("Backspace");
            assert_eq!(below(&d), [END, "- "], "{mode:?}");
            d.keys("x");
            assert_eq!(below(&d), [END, "- x"], "{mode:?}");
            d.settle();
            assert_eq!(below(&d), [END, "- x"], "{mode:?}");
            assert!(d.items().is_empty());
            let written = if mode == Mode::Edit { "\\- x" } else { "{++\\- x++}" };
            assert!(d.last().contains(written), "{}", d.last());
        }
        assert!(at_end(Mode::Edit, " - ").items().is_empty());
    }
    #[test]
    fn enter_before_the_first_nested_item_keeps_the_list_where_it_is() {
        for mode in BOTH {
            let d = open("# Plan\n\n- Parent\n  1. One\n  2. Two\n", mode);
            d.caret_at("One", 0);
            d.press("Enter");
            d.settle();
            assert_eq!(below(&d), ["- Parent", "  1. ", "  2. One", "  3. Two"], "{mode:?}");
            assert_eq!(*d.files.text.borrow(), "# Plan\n\n- Parent\n  1. One\n  2. Two\n");
            d.caret_in_line(2, 0);
            d.keys("Zero");
            d.settle();
            assert_eq!(below(&d), ["- Parent", "  1. Zero", "  2. One", "  3. Two"], "{mode:?}");
            assert!(d.plain().starts_with("# Plan\n\n- Parent\n  1. Zero\n"));
        }
    }
    #[test]
    fn the_arrows_reach_an_empty_first_item() {
        for mode in BOTH {
            for (text, line) in [("# Plan\n\n- Parent\n  1. One\n  2. Two\n", 2), ("# Plan\n\n1. One\n2. Two\n", 1)] {
                let d = open(text, mode);
                d.caret_at("One", 0);
                d.press("Enter");
                d.settle();
                d.caret_at("One", 0);
                d.press("ArrowUp");
                assert_eq!(d.caret(), at(line, ""));
                d.press("ArrowUp");
                d.press("ArrowDown");
                assert_eq!(d.caret(), at(line, ""));
                d.keys("Zero");
                assert_eq!(d.lines()[line], "Zero");
            }
        }
    }
    #[test]
    fn stay_numbered_from_one_without_their_first_item() {
        for mode in BOTH {
            let d = open("# Plan\n\n1. One\n2. Two\n3. Three\n", mode);
            d.caret_at("One", 0);
            d.press("Enter");
            d.caret_in_line(1, 0);
            d.press("Backspace");
            d.settle();
            assert!(below(&d).ends_with(&["1. One".into(), "2. Two".into(), "3. Three".into()]), "{:?}", d.outline());
            assert_eq!(*d.files.text.borrow(), "# Plan\n\n1. One\n2. Two\n3. Three\n", "{mode:?}");
        }
    }
    #[test]
    fn tab_nests_and_shift_tab_brings_out() {
        for mode in BOTH {
            let d = open("# Plan\n\n- Alpha\n- Beta\n- Gamma\n", mode);
            d.caret_after("Be");
            d.press("Tab");
            d.keys("x");
            assert_eq!(below(&d), ["- Alpha", "  - Bexta", "- Gamma"]);
            d.settle();
            assert_eq!(d.plain(), "# Plan\n\n- Alpha\n  - Bexta\n- Gamma\n");
            d.press("shift+Tab");
            assert_eq!(below(&d), ["- Alpha", "- Bexta", "- Gamma"]);
            d.settle();
            assert_eq!(d.plain(), "# Plan\n\n- Alpha\n- Bexta\n- Gamma\n");
        }
    }
    #[test]
    fn a_nested_empty_item_stays_while_the_file_is_written() {
        for mode in BOTH {
            for (start, rows, written) in [
                ("1. One\n", ["1. One", "  1. Two"], "1. One\n   1. Two\n"),
                ("- One\n", ["- One", "  - Two"], "- One\n  - Two\n"),
            ] {
                let d = open(&format!("# Plan\n\n{start}"), mode);
                d.caret_after("One");
                d.press("Enter");
                d.press("Tab");
                let empty = rows.map(|r| r.replace("Two", ""));
                assert_eq!(below(&d), empty);
                d.settle();
                assert_eq!(below(&d), empty, "{mode:?}");
                assert_eq!(*d.files.text.borrow(), format!("# Plan\n\n{start}"));
                d.keys("Two");
                assert_eq!(below(&d), rows);
                d.settle();
                assert_eq!(d.plain(), format!("# Plan\n\n{written}"));
            }
            let d = open("# Plan\n\n- Alpha\n- Beta\n- Gamma\n", mode);
            d.caret_after("Gamma");
            d.press("Enter");
            d.press("Tab");
            d.keys("Delta\n");
            d.settle();
            d.keys("Eps");
            assert_eq!(below(&d), ["- Alpha", "- Beta", "- Gamma", "  - Delta", "  - Eps"], "{mode:?}");
        }
    }
}

mod one_suggestion {
    use super::*;

    fn entries(text: &str) -> usize {
        text.lines().filter(|l| l.starts_with("  s") && l.ends_with(':')).count()
    }
    #[test]
    fn goes_on_into_the_next_blocks() {
        let d = at_end(Mode::Suggest, " soon\nNext\nAfter");
        d.settle();
        assert_eq!((ids(&d.last()), entries(&d.last())), (vec!["s1", "s1", "s1"], 1));

        let d = at_end(Mode::Suggest, " soon");
        d.settle();
        d.keys("\nNext");
        d.settle();
        assert_eq!((ids(&d.last()), entries(&d.last())), (vec!["s1", "s1"], 1));
    }
    #[test]
    fn does_not_go_on_from_someone_elses() {
        let d = suggest(
            "# Plan\n\nWe ship {++today++}{#s1}\n\n---\nsuggestions:\n  s1:\n    by: Agent\n    at: 2026-01-01T00:00:00.000Z\n",
        );
        d.caret_after("today");
        d.keys("\nNext");
        d.settle();
        assert_eq!(ids(&d.last()), ["s1", "s2"]);
    }
    #[test]
    fn can_be_split_by_enter() {
        let d = at_end(Mode::Suggest, " ship soon");
        d.settle();
        d.caret_at("ship soon", 4);
        d.press("Enter");
        d.settle();
        assert_eq!((ids(&d.last()), entries(&d.last())), (vec!["s1", "s1"], 1));
    }
    #[test]
    fn is_a_deletion_across_blocks() {
        let d = suggest(THREE);
        d.select_across("One.", 1, "Three.", 2);
        d.press("Backspace");
        d.settle();
        assert!(ids(&d.last()).iter().all(|id| *id == "s1"));
        assert_eq!(entries(&d.last()), 1);
    }
}

#[test]
fn backspace_and_delete_at_the_edges_join_blocks() {
    for mode in BOTH {
        for (phrase, index, key) in [("Two.", 0, "Backspace"), ("One.", 4, "Delete")] {
            let d = open(THREE, mode);
            d.caret_at(phrase, index);
            d.press(key);
            assert_eq!(below(&d), ["One.Two.", "Three."]);
            d.keys("X");
            assert_eq!(below(&d), ["One.XTwo.", "Three."]);
            d.settle();
            assert_eq!(d.plain(), "# Plan\n\nOne.XTwo.\n\nThree.\n");
        }
    }
    let d = edit("- one\n- two\n");
    d.caret_at("two", 0);
    d.press("Backspace");
    d.settle();
    assert_eq!(d.last(), "- onetwo\n");
}

#[test]
fn enter_in_a_quote_goes_on_in_it_and_leaves_it_from_an_empty_line() {
    for mode in BOTH {
        let d = open("# Plan\n\n> One.\n", mode);
        d.caret_after("One.");
        d.press("Enter");
        d.settle();
        assert_eq!(below(&d), ["> One.", "> "], "{mode:?}");
        d.keys("Two");
        d.settle();
        assert_eq!(d.plain(), "# Plan\n\n> One.\n>\n> Two\n");
    }
    let d = edit("# Plan\n\n> One.\n");
    d.caret_after("One.");
    d.keys("\n\nAfter");
    assert_eq!(below(&d), ["> One.", "After"]);
    d.settle();
    assert_eq!(d.last(), "# Plan\n\n> One.\n\nAfter\n");
    let d = edit("# Plan\n\n> [!NOTE]\n> One.\n");
    d.caret_after("One.");
    d.keys("\nTwo");
    d.settle();
    assert_eq!(d.last(), "# Plan\n\n> [!NOTE]\n> One.\n>\n> Two\n");
}

mod a_new_file {
    use super::*;

    #[test]
    fn has_the_caret_in_its_first_line() {
        let d = suggest("");
        assert_eq!(d.caret(), at(0, ""));
        assert!(d.text_rows()[0].hint);
        d.keys("Hi");
        assert_eq!(d.outline(), ["Hi"]);
        let d = suggest("# Plan\n");
        assert_eq!(d.caret(), None);
    }
    #[test]
    fn has_its_words_first_and_the_metadata_after_them() {
        let d = suggest("");
        d.keys("one\ntwo");
        d.settle();
        let wanted = "{++one++}{#s1}\n\n{++two++}{#s1}\n\n---\nsuggestions:\n  s1:\n";
        assert!(d.last().starts_with(wanted), "{}", d.last());
        let d = edit("");
        d.keys("one\ntwo");
        d.settle();
        assert_eq!(d.last(), "one\n\ntwo");
    }
    #[test]
    fn can_have_properties_already() {
        const FRONT: &str = "---\nmeeting: \"Product status\"\n---\n";
        let d = edit(FRONT);
        d.focus();
        d.keys("first");
        d.settle();
        d.keys("\nsecond\nthird");
        d.settle();
        assert_eq!(d.last(), format!("{FRONT}first\n\nsecond\n\nthird"));
    }
}

#[test]
fn a_keyboard_on_the_screen_takes_an_emoji_and_nothing_more() {
    let d = edit("First line.\n\nSecond ab\n");
    d.caret_after("Second ab");
    // It says these one right after the other, before the page is drawn.
    let tree = d.ui.tree();
    tree.commit("C");
    tree.commit("😃");
    tree.take_around(2, 0, char::len_utf16, || d.ui.settle());
    assert_eq!(d.now(), "First line.\n\nSecond abC\n");
    tree.commit("👨‍👩‍👧");
    tree.take_around(8, 0, char::len_utf16, || d.ui.settle());
    assert_eq!(d.now(), "First line.\n\nSecond abC\n");
    tree.take_around(3, 0, char::len_utf16, || d.ui.settle());
    assert_eq!(d.now(), "First line.\n\nSecond \n");
}

#[test]
fn the_keyboard_corrects_nothing_in_code() {
    let d = edit("Words.\n\n```\nlet ab\n```\n");
    let corrects = || d.ui.tree().typing().corrects();
    d.caret_after("Words.");
    d.settle();
    assert!(corrects());
    d.caret_after("let ab");
    d.settle();
    assert!(!corrects());
    d.caret_after("Words.");
    d.settle();
    assert!(corrects());
}

#[test]
fn code_keeps_no_empty_lines_from_the_saves_between_the_keys() {
    for (file, whole) in [
        ("```\nlet a\n```\n", "```\nlet a\nb\n\nc\n```\n"),
        ("```\nlet a\n```\n\nEnd.\n", "```\nlet a\nb\n\nc\n```\n\nEnd.\n"),
    ] {
        let d = edit(file);
        d.caret_after("let a");
        for key in ["\n", "b", "\n", "\n", "c"] {
            d.keys(key);
            d.settle();
        }
        assert_eq!(d.last(), whole);
        // Empty lines that are taken back go as well.
        for _ in 0..4 {
            d.press("Backspace");
            d.settle();
        }
        assert_eq!(d.last(), file.replace("let a", "let a\n"));
    }
}

#[test]
fn code_in_lists_and_quotes_is_written_as_any_other() {
    // The file, and what it is after `b`, Enter and `c` behind the `a`, with and without saves in between.
    let cases = [
        ("```\na\n```\n", "```\nab\nc\n```\n"),
        ("  ```\n  a\n  ```\n", "  ```\n  ab\n  c\n  ```\n"),
        ("- one\n\n  ```\n  a\n  ```\n- two\n", "- one\n\n  ```\n  ab\n  c\n  ```\n- two\n"),
        ("- ```\n  a\n  z\n  ```\n", "- ```\n  ab\n  c\n  z\n  ```\n"),
        ("10. ```rust\n    a\n    ```\n", "10. ```rust\n    ab\n    c\n    ```\n"),
        ("> ```\n> a\n> ```\n", "> ```\n> ab\n> c\n> ```\n"),
        ("> - ```\n>   a\n>   ```\n\nEnd.\n", "> - ```\n>   ab\n>   c\n>   ```\n\nEnd.\n"),
        ("- > ```\n  > a\n  > ```\n", "- > ```\n  > ab\n  > c\n  > ```\n"),
        ("One.\n\n    a\n    z\n\nEnd.\n", "One.\n\n    ab\n    c\n    z\n\nEnd.\n"),
        ("\ta\n\tz\n", "\tab\n\tc\n\tz\n"),
        ("- one\n\n      a\n      z\n", "- one\n\n      ab\n      c\n      z\n"),
        ("```\na\n", "```\nab\nc\n"),
        ("> ```\n> a\n", "> ```\n> ab\n> c\n"),
    ];
    for (file, whole) in cases {
        for saves in [false, true] {
            let d = edit(file);
            d.caret_after("a");
            for key in ["b", "\n", "c"] {
                d.keys(key);
                if saves {
                    d.settle();
                }
            }
            assert_eq!(d.now(), whole, "{file:?}, saves: {saves}");
            // Back over the start of the line, and all of it taken back.
            d.times(3, "Backspace");
            assert_eq!(d.now(), file, "{file:?}, saves: {saves}");
        }
    }
}

#[test]
fn nested_code_keeps_what_is_before_its_other_lines() {
    let d = edit("> ```\n>a\n>\n>  b\n> ```\n");
    d.caret_after(" b");
    d.keys("c");
    assert_eq!(d.now(), "> ```\n>a\n>\n>  bc\n> ```\n");
    d.paste("\n```\n\nd");
    assert_eq!(d.now(), "> ````\n>a\n>\n>  bc\n> ```\n>\n> d\n> ````\n");

    let d = edit("- ```\n  ```\n");
    d.caret_in_line(0, 0);
    d.keys("ab");
    assert_eq!(d.now(), "- ```\n  ab\n  ```\n");

    let d = edit("> ```\n> ```\n");
    d.caret_in_line(0, 0);
    d.keys("\n");
    assert_eq!(d.now(), "> ```\n>\n> ```\n");
}

#[test]
fn a_new_line_of_code_stays_where_the_file_ends_without_one() {
    for saves in [false, true] {
        let d = edit("```\na");
        d.caret_after("a");
        for key in ["\n", "b"] {
            d.keys(key);
            if saves {
                d.settle();
            }
        }
        assert_eq!(d.now().trim_end(), "```\na\nb");
    }
}

/// Words, spaces, new lines and saves in any order: the file has the code that is shown.
#[test]
fn nested_code_is_read_as_it_is_shown_after_any_keys() {
    let code = |doc: &markdown::md::Doc| {
        let blocks = doc.walk(ROOT).into_iter().filter(|id| matches!(doc.kind(*id), Kind::CodeBlock { .. }));
        let text = |id| doc.children(id).iter().map(|run| doc.text(*run)).collect::<String>();
        blocks.map(|id| text(id).trim_end().to_owned()).collect::<Vec<_>>()
    };
    let keys =
        ["x", "`", "*", "Space", "Enter", "Enter", "Backspace", "Delete", "ArrowLeft", "ArrowRight", "ArrowDown"];
    let files = [
        "> ```\n> a\n> bc\n> ```\n",
        "- x\n\n  ```\n  a\n\n  bc\n  ```\n- y\n",
        "- > ~~~\n  > a\n  >\n  > bc\n  > ~~~\n",
        "  ```\n  a\n b\n  ```\n\nEnd.\n",
        "```\na\nbc\n",
    ];
    for file in files {
        for seed in 1..=30_u32 {
            let d = edit(file);
            d.caret_after("a");
            let mut state = seed.wrapping_mul(2_654_435_761);
            let mut pressed = vec![];
            for _ in 0..12 {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                match keys.get((state >> 7) as usize % (keys.len() + 2)) {
                    Some(key) => {
                        d.press(key);
                        pressed.push(*key);
                    }
                    None => {
                        d.settle();
                        pressed.push("a save");
                    }
                }
                let text = d.now();
                assert_eq!(d.read(|e| code(e.doc())), code(&parse(&text)), "{file:?} after {pressed:?}: {text:?}");
            }
        }
    }
}

#[test]
fn no_empty_line_starts_at_the_end_of_code_without_a_fence() {
    let d = edit("    a\n\nEnd.\n");
    d.caret_after("a");
    d.keys("\nb");
    assert_eq!(d.now(), "    ab\n\nEnd.\n");
}

#[test]
fn nested_code_becomes_another_block_and_code_without_a_fence_stays() {
    let make = |file: &str, block| {
        let d = edit(file);
        d.caret_after("a");
        d.change(|e| e.make_block(block));
        d.now()
    };
    assert_eq!(make("> ```\n> a\n> b\n> ```\n", Block::Paragraph), "a\nb\n");
    let bare = "One.\n\n    a\n    b\n\nEnd.\n";
    for block in [Block::Paragraph, Block::Heading(2), Block::Quote, Block::Bullet, Block::Code] {
        assert_eq!(make(bare, block), bare, "{block:?}");
    }
}

#[test]
fn a_note_is_written_beside_code_that_ends_the_file() {
    let d = edit("Words.\n\n```\na\n\n\n");
    d.caret_after("a");
    d.keys("\nb");
    d.select("Words");
    d.ui.by_role(Role::Button, "Comment").click();
    d.keys("hm");
    d.press("cmd+Enter");
    d.settle();
    assert!(d.last().contains("\n\n```\na\nb\n") && d.last().contains("\n---\ncomments:\n"), "{}", d.last());
}

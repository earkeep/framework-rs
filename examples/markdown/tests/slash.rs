//! The menu of `/`. After `slash.browser.test.ts`.

mod desk;

use desk::{Desk, edit, open, suggest};
use earkeep_framework::prelude::*;
use markdown::{editor::Mode, md::Kind};

const NOTE: &str = "# Plan\n\nWe ship on Thursday.\n";
const END: &str = "We ship on Thursday.";
const BOTH: [Mode; 2] = [Mode::Edit, Mode::Suggest];

fn items(d: &Desk) -> Vec<String> {
    d.ui.all_by_role(Role::MenuItem).iter().map(|i| i.name().to_owned()).collect()
}
fn is_open(d: &Desk) -> bool {
    d.ui.has_role(Role::Menu, "Insert")
}
/// Types, with `⏎` for Enter.
fn at_end(text: &str, mode: Mode, keys: &str) -> Desk {
    let d = open(text, mode);
    d.caret_after(END);
    d.keys(keys);
    d
}
fn grown(more: &str) -> String {
    NOTE.replace("Thursday.\n", &format!("Thursday.\n\n{more}\n"))
}

mod the_menu {
    use super::*;

    #[test]
    fn offers_formats_blocks_and_things_and_narrows() {
        let d = at_end(NOTE, Mode::Edit, "\n/");
        assert!(is_open(&d));
        for section in ["Text", "Block", "Insert"] {
            assert!(d.ui.has_text(section));
        }
        for name in ["Bold", "Checklist", "Table"] {
            assert!(items(&d).contains(&name.to_owned()));
        }
        d.keys("h2");
        assert_eq!(items(&d), ["Heading 2"]);
        d.keys(" ");
        assert!(!is_open(&d));
    }
    #[test]
    fn finds_by_words_of_the_name_and_by_other_names() {
        use markdown::md::slash::matching;
        let names = |q: &str| matching(q, false).iter().map(|c| c.label).collect::<Vec<_>>();
        assert_eq!(names("HEAD"), ["Heading 1", "Heading 2", "Heading 3"]);
        assert_eq!(names("h2"), ["Heading 2"]);
        assert_eq!(names("ul"), ["Bulleted list"]);
        assert!(names("zzz").is_empty());
        assert_eq!(names("").len(), matching("", true).len() + 1, "all but code");
    }
    #[test]
    fn opens_where_a_slash_is_typed_and_not_after_one_in_the_file() {
        let d = edit("# Plan\n\nWe ship on and/or Thursday.\n");
        d.caret_after("We");
        d.keys("/");
        assert!(is_open(&d));
        d.press("Escape");
        d.caret_after("and/");
        assert!(!is_open(&d));
        let d = suggest(NOTE);
        d.caret_after("We ship");
        d.keys("/");
        assert!(is_open(&d));
    }
    #[test]
    fn opens_at_the_end_of_a_suggestion_that_is_written() {
        let d = at_end(NOTE, Mode::Suggest, " soon");
        d.settle();
        d.caret_after("soon");
        d.keys(" /");
        assert!(is_open(&d));
    }
    #[test]
    fn closes_on_escape_and_leaves_what_was_typed() {
        let d = at_end(NOTE, Mode::Edit, "\n/h");
        d.press("Escape");
        assert!(!is_open(&d));
        d.settle();
        assert_eq!(d.last(), grown("/h"));
    }
    #[test]
    fn stays_while_the_file_would_be_written() {
        for (mode, written) in [(Mode::Edit, "\n\n## Risks\n"), (Mode::Suggest, "\n\n## {++Risks++}{#s1}\n")] {
            let d = at_end(NOTE, mode, "\n/");
            d.settle();
            assert!(is_open(&d));
            d.keys("h2\nRisks");
            d.settle();
            assert!(d.last().contains(written), "{}", d.last());
        }
    }
    #[test]
    fn has_no_code_while_suggesting() {
        let d = at_end(NOTE, Mode::Suggest, "\n/");
        assert!(is_open(&d) && !items(&d).contains(&"Code block".to_owned()));
        let d = at_end(NOTE, Mode::Edit, "\n/");
        assert!(items(&d).contains(&"Code block".to_owned()));
    }
    #[test]
    fn goes_above_the_line_without_room_below_it() {
        let lines: String = (1..=60).map(|i| format!("Line {i}.\n\n")).collect();
        let d = edit(&lines);
        d.caret_after("Line 60.");
        d.keys(" /");
        d.ui.advance(Duration::from_millis(50));
        let menu = d.ui.tree().bounds(d.ui.by_role(Role::Menu, "Insert").id()).unwrap();
        let caret = d.point_of("Line 60.", 0);
        assert!(menu.bottom() < caret.y && menu.y > 40.0, "{menu:?} {caret:?}");

        let d = at_end(NOTE, Mode::Edit, " /");
        d.ui.advance(Duration::from_millis(50));
        let menu = d.ui.tree().bounds(d.ui.by_role(Role::Menu, "Insert").id()).unwrap();
        assert!(menu.y > d.point_of(END, 0).y);
    }
}

mod blocks {
    use super::*;

    #[test]
    fn changes_the_kind_and_writes_nothing_in_it() {
        let d = at_end(NOTE, Mode::Edit, "\n/h2\n");
        assert!(!is_open(&d));
        assert_eq!(d.blocks(), ["h1", "p", "h2"]);
        assert_eq!(d.caret(), Some((2, String::new())));
        let hint = "Write, or press / for more";
        assert!(d.ui.tree().text_of(d.ui.tree().root()).contains(hint));
        d.caret_at("We ship", 2);
        assert!(!d.ui.tree().text_of(d.ui.tree().root()).contains(hint));
        assert_eq!(d.blocks(), ["h1", "p", "h2"]);
        d.caret_in_line(2, 0);
        d.keys("Risks");
        d.settle();
        assert_eq!(d.last(), grown("## Risks"));
    }
    #[test]
    fn keeps_an_empty_heading_with_the_caret_in_it_while_the_file_is_written() {
        let d = at_end(NOTE, Mode::Edit, "\n/h2\n");
        d.settle();
        assert_eq!(d.caret(), Some((2, String::new())));
        d.keys("Risks");
        d.settle();
        assert_eq!(d.last(), grown("## Risks"));
    }
    #[test]
    fn keeps_a_heading_that_was_emptied_after_it_was_written() {
        for mode in BOTH {
            let d = at_end(NOTE, mode, "\n/h2\nab");
            d.settle();
            d.times(2, "Backspace");
            for _ in 0..2 {
                assert_eq!(d.blocks(), ["h1", "p", "h2"], "{mode:?}");
                assert_eq!(d.caret(), Some((2, String::new())), "{mode:?}");
                let row = d.ui.tree().bounds(d.element_of("")).unwrap();
                assert!(row.h > 10.0);
                d.settle();
            }
            d.keys("c");
            assert_eq!(d.lines()[2], "c", "{mode:?}");
        }
    }
    #[test]
    fn writes_an_empty_block_that_the_first_words_go_into() {
        for (command, written) in
            [("bullet", "- a"), ("check", "- [ ] a"), ("blockquote", "> a"), ("warn", "> [!WARNING]\n> a")]
        {
            let d = at_end(NOTE, Mode::Edit, &format!("\n/{command}\n"));
            assert_eq!(d.lines()[2], "");
            d.settle();
            d.keys("a");
            assert_eq!(d.lines()[2], "a", "{command}");
            d.settle();
            assert_eq!(d.last(), grown(written));
        }
    }
    #[test]
    fn turns_a_nested_list_into_another_kind_and_keeps_the_outer_one() {
        let d = edit("1. One\n");
        d.caret_after("One");
        d.press("Enter");
        d.press("Tab");
        d.keys("/bullet\nTwo");
        d.settle();
        assert_eq!(d.last(), "1. One\n   - Two\n");
    }
    #[test]
    fn brings_an_item_out_in_the_kind_of_the_outer_list() {
        for mode in BOTH {
            let d = open("1. One\n", mode);
            d.caret_after("One");
            d.press("Enter");
            d.press("Tab");
            d.keys("/bullet\nTwo\nThree");
            d.settle();
            assert_eq!(d.plain(), "1. One\n   - Two\n   - Three\n", "{mode:?}");
            d.press("shift+Tab");
            d.settle();
            assert_eq!(d.plain(), "1. One\n   - Two\n2. Three\n", "{mode:?}");
        }
    }
    #[test]
    fn picks_with_the_arrows_and_with_a_click() {
        let d = at_end(NOTE, Mode::Edit, "\n/list");
        d.press("ArrowDown");
        d.keys("\nFirst");
        d.settle();
        assert_eq!(d.last(), grown("1. First"));

        let d = at_end(NOTE, Mode::Edit, "\n/");
        d.ui.advance(Duration::from_millis(50));
        d.ui.by_role(Role::MenuItem, "Quote").click();
        d.keys("Ship it");
        d.settle();
        assert_eq!(d.last(), grown("> Ship it"));
    }
    #[test]
    fn changes_the_block_the_slash_is_in_and_keeps_its_words() {
        let d = at_end(NOTE, Mode::Edit, " /h3\n");
        assert_eq!(d.blocks(), ["h1", "h3"]);
        d.settle();
        assert_eq!(d.last(), "# Plan\n\n### We ship on Thursday.\n");
    }
    #[test]
    fn writes_a_checklist_and_a_hint() {
        let d = at_end(NOTE, Mode::Edit, "\n/check\nBook the room");
        d.settle();
        assert!(d.last().contains("\n\n- [ ] Book the room\n"));
        d.caret_after("Book the room");
        d.keys("\n\n/tip\nBring a charger");
        d.settle();
        assert!(d.last().contains("\n\n> [!TIP]\n> Bring a charger\n"), "{}", d.last());
    }
    #[test]
    fn writes_a_divider_and_opens_a_line_after_it() {
        let d = at_end(NOTE, Mode::Edit, "\n/hr\n");
        assert_eq!(d.blocks()[2], "hr");
        d.keys("Note: this: is prose");
        d.settle();
        assert_eq!(d.last(), grown("---\n\nNote: this: is prose"));
        assert!(d.read(|e| e.problem()).is_none(), "it is not taken for metadata");
        d.keys(" /bold\nx");
        assert_eq!(d.strong(), ["x"]);
    }
    #[test]
    fn writes_the_metadata_after_a_divider_that_ends_the_text() {
        let d = at_end(NOTE, Mode::Suggest, "\n/hr\n");
        d.caret_after(END);
        d.keys(" soon");
        d.settle();
        let wanted = "Thursday.{++ soon++}{#s1}\n\n---\n\n---\nsuggestions:";
        assert!(d.last().contains(wanted), "{}", d.last());
        assert!(d.blocks().contains(&"hr") && !d.text().contains("suggestions"));
    }
}

mod formats {
    use super::*;

    #[test]
    fn puts_the_words_typed_next_into_it() {
        let d = at_end(NOTE, Mode::Edit, " /bold\n");
        assert_eq!(d.lines()[1], "We ship on Thursday. ");
        assert!(d.strong().is_empty());
        d.keys("really");
        assert_eq!(d.strong(), ["really"]);
        d.settle();
        assert_eq!(d.last(), "# Plan\n\nWe ship on Thursday. **really**\n");
    }
    #[test]
    fn leaves_it_again_with_or_without_a_space_before() {
        for keys in [" /bold\nreally/clear\n soon", " /bold\nreally /clear\nsoon"] {
            let d = at_end(NOTE, Mode::Edit, keys);
            assert_eq!(d.strong(), ["really"]);
            assert_eq!(d.lines()[1], "We ship on Thursday. really soon");
            d.settle();
            assert_eq!(d.last(), "# Plan\n\nWe ship on Thursday. **really** soon\n");
            d.keys("er");
            d.settle();
            assert_eq!(d.last(), "# Plan\n\nWe ship on Thursday. **really** sooner\n");
        }
    }
    #[test]
    fn suggests_the_words_while_suggesting() {
        for keys in [" /italic\nmaybe /clear\nlater", " /italic\nmaybe/clear\n later"] {
            let d = at_end(NOTE, Mode::Suggest, keys);
            assert_eq!(d.emphasis(), ["maybe"]);
            d.settle();
            let written = d.last();
            assert!(written.contains("*{++maybe++}{#s"), "{written}");
            assert!(written.contains("}*{++ later++}"), "{written}");
        }
    }
    #[test]
    fn forgets_it_when_the_caret_moves() {
        let d = at_end(NOTE, Mode::Edit, " /bold\n");
        d.caret_at("We ship", 2);
        d.keys("x");
        assert!(d.strong().is_empty());
    }
}

mod things {
    use super::*;

    #[test]
    fn writes_a_table_with_its_first_heading_selected() {
        let d = at_end(NOTE, Mode::Edit, "\n/table\n");
        assert_eq!(d.count(|k| matches!(k, Kind::TableCell { header: true, .. })), 2);
        d.keys("Name");
        d.settle();
        assert!(d.last().contains("\n\n| Name | Column 2 |\n| --- | --- |\n|  |  |\n"), "{}", d.last());

        let d = at_end(NOTE, Mode::Suggest, "\n/table\n");
        d.keys("Name");
        d.settle();
        assert!(d.last().contains("| {++Name++}{#s1} | {++Column 2++}{#s1} |"), "{}", d.last());
    }
    #[test]
    fn types_into_an_empty_cell() {
        let d = edit("| a | b |\n| --- | --- |\n|  |  |\n");
        d.caret_in_line(2, 0);
        d.keys("x");
        d.settle();
        assert_eq!(d.last(), "| a | b |\n| --- | --- |\n|  x|  |\n");
    }
    #[test]
    fn inserts_a_picture_that_was_picked() {
        let image = earkeep_framework::scene::Image::from_rgba(2, 2, vec![200; 16]).unwrap();
        for (mode, written) in
            [(Mode::Edit, "![a b](<pics/a b.png>)"), (Mode::Suggest, "{++![a b](<pics/a b.png>)++}{#s1}")]
        {
            let d = open(NOTE, mode);
            d.files.picks.replace(Some("pics/a b.png".to_owned()));
            d.files.images.borrow_mut().insert("pics/a b.png".to_owned(), image.clone().into());
            d.caret_after(END);
            d.keys("\n/image\n");
            d.settle();
            assert!(d.last().contains(&format!("\n\n{written}\n")), "{}", d.last());
            assert!(d.ui.has_role(Role::Image, "a b"), "{}", d.ui.semantics().to_text());
        }
    }
}

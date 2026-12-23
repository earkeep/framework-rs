//! Comments: writing, changing and answering them, and where their cards are. After
//! `comment.browser.test.ts`, without what is only about its animations.

mod desk;

use desk::{Desk, suggest};
use earkeep_framework::{prelude::*, scene::Rect};

const NOTE: &str = "# Rollout plan

We ship the beta on Friday, behind the existing flag.
";
const REVIEWED: &str = "# Rollout plan

We ship {==on Thursday==}{>>is that still true after the freeze?<<}{#c1}, behind
the existing flag.

The importer is {~~deprecated~>removed~~}{#s1}.

---
comments:
  c1:
    by: Sam
    at: \"2026-08-03T09:40:00.000Z\"
  c2:
    by: Claude Code
    at: \"2026-08-03T09:52:00.000Z\"
    re: c1
    body: No, the freeze moved it to the following Tuesday.
suggestions:
  s1:
    by: Claude Code
    at: \"2026-08-03T09:52:00.000Z\"
";
const SPACED: &str = "# Rollout plan

We ship {==on Thursday==}{>>Is that still true after the freeze, or does it move?<<}{#c1}, behind the flag.

A paragraph in between that nobody has anything to say about, long enough to put
real distance between the notes above and below it.

The {==importer==}{>>Which one: the CSV path or the API one?<<}{#c2} is deprecated.

Right {==after it==}{>>and this one<<}{#c3} on the very next line.

---
comments:
  c1:
    by: Sam
    at: \"2026-08-03T09:40:00.000Z\"
  c2:
    by: Sam
    at: \"2026-08-03T09:41:00.000Z\"
  c3:
    by: Sam
    at: \"2026-08-03T09:42:00.000Z\"
";

fn button(d: &Desk, name: &str) {
    d.ui.by_role(Role::Button, name).click();
}
fn can_comment(d: &Desk) -> bool {
    !d.ui.by_role(Role::Button, "Comment").is_disabled()
}
/// The texts of the comments in the margin.
fn cards(d: &Desk) -> Vec<String> {
    let all = d.ui.all_by_role(Role::ListItem);
    all.iter().filter_map(|i| Some(i.name().strip_prefix("Comment: ")?.to_owned())).collect()
}
/// Where the cards are once they are at rest, from top to bottom.
fn places(d: &Desk) -> Vec<(String, Rect)> {
    d.ui.advance(Duration::from_millis(300));
    let all = d.ui.all_by_role(Role::ListItem);
    let mut all: Vec<_> =
        all.iter().map(|i| (i.name().to_owned(), d.ui.tree().bounds(i.id()).expect("it is laid out"))).collect();
    all.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
    all
}
fn place(d: &Desk, name: &str) -> Rect {
    places(d).into_iter().find(|(n, _)| n.contains(name)).unwrap_or_else(|| panic!("no card {name:?}")).1
}
/// How far a card is below the line of its words.
fn off(d: &Desk, name: &str, words: &str) -> f32 {
    place(d, name).y - d.rect_of(words, 0).y
}
fn do_not_overlap(d: &Desk) {
    for pair in places(d).windows(2) {
        assert!(pair[1].1.y >= pair[0].1.bottom(), "{pair:?}");
    }
}

mod writing {
    use super::*;

    #[test]
    fn is_offered_while_words_are_selected() {
        let d = suggest(NOTE);
        assert!(!can_comment(&d));
        d.select("the beta");
        assert!(can_comment(&d));
        d.press("ArrowRight");
        assert!(!can_comment(&d));
        d.select_across("Rollout", 1, "We ship", 4);
        assert!(can_comment(&d), "also over two blocks");
    }
    #[test]
    fn makes_a_card_and_marks_the_words() {
        let d = suggest(NOTE);
        d.select("the beta");
        d.comment("which beta?");
        assert_eq!((cards(&d), d.marks()), (vec!["which beta?".into()], vec!["the beta".into()]));
        assert!(!d.ui.has_role(Role::Button, "Reply"), "it is in no file yet");
        assert!(d.ui.has_role(Role::Button, "Delete"));
        d.settle();
        assert_eq!(d.writes().len(), 1);
        let text = d.last();
        assert!(text.contains("We ship {==the beta==}{>>which beta?<<}{#c1} on Friday"));
        assert!(text.contains("comments:\n  c1:\n    by: You"), "{text}");
        assert!(text.starts_with("# Rollout plan\n\n"));
        assert!(d.ui.has_role(Role::Button, "Reply"));
        assert_eq!(cards(&d), ["which beta?"]);
    }
    #[test]
    fn says_why_a_text_cannot_be_one() {
        let d = suggest(NOTE);
        d.select("the beta");
        d.comment("ends early <<} here");
        assert!(cards(&d).is_empty());
        assert!(d.ui.has_text("A comment can't have these signs in it: <<}"));
        let field = d.ui.by_role(Role::TextBox, "Comment");
        assert_eq!(field.value(), "ends early <<} here", "nothing typed is lost");
        field.fill("ends well");
        d.press("cmd+Enter");
        assert_eq!(cards(&d), ["ends well"]);
    }
    #[test]
    fn can_be_given_up() {
        let d = suggest(NOTE);
        d.select("the beta");
        button(&d, "Comment");
        d.keys("which");
        d.press("Escape");
        assert!(!d.ui.has_role(Role::TextBox, "Comment"));
        d.settle();
        assert!(d.writes().is_empty());
        assert_eq!(d.selected(), "the beta");
    }
    #[test]
    fn takes_the_next_id() {
        let d = suggest(REVIEWED);
        d.select("the existing flag");
        d.comment("which flag?");
        d.settle();
        assert!(d.last().contains("{>>which flag?<<}{#c3}"));
    }
    #[test]
    fn marked_words_take_no_typing() {
        let d = suggest(REVIEWED);
        d.caret_at("on Thursday", 2);
        d.keys("x");
        assert_eq!(d.now(), desk::prose(REVIEWED));
    }
    #[test]
    fn does_not_go_over_what_has_marks() {
        let text = |d: &Desk| d.ui.tree().text_of(d.ui.tree().root());
        for (words, why) in
            [(("The importer is ", 4, "removed", 3), "suggestion"), (("We ship ", 0, "on Thursday", 4), "comment")]
        {
            let d = suggest(REVIEWED);
            d.select_across(words.0, words.1, words.2, words.3);
            assert!(!can_comment(&d) && text(&d).contains(why), "{why}: {}", text(&d));
        }
        let d = suggest("# Plan\n\nBefore.\n\n```\nlet a = 1;\n```\n\nAfter.\n");
        d.select("let a");
        assert!(!can_comment(&d) && text(&d).contains("code"));
        d.select_across("Before.", 0, "After.", 3);
        assert!(!can_comment(&d) && text(&d).contains("code"));
    }
    #[test]
    fn goes_over_the_whole_of_a_format() {
        let text = "# Plan\n\nWe ship **the beta** on `friday` now.\n";
        let d = suggest(text);
        d.select_across("We ship", 3, "the beta", 3);
        d.comment("Which one?");
        assert_eq!(d.marks(), ["ship the beta"]);
        d.settle();
        assert!(d.last().contains("We {==ship **the beta**==}{>>Which one?<<}{#c1} on"));

        let d = suggest(text);
        let code = d.read(|e| {
            let doc = e.doc();
            let all = doc.walk(markdown::md::node::ROOT);
            all.into_iter().find(|id| matches!(doc.kind(*id), markdown::md::Kind::CodeSpan { .. })).unwrap()
        });
        let (on, at) = d.run_with(" on ");
        d.select_nodes((on, at + 1), (code, "friday".len()));
        d.comment("Sure?");
        d.settle();
        assert!(d.last().contains("{==on `friday`==}{>>Sure?<<}{#c1}"), "{}", d.last());
    }
}

mod across_blocks {
    use super::*;

    const BLOCKS: &str = "# Plan\n\nWe ship on Friday.\n\nThe beta goes out.\n\n- one\n- two\n";

    #[test]
    fn it_is_one_comment() {
        let d = suggest(BLOCKS);
        d.select_across("We ship", 3, "The beta", 3);
        d.comment("Both?");
        assert_eq!((d.marks(), cards(&d).len()), (vec!["ship on Friday.".into(), "The".into()], 1));
        d.settle();
        let text = d.last();
        assert!(text.contains("We {==ship on Friday.==}{#c1}\n\n{==The==}{>>Both?<<}{#c1} beta"), "{text}");
        assert_eq!(text.matches("  c1:\n").count(), 1);
        assert_eq!(cards(&d), ["Both?"]);
        button(&d, "Delete");
        d.settle();
        assert_eq!((d.last(), d.marks().len()), (BLOCKS.to_owned(), 0));
    }
    #[test]
    fn it_takes_items_in() {
        let d = suggest(BLOCKS);
        d.select_across("The beta", 0, "two", 3);
        d.comment("All of it");
        d.settle();
        let wanted = "{==The beta goes out.==}{#c1}\n\n- {==one==}{#c1}\n- {==two==}{>>All of it<<}{#c1}\n";
        assert!(d.last().contains(wanted), "{}", d.last());
    }
}

mod changing {
    use super::*;

    #[test]
    fn rewrites_the_text_and_not_the_words() {
        let d = suggest(REVIEWED);
        button(&d, "Edit");
        let field = d.ui.by_role(Role::TextBox, "Edit comment");
        assert_eq!(field.value(), "is that still true after the freeze?");
        field.fill("still true?");
        button(&d, "Save");
        d.settle();
        assert!(d.last().contains("{==on Thursday==}{>>still true?<<}{#c1}"));
    }
    #[test]
    fn deletes_it_with_its_replies() {
        let d = suggest(REVIEWED);
        button(&d, "Delete with its replies");
        d.settle();
        let text = d.last();
        assert!(d.marks().is_empty() && text.contains("We ship on Thursday, behind"));
        for gone in ["{>>", "c1:", "re: c1"] {
            assert!(!text.contains(gone), "{text}");
        }
        assert!(text.contains("s1:") && text.contains("{~~deprecated~>removed~~}{#s1}"));
    }
    #[test]
    fn deletes_one_about_bold_words() {
        for (words, left) in [
            ("**on Thursday**", "We ship **on Thursday**, behind"),
            ("*late* on **Thursday**", "We ship *late* on **Thursday**, behind"),
            ("[on *Thursday*](https://example.com)", "We ship [on *Thursday*](https://example.com), behind"),
        ] {
            let d = suggest(&REVIEWED.replace("on Thursday", words));
            button(&d, "Delete with its replies");
            d.settle();
            assert!(d.last().contains(left), "{}", d.last());
        }
    }
    #[test]
    fn leaves_no_trace_of_the_last_one() {
        let d = suggest(NOTE);
        d.select("the beta");
        d.comment("which beta?");
        d.settle();
        assert!(d.last().contains("---"));
        button(&d, "Delete");
        d.settle();
        assert_eq!((d.last(), cards(&d).len()), (NOTE.to_owned(), 0));
        assert!(!d.ui.has_role(Role::List, "Comments"));
    }
    #[test]
    fn shows_and_writes_replies() {
        let d = suggest(REVIEWED);
        assert!(d.ui.has_text("Claude Code"));
        assert!(d.ui.has_text("No, the freeze moved it to the following Tuesday."));
        button(&d, "Reply");
        d.keys("Confirmed, Tuesday.");
        d.press("cmd+Enter");
        d.settle();
        let text = d.last();
        assert!(
            text.matches("re: c1").count() == 2 && text.contains("Confirmed, Tuesday.") && text.contains("by: You")
        );
        assert_eq!(desk::prose(&text), desk::prose(REVIEWED));
        assert!(d.ui.has_text("Confirmed, Tuesday."));
    }
    #[test]
    fn is_not_offered_while_reading() {
        let d = desk::open(REVIEWED, markdown::editor::Mode::View);
        assert_eq!(cards(&d).len(), 1);
        for name in ["Edit", "Reply", "Delete with its replies"] {
            assert!(!d.ui.has_role(Role::Button, name));
        }
    }
    #[test]
    fn lights_up_the_card_of_the_words_with_the_caret() {
        let d = suggest(REVIEWED);
        let lit = |d: &Desk| (d.read(|e| e.notes()[0].active), d.text_rows()[1].pieces.iter().any(|p| p.active));
        assert_eq!(lit(&d), (false, false));
        d.caret_at("on Thursday", 2);
        assert_eq!(lit(&d), (true, true));
        d.caret_at("We ship", 2);
        assert_eq!(lit(&d), (false, false));
    }
}

mod metadata_that_cannot_be_read {
    use super::*;

    const BROKEN: &str =
        "# Notes\n\nBody text here.\n\n---\nsuggestions:\n  s1:\n    by: Sam\nproject: something-else\n";

    #[test]
    fn is_told_and_left_alone() {
        let d = suggest(BROKEN);
        assert!(d.ui.tree().text_of(d.ui.tree().root()).contains("can't be read"));
        d.select("Body text");
        assert!(!can_comment(&d));
        d.caret_at("Body text", 5);
        d.keys("x");
        d.press("Enter");
        d.press("Backspace");
        d.settle();
        assert!(d.writes().is_empty());
        assert_eq!(*d.files.text.borrow(), BROKEN);
    }
}

#[test]
fn a_suggestion_has_an_id_and_an_entry_too() {
    let d = suggest(NOTE);
    d.caret_after("We ship ");
    d.keys("only ");
    d.settle();
    assert!(d.last().contains("{++only ++}{#s1}") && d.last().contains("suggestions:\n  s1:\n    by: You"));
    let d = suggest(REVIEWED);
    d.caret_at("the existing", 2);
    d.keys("z");
    d.settle();
    assert!(d.last().contains("{#s2}"));
}

mod where_the_cards_are {
    use super::*;

    #[test]
    fn beside_the_paper_which_keeps_its_width() {
        let d = suggest(SPACED);
        let words = d.ui.tree().bounds(d.element_of("Rollout plan")).unwrap();
        let card = place(&d, "still true");
        assert!(card.x >= words.right() && card.w > 200.0, "{card:?} {words:?}");
        let bare = suggest(NOTE);
        assert_eq!(bare.ui.tree().bounds(bare.element_of("Rollout plan")).unwrap().w, words.w);
    }
    #[test]
    fn beside_their_words_and_below_each_other() {
        let d = suggest(SPACED);
        assert!(off(&d, "still true", "on Thursday").abs() < 6.0, "{}", off(&d, "still true", "on Thursday"));
        assert!(place(&d, "Which one").y - place(&d, "still true").y > 60.0);
        assert!(off(&d, "this one", "after it") > 6.0, "it was pushed down");
        do_not_overlap(&d);
    }
    #[test]
    fn the_one_being_read_is_at_its_words() {
        let d = suggest(SPACED);
        d.caret_at("after it", 1);
        assert!(off(&d, "this one", "after it").abs() < 6.0);
        do_not_overlap(&d);
        // They stay there when the caret goes, until another one is read.
        let arranged = places(&d);
        d.caret_at("A paragraph", 1);
        assert_eq!(places(&d), arranged);
        d.caret_at("importer", 1);
        assert_ne!(places(&d), arranged);
        assert!(off(&d, "Which one", "importer").abs() < 6.0);
        do_not_overlap(&d);
    }
    #[test]
    fn a_new_one_is_at_its_words_and_stays_there() {
        for (text, words) in [(NOTE, "behind the existing flag"), (SPACED, "real distance"), (SPACED, "Rollout plan")] {
            let d = suggest(text);
            d.select(words);
            button(&d, "Comment");
            assert!(off(&d, "New comment", words).abs() < 6.0, "{words}: {}", off(&d, "New comment", words));
            do_not_overlap(&d);
            let was = place(&d, "New comment").y;
            d.keys("which distance?");
            d.press("cmd+Enter");
            assert!((place(&d, "which distance?").y - was).abs() < 4.0);
            d.settle();
            assert!((place(&d, "which distance?").y - was).abs() < 4.0);
            do_not_overlap(&d);
        }
    }
    #[test]
    fn the_one_being_read_is_whole_at_the_bottom_of_the_window() {
        let lines: String =
            (1..=17).map(|i| format!("Paragraph {i}, which nobody has anything to say about.\n\n")).collect();
        let text = format!(
            "# Rollout plan\n\n{lines}Right {{==at the bottom==}}{{>>Is this one all right, or should it say what the \
             window is, and how far down it goes before the reader has to scroll?<<}}{{#c1}} of the window.\n\n---\n\
             comments:\n  c1:\n    by: Sam\n    at: \"2026-08-03T09:40:00.000Z\"\n"
        );
        let d = suggest(&text);
        // The last line is just above the bottom.
        let line = d.point_of("at the bottom", 0).y;
        d.ui.resize(1080.0, line + 30.0);
        d.caret_at("at the bottom", 1);
        let card = place(&d, "Is this one");
        assert!(card.h > 60.0 && card.bottom() <= line + 30.0 - 15.0, "{card:?} {line}");
        d.select("of the window");
        button(&d, "Comment");
        assert!(place(&d, "New comment").bottom() <= line + 30.0 - 15.0);
    }
    #[test]
    fn under_the_paper_in_a_narrow_window() {
        let d = suggest(SPACED);
        d.ui.resize(720.0, 700.0);
        let last = d.point_of("very next line", 0);
        let all = places(&d);
        assert!(all.iter().all(|(_, r)| r.y > last.y && r.w > 200.0), "{all:?}");
        do_not_overlap(&d);
    }
}

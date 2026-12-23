//! Typing and deleting while suggesting. After `editing.browser.test.ts`.

mod desk;

use desk::{NOTE, REVIEWED, suggest};
use markdown::md::{Kind, Mark, node::ROOT};

const LAUNCH: &str = "The launch moves";

mod typing {
    use super::*;

    #[test]
    fn makes_one_insertion_mid_word() {
        let d = suggest(NOTE);
        d.caret_at(LAUNCH, "The launch ".len());
        d.keys("quickly ");
        assert_eq!(d.ins(), ["quickly "]);
        d.check_drawn();
    }
    #[test]
    fn keeps_two_bursts_in_a_row_as_one_suggestion() {
        let d = suggest(NOTE);
        d.caret_at(LAUNCH, "The launch ".len());
        d.keys("qui");
        d.ui.advance(std::time::Duration::from_millis(300));
        d.keys("ckly ");
        assert_eq!(d.ins(), ["quickly "]);
    }
    #[test]
    fn makes_a_separate_suggestion_in_a_separate_place() {
        let d = suggest(NOTE);
        d.caret_at(LAUNCH, "The launch ".len());
        d.keys("a");
        d.caret_at("The nice-to-haves", "The ".len());
        d.keys("b");
        assert_eq!(d.ins(), ["a", "b"]);
    }
    #[test]
    fn works_at_the_edges_of_a_block() {
        let d = suggest(NOTE);
        d.caret_at(LAUNCH, 0);
        d.keys("So ");
        assert_eq!(d.ins(), ["So "]);
        let d = suggest(NOTE);
        d.caret_after("The launch moves up a week.");
        d.keys("!");
        assert_eq!(d.ins(), ["!"]);
    }
    #[test]
    fn works_inside_a_heading() {
        let d = suggest(NOTE);
        d.caret_at("Product review", "Product ".len());
        d.keys("design ");
        assert_eq!(d.lines()[0], "Product design review");
        assert_eq!(d.ins(), ["design "]);
    }
    #[test]
    fn takes_every_character_whole() {
        let d = suggest(NOTE);
        d.caret_at(LAUNCH, "The launch ".len());
        d.keys("naïve ");
        assert_eq!(d.ins(), ["naïve "]);
        let d = suggest(NOTE);
        d.caret_at(LAUNCH, "The launch ".len());
        d.paste("🎉 ");
        assert_eq!(d.ins(), ["🎉 "]);
        d.times(2, "Backspace");
        assert_eq!(d.ins(), [""; 0]);
    }
    #[test]
    fn treats_typed_delimiters_as_text() {
        for typed in ["{++x++} ", "~~old~>new~~ "] {
            let d = suggest(NOTE);
            d.caret_at(LAUNCH, "The launch ".len());
            d.keys(typed);
            assert_eq!(d.ins(), [typed]);
        }
        // Nor does it end the suggestion that it is typed into.
        for (typed, after) in [("{++x++} ", "{++x++} "), ("a--}b", "a--}b")] {
            let d = suggest(NOTE);
            d.caret_at(LAUNCH, "The launch ".len());
            d.keys(typed);
            d.settle();
            assert_eq!(d.ins(), [after], "{}", d.first());
        }
    }
}

mod deleting {
    use super::*;

    #[test]
    fn strikes_with_backspace_and_delete() {
        for (at, count, key, struck) in [
            ("The launch".len(), 1, "Backspace", "h"),
            ("The launch".len(), 6, "Backspace", "launch"),
            ("The ".len(), 1, "Delete", "l"),
            ("The ".len(), 6, "Delete", "launch"),
        ] {
            let d = suggest(NOTE);
            d.caret_at(LAUNCH, at);
            d.times(count, key);
            assert_eq!(d.del(), [struck]);
        }
    }
    #[test]
    fn strikes_a_selected_word() {
        let d = suggest(NOTE);
        d.select_in(LAUNCH, "The ".len(), 6);
        d.press("Backspace");
        assert_eq!(d.del(), ["launch"]);
    }
    #[test]
    fn takes_typed_text_back_and_leaves_nothing_behind() {
        let d = suggest(NOTE);
        d.caret_at(LAUNCH, "The launch ".len());
        d.keys("xy");
        d.times(2, "Backspace");
        assert_eq!(d.ins(), [""; 0]);
        assert!(d.text().contains("The launch moves up a week."));
    }
    #[test]
    fn gives_back_when_the_caret_is_put_inside_a_new_deletion() {
        let d = suggest(NOTE);
        d.caret_at(LAUNCH, "The launch".len());
        d.times(3, "Backspace");
        assert_eq!(d.del(), ["nch"]);
        d.press("Delete");
        assert_eq!(d.del(), ["ch"]);
    }
    #[test]
    fn does_nothing_at_the_very_start() {
        let d = suggest(NOTE);
        let before = d.text();
        d.caret_at("Product review", 0);
        d.press("Backspace");
        assert_eq!(d.del(), [""; 0]);
        assert_eq!(d.text(), before);
    }
    #[test]
    fn does_not_empty_the_document_when_all_is_selected() {
        let d = suggest(NOTE);
        d.focus();
        d.press("cmd+a");
        d.press("Backspace");
        assert!(d.text().contains("The launch moves up a week."), "{}", d.text());
    }
    #[test]
    fn strikes_a_selection_of_two_blocks_and_keeps_their_words() {
        let d = suggest(NOTE);
        let before = d.text();
        d.select_across("Product review", 1, LAUNCH, 4);
        d.press("Backspace");
        assert_eq!(d.text(), before);
    }
}

mod beside_a_code_span {
    use super::*;

    const WITH_CODE: &str =
        "# Notes\n\nThe run at `2026-08-04T113226` was **poor quality**, and the rest was reconstructed.\n";

    #[test]
    fn repeats_nothing_after_it() {
        let d = suggest(WITH_CODE);
        d.caret_at("The run at", "The ".len());
        d.keys("Q");
        let shown = "The Qrun at 2026-08-04T113226 was poor quality, and the rest was reconstructed.";
        assert_eq!(d.lines()[1], shown);
        d.settle();
        assert_eq!(d.lines()[1], shown);
        assert!(d.first().contains("The {++Q++}{#s1}run at `2026-08-04T113226` was **poor quality**"));
    }
}

mod metadata {
    use super::*;

    const THREADED: &str = include_str!("fixtures/threaded.md");

    #[test]
    fn drops_the_entry_of_an_insertion_taken_back_after_it_was_written() {
        let d = suggest(NOTE);
        d.caret_at(LAUNCH, "The launch ".len());
        d.keys("fast");
        d.settle();
        assert!(d.first().contains("{++fast++}{#s1}") && d.first().contains("  s1:"));
        d.times(4, "Backspace");
        d.settle();
        assert!(!d.last().contains("s1") && !d.last().contains("suggestions:"), "{}", d.last());
    }
    #[test]
    fn drops_the_entry_when_struck_words_are_all_given_back() {
        let d = suggest(NOTE);
        d.caret_at(LAUNCH, "The launch".len());
        d.times(3, "Backspace");
        d.settle();
        assert!(d.first().contains("{--nch--}{#s1}"));
        d.times(3, "Delete");
        d.settle();
        assert!(!d.last().contains("s1") && !d.last().contains("suggestions:"), "{}", d.last());
    }
    #[test]
    fn keeps_a_reply_which_never_had_a_marker_to_lose() {
        let d = suggest(THREADED);
        d.caret_at("the existing flag", "the ".len());
        d.keys("x");
        d.settle();
        assert!(d.last().contains("re: c1") && d.last().contains("No, the freeze moved it"));
        assert_eq!(d.read(|e| e.notes())[0].replies.len(), 1);
    }
    #[test]
    fn takes_the_thread_with_the_note() {
        let d = suggest(THREADED);
        d.ui.by_role(earkeep_framework::prelude::Role::Button, "Delete with its replies").click();
        d.settle();
        assert!(!d.last().contains("c1") && !d.last().contains("the freeze moved it"), "{}", d.last());
    }
    #[test]
    fn keeps_the_entry_while_any_piece_of_a_split_suggestion_is_left() {
        let d = suggest(NOTE);
        d.select_across(LAUNCH, 0, "are cut", "are cut".len());
        d.press("Backspace");
        d.settle();
        assert!(d.first().contains("{#s1}"));
        d.select("The launch moves up a week.");
        d.press("Backspace");
        d.settle();
        assert!(d.last().contains("{#s1}") && d.last().contains("  s1:"), "{}", d.last());
    }
}

mod against_what_was_just_struck {
    use super::*;

    #[test]
    fn puts_the_words_in_front_of_the_struck_run_where_the_caret_is() {
        let d = suggest(NOTE);
        d.caret_at(LAUNCH, "The launch".len());
        d.times(4, "Backspace");
        d.keys("es");
        assert_eq!((d.del(), d.ins()), (vec!["unch".to_owned()], vec!["es".to_owned()]));
        assert!(d.text().contains("The laesunch moves"));
        d.settle();
        assert!(d.first().contains("The la{++es++}{#s1}{--unch--}{#s2}"), "{}", d.first());
    }
    #[test]
    fn keeps_growing_that_one_insertion() {
        let d = suggest(NOTE);
        d.caret_at(LAUNCH, "The launch".len());
        d.times(4, "Backspace");
        d.keys("est");
        assert_eq!((d.del(), d.ins()), (vec!["unch".to_owned()], vec!["est".to_owned()]));
    }
    #[test]
    fn lands_after_the_run_when_the_caret_is_behind_it() {
        let d = suggest(NOTE);
        d.caret_at(LAUNCH, "The ".len());
        d.times(6, "Delete");
        d.keys("release");
        assert!(d.text().contains("The launchrelease moves"));
        d.settle();
        assert!(d.first().contains("The {~~launch~>release~~}{#s1} moves"), "{}", d.first());
    }
}

mod over_a_selection {
    use super::*;

    #[test]
    fn proposes_one_substitution() {
        let d = suggest(NOTE);
        d.select_in(LAUNCH, "The ".len(), 6);
        d.keys("release");
        assert_eq!((d.del(), d.ins()), (vec!["launch".to_owned()], vec!["release".to_owned()]));
        d.settle();
        assert!(d.first().contains("The {~~launch~>release~~}{#s1} moves up a week."));
    }
}

mod what_a_suggestion_cannot_say {
    use super::*;

    #[test]
    fn a_line_break_and_an_indent_do_nothing() {
        for key in ["shift+Enter", "cmd+i"] {
            let d = suggest(NOTE);
            let before = d.now();
            d.caret_at(LAUNCH, "The launch".len());
            d.press(key);
            assert_eq!(d.now(), before, "{key}");
        }
    }
    #[test]
    fn a_format_is_no_suggestion() {
        let d = suggest(NOTE);
        d.select_in(LAUNCH, "The ".len(), 6);
        d.press("cmd+b");
        assert_eq!(d.strong(), ["launch"]);
        assert!(d.ins().is_empty() && d.del().is_empty());
    }
    #[test]
    fn undo_strikes_nothing_out() {
        let d = suggest(NOTE);
        let before = d.now();
        d.caret_at(LAUNCH, "The launch ".len());
        d.keys("x");
        d.press("cmd+z");
        assert!(d.del().is_empty());
        assert_eq!(d.now(), before);
    }
}

mod across_blocks {
    use super::*;

    const PROSE: &str = "# Rollout

We ship the beta on Friday.

The importer is deprecated in this release.

One more line, which nobody selected.
";

    #[test]
    fn strikes_each_blocks_share_of_the_words() {
        let d = suggest(PROSE);
        d.select_across("beta", 0, "deprecated", "deprecated".len());
        d.press("Backspace");
        assert_eq!(d.del(), ["beta on Friday.", "The importer is deprecated"]);
        assert_eq!(d.lines().len(), 4);
        d.settle();
        let written = d.first();
        assert!(written.contains("We ship the {--beta on Friday.--}{#s1}"), "{written}");
        assert!(written.contains("{--The importer is deprecated--}{#s1} in this release."));
        assert_eq!(written.matches("  s1:").count(), 1);
        assert!(!written.contains("s2"));
    }
    #[test]
    fn goes_through_items() {
        let d = suggest(NOTE);
        d.select_across("moves up", 0, "are cut", "are cut".len());
        d.press("Backspace");
        assert_eq!(d.del(), ["moves up a week.", "The nice-to-haves are cut"]);
        assert_eq!(d.items().len(), 2);
    }
    #[test]
    fn types_over_it_where_the_words_end() {
        let d = suggest(PROSE);
        d.select_across("beta", 0, "deprecated", "deprecated".len());
        d.keys("gone");
        assert_eq!(d.del(), ["beta on Friday.", "The importer is deprecated"]);
        assert_eq!(d.ins(), ["gone"]);
    }
    #[test]
    fn gives_it_all_back_when_the_same_is_deleted_again() {
        let d = suggest(PROSE);
        let before = d.text();
        d.select_across("beta", 0, "deprecated", "deprecated".len());
        d.press("Backspace");
        assert_eq!(d.del().len(), 2);
        d.select_across("beta", 0, "deprecated", "deprecated".len());
        d.press("Backspace");
        assert!(d.del().is_empty());
        assert_eq!(d.text(), before);
    }
    #[test]
    fn refuses_when_words_with_a_note_are_in_the_way() {
        let d = suggest(REVIEWED);
        let before = d.now();
        d.select_across("Add ", 0, "second paragraph", "second".len());
        d.press("Backspace");
        assert_eq!(d.now(), before);
    }
}

mod pasting {
    use super::*;

    #[test]
    fn arrives_as_one_suggestion() {
        let d = suggest(NOTE);
        d.caret_at(LAUNCH, "The launch ".len());
        d.paste("pasted words ");
        assert_eq!(d.ins(), ["pasted words "]);
    }
    #[test]
    fn puts_lines_into_one_when_only_the_words_are_wanted() {
        let d = suggest(NOTE);
        d.caret_at(LAUNCH, "The launch ".len());
        d.set_clipboard("one\ntwo");
        d.press("cmd+shift+v");
        assert_eq!(d.ins(), ["one two"]);
    }
}

mod against_markers_in_the_file {
    use super::*;

    fn nested(d: &desk::Desk) -> usize {
        d.read(|e| {
            let doc = e.doc();
            let marker = |k: &Kind| matches!(k, Kind::Critic { .. } | Kind::SubOld | Kind::SubNew);
            let inside = |id| doc.ancestors(id).any(|a| marker(doc.kind(a)));
            doc.walk(ROOT).into_iter().filter(|id| marker(doc.kind(*id)) && inside(*id)).count()
        })
    }

    #[test]
    fn changes_an_insertion_in_place() {
        let d = suggest(REVIEWED);
        d.caret_at("always, with no start button", "always".len());
        d.keys("!");
        assert_eq!(nested(&d), 0);
        d.settle();
        assert!(d.first().contains("{++always!, with no start button++}{#s2}"), "{}", d.first());
    }
    #[test]
    fn lands_beside_struck_words_and_not_in_them() {
        for (at, typed) in [("continuously".len(), "ish"), (3, "Z")] {
            let d = suggest(REVIEWED);
            d.caret_at("continuously", at);
            d.keys(typed);
            assert!(d.ins().iter().any(|i| i.contains(typed)), "{:?}", d.ins());
            assert_eq!(nested(&d), 0);
        }
    }
    #[test]
    fn changes_the_new_half_of_a_substitution_in_place() {
        let d = suggest(REVIEWED);
        d.caret_at("needs a tighter claim", "needs a ".len());
        d.keys("much ");
        assert!(d.text().contains("needs a much tighter claim"));
        d.settle();
        assert!(d.first().contains("{~~is vague~>needs a much tighter claim~~}{#s1}"), "{}", d.first());
    }
    #[test]
    fn puts_a_key_in_the_old_half_beside_the_whole_of_it() {
        let d = suggest(REVIEWED);
        d.caret_at("is vague", "is ".len());
        d.keys("very");
        assert!(d.ins().iter().any(|i| i.contains("very")));
        assert_eq!(nested(&d), 0);
    }
    #[test]
    fn gives_letters_back_out_of_a_deletion() {
        let d = suggest(REVIEWED);
        d.caret_after("continuously");
        d.press("Backspace");
        assert!(d.del().contains(&"continuousl".to_owned()));
        assert!(d.text().contains("continuously"));
        d.settle();
        let wanted = "{--continuousl--}y{++always, with no start button++}{#s2}";
        assert!(d.first().contains(wanted), "{}", d.first());
    }
    #[test]
    fn takes_an_insertion_out_with_its_last_letter() {
        let d = suggest("Earkeep {++now++}{#s2} records.\n");
        d.caret_after("now");
        d.times(3, "Backspace");
        assert!(d.ins().is_empty());
        d.settle();
        assert!(d.first().starts_with("Earkeep  records.\n"), "{}", d.first());
    }
    #[test]
    fn leaves_words_with_a_note_alone() {
        let d = suggest(REVIEWED);
        let before = d.now();
        d.caret_at("one concrete example", "one ".len());
        d.keys("very ");
        assert_eq!(d.now(), before);
        d.select_in("one concrete example", "one ".len(), 8);
        d.press("Backspace");
        assert_eq!(d.now(), before);
    }

    /// The document with every suggestion refused.
    fn refused(text: &str) -> String {
        let mut out = String::new();
        let mut rest = text;
        while let Some(at) = rest.find("{++").into_iter().chain(rest.find("{--")).chain(rest.find("{~~")).min() {
            out.push_str(&rest[..at]);
            let (end, old) = match &rest[at..at + 3] {
                "{++" => ("++}", 0..0),
                "{--" => ("--}", 3..usize::MAX),
                _ => ("~~}", 3..usize::MAX),
            };
            let close = at + rest[at..].find(end).expect("a marker is closed");
            if old.start > 0 {
                let words = &rest[at + 3..close];
                out.push_str(words.split("~>").next().unwrap());
            }
            rest = &rest[close + 3..];
            if let Some(id) = rest.strip_prefix("{#") {
                rest = &id[id.find('}').expect("an id is closed") + 1..];
            }
        }
        out + rest
    }

    fn random(seed: u32) -> impl FnMut() -> f64 {
        let mut state = seed;
        move || {
            state = state.wrapping_add(0x6d2b_79f5);
            let mut mixed = state;
            mixed = (mixed ^ (mixed >> 15)).wrapping_mul(mixed | 1);
            mixed ^= mixed.wrapping_add((mixed ^ (mixed >> 7)).wrapping_mul(mixed | 61));
            f64::from(mixed ^ (mixed >> 14)) / 4_294_967_296.0
        }
    }
    const KEYS: [&str; 8] = ["a", "b", "Space", "z", "Backspace", "Backspace", "Delete", "Delete"];

    fn sequence(d: &desk::Desk, seed: u32, check: impl Fn(usize)) {
        let mut next = random(seed.wrapping_mul(104_729));
        d.focus();
        for step in 0..14 {
            if step == 0 || next() < 0.35 {
                let runs: Vec<_> = d.read(|e| {
                    let doc = e.doc();
                    let texts = doc.walk(ROOT).into_iter().filter(|n| doc.kind(*n).is_text());
                    texts.map(|n| (n, doc.text(n).to_owned())).filter(|(_, t)| !t.is_empty()).collect()
                });
                let (node, text) = &runs[(next() * runs.len() as f64) as usize];
                let at = text.floor_char_boundary((next() * (text.len() + 1) as f64) as usize);
                d.select_nodes((*node, at), (*node, at));
            }
            d.press(KEYS[(next() * KEYS.len() as f64) as usize]);
            check(step);
        }
    }

    #[test]
    fn stays_well_formed_under_random_keys() {
        for seed in 1..=60 {
            let d = suggest(NOTE);
            sequence(&d, seed, |step| {
                assert_eq!(nested(&d), 0, "seed {seed}, step {step}");
            });
        }
    }
    #[test]
    fn refusing_everything_gives_the_original_after_random_keys() {
        for seed in 1..=60 {
            let d = suggest(NOTE);
            sequence(&d, seed, |_| {});
            d.settle();
            let Some(written) = d.writes().last().cloned() else { continue };
            // Two blocks that were joined stay joined: that is structure, and no suggestion.
            let words =
                |text: &str| text.split_whitespace().filter(|w| !matches!(*w, "-" | "#" | "##")).collect::<String>();
            assert_eq!(words(&refused(&desk::prose(&written))), words(NOTE), "seed {seed}:\n{written}");
            assert_eq!(d.count(|k| k.is_mark(Mark::Highlight)), 0);
        }
    }
}

mod where_the_caret_lands {
    use super::*;

    #[test]
    fn takes_typing_after_a_click_below_the_last_line() {
        let d = suggest(NOTE);
        d.click_at(500.0, 780.0, Default::default());
        d.keys("z");
        assert_eq!(d.ins(), ["z"]);
        assert!(d.text().ends_with("for the rest.z"), "{}", d.text());
    }
    #[test]
    fn takes_typing_where_a_click_was() {
        let d = suggest(NOTE);
        let p = d.point_of("moves up", 6);
        d.click_at(p.x, p.y, Default::default());
        d.keys("z");
        assert!(d.text().contains("moves zup"), "{}", d.text());
    }
}

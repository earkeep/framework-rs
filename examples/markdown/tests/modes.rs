//! View, Suggest and Edit; the properties; undo. After `modes.browser.test.ts` and
//! `history.browser.test.ts`.

mod desk;

use desk::{edit, open, suggest};
use earkeep_framework::prelude::*;
use markdown::editor::Mode;

const NOTE: &str = "# Plan

We ship on Thursday, behind the \\*new\\* flag &amp; a switch.

The importer is deprecated.
";

#[test]
fn view_takes_nothing_from_the_keyboard_and_offers_no_comment() {
    let d = open(NOTE, Mode::View);
    d.caret_at("We ship", 3);
    d.keys("xyz");
    d.press("Backspace");
    d.select("Thursday");
    d.settle();
    assert!(d.writes().is_empty());
    assert!(!d.ui.has_role(Role::Button, "Comment"));
    d.press("cmd+c");
    assert_eq!(d.clipboard().as_deref(), Some("Thursday"), "it can be copied, though");
}

#[test]
fn a_space_at_the_end_of_a_paragraph_stays_before_the_next_word() {
    let d = edit(NOTE);
    d.caret_after("is deprecated.");
    d.keys(" soon");
    assert_eq!(d.lines()[2], "The importer is deprecated. soon");
    d.settle();
    assert_eq!(d.last(), NOTE.replace("deprecated.", "deprecated. soon"));
    let d = suggest(NOTE);
    d.caret_after("is deprecated.");
    d.keys(" soon");
    assert_eq!(d.ins(), [" soon"]);
    // Also when the reader stops in between, for long enough to have it written.
    let d = edit(NOTE);
    d.caret_after("is deprecated.");
    d.keys(" ");
    d.settle();
    d.keys("soon");
    assert_eq!(d.lines()[2], "The importer is deprecated. soon");
}

mod editing {
    use super::*;

    #[test]
    fn writes_what_is_typed_with_no_marker() {
        let d = edit(NOTE);
        d.caret_after("We ship on ");
        d.keys("next ");
        assert!(d.ins().is_empty());
        d.settle();
        assert_eq!(d.last(), NOTE.replace("on Thursday", "on next Thursday"));
    }
    #[test]
    fn keeps_the_escapes_and_entities_beside_it() {
        let d = edit(NOTE);
        d.caret_after("a switch");
        d.times(6, "Backspace");
        d.keys("toggle");
        d.settle();
        assert_eq!(d.last(), NOTE.replace("a switch.", "a toggle."));
    }
    #[test]
    fn deletes_a_selection_outright() {
        let d = edit(NOTE);
        d.select(" is deprecated");
        d.press("Backspace");
        assert!(d.del().is_empty());
        d.settle();
        assert_eq!(d.last(), NOTE.replace("The importer is deprecated.", "The importer."));
    }
    #[test]
    fn enter_splits_a_paragraph_and_typing_goes_on_in_the_second() {
        let d = edit(NOTE);
        d.caret_after("The importer");
        d.press("Enter");
        assert_eq!(
            d.lines()[1..],
            ["We ship on Thursday, behind the *new* flag & a switch.", "The importer", "is deprecated."]
        );
        d.keys("It ");
        d.settle();
        assert_eq!(d.last(), NOTE.replace("The importer is", "The importer\n\nIt is"));
    }
    #[test]
    fn enter_at_the_end_opens_a_paragraph() {
        let d = edit(NOTE);
        d.caret_after("is deprecated.");
        d.press("Enter");
        d.keys("Next");
        assert_eq!(d.lines().last().unwrap(), "Next");
        d.settle();
        assert_eq!(d.last(), NOTE.replace("is deprecated.\n", "is deprecated.\n\nNext\n"));
    }
    #[test]
    fn undo_takes_an_edit_back() {
        let d = edit(NOTE);
        d.caret_after("We ship");
        d.keys(" soon");
        d.press("cmd+z");
        d.settle();
        assert_eq!(d.now(), NOTE);
        assert!(d.writes().last().is_none_or(|w| w == NOTE));
    }
}

mod the_menu_of_modes {
    use super::*;

    fn modes(d: &desk::Desk) -> Vec<String> {
        d.ui.all_by_role(Role::MenuItem).iter().map(|i| i.name().to_owned()).collect()
    }

    #[test]
    fn names_the_mode_and_switches() {
        let d = suggest(NOTE);
        assert!(modes(&d).is_empty());
        d.ui.by_role(Role::Button, "Mode: Suggesting").click();
        assert_eq!(modes(&d), ["Editing", "Suggesting", "Viewing"]);
        d.ui.by_role(Role::MenuItem, "Viewing").click();
        assert!(modes(&d).is_empty());
        assert!(d.ui.has_role(Role::Button, "Mode: Viewing"));
        assert_eq!(d.read(|e| e.mode()), Mode::View);
        d.press("cmd+alt+1");
        assert_eq!(d.read(|e| e.mode()), Mode::Edit);
    }
    #[test]
    fn closes_on_a_click_elsewhere_and_on_escape() {
        let d = edit(NOTE);
        d.ui.by_role(Role::Button, "Mode: Editing").click();
        let p = d.point_of("The importer", 3);
        d.click_at(p.x, p.y, Default::default());
        assert!(modes(&d).is_empty());
        d.ui.by_role(Role::Button, "Mode: Editing").click();
        assert_eq!(modes(&d).len(), 3);
        d.press("Escape");
        assert!(modes(&d).is_empty());
        assert_eq!(d.read(|e| e.mode()), Mode::Edit);
    }
    #[test]
    fn a_suggestion_that_waits_is_written_before_edit_takes_over() {
        let d = suggest(NOTE);
        d.caret_after("We ship");
        d.keys(" soon");
        d.press("cmd+alt+1");
        assert!(d.last().contains("{++ soon++}{#s1}"));
        d.keys("er");
        d.settle();
        assert!(d.last().contains("{++ sooner++}{#s1}"), "typed inside it, it is still a suggestion: {}", d.last());
    }
}

mod properties {
    use super::*;

    const FRONT: &str = "---
title: Rollout plan
# kept in sync by the agent
status: \"draft\"
published: false
tags: [launch, q3]
---
# Rollout

Body.
";

    #[test]
    fn are_fields_and_no_text() {
        let d = edit(FRONT);
        assert_eq!(d.lines(), ["Rollout", "Body."]);
        assert_eq!(d.blocks(), ["h1", "p"]);
        let keys: Vec<_> = d.read(|e| e.fields()).into_iter().map(|(k, _)| k).collect();
        assert_eq!(keys, ["title", "status", "published", "tags"]);
        assert_eq!(d.ui.by_role(Role::TextBox, "tags").value(), "launch, q3");
    }
    #[test]
    fn a_change_is_written_into_its_own_bytes() {
        let d = edit(FRONT);
        let field = d.ui.by_role(Role::TextBox, "status");
        field.click();
        field.fill("final");
        d.press("Enter");
        let once = FRONT.replace("status: \"draft\"", "status: \"final\"");
        assert_eq!(d.last(), once);
        d.ui.by_role(Role::Checkbox, "published").click();
        assert_eq!(d.last(), once.replace("published: false", "published: true"));
    }
    #[test]
    fn are_only_shown_outside_of_edit() {
        let d = suggest(FRONT);
        assert!(!d.ui.has_role(Role::TextBox, "title"));
        assert!(d.ui.has_text("Rollout plan"));
    }
    #[test]
    fn leave_the_places_in_the_text_right() {
        let d = suggest(FRONT);
        d.caret_after("Body");
        d.keys("!");
        d.settle();
        assert!(d.last().contains("---\n# Rollout\n\nBody{++!++}{#s1}.\n"), "{}", d.last());
        assert!(d.last().starts_with(&FRONT[..FRONT.find("# Rollout").unwrap()]));
    }
}

mod undo {
    use super::*;
    use desk::NOTE;

    #[test]
    fn takes_back_a_word_in_one_press() {
        let d = suggest(NOTE);
        d.caret_after("The launch ");
        d.keys("quickly ");
        d.press("cmd+z");
        assert!(d.ins().is_empty());
        assert!(d.text().contains("The launch moves up a week."));
        d.keys("x");
        assert_eq!(d.ins(), ["x"]);
        assert!(d.text().contains("The launch xmoves up a week."), "the caret is where it was");
    }
    #[test]
    fn takes_back_a_deletion() {
        let d = suggest(NOTE);
        d.caret_after("The launch");
        d.times(3, "Backspace");
        d.press("cmd+z");
        assert!(d.del().is_empty());
    }
    #[test]
    fn takes_the_marker_and_its_entry_out_of_the_file() {
        let d = suggest(NOTE);
        d.caret_after("The launch ");
        d.keys("quickly ");
        d.settle();
        assert!(d.first().contains("{++quickly ++}{#s1}") && d.first().contains("  s1:"));
        d.press("cmd+z");
        d.settle();
        assert_eq!(d.last(), NOTE);
    }
    #[test]
    fn does_nothing_when_there_is_nothing_to_take_back() {
        let d = suggest(NOTE);
        d.caret_after("The launch");
        d.press("cmd+z");
        assert_eq!(d.now(), NOTE);
        assert!(d.ui.by_role(Role::Button, "Undo").is_disabled());
    }
    #[test]
    fn takes_back_a_note() {
        let d = suggest(NOTE);
        d.select("up a week");
        d.ui.by_role(Role::Button, "Comment").click();
        d.keys("which week?");
        d.press("cmd+Enter");
        assert_eq!(d.marks(), ["up a week"]);
        d.press("cmd+z");
        assert!(d.marks().is_empty());
        assert!(d.read(|e| e.notes()).is_empty());
    }
    #[test]
    fn goes_back_one_run_at_a_time_and_forward_again() {
        let d = suggest(NOTE);
        d.caret_after("The launch ");
        d.keys("quickly ");
        d.caret_after("are ");
        d.keys("never ");
        assert_eq!(d.ins(), ["quickly ", "never "]);
        d.press("cmd+z");
        assert_eq!(d.ins(), ["quickly "]);
        d.press("cmd+z");
        assert!(d.ins().is_empty());
        d.press("cmd+shift+z");
        assert_eq!(d.ins(), ["quickly "]);
        d.press("cmd+shift+z");
        assert_eq!(d.ins(), ["quickly ", "never "]);
    }
    #[test]
    fn redo_puts_the_caret_after_what_it_brings_back() {
        // What is typed, what the line shows once it is read again, and all of it with an x after it.
        let cases = [
            (" *a*", "Two. a", "One.\n\nTwo. *ax*\n"),
            ("&amp;", "Two.&", "One.\n\nTwo.&amp;x\n"),
            ("\n# a", "a", "One.\n\nTwo.\n\n# ax\n"),
            (" b ", "Two. b ", "One.\n\nTwo. b x\n"),
        ];
        for (typed, shown, whole) in cases {
            let d = edit("One.\n\nTwo.\n");
            d.caret_after("Two.");
            d.keys(typed);
            d.press("cmd+z");
            d.press("cmd+shift+z");
            let (line, at) = d.read(|e| e.caret_line()).unwrap_or_else(|| panic!("no caret after {typed:?}"));
            let text = d.read(|e| desk::text_in(e.doc(), line));
            assert_eq!((&*text, at), (shown, shown.len()), "after {typed:?}");
            d.keys("x");
            assert_eq!(d.now(), whole);
        }
    }
    #[test]
    fn redo_with_nothing_to_bring_back_changes_no_step() {
        // Read again, the text has no `*`s, so the caret at its end has the number that the place after the first one has now.
        let d = edit("One.\n\nTwo abcd\n");
        d.caret_after("abcd");
        d.keys("*x*");
        d.change(|e| e.redo());
        d.caret_after("abcd*");
        d.keys("y");
        d.press("cmd+z");
        assert_eq!(d.now(), "One.\n\nTwo abcd*x*\n");
    }
    #[test]
    fn redo_is_gone_once_something_else_is_typed() {
        let d = suggest(NOTE);
        d.caret_after("The launch ");
        d.keys("quickly ");
        d.press("cmd+z");
        d.keys("slowly ");
        d.press("cmd+shift+z");
        assert_eq!(d.ins(), ["slowly "]);
    }
    #[test]
    fn is_forgotten_when_someone_else_writes() {
        let d = suggest(NOTE);
        d.caret_after("The launch ");
        d.keys("quickly ");
        d.settle();
        let agent = d.last().replace("not deferred.", "not deferred.\n- The agent added this line.");
        d.files.text.replace(agent);
        d.ui.advance(Duration::from_secs(3));
        assert!(d.text().contains("The agent added this line."));
        d.press("cmd+z");
        assert!(d.text().contains("The agent added this line."));
        assert_eq!(d.ins(), ["quickly "]);
    }
    #[test]
    fn is_not_undone_by_a_change_from_elsewhere() {
        let d = suggest(NOTE);
        d.caret_after("The launch ");
        d.keys("quickly ");
        d.settle();
        d.press("cmd+z");
        d.settle();
        let agent = d.files.text.borrow().replace("deferred.", "deferred!");
        d.files.text.replace(agent);
        d.ui.advance(Duration::from_secs(4));
        assert!(d.ins().is_empty());
        assert!(d.text().contains("deferred!"));
    }
    #[test]
    fn of_words_that_someone_else_changed_is_left_out_and_told() {
        let d = suggest(NOTE);
        d.caret_after("The launch ");
        d.keys("quickly ");
        d.settle();
        d.press("cmd+z");
        let agent = d.files.text.borrow().replace("deferred.", "deferred!");
        d.files.text.replace(agent.clone());
        d.settle();
        assert_eq!(*d.files.text.borrow(), agent, "what the other wrote is kept");
        assert!(d.read(|e| e.problem()).is_some());
        assert!(d.ui.has_role(Role::Alert, "") || d.ui.has_text(d.read(|e| e.problem()).unwrap()));
    }
}

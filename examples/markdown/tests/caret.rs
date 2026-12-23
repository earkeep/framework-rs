//! Where the caret goes. After `caret.browser.test.ts` and `editor.browser.test.ts`; the moves
//! between lines are the browser's own work there, so their tests are new.

mod desk;

use desk::{Desk, NOTE, edit, open, suggest};
use markdown::editor::Mode;

const NOTE_ONE: &str = "Ship the beta on Friday.\n";

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Plain,
    Added,
    Struck,
}
struct Seen {
    letters: Vec<(char, State)>,
    caret: usize,
    /// Where each line starts.
    starts: Vec<usize>,
}
impl Seen {
    fn text(&self) -> String {
        self.letters.iter().map(|(c, _)| c).collect()
    }
    fn state(&self, at: usize) -> Option<State> {
        self.letters.get(at).map(|(_, s)| *s)
    }
}

/// What a reader sees: the letters, what each is, and the caret between two of them.
fn see(d: &Desk) -> Seen {
    use markdown::md::Mark;
    let mut seen = Seen { letters: vec![], caret: 0, starts: vec![] };
    for row in d.text_rows() {
        seen.starts.push(seen.letters.len());
        if let Some(at) = row.caret {
            seen.caret = seen.letters.len() + row.text()[..at].chars().count();
        }
        for piece in &row.pieces {
            let state = match piece.look.mark {
                Some(Mark::Ins) => State::Added,
                Some(Mark::Del) => State::Struck,
                _ => State::Plain,
            };
            seen.letters.extend(piece.text.chars().map(|c| (c, state)));
        }
    }
    seen
}
fn place(d: &Desk, at: usize) {
    let seen = see(d);
    let line = seen.starts.iter().rposition(|s| *s <= at).unwrap();
    let text: String = d.lines()[line].chars().take(at - seen.starts[line]).collect();
    d.caret_in_line(line, text.len());
}
fn find(d: &Desk, phrase: &str) -> usize {
    let text = see(d).text();
    text[..text.find(phrase).unwrap()].chars().count()
}

/// Presses Backspace or Delete inside a line, and checks what it did to the letter beside the caret.
fn press(d: &Desk, forward: bool) {
    let before = see(d);
    d.press(if forward { "Delete" } else { "Backspace" });
    let after = see(d);
    let near = if forward { Some(before.caret) } else { before.caret.checked_sub(1) };
    let Some(near) = near else { return };
    let mut wanted = before.letters.clone();
    let mut caret = before.caret;
    match before.state(near).unwrap() {
        State::Plain => {
            wanted[near].1 = State::Struck;
            caret = if forward { near + 1 } else { near };
        }
        State::Struck => {
            wanted[near].1 = State::Plain;
            caret = if forward { near + 1 } else { near };
        }
        State::Added => {
            wanted.remove(near);
            caret -= usize::from(!forward);
        }
    }
    assert_eq!(after.letters, wanted, "{}", before.text());
    assert_eq!(after.caret, caret, "{}", before.text());
}

#[test]
fn backspace_steps_back_over_what_it_strikes() {
    let d = suggest(NOTE);
    place(&d, find(&d, "launch") + 6);
    for struck in ["h", "ch", "nch", "unch", "aunch", "launch"] {
        press(&d, false);
        assert_eq!(d.del(), [struck]);
    }
    for _ in 0..6 {
        press(&d, true);
    }
    assert!(d.del().is_empty(), "and Delete gives it all back");
}
#[test]
fn delete_steps_forward_over_what_it_strikes() {
    let d = suggest(NOTE);
    place(&d, find(&d, "launch"));
    for struck in ["l", "la", "lau", "laun", "launc", "launch"] {
        press(&d, true);
        assert_eq!(d.del(), [struck]);
    }
}
#[test]
fn both_remove_from_an_addition() {
    let d = suggest(NOTE);
    let before = see(&d).text();
    place(&d, find(&d, "launch") + 6);
    d.keys("ing");
    press(&d, false);
    assert_eq!(d.ins(), ["in"]);
    place(&d, find(&d, "in moves"));
    press(&d, true);
    assert_eq!(d.ins(), ["n"]);
    press(&d, true);
    assert!(d.ins().is_empty() && d.del().is_empty());
    assert_eq!(see(&d).text(), before);
}
#[test]
fn both_give_back_to_a_deletion() {
    for (at, forward, left) in [(3, false, "nc"), (0, true, "ch")] {
        let d = suggest(NOTE);
        place(&d, find(&d, "launch") + 6);
        d.times(3, "Backspace");
        place(&d, find(&d, "nch") + at);
        press(&d, forward);
        assert_eq!(d.del(), [left]);
    }
}
#[test]
fn nothing_happens_where_there_is_nothing_to_reach() {
    let d = suggest(NOTE);
    place(&d, 0);
    d.press("Backspace");
    assert_eq!(d.now(), NOTE);
    d.press("cmd+ArrowDown");
    d.press("Delete");
    assert_eq!(d.now(), NOTE);
}
#[test]
fn delete_takes_the_next_letter_that_is_seen() {
    let d = suggest(NOTE);
    place(&d, find(&d, "launch") + 6);
    d.keys("x ");
    d.press("Delete");
    assert_eq!(d.del(), [" "]);
}

#[test]
fn holds_the_rules_under_random_keys() {
    for seed in 1..=40_u32 {
        let d = suggest("# Notes\n\nThe launch moves up a week, and the rest is cut.\n");
        let mut state = seed.wrapping_mul(104_729);
        let mut next = move || {
            state = state.wrapping_add(0x6d2b_79f5);
            let mut mixed = (state ^ (state >> 15)).wrapping_mul(state | 1);
            mixed ^= mixed.wrapping_add((mixed ^ (mixed >> 7)).wrapping_mul(mixed | 61));
            f64::from(mixed ^ (mixed >> 14)) / 4_294_967_296.0
        };
        let mut held = 0;
        for step in 0..18 {
            if held == 0 {
                // Not at the edges of the lines, where a key joins them.
                let from = see(&d).starts[1] + 1;
                let room = see(&d).letters.len() - from;
                place(&d, from + (next() * room as f64) as usize);
                held = 1 + (next() * 5.0) as usize;
            }
            held -= 1;
            let seen = see(&d);
            if seen.starts.contains(&seen.caret) || seen.caret == seen.letters.len() {
                held = 0;
                continue;
            }
            if next() < 0.2 {
                let beside = [seen.caret.checked_sub(1).and_then(|i| seen.state(i)), seen.state(seen.caret)];
                if beside.contains(&Some(State::Struck)) {
                    continue;
                }
                let text = ["a", "no", "very"][(next() * 3.0) as usize];
                d.keys(text);
                let after = see(&d);
                let mut wanted: Vec<char> = seen.text().chars().collect();
                wanted.splice(seen.caret..seen.caret, text.chars());
                assert_eq!(after.text(), wanted.into_iter().collect::<String>(), "seed {seed}, step {step}");
                assert_eq!(after.caret, seen.caret + text.len(), "seed {seed}, step {step}");
                continue;
            }
            press(&d, next() < 0.5);
        }
    }
}

mod on_one_line {
    use super::*;

    #[test]
    fn leaves_the_caret_at_the_end_of_what_was_typed() {
        let d = suggest(NOTE_ONE);
        d.caret_after("Ship the ");
        d.keys("quiet ");
        assert_eq!(d.caret(), Some((0, "Ship the quiet ".to_owned())));
        assert_eq!(d.now(), "Ship the {++quiet ++}beta on Friday.\n");
        d.settle();
        assert_eq!(d.caret(), Some((0, "Ship the quiet ".to_owned())));
    }
    #[test]
    fn leaves_the_file_alone_when_all_is_taken_back() {
        let d = suggest(NOTE_ONE);
        d.caret_after("Ship the ");
        d.keys("aaaa");
        d.times(4, "Backspace");
        d.settle();
        assert!(d.writes().is_empty());
        assert_eq!(d.now(), NOTE_ONE);
    }
    #[test]
    fn puts_words_beside_struck_ones() {
        let d = suggest("Earkeep {--records--}{#s1} the day.\n");
        d.caret_after("records");
        d.keys("keeps");
        assert!(d.now().contains("{--records--}{#s1}") && d.text().contains("keeps"));
    }
}

mod moving {
    use super::*;

    /// The key that does the same on this system, from its name on a Mac.
    fn native(key: &str) -> &str {
        match key {
            _ if cfg!(target_vendor = "apple") => key,
            "alt+ArrowLeft" => "ctrl+ArrowLeft",
            "alt+ArrowRight" => "ctrl+ArrowRight",
            "shift+alt+ArrowRight" => "shift+ctrl+ArrowRight",
            "cmd+ArrowRight" => "End",
            "cmd+ArrowUp" => "ctrl+Home",
            "cmd+ArrowDown" => "ctrl+End",
            other => other,
        }
    }
    fn walk(d: &Desk, key: &str) -> (usize, String) {
        d.press(native(key));
        d.caret().expect("there is a caret")
    }
    fn at(line: usize, before: &str) -> (usize, String) {
        (line, before.to_owned())
    }

    #[test]
    fn by_letters_words_and_to_the_edges() {
        let d = edit("One naïve word.\n\nTwo.\n");
        d.caret_in_line(0, 0);
        assert_eq!(walk(&d, "ArrowRight"), at(0, "O"));
        assert_eq!(walk(&d, "alt+ArrowRight"), at(0, "One"));
        assert_eq!(walk(&d, "alt+ArrowRight"), at(0, "One naïve"));
        assert_eq!(walk(&d, "alt+ArrowLeft"), at(0, "One "));
        assert_eq!(walk(&d, "cmd+ArrowRight"), at(0, "One naïve word."));
        assert_eq!(walk(&d, "ArrowRight"), at(1, ""));
        assert_eq!(walk(&d, "ArrowLeft"), at(0, "One naïve word."));
        assert_eq!(walk(&d, "Home"), at(0, ""));
        assert_eq!(walk(&d, "cmd+ArrowDown"), at(1, "Two."));
        assert_eq!(walk(&d, "cmd+ArrowUp"), at(0, ""));
    }
    #[test]
    fn up_and_down_keeps_its_place_through_a_short_line() {
        let d = edit("A line that is long.\n\nTwo\n\nA line that is long.\n");
        d.caret_in_line(0, 12);
        assert_eq!(walk(&d, "ArrowDown"), at(1, "Two"));
        assert_eq!(walk(&d, "ArrowDown"), at(2, "A line that "));
        assert_eq!(walk(&d, "ArrowUp"), at(1, "Two"));
        assert_eq!(walk(&d, "ArrowUp"), at(0, "A line that "));
        assert_eq!(walk(&d, "ArrowUp"), at(0, ""));
    }
    #[test]
    fn up_and_down_goes_through_the_lines_of_one_paragraph() {
        let words = "word ".repeat(60);
        let d = edit(&format!("{words}\n\nEnd\n"));
        d.caret_in_line(0, 2);
        let mut seen = vec![0];
        loop {
            let (line, before) = walk(&d, "ArrowDown");
            if line == 1 {
                break;
            }
            assert!(before.len() > *seen.last().unwrap());
            seen.push(before.len());
        }
        assert!(seen.len() >= 3, "{seen:?}");
    }
    #[test]
    fn goes_through_a_table_by_rows() {
        let d = edit("Before\n\n| aa | bb |\n| --- | --- |\n| cc | dd |\n\nAfter\n");
        d.caret_in_line(2, 1);
        assert_eq!(walk(&d, "ArrowDown"), at(4, "d"));
        assert_eq!(walk(&d, "ArrowDown").0, 5);
        assert_eq!(walk(&d, "ArrowLeft").0, 5);
    }
    #[test]
    fn holds_a_rule_on_the_way() {
        let d = edit("One\n\n---\n\nTwo\n");
        for (from, to, line) in [("ArrowDown", "ArrowDown", 1), ("ArrowUp", "ArrowUp", 0)] {
            d.caret_in_line(1 - line, if line == 1 { 3 } else { 0 });
            d.press(from);
            assert!(d.caret().is_none() && d.read(|e| e.whole().is_some()));
            d.keys("ignored");
            d.press(to);
            assert_eq!(d.caret().unwrap().0, line);
        }
        d.caret_in_line(0, 3);
        d.press("ArrowRight");
        d.press("Delete");
        d.settle();
        assert_eq!(d.last(), "One\n\nTwo\n");
    }
    #[test]
    fn shift_selects() {
        let d = open("One two.\n\nThree.\n", Mode::Edit);
        d.caret_in_line(0, 4);
        d.press(native("shift+alt+ArrowRight"));
        assert_eq!(d.selected(), "two");
        d.press("shift+ArrowDown");
        assert!(d.selected().starts_with("two.\nThree"), "{}", d.selected());
        d.press("ArrowLeft");
        assert_eq!(d.caret(), Some(at(0, "One ")));
        d.press("cmd+a");
        assert_eq!(d.selected(), "One two.\nThree.");
        d.press("Escape");
        assert_eq!(d.selected(), "");
    }
    #[test]
    fn a_double_click_takes_a_word_and_a_drag_what_it_passes() {
        use earkeep_framework::{
            prelude::Duration,
            tree::{Button, Modifiers},
        };
        let d = edit(NOTE_ONE);
        let (tree, p) = (d.ui.tree(), d.point_of("beta", 2));
        d.ui.advance(Duration::from_secs(1));
        for _ in 0..2 {
            tree.pointer_pressed(p, Button::Left, Modifiers::NONE);
            tree.pointer_released(p, Button::Left, Modifiers::NONE);
            d.ui.settle();
        }
        assert_eq!(d.selected(), "beta");
        d.ui.advance(Duration::from_secs(1));
        tree.pointer_pressed(d.point_of("Ship", 0), Button::Left, Modifiers::NONE);
        d.ui.settle();
        tree.pointer_moved(d.point_of("beta", 4), Modifiers::NONE);
        d.ui.settle();
        tree.pointer_released(d.point_of("beta", 4), Button::Left, Modifiers::NONE);
        d.ui.settle();
        assert_eq!(d.selected(), "Ship the beta");
        tree.pointer_moved(d.point_of("Ship", 1), Modifiers::NONE);
        d.ui.settle();
        assert_eq!(d.selected(), "Ship the beta", "the drag is over");
    }
}

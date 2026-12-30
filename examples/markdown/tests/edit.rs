//! Earkeep's `edit`, `history`, `flush` and `splice` tests.

use std::rc::Rc;

use markdown::md::{
    Doc, Id, Kind, Mark,
    edit::*,
    flush::{Answer, Flushed, Outcome, flush},
    history::{History, Made, Place, Step},
    html::render,
    keys::{self, Reach},
    node::ROOT,
    parse,
    print::collect_edits,
    splice::{self, Edit},
};

fn with(doc: &Doc, phrase: &str) -> Id {
    let found = doc.walk(ROOT).into_iter().find(|id| doc.text(*id).contains(phrase));
    found.unwrap_or_else(|| panic!("no text holds {phrase}"))
}
fn written(doc: &Doc) -> String {
    splice::apply(&doc.source, &collect_edits(doc)).unwrap()
}
fn type_keys(doc: &mut Doc, mut caret: Caret, keys: &str) -> Caret {
    for key in keys.chars() {
        caret = keys::insert(doc, caret, &key.to_string()).unwrap();
    }
    caret
}
fn backspace(doc: &mut Doc, at: Caret) -> Caret {
    keys::erase(doc, Reach { node: at.node, start: at.offset - 1, end: at.offset }, false).unwrap()
}

#[test]
fn what_may_be_edited() {
    let check = |src: &str, phrase| {
        let doc = parse(src);
        editable(&doc, with(&doc, phrase))
    };
    assert_eq!(check("Ship the beta.\n", "beta"), Ok(()));
    let anchored = "Add {==one example==}{>>needs a source<<}{#c1} here.\n";
    assert_eq!(check(anchored, "one example"), Err(Refusal::Anchored));
    assert_eq!(check("Look {==just here==} now.\n", "just here"), Ok(()));
    assert_eq!(check("Earkeep {--records--}{#s1} the day.\n", "records"), Err(Refusal::InDeletion));
}

#[test]
fn typing_beside_a_deletion() {
    let doc = parse("Earkeep {--records--}{#s1} the day.\n");
    let node = with(&doc, "records");
    let (marker, before) = insertion_escape(&doc, node, 7).unwrap();
    assert!(!before && doc.kind(marker).is_mark(Mark::Del));
    assert!(insertion_escape(&doc, node, 0).unwrap().1);
    let doc = parse("Ship the beta.\n");
    assert_eq!(insertion_escape(&doc, with(&doc, "beta"), 2), None);
}

#[test]
fn an_edit_reaches_the_file_as_one_small_splice() {
    let mut doc = parse("Ship the beta on Friday.\n");
    let node = with(&doc, "beta");
    insert_text(&mut doc, node, 9, "quiet ").unwrap();
    assert_eq!(written(&doc), "Ship the quiet beta on Friday.\n");

    let mut doc = parse("Ship the beta on Friday.\n");
    delete_text(&mut doc, node, 9, 13).unwrap();
    assert_eq!(written(&doc), "Ship the  on Friday.\n");

    let mut doc = parse("The {++draft ++}{#s1} plan.\n");
    let node = with(&doc, "draft");
    insert_text(&mut doc, node, 0, "first ").unwrap();
    assert_eq!(written(&doc), "The {++first draft ++}{#s1} plan.\n");

    let mut doc = parse("Look {==just here==} now.\n");
    let marker = marker_around(&doc, with(&doc, "just here")).unwrap();
    unwrap_marker(&mut doc, marker);
    assert_eq!(written(&doc), "Look just here now.\n");
}

#[test]
fn escapes_beside_an_edit_stay() {
    // Not in Earkeep's tests: there, striking part of such a run wrote the wrong bytes.
    let source = "Say \\*hi\\* &amp; go on.\n";
    let mut doc = parse(source);
    let node = with(&doc, "hi");
    let at = doc.text(node).find("hi").unwrap();
    begin_deletion(&mut doc, node, at, at + 2, None).unwrap();
    assert_eq!(written(&doc), "Say \\*{--hi--}\\* &amp; go on.\n");
    let mut doc = parse("Say {==\\*hi\\* &amp; go==} on.\n");
    let marker = marker_around(&doc, with(&doc, "hi")).unwrap();
    unwrap_marker(&mut doc, marker);
    assert_eq!(written(&doc), "Say \\*hi\\* &amp; go on.\n");
}

const SOURCE: &str = "Ship the beta on Friday.\n";

#[test]
fn what_is_typed_shows_and_is_not_in_the_file() {
    let mut doc = parse(SOURCE);
    let node = with(&doc, "beta");
    let marker = begin_insertion(&mut doc, node, 9, "quiet ").unwrap();
    assert!(doc.kind(marker).tag().unwrap().provisional);
    assert_eq!(doc[marker].span, None);
    assert!(render(&doc).contains("<ins>quiet </ins>"));
}

#[test]
fn typing_makes_one_suggestion() {
    let mut doc = parse(SOURCE);
    let node = with(&doc, "beta");
    let caret = type_keys(&mut doc, Caret { node, offset: 9 }, "quiet ");
    let marker = marker_around(&doc, caret.node).unwrap();
    commit_marker(&mut doc, marker, "s1");
    assert_eq!(written(&doc), "Ship the {++quiet ++}{#s1}beta on Friday.\n");
}

#[test]
fn typing_that_is_taken_back_proposes_nothing() {
    let mut doc = parse(SOURCE);
    let node = with(&doc, "beta");
    let mut caret = type_keys(&mut doc, Caret { node, offset: 9 }, "aaaa");
    for _ in 0..4 {
        caret = backspace(&mut doc, caret);
    }
    assert_eq!(written(&doc), SOURCE);
}

#[test]
fn struck_words_stay_in_the_file() {
    let mut doc = parse(SOURCE);
    let node = with(&doc, "beta");
    let marker = begin_deletion(&mut doc, node, 9, 13, None).unwrap();
    assert!(render(&doc).contains("<del>beta</del>"));
    commit_marker(&mut doc, marker, "s1");
    assert_eq!(written(&doc), "Ship the {--beta--}{#s1} on Friday.\n");
}

#[test]
fn no_edit_starts_where_it_is_refused() {
    let mut doc = parse("Add {==one example==}{>>why?<<}{#c1} here.\n");
    let node = with(&doc, "one example");
    assert_eq!(begin_insertion(&mut doc, node, 3, "x"), None);
}

#[test]
fn typing_over_a_word_is_a_replacement() {
    let mut doc = parse(SOURCE);
    let node = with(&doc, "beta");
    keys::overwrite(&mut doc, Reach { node, start: 9, end: 13 }, "alpha").unwrap();
    assert_eq!(written(&doc), "Ship the {~~beta~>alpha~~} on Friday.\n");
}

#[test]
fn notes_come_and_go() {
    let mut doc = parse(SOURCE);
    let node = with(&doc, "beta");
    assert_eq!(add_comment(&mut doc, node, 9, 9, "x"), Err(CommentRefusal::EmptyRange));
    assert_eq!(add_comment(&mut doc, node, 9, 13, " "), Err(CommentRefusal::EmptyBody));
    assert_eq!(add_comment(&mut doc, node, 9, 13, "a <<} b"), Err(CommentRefusal::BodyUnwrappable));
    let comment = add_comment(&mut doc, node, 9, 13, "which\n one?").unwrap();
    assert_eq!(written(&doc), "Ship the {==beta==}{>>which one?<<} on Friday.\n");
    assert!(edit_comment(&mut doc, comment, "why?"));
    assert_eq!(written(&doc), "Ship the {==beta==}{>>why?<<} on Friday.\n");

    let mut doc = parse("Ship {==the==}{>>why?<<}{#c1} beta.\n");
    let comment = doc.walk(ROOT).into_iter().find(|n| matches!(doc.kind(*n), Kind::Comment { .. })).unwrap();
    remove_comment(&mut doc, comment);
    assert_eq!(written(&doc), "Ship the beta.\n");
}

#[test]
fn splices() {
    let insert = |at, text: &str| Edit { start: at, end: at, text: text.into(), label: "" };
    let edits = [insert(0, "prose"), insert(0, "\n\n---\nmeta\n")];
    assert_eq!(splice::apply("", &edits).unwrap(), "prose\n\n---\nmeta\n");
    let edits = [Edit { start: 1, end: 2, text: "B".into(), label: "" }, insert(1, "+")];
    assert_eq!(splice::apply("ab", &edits).unwrap(), "a+B");
    let over = [Edit { start: 0, end: 2, text: String::new(), label: "a" }, insert(1, "+")];
    assert!(splice::apply("ab", &over).is_err());
}

mod flushing {
    use super::*;

    const NOTE: &str = SOURCE;
    const WRITTEN: &str = "Ship the {++quiet ++}{#s1}beta on Friday.\n";

    /// Writes to a file that holds `fresh`, if given, when we write first.
    fn run(doc: &Doc, fresh: Option<&str>, disk: &str) -> (Flushed, Vec<String>) {
        let mut seen = vec![];
        let mut fresh = fresh;
        let mut write = |text: &str, _: &str| {
            seen.push(text.to_owned());
            match fresh.take() {
                Some(fresh) => Answer::Conflict { text: fresh.into(), hash: "agent".into() },
                None => Answer::Written { hash: format!("h{}", text.len()) },
            }
        };
        let flushed = flush(doc, NOTE, "h0", &mut write, &[], disk).unwrap();
        (flushed, seen)
    }
    fn quiet() -> Doc {
        let mut doc = parse(NOTE);
        let node = with(&doc, "beta");
        insert_text(&mut doc, node, 9, "quiet ").unwrap();
        doc
    }

    #[test]
    fn writes_what_changed_and_only_then() {
        let (flushed, seen) = run(&parse(NOTE), None, NOTE);
        assert_eq!((flushed.outcome, seen.len()), (Outcome::Unchanged, 0));
        let (flushed, seen) = run(&quiet(), None, NOTE);
        assert_eq!((flushed.outcome, flushed.text.as_str()), (Outcome::Written, "Ship the quiet beta on Friday.\n"));
        assert_eq!(seen, ["Ship the quiet beta on Friday.\n"]);
    }

    #[test]
    fn writes_nothing_when_the_edits_come_out_to_the_same_bytes() {
        let mut doc = parse(NOTE);
        let node = with(&doc, "beta");
        let caret = type_keys(&mut doc, Caret { node, offset: 9 }, "xy");
        let caret = backspace(&mut doc, caret);
        backspace(&mut doc, caret);
        let (flushed, seen) = run(&doc, None, NOTE);
        assert_eq!((flushed.outcome, seen.len()), (Outcome::Unchanged, 0));
    }

    #[test]
    fn follows_the_words_when_someone_wrote_first() {
        let fresh = format!("{NOTE}\nAgent added a line.\n");
        let (flushed, seen) = run(&quiet(), Some(&fresh), NOTE);
        assert_eq!(flushed.outcome, Outcome::Written);
        assert_eq!(seen[1], "Ship the quiet beta on Friday.\n\nAgent added a line.\n");
        let fresh = format!("Added above.\n\n{NOTE}");
        assert_eq!(run(&quiet(), Some(&fresh), NOTE).0.text, "Added above.\n\nShip the quiet beta on Friday.\n");
    }

    #[test]
    fn takes_theirs_when_the_words_are_gone() {
        let (flushed, seen) = run(&quiet(), Some("Something else entirely.\n"), NOTE);
        assert_eq!((flushed.outcome, flushed.text.as_str()), (Outcome::Conflict, "Something else entirely.\n"));
        assert_eq!(seen.len(), 1);
    }

    #[test]
    fn writes_the_difference_after_an_undo() {
        let (flushed, seen) = run(&parse(NOTE), None, WRITTEN);
        assert_eq!((flushed.outcome, seen), (Outcome::Written, vec![NOTE.to_owned()]));
        let mut doc = parse(NOTE);
        let node = with(&doc, "beta");
        insert_text(&mut doc, node, 9, "loud ").unwrap();
        assert_eq!(run(&doc, None, WRITTEN).1, ["Ship the loud beta on Friday.\n"]);
        let fresh = format!("{WRITTEN}\nAgent added a line.\n");
        assert_eq!(run(&parse(NOTE), Some(&fresh), WRITTEN).1[1], format!("{NOTE}\nAgent added a line.\n"));
    }
}

mod undo {
    use super::*;

    fn at(text: &str, caret: impl Into<Option<usize>>) -> Step {
        Step { text: Rc::from(text), caret: caret.into(), place: Place::default(), words: None }
    }

    #[test]
    fn walks_back_and_forward() {
        let mut history = History::new(at("", 0));
        assert_eq!(history.undo(), None);
        history.record(Made::Type, Some(0), at("a", 1));
        history.record(Made::Erase, Some(1), at("", 0));
        assert_eq!(history.redo(), None);
        assert_eq!(history.undo(), Some(at("a", 1)));
        assert_eq!(history.undo(), Some(at("", 0)));
        assert_eq!(history.undo(), None);
        assert_eq!(history.redo(), Some(at("a", 1)));
    }

    #[test]
    fn an_edit_after_an_undo_ends_the_redo() {
        let mut history = History::new(at("a", 1));
        history.record(Made::Type, Some(1), at("ab", 2));
        history.undo();
        history.record(Made::Type, Some(1), at("ax", 2));
        assert_eq!(history.redo(), None);
        assert_eq!(history.undo(), Some(at("a", 1)));
    }

    #[test]
    fn a_run_of_presses_is_one_step() {
        let mut history = History::new(at("", 0));
        for (before, text) in ["a", "ab", "abc"].into_iter().enumerate() {
            history.record(Made::Type, Some(before), at(text, before + 1));
        }
        assert_eq!(history.undo(), Some(at("", 0)));
        assert_eq!(history.undo(), None);

        let mut history = History::new(at("xx", 0));
        history.record(Made::Type, Some(0), at("axx", 1));
        history.record(Made::Type, Some(3), at("axxb", 4));
        assert_eq!(history.undo(), Some(at("axx", 3)));
        assert_eq!(history.undo(), Some(at("xx", 0)));

        let mut history = History::new(at("", None));
        history.record(Made::Note, None, at("one", None));
        history.record(Made::Note, None, at("two", None));
        assert_eq!(history.undo(), Some(at("one", None)));
        assert_eq!(history.undo(), Some(at("", None)));
    }

    #[test]
    fn a_commit_is_no_step_and_ends_the_run() {
        let mut history = History::new(at("a", 1));
        history.record(Made::Type, Some(1), at("a{++b++}", 2));
        history.settle(at("a{++b++}{#s1}", 2));
        assert_eq!(history.undo(), Some(at("a", 1)));
        assert_eq!(history.redo(), Some(at("a{++b++}{#s1}", 2)));

        let mut history = History::new(at("", 0));
        history.record(Made::Type, Some(0), at("a", 1));
        history.settle(at("a", 1));
        history.record(Made::Type, Some(1), at("ab", 2));
        assert_eq!(history.undo(), Some(at("a", 1)));
        history.reset(at("ab and theirs", None));
        assert!(!history.can_undo() && !history.can_redo());
    }
}

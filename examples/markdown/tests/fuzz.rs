//! Earkeep's fuzz test: random keys, and what has to hold after each of them.
//!
//! - Refusing every suggestion gives the file back, byte by byte.
//! - What is printed reads as itself, the tree stays sound, and the markup is as small as it can be.
//! - A press changes the character it moves over, by what that was, and the caret ends beside it.
//!
//! `FUZZ_MS` sets how long each source is tried. Seeds start at 1, so a longer run also does all
//! that a short one does.

use std::time::{Duration, Instant};

use markdown::md::{
    Doc, Id, Kind, Mark,
    edit::{Caret, is_struck},
    keys::{self, Reach, is_added},
    node::ROOT,
    parse,
    print::print,
};

fn random(seed: u32) -> impl FnMut() -> f64 {
    let mut state = seed;
    move || {
        state = state.wrapping_add(0x6d2b79f5);
        let mut mixed = (state ^ (state >> 15)).wrapping_mul(state | 1);
        mixed ^= mixed.wrapping_add((mixed ^ (mixed >> 7)).wrapping_mul(mixed | 61));
        f64::from(mixed ^ (mixed >> 14)) / 4294967296.0
    }
}

/// The text with every suggestion refused. Not the parser's work: it has to be able to disagree.
fn reject_all(text: &str) -> String {
    let mut out = text.to_owned();
    for (open, close, keep) in
        [("{++", "++}", false), ("{--", "--}", true), ("{~~", "~~}", true), ("{==", "==}", true), ("{>>", "<<}", false)]
    {
        let mut from = 0;
        while let Some(start) = out[from..].find(open).map(|i| from + i) {
            let Some(end) = out[start + 3..].find(close).map(|i| start + 3 + i) else { break };
            let mut kept = if keep { out[start + 3..end].to_owned() } else { String::new() };
            if open == "{~~" {
                kept.truncate(kept.find("~>").unwrap());
            }
            let mut after = end + 3;
            if out[after..].starts_with("{#") {
                after += out[after..].find('}').unwrap() + 1;
            }
            out.replace_range(start..after, &kept);
            from = start + kept.len();
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Plain,
    Added,
    Struck,
}

#[derive(Clone, Debug)]
struct Cell {
    char: char,
    state: State,
    /// Where it is in the file, which nothing changes. None if it was typed.
    key: Option<usize>,
}
struct Run {
    node: Id,
    block: Id,
    at: usize,
}
fn runs(doc: &Doc) -> Vec<Run> {
    let mut at = 0;
    let texts = doc.walk(ROOT).into_iter().filter(|n| doc.kind(*n).is_text());
    texts
        .map(|node| {
            let run = Run { node, block: doc.block_of(node), at };
            at += doc.text(node).len();
            run
        })
        .collect()
}
/// All sources are ASCII, so a byte is a character.
fn see(doc: &Doc, caret: Caret) -> (Vec<Cell>, usize) {
    let mut cells = vec![];
    let mut at = usize::MAX;
    for run in runs(doc) {
        if run.node == caret.node {
            at = cells.len() + caret.offset;
        }
        let state = match () {
            _ if is_struck(doc, run.node) => State::Struck,
            _ if is_added(doc, run.node) => State::Added,
            _ => State::Plain,
        };
        let start = doc[run.node].span.map(|s| s.start);
        cells.extend(doc.text(run.node).chars().enumerate().map(|(i, char)| Cell {
            char,
            state,
            key: start.map(|s| s + i),
        }));
    }
    (cells, at)
}
fn spell(cells: &[Cell], without: Option<State>) -> String {
    cells.iter().filter(|c| Some(c.state) != without).map(|c| c.char).collect()
}

/// The character a key acts on. No key leaves its block.
fn beside(doc: &Doc, caret: Caret, forward: bool) -> Option<Reach> {
    let runs = runs(doc);
    let home = runs.iter().find(|r| r.node == caret.node)?;
    let want = (home.at + caret.offset).checked_sub(usize::from(!forward))?;
    let run = runs.iter().find(|r| want >= r.at && want < r.at + doc.text(r.node).len())?;
    (run.block == home.block).then(|| Reach { node: run.node, start: want - run.at, end: want - run.at + 1 })
}

fn holds_the_rules(before: &(Vec<Cell>, usize), after: &(Vec<Cell>, usize), forward: bool) -> Result<(), String> {
    let target = if forward { before.1 } else { before.1 - 1 };
    let was = &before.0[target];
    let (refused, wanted) = (spell(&after.0, Some(State::Added)), spell(&before.0, Some(State::Added)));
    if refused != wanted {
        return Err(format!("refusing all gives {refused:?}, not {wanted:?}"));
    }
    let mut accepted = spell(&before.0, Some(State::Struck));
    let at = before.0[..target].iter().filter(|c| c.state != State::Struck).count();
    if was.state == State::Struck {
        accepted.insert(at, was.char);
    } else {
        accepted.remove(at);
    }
    let taken = spell(&after.0, Some(State::Struck));
    if taken != accepted {
        return Err(format!("accepting all gives {taken:?}, not {accepted:?}"));
    }
    if was.state == State::Added {
        let kept = after.0[..after.1].iter().filter(|c| c.state != State::Struck).count();
        return if kept == at { Ok(()) } else { Err(format!("the caret is after {kept} characters, not {at}")) };
    }
    let beside = after.0.get(if forward { after.1.wrapping_sub(1) } else { after.1 });
    let wanted = if was.state == State::Plain { State::Struck } else { State::Plain };
    match beside {
        Some(cell) if cell.key == was.key && cell.state == wanted => Ok(()),
        other => Err(format!("beside the caret is {other:?}, not {was:?} turned {wanted:?}")),
    }
}

fn is_minimal(doc: &Doc, printed: &str) -> Result<(), String> {
    let folds = |id: Id| match doc.kind(id) {
        Kind::Substitution { tag } | Kind::Critic { mark: Mark::Ins | Mark::Del, tag } => tag.provisional,
        _ => false,
    };
    let adds = |id: Id| !doc.kind(id).is_mark(Mark::Del);
    let strikes = |id: Id| !doc.kind(id).is_mark(Mark::Ins);
    for parent in doc.walk(ROOT) {
        let shown = doc.children(parent).iter().copied();
        let shown: Vec<Id> = shown.filter(|c| !doc.kind(*c).is_text() || !doc.text(*c).is_empty()).collect();
        for pair in shown.windows(2) {
            if folds(pair[0]) && folds(pair[1]) && !(adds(pair[0]) && strikes(pair[1])) {
                return Err(format!("{} beside {}", doc.kind(pair[0]).name(), doc.kind(pair[1]).name()));
            }
        }
    }
    let empty = ["{++++}", "{----}", "{~~~>", "~>~~}"].into_iter().find(|e| printed.contains(e));
    empty.map_or(Ok(()), |e| Err(format!("{e} says nothing")))
}

fn is_sound(doc: &Doc, caret: Caret) -> Result<(), String> {
    if !doc.is_attached(caret.node) || caret.offset > doc.text(caret.node).len() {
        return Err("the caret is nowhere".into());
    }
    let marker = |id: Id| matches!(doc.kind(id), Kind::Critic { .. } | Kind::Substitution { .. });
    for id in doc.walk(ROOT) {
        let name = doc.kind(id).name();
        if marker(id) && doc.ancestors(id).any(marker) {
            return Err(format!("{name} in another marker"));
        }
        if doc.kind(id).is_mark(Mark::Del) || *doc.kind(id) == Kind::SubOld {
            for run in doc.children(id).iter().filter(|r| doc[**r].span.is_some()) {
                if doc.text(*run) != doc.slice(*run) {
                    return Err(format!("{:?} is struck and {:?} is claimed", doc.text(*run), doc.slice(*run)));
                }
            }
        }
        let mut end = doc[id].span.map_or(0, |s| s.start);
        for child in doc.children(id) {
            if doc.parent(*child) != Some(id) {
                return Err(format!("a child of {name} does not know it"));
            }
            let (Some(own), Some(outer)) = (doc[*child].span, doc[id].span) else { continue };
            if own.start < end || own.end > outer.end || own.end < own.start {
                return Err(format!("{} {own:?} in {name} {outer:?} after {end}", doc.kind(*child).name()));
            }
            end = own.end;
        }
    }
    Ok(())
}

const SOURCES: [&str; 7] = [
    "Ship the beta on Friday.\n",
    "# Plan\n\nOne short paragraph.\n\n- first item\n- second item\n",
    "Some *emphasis* and a [link](https://example.com) in one line.\n",
    "> A quote.\n>\n> With two paragraphs.\n\n1. one\n2. two\n",
    "A line with a [[wikilink]] and trailing spaces.  \nAnd a second line.\n",
    // Markers of someone else, which own their braces too.
    "The intro {--is vague--}{#s1} today.\n",
    "Earkeep {++always++}{#s2} records, and {~~stops~>never stops~~}{#s3} there.\n",
];
const WORDS: [&str; 5] = ["quickly", "x", "the ", "revised", "one two"];

fn one_run(index: usize, seed: u32) {
    let source = SOURCES[index];
    let mut next = random(seed.wrapping_mul(7919).wrapping_add(index as u32));
    let mut below = |n: usize| (next() * n as f64) as usize;
    let mut doc = parse(source);
    let mut caret = None;
    let mut held = 0;
    for step in 1..=25 {
        let place = |doc: &Doc| format!("source {}, seed {seed}, step {step}\n{}", index + 1, print(doc));
        // Someone clicks somewhere and then holds a key for a while.
        if held == 0 {
            let runs: Vec<Run> = runs(&doc).into_iter().filter(|r| !doc.text(r.node).is_empty()).collect();
            if runs.is_empty() {
                break;
            }
            let node = runs[below(runs.len())].node;
            caret = Some(Caret { node, offset: below(doc.text(node).len() + 1) });
            held = 1 + below(8);
        }
        held -= 1;
        let at = caret.unwrap();
        let before = see(&doc, at);
        let roll = below(100);
        if roll < 20 {
            // Words typed in struck ones land beside them, which other tests are about.
            let near = [before.1.checked_sub(1), Some(before.1)];
            if near.iter().flatten().filter_map(|i| before.0.get(*i)).any(|c| c.state == State::Struck) {
                continue;
            }
            let word = WORDS[below(WORDS.len())];
            let Ok(now) = keys::insert(&mut doc, at, word) else { continue };
            let after = see(&doc, now);
            let mut wanted = spell(&before.0, None);
            wanted.insert_str(before.1, word);
            assert_eq!(spell(&after.0, None), wanted, "{}", place(&doc));
            assert!(
                after.0[before.1..before.1 + word.len()].iter().all(|c| c.state == State::Added),
                "{}",
                place(&doc)
            );
            assert_eq!(after.1, before.1 + word.len(), "{}", place(&doc));
            caret = Some(now);
        } else {
            let forward = roll < 60;
            let press = beside(&doc, at, forward).map(|reach| keys::erase(&mut doc, reach, forward));
            let Some(Ok(now)) = press else {
                assert_eq!(spell(&see(&doc, at).0, None), spell(&before.0, None), "{}", place(&doc));
                held = 0;
                continue;
            };
            let rules = holds_the_rules(&before, &see(&doc, now), forward);
            rules.unwrap_or_else(|e| panic!("{e}\n{}", place(&doc)));
            caret = Some(now);
        }
        let printed = print(&doc);
        is_sound(&doc, caret.unwrap()).unwrap_or_else(|e| panic!("{e}\n{}", place(&doc)));
        is_minimal(&doc, &printed).unwrap_or_else(|e| panic!("{e}\n{}", place(&doc)));
        assert_eq!(reject_all(&printed), reject_all(source), "{}", place(&doc));
        assert_eq!(print(&parse(&printed)), printed, "{}", place(&doc));
    }
}

fn fuzz(index: usize) {
    let budget = std::env::var("FUZZ_MS").ok().and_then(|ms| ms.parse().ok()).unwrap_or(400);
    let until = Instant::now() + Duration::from_millis(budget);
    let mut seed = 0;
    // A busy machine takes longer, and does not test less.
    while seed < 40 || Instant::now() < until {
        seed += 1;
        one_run(index, seed);
    }
    println!("source {}: {seed} runs", index + 1);
}

macro_rules! sources {
    ($($name:ident $index:literal),*) => {$(#[test] fn $name() { fuzz($index); })*};
}
sources!(prose 0, blocks 1, inline 2, quotes 3, breaks 4, their_deletion 5, their_suggestions 6);

//! Earkeep's `format` and `slash` tests. A case is the file before and after, with `«»` around the
//! selection or `‸` for the caret, and `_` for the character that stands in an empty block.

use markdown::md::{
    Doc,
    format::{Block::*, Closing, Inline, *},
    node::{Alert, Span},
    parse, slash,
};

/// A source and the selection marked in it.
fn marked(src: &str) -> (Doc, Span) {
    let mut text = src.replace('_', EMPTY);
    if let Some(at) = text.find('‸') {
        text = text.replace('‸', "");
        return (parse(&text), Span::at(at));
    }
    let start = text.find('«').unwrap();
    text = text.replace('«', "");
    let end = text.find('»').unwrap();
    (parse(&text.replace('»', "")), Span { start, end })
}
fn shown(out: Option<Rewrite>) -> Option<String> {
    let Rewrite { mut text, select, .. } = out?;
    if select.is_empty() {
        text.insert(select.start, '‸');
    } else {
        text.insert(select.end, '»');
        text.insert(select.start, '«');
    }
    Some(text.replace(EMPTY, "_"))
}
#[track_caller]
fn check<T: std::fmt::Debug + Copy>(run: impl Fn(&Doc, Span, T) -> Option<Rewrite>, cases: &[(&str, T, Option<&str>)]) {
    let failed: Vec<String> = cases
        .iter()
        .filter_map(|(src, with, wanted)| {
            let (doc, select) = marked(src);
            let out = shown(run(&doc, select, *with));
            (out.as_deref() != *wanted).then(|| format!("{src:?} {with:?}\n  gives {out:?}\n  not   {wanted:?}"))
        })
        .collect();
    assert!(failed.is_empty(), "\n{}", failed.join("\n"));
}

#[test]
fn inline_formats() {
    use Inline::*;
    check(
        toggle_inline,
        &[
            ("a «word» b\n", Strong, Some("a **«word»** b\n")),
            ("a «word» b\n", Emphasis, Some("a *«word»* b\n")),
            ("a «word» b\n", Strike, Some("a ~~«word»~~ b\n")),
            ("a «word» b\n", Code, Some("a `«word»` b\n")),
            ("a« word »b\n", Strong, Some("a **«word»** b\n")),
            ("a **«word»** b\n", Strong, Some("a «word» b\n")),
            ("a **bo«ld wo»rd** b\n", Strong, Some("a bo«ld wo»rd b\n")),
            ("a `«code»` b\n", Code, Some("a «code» b\n")),
            ("«a [li»nk](u) b\n", Strong, Some("**«a [link](u)»** b\n")),
            ("«a`b»\n", Code, Some("``«a`b»``\n")),
            ("# A «b»\n", Emphasis, Some("# A *«b»*\n")),
            ("- «x»\n", Strong, Some("- **«x»**\n")),
            ("«a\n\nb»\n", Strong, None),
            ("```\n«code»\n```\n", Strong, None),
        ],
    );
    let (doc, select) = marked("**a *«b»*** [c](u)\n");
    assert_eq!(active_inline(&doc, select), [Strong, Emphasis]);
}

#[test]
fn links() {
    check(
        |doc, select, url| set_link(doc, select, url),
        &[
            ("see «here» now\n", Some("https://x.test/a"), Some("see [«here»](https://x.test/a) now\n")),
            ("see [«here»](https://x.test/a) now\n", None, Some("see «here» now\n")),
            ("see [«here»](https://x.test/a) now\n", Some("b"), Some("see [«here»](b) now\n")),
            ("«a»\n", Some("my file.md"), Some("[«a»](<my file.md>)\n")),
        ],
    );
}

#[test]
fn block_formats() {
    check(
        set_block,
        &[
            ("Wor‸d\n", Heading(1), Some("# Wor‸d\n")),
            ("Wor‸d\n", Heading(3), Some("### Wor‸d\n")),
            ("Wor‸d\n", Bullet, Some("- Wor‸d\n")),
            ("Wor‸d\n", Numbered, Some("1. Wor‸d\n")),
            ("Wor‸d\n", Task, Some("- [ ] Wor‸d\n")),
            ("Wor‸d\n", Quote, Some("> Wor‸d\n")),
            ("Wor‸d\n", Alert(Alert::Note), Some("> [!NOTE]\n> Wor‸d\n")),
            ("Wor‸d\n", Alert(Alert::Caution), Some("> [!CAUTION]\n> Wor‸d\n")),
            ("Wor‸d\n", Code, Some("```\nWor‸d\n```\n")),
            ("## Ti‸tle\n", Paragraph, Some("Ti‸tle\n")),
            ("one\ntw‸o\n", Quote, Some("> one\n> tw‸o\n")),
            // Items.
            ("- a\n- b‸\n", Numbered, Some("- a\n1. b‸\n")),
            ("- a‸\n", Task, Some("- [ ] a‸\n")),
            ("- [ ] a‸\n", Bullet, Some("- a‸\n")),
            ("- a\n- b‸\n- c\n", Heading(2), Some("- a\n\n## b‸\n\n- c\n")),
            ("- a‸\n", Paragraph, Some("a‸\n")),
            ("1. a‸\n2. b\n3. c\n", Heading(2), Some("## a‸\n\n1. b\n2. c\n")),
            ("1. a‸\n2. b\n", Paragraph, Some("a‸\n\n1. b\n")),
            // A nested list as a whole, and what is under its items with it.
            ("1. one\n   1. tw‸o\n", Bullet, Some("1. one\n   - tw‸o\n")),
            ("1. one\n   1. a\n   2. b‸\n   3. c\n2. two\n", Bullet, Some("1. one\n   - a\n   - b‸\n   - c\n2. two\n")),
            ("- one\n  - a‸\n  - b\n", Numbered, Some("- one\n  1. a‸\n  2. b\n")),
            ("- one\n  - a‸\n  - b\n", Task, Some("- one\n  - [ ] a‸\n  - [ ] b\n")),
            ("- one\n  - [x] a‸\n  - [ ] b\n", Bullet, Some("- one\n  - a‸\n  - b\n")),
            ("- one\n  - two\n    - thr‸ee\n", Numbered, Some("- one\n  - two\n    1. thr‸ee\n")),
            ("- one\n  1. a‸\n", Numbered, None),
            ("- one\n  - a‸\n    - deep\n  - b\n", Numbered, Some("- one\n  1. a‸\n     - deep\n  2. b\n")),
            ("1. one\n   1. a‸\n      more\n", Bullet, Some("1. one\n   - a‸\n     more\n")),
            // Quotes.
            ("> a‸\n", Alert(Alert::Tip), Some("> [!TIP]\n> a‸\n")),
            ("> [!TIP]\n> a‸\n", Alert(Alert::Warning), Some("> [!WARNING]\n> a‸\n")),
            ("> [!TIP]\n> a‸\n", Quote, Some("> a‸\n")),
            ("> a‸\n", Paragraph, Some("a‸\n")),
            ("```\nco‸de\n```\n", Paragraph, Some("co‸de\n")),
            ("«a\n\nb»\n", Bullet, Some("- «a\n\n- b»\n")),
            ("# A‸\n", Heading(1), None),
            // Empty ones.
            ("_‸\n", Heading(1), Some("# ‸_\n")),
            ("A\n\n_‸\n", Bullet, Some("A\n\n- ‸_\n")),
            ("_‸\n", Alert(Alert::Tip), Some("> [!TIP]\n> ‸_\n")),
        ],
    );
    for (src, kind) in [
        ("a‸\n", Paragraph),
        ("## a‸\n", Heading(2)),
        ("1. a‸\n", Numbered),
        ("- [x] a‸\n", Task),
        ("- one\n  1. a‸\n", Numbered),
        ("1. one\n   - [ ] a‸\n", Task),
        ("> [!NOTE]\n> a‸\n", Alert(Alert::Note)),
        ("> a‸\n", Quote),
    ] {
        let (doc, select) = marked(src);
        assert_eq!(block_kind_at(&doc, select.start), Some(kind), "{src:?}");
    }
}

#[test]
fn inserting() {
    check(
        |doc, at, _| insert_after(doc, at.start, "---", None, &[]),
        &[("A\n\n_‸\n", (), Some("A\n\n---‸\n")), ("A‸\n\nB\n", (), Some("A\n\n---‸\n\nB\n"))],
    );
    // Not in Earkeep's tests: a list's range takes in the newline after it.
    check(
        |doc, at, _| insert_after(doc, at.start, "---", None, &[]),
        &[("- a‸\n\nB\n", (), Some("- a\n\n---‸\n\nB\n"))],
    );
}

#[test]
fn an_empty_block_taken_out() {
    check(
        |doc, at, forward| remove_block(doc, at.start, forward),
        &[
            ("A\n\n_‸\n\nB\n", false, Some("A‸\n\nB\n")),
            ("# Title\n\n##‸\n", false, Some("# Title‸\n")),
            ("A\n\n_‸\n\nB\n", true, Some("A\n\n‸B\n")),
            ("_‸\n\nB\n", false, Some("‸B\n")),
            ("1.‸\n2. a\n3. b\n", true, Some("1. ‸a\n2. b\n")),
            ("- a\n-‸\n- b\n", false, Some("- a‸\n- b\n")),
            ("- [ ] a\n- [ ]‸\n", false, Some("- [ ] a‸\n")),
            ("A\n\n>‸\n", false, Some("A‸\n")),
            ("A\n\n> [!NOTE]\n> _‸\n", false, Some("A‸\n")),
            ("A\n\nB‸\n", false, None),
            ("A\n\n_\n\n##\n\n-‸\n", false, Some("A\n\n_\n\n##‸\n")),
            ("A\n\n-\n\n##‸\n", false, Some("A\n\n-‸\n")),
            // A rule is one too.
            ("A\n\n-‸--\n\nB\n", false, Some("A‸\n\nB\n")),
            ("A\n\n-‸--\n\nB\n", true, Some("A\n\n‸B\n")),
            ("A\n\n---\n\n_‸\n", false, Some("A\n\n---‸\n")),
        ],
    );
    check(
        |doc, at, forward| erase_empty(doc, at.start, forward),
        &[
            ("- a\n- ‸_\n", false, Some("- a\n\n‸_\n")),
            ("1. a\n2. ‸_\n", false, Some("1. a\n\n‸_\n")),
            ("- [ ] ‸_\n", false, Some("‸_\n")),
            ("1. ‸_\n2. a\n3. b\n", false, Some("‸_\n\n1. a\n2. b\n")),
            ("3. ‸_\n4. a\n", false, Some("‸_\n\n3. a\n")),
            ("9. ‸_\n10. a\n    more\n", false, Some("‸_\n\n9. a\n   more\n")),
            ("A\n\n- ‸_\n", true, Some("A‸\n")),
            ("A\n\n##‸\n", false, Some("A‸\n")),
        ],
    );
}

#[test]
fn blocks_joined() {
    check(
        |doc, select, _| join_blocks(doc, select),
        &[
            ("Al«\n\nB\n\n»C\n\nD\n", (), Some("Al‸C\n\nD\n")),
            ("# Ti«\n\n- »x\n", (), Some("# Ti‸x\n")),
            ("- a«\n- »b\n", (), Some("- a‸b\n")),
            ("**a«**\n\n**»b**\n", (), Some("**a‸b**\n")),
            ("*a«*\n\n»b\n", (), Some("*a‸*b\n")),
            ("a«b»c\n", (), None),
        ],
    );
    use Closing::*;
    check(
        close_across,
        &[
            ("# Plan\n\n«_\n\n»_\n\nThree.\n", Join, Some("# Plan\n\n‸__\n\nThree.\n")),
            ("A«\n\n»_\n", Join, Some("A‸_\n")),
            ("A«\n\nB\n\n»C\n", Join, Some("A‸C\n")),
            ("{++Aa«++}{#s1}\n\n_\n\n»{++Dd++}{#s1}\n", JoinIfEmpty, Some("{++Aa‸++}{#s1}{++Dd++}{#s1}\n")),
            ("A «{--a--}\n\n»{--b--}\n", JoinIfEmpty, Some("A ‸{--a--}{--b--}\n")),
            ("A\n\n«_\n\n- \n- [ ] \n\n> \n\n»_\n\nD\n", JoinIfEmpty, Some("A\n\n‸__\n\nD\n")),
            ("A «{--a--}{#s1}\n\n»{--b--}{#s1}\n", Keep, None),
            ("A\n\n«_\n\n{--b--}{#s1}\n\n»_\n\nD\n", JoinIfEmpty, Some("A‸\n\n{--b--}{#s1}\n\nD\n")),
        ],
    );
}

#[test]
fn typing_in_a_chosen_format() {
    use Inline::*;
    check(
        |doc, at, (format, suggest)| type_formatted(doc, at.start, format, "x", suggest),
        &[
            ("a ‸\n", (Some(Strong), false), Some("a **x‸**\n")),
            ("a ‸b\n", (Some(Emphasis), false), Some("a *x‸*b\n")),
            ("_‸\n", (Some(Strike), false), Some("~~x‸~~\n")),
            ("**a‸**\n", (Some(Strong), false), Some("**ax‸**\n")),
            ("a ‸\n", (Some(Strong), true), Some("a **{++x‸++}**\n")),
            ("{++a ‸++}{#s1}\n", (Some(Strong), true), Some("{++a ++}{#s1}**{++x‸++}**\n")),
            ("{++a ‸b++}\n", (Some(Strong), true), Some("{++a **x‸**b++}\n")),
            ("**a‸**\n", (None, false), Some("**a**x‸\n")),
            ("***a‸***\n", (None, false), Some("***a***x‸\n")),
            ("[a‸](u)\n", (None, false), Some("[a](u)x‸\n")),
            ("**‸a**\n", (None, false), Some("x‸**a**\n")),
            ("**a‸b**\n", (None, false), Some("**a**x‸**b**\n")),
            ("*a **b‸c***\n", (None, false), Some("*a **b***x‸***c***\n")),
            ("**{++a‸++}**\n", (None, true), Some("**{++a++}**{++x‸++}\n")),
            ("{++**a‸**++}{#s1}\n", (None, true), Some("{++**a**++}{#s1}{++x‸++}\n")),
        ],
    );
}

#[test]
fn enter_in_a_block() {
    check(
        |doc, at, _| split_block(doc, at.start),
        &[
            ("ab‸cd\n", (), Some("ab\n\n‸cd\n")),
            ("- ab‸cd\n- e\n", (), Some("- ab\n- ‸cd\n- e\n")),
            ("1. ab‸cd\n", (), Some("1. ab\n2. ‸cd\n")),
            ("- [x] ab‸cd\n", (), Some("- [x] ab\n- [ ] ‸cd\n")),
            ("  - ab‸cd\n", (), Some("  - ab\n  - ‸cd\n")),
            ("> ab‸cd\n", (), Some("> ab\n>\n> ‸cd\n")),
            ("> [!NOTE]\n> ab‸cd\n", (), Some("> [!NOTE]\n> ab\n>\n> ‸cd\n")),
            ("## Ti‸tle\n", (), Some("## Ti\n\n‸tle\n")),
            ("ab‸  cd\n", (), Some("ab\n\n‸cd\n")),
            ("**ab‸cd**\n", (), Some("**ab**\n\n**‸cd**\n")),
            ("{++ab‸cd++}{#s1}\n", (), Some("{++ab++}{#s1}\n\n{++‸cd++}{#s1}\n")),
            ("A\n\n‸bc\n", (), Some("A\n\n_\n\n‸bc\n")),
            ("- a\n- ‸bc\n", (), Some("- a\n- _\n- ‸bc\n")),
            ("## ‸Title\n", (), Some("_\n\n## ‸Title\n")),
            ("```\na‸b\n```\n", (), None),
            ("ab‸\n", (), None),
        ],
    );
    let (doc, at) = marked("{++ab‸cd++}\n");
    assert_eq!(split_block(&doc, at.start).unwrap().fresh, [Span { start: 0, end: 8 }]);
}

#[test]
fn rules_and_lists_from_typed_characters() {
    // `_` would be the stand-in here, so those are written out.
    for (src, wanted) in [
        ("A\n\n---\n", Some("A\n\n---\n")),
        ("A\n\n*****\n", Some("A\n\n*****\n")),
        ("A\n\n{++___++}{#s1}\n", Some("A\n\n___\n")),
        ("A\n\na---\n", None),
        ("A\n\n--\n", None),
        ("> ---\n", None),
    ] {
        let out = rule_from(&parse(src), src.len() - 1);
        assert_eq!(out.as_ref().map(|o| o.text.as_str()), wanted, "{src:?}");
        assert_eq!(out.and_then(|o| o.after), wanted.map(|_| 3), "{src:?}");
    }
    check(
        |doc, at, marker| list_from(doc, at.start, marker),
        &[
            ("A\n\n-‸\n", "-", Some("A\n\n- ‸_\n")),
            ("A\n\n\\*‸\n", "*", Some("A\n\n* ‸_\n")),
            ("A\n\n{++3)++}‸\n", "3)", Some("A\n\n3) ‸_\n")),
            ("A\n\nx -‸\n", "-", None),
        ],
    );
    check(
        |doc, at, (marker, suggest)| unlist(doc, at.start, marker, suggest),
        &[
            ("A\n\n- ‸_\n", ("-", false), Some("A\n\n\\-‸\n")),
            ("A\n\n3) ‸_\n", ("3)", false), Some("A\n\n3\\)‸\n")),
            ("A\n\n* ‸_\n", ("*", true), Some("A\n\n{++\\* ‸++}\n")),
        ],
    );
}

#[test]
fn tab_in_a_list() {
    check(
        |doc, select, _| indent_items(doc, select, false),
        &[
            ("- a\n- b‸\n", (), Some("- a\n  - b‸\n")),
            ("1. a\n2. b‸\n", (), Some("1. a\n   1. b‸\n")),
            ("- [ ] a\n- [ ] b‸\n", (), Some("- [ ] a\n  - [ ] b‸\n")),
            ("> - a\n> - b‸\n", (), Some("> - a\n>   - b‸\n")),
            ("- a\n- ‸_\n", (), Some("- a\n  - ‸_\n")),
            ("- a\n  * x\n- b‸\n", (), Some("- a\n  * x\n  * b‸\n")),
            ("1. a\n   1. x\n2. b‸\n", (), Some("1. a\n   1. x\n   2. b‸\n")),
            ("- a\n- b‸\n  - c\n", (), Some("- a\n  - b‸\n    - c\n")),
            ("- a\n- «b\n- c»\n", (), Some("- a\n  - «b\n  - c»\n")),
            ("- a‸\n- b\n", (), None),
            ("a‸\n", (), None),
        ],
    );
    check(
        |doc, select, _| indent_items(doc, select, true),
        &[
            ("- a\n  - b‸\n", (), Some("- a\n- b‸\n")),
            ("- a\n  * b‸\n", (), Some("- a\n- b‸\n")),
            ("1. a\n   1. b‸\n2. c\n", (), Some("1. a\n2. b‸\n2. c\n")),
            ("> - a\n>   - b‸\n", (), Some("> - a\n> - b‸\n")),
            ("- a\n  - b‸\n    - c\n", (), Some("- a\n- b‸\n  - c\n")),
            ("- a\n  - [ ] b‸\n", (), Some("- a\n- b‸\n")),
            ("1. a\n   - [x] b‸\n", (), Some("1. a\n2. b‸\n")),
            ("- [ ] a\n  - b‸\n", (), Some("- [ ] a\n- [ ] b‸\n")),
            ("- [ ] a\n  1. b‸\n", (), Some("- [ ] a\n- [ ] b‸\n")),
            ("- [ ] a\n  - [x] b‸\n", (), Some("- [ ] a\n- [x] b‸\n")),
            ("- a\n- b‸\n", (), None),
        ],
    );
}

#[test]
fn a_note_over_a_selection() {
    for (src, wanted) in [
        ("We «ship **the» beta** now\n", Some(("We {==ship **the beta**==}{>>n<<} now\n", 1))),
        ("A «b\n\nc» d\n", Some(("A {==b==}\n\n{==c==}{>>n<<} d\n", 2))),
        ("«A\n\n- b\n- c»\n", Some(("{==A==}\n\n- {==b==}\n- {==c==}{>>n<<}\n", 3))),
        ("# T«i\n\nx\n\ny»z\n", Some(("# T{==i==}\n\n{==x==}\n\n{==y==}{>>n<<}z\n", 3))),
        ("«a\n\n```\nb\n```\n\nc»\n", None),
        ("«a {++b++}{#s1}\n\nc»\n", None),
        ("«a\n\n{==b==}{>>x<<}{#c1} c»\n", None),
    ] {
        let (doc, select) = marked(src);
        let out = wrap_comment(&doc, select, "n");
        assert_eq!(out.as_ref().map(|o| (o.text.as_str(), o.fresh.len())), wanted, "{src:?}");
    }
}

#[test]
fn a_box_is_ticked_and_cleared() {
    let doc = parse("- [ ] a\n- [x] b\n");
    assert_eq!(toggle_task(&doc, 2).unwrap().text, "- [x] a\n- [x] b\n");
    assert_eq!(toggle_task(&doc, 10).unwrap().text, "- [ ] a\n- [ ] b\n");
    assert_eq!(toggle_task(&doc, 7), None);
}

#[test]
fn pasting_markdown() {
    check(
        |doc, select, markdown| paste_markdown(doc, select, markdown, &[]),
        &[
            ("We ‸ship.\n", "**really** ", Some("We **really** ‸ship.\n")),
            ("# T\n\n‸_\n", "a *b*", Some("# T\n\na *b*‸\n")),
            ("We **sh‸ip**.\n", "*x*", None),
            ("# T\n\n‸_\n\nEnd\n", "## A\n\nB", Some("# T\n\n## A\n\nB‸\n\nEnd\n")),
            ("- a\n- ‸_\n", "- x\n  - y", Some("- a\n- x\n  - y‸\n")),
            ("- a\n  - ‸_\n", "- x\n- y", Some("- a\n  - x\n  - y‸\n")),
            ("# ‸_\n", "A\n\nB", Some("# _\n\nA\n\nB‸\n")),
            ("# ‸_\n", "# Plan\n\nB", Some("# Plan\n\nB‸\n")),
            ("One‸\n\nTwo\n", "## A\n\nB", Some("One\n\n## A\n\nB‸\n\nTwo\n")),
            ("‸One\n", "## A\n\nB", Some("## A\n\nB‸\n\nOne\n")),
            ("On‸e\n", "## A\n\nB", Some("On\n\n## A\n\nB‸\n\ne\n")),
            ("- a‸\n- b\n", "- x\n- y", Some("- a\n- x\n- y‸\n- b\n")),
            ("- a\n  - b‸\n", "- x\n  - y", Some("- a\n  - b\n  - x\n    - y‸\n")),
            ("> One‸\n", "A\n\nB", Some("> One\n>\n> A\n>\n> B‸\n")),
            ("- One‸\n", "A\n\nB", Some("- One\n\n  A\n\n  B‸\n")),
            ("We «ship»\\.\n", "## A\n\nB", Some("We \n\n## A\n\nB‸\n\n\\.\n")),
            ("We **sh‸ip**.\n", "A\n\nB", Some("We **sh**\n\nA\n\nB‸\n\n**ip**.\n")),
        ],
    );
    let (text, fresh) = as_suggestion("## A\n\n- b\n- c").unwrap();
    assert_eq!(text, "## {++A++}\n\n- {++b++}\n- {++c++}");
    assert_eq!(as_suggestion("```\ncode\n```"), None);
    assert_eq!(as_suggestion("A\n\n---"), None);
    let (doc, at) = marked("One‸\n");
    let out = paste_markdown(&doc, at, &text, &fresh).unwrap();
    assert_eq!(out.text, "One\n\n## {++A++}\n\n- {++b++}\n- {++c++}\n");
    let fresh: Vec<&str> = out.fresh.iter().map(|r| &out.text[r.start..r.end]).collect();
    assert_eq!(fresh, ["{++A++}", "{++b++}", "{++c++}"]);
}

#[test]
fn copying_blocks() {
    for (src, wanted) in [
        ("# T\n\n«## A\n\n- b\n  - c\n\nD»\n", Some("## A\n\n- b\n  - c\n\nD")),
        ("- a«b\n- c»\n", Some("- b\n- c")),
        ("> On«e\n>\n> Tw»o\n", Some("> e\n>\n> Tw")),
        ("- a\n  - «b\n  - c»\n", Some("- b\n- c")),
        ("«We {++ship++}{#s1} {--now--}{#s2}{~~a~>b~~}\n\n{==X==}{>>note<<}{#c1}»\n", Some("We ship b\n\nX")),
        ("We «ship» it.\n", None),
    ] {
        let (doc, select) = marked(src);
        assert_eq!(copied_markdown(&doc.source, select, false).as_deref(), wanted, "{src:?}");
    }
}

#[test]
fn the_slash_menu() {
    let labels = |query, suggest| slash::matching(query, suggest).into_iter().map(|c| c.label).collect::<Vec<_>>();
    assert_eq!(labels("", false).len(), slash::COMMANDS.len());
    assert!(slash::COMMANDS.is_sorted_by_key(|c| c.section));
    assert_eq!(labels("HEAD", false), ["Heading 1", "Heading 2", "Heading 3"]);
    assert_eq!(labels("h2", false), ["Heading 2"]);
    assert_eq!(labels("ul", false), ["Bulleted list"]);
    assert_eq!(labels("zzz", false), [""; 0]);
    assert!(labels("", false).contains(&"Code block") && !labels("", true).contains(&"Code block"));
}

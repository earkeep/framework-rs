//! Earkeep's `endmatter` and `frontmatter` tests, and the commit that writes the first.

use std::collections::{BTreeMap, HashSet};

use markdown::md::{
    commit::{commit_provisional, inline_ids, next_id, prune},
    edit::Caret,
    endmatter::{self, COMMENTS, Endmatter, Found, SUGGESTIONS},
    frontmatter::{self, Field},
    keys::{self, Reach},
    node::ROOT,
    parse,
    print::collect_edits,
    splice,
};

#[track_caller]
fn ok(text: &str) -> Endmatter {
    match endmatter::find(text, 0) {
        Found::Ok(found) => found,
        other => panic!("{other:?} in {text:?}"),
    }
}
fn written(metadata: &Endmatter, text: &str) -> String {
    splice::apply(text, &[metadata.edit(text)]).unwrap()
}

#[test]
fn finds_the_metadata() {
    let notes: BTreeMap<String, String> = serde_json::from_str(include_str!("fixtures/notes.json")).unwrap();
    let mut ids = ok(&notes["REVIEWED_NOTE"]).ids(None);
    ids.sort();
    assert_eq!(ids, ["c1", "s1", "s2"]);
    assert!(matches!(endmatter::find(&notes["UNREADABLE_ENDMATTER_NOTE"], 0), Found::Unreadable { .. }));
    let src = "one\n\n---\n\ntwo\n\n---\nsuggestions:\n  s1:\n    by: A\n";
    assert_eq!(&src[..ok(src).start], "one\n\n---\n\ntwo\n\n");
    let src = "one\n\n---\n\n---\nsuggestions:\n  s1:\n    by: A\n";
    assert_eq!(&src[..ok(src).start], "one\n\n---\n\n");
}

#[test]
fn takes_nothing_else_for_it() {
    for src in [
        "# Title\n\nJust prose.\n",
        "---\ntitle: A note\n---\n\nBody text.\n",
        "Body\n\nA heading\n---\n\nmore body\n",
        "one\n\n---\n\ntwo\n\nthree\n",
        "body\n\n---\n",
        "body\n\n---\ntitle: something\nauthor: someone\n",
        "one\n\n---\n\nNote: this: breaks YAML\n",
        "one\n\n---\n\n- a: [\n- b\n",
        "one\n\n---\n\n> quoted *prose*\n\n```\ncode: [\n```\n",
    ] {
        assert_eq!(endmatter::find(src, 0), Found::None, "{src:?}");
    }
    for src in [
        "body\n\n---\nsuggestions:\n  s1:\n    by: A\nextra: nope\n",
        "body\n\n---\ncomments:\n  c1:\n   - broken\n  : :\n",
    ] {
        assert!(matches!(endmatter::find(src, 0), Found::Unreadable { .. }), "{src:?}");
    }
}

const SRC: &str = "Body.\n\n---\ncomments:\n  c1:\n    by: Jakub # a trailing comment\n    at: \"2026-08-03T09:40:00.000Z\"\n    body: |\n      a multi-line\n      reply body\nsuggestions:\n  s1:\n    by: AI\n    unknown_key: kept\n";

#[test]
fn an_entry_changes_nothing_else() {
    let mut metadata = ok(SRC);
    metadata.upsert(SUGGESTIONS, "s2", &[("by", "Jakub"), ("at", "2026-08-03T10:00:00.000Z")]);
    let added = "  s2:\n    by: Jakub\n    at: 2026-08-03T10:00:00.000Z\n";
    assert_eq!(written(&metadata, SRC), format!("{SRC}{added}"));
    let long = "x".repeat(200);
    metadata.upsert(COMMENTS, "c2", &[("by", "AI"), ("body", &long), ("re", "c1")]);
    let out = written(&metadata, SRC);
    assert!(
        out.contains(&format!("      reply body\n  c2:\n    by: AI\n    body: {long}\n    re: c1\nsuggestions:\n")),
        "{out}"
    );
    metadata.upsert(COMMENTS, "c2", &[("by", "x: y"), ("body", "two\nlines")]);
    assert_eq!(metadata.get(COMMENTS, "c2").unwrap().get("body"), Some("two\nlines"));
    assert_eq!(metadata.get(COMMENTS, "c2").unwrap().get("by"), Some("x: y"));
    assert_eq!(metadata.get(COMMENTS, "c1").unwrap().get("body"), Some("a multi-line\nreply body\n"));
    assert_eq!(metadata.get(SUGGESTIONS, "s1").unwrap().get("unknown_key"), Some("kept"));
    assert_eq!(metadata.get(SUGGESTIONS, "nope"), None);
}

#[test]
fn entries_go_with_their_root_and_the_block() {
    let mut metadata = ok(SRC);
    metadata.upsert(SUGGESTIONS, "s2", &[("by", "x")]);
    metadata.remove(SUGGESTIONS, "s1");
    assert!(metadata.serialize().contains("suggestions:\n  s2:\n") && !metadata.serialize().contains("s1:"));
    metadata.remove(SUGGESTIONS, "s2");
    assert!(!metadata.serialize().contains("suggestions:") && metadata.serialize().starts_with("---\ncomments:\n"));
    metadata.remove(COMMENTS, "c1");
    assert_eq!(written(&metadata, SRC), "Body.\n");
    let body = "# Title\n\nJust prose.\n";
    assert_eq!(written(&Endmatter::default(), body), body);
}

#[test]
fn a_new_block_can_be_found_again() {
    let mut metadata = Endmatter::default();
    metadata.upsert(COMMENTS, "c1", &[("by", "x")]);
    assert_eq!(written(&metadata, "text\n\n\n\n"), "text\n\n---\ncomments:\n  c1:\n    by: x\n");
    let out = written(&metadata, "# Title\n\nJust prose.\n");
    assert!(out.contains("Just prose.\n\n---\n"));
    assert_eq!(ok(&out).ids(None), ["c1"]);
}

#[test]
fn entries_on_one_line_can_change_too() {
    let mut metadata = ok("b\n\n---\ncomments: {c1: {by: A}, c2: {by: B, re: c1}}\n");
    metadata.remove(COMMENTS, "c1");
    metadata.upsert(COMMENTS, "c3", &[("by", "C")]);
    assert_eq!(metadata.yaml, "comments:\n  c2: {by: B, re: c1}\n  c3:\n    by: C\n");
}

#[test]
fn threads() {
    let src = "Body.\n\n---\ncomments:\n  c1:\n    by: Jakub\n  c2:\n    by: AI\n    re: c1\n  c3:\n    by: Jakub\n    re: c2\n  c4:\n    by: AI\n    re: cX\n  c5:\n    by: Jakub\n";
    let metadata = ok(src);
    assert_eq!(metadata.replies("c1").into_iter().collect::<Vec<_>>(), ["c2", "c3"]);
    assert!(metadata.replies("c5").is_empty());
    let cyclic = ok("b\n\n---\ncomments:\n  a:\n    re: b\n  b:\n    re: a\n");
    assert!(cyclic.replies("a").len() <= 2);
}

#[test]
fn ids_are_never_used_twice() {
    let used = |ids: &[&str]| ids.iter().map(|i| i.to_string()).collect::<HashSet<_>>();
    assert_eq!(next_id('c', &used(&[])), "c1");
    assert_eq!(next_id('c', &used(&["c1", "c7", "s9", "cx"])), "c8");
}

#[test]
fn a_commit_names_what_was_typed() {
    let source = "One {++x++}{#s4} line.\n\nTwo lines.\n";
    let mut doc = parse(source);
    let mut metadata = Endmatter::default();
    let run =
        |doc: &markdown::md::Doc, text: &str| doc.walk(ROOT).into_iter().find(|n| doc.text(*n).contains(text)).unwrap();
    let node = run(&doc, "line.");
    let next = run(&doc, "Two");
    // Over the blank line: two deletions, one suggestion.
    let reach = [Reach { node, start: 1, end: 6 }, Reach { node: next, start: 0, end: 4 }];
    let caret = keys::erase_across(&mut doc, &reach, true).unwrap();
    commit_provisional(&mut doc, &mut metadata, "Ana", "now");
    let mut edits = collect_edits(&doc);
    edits.push(metadata.edit(source));
    let out = splice::apply(source, &edits).unwrap();
    let entry = "\n---\nsuggestions:\n  s5:\n    by: Ana\n    at: now\n";
    assert_eq!(out, format!("One {{++x++}}{{#s4}} {{--line.--}}{{#s5}}\n\n{{--Two --}}{{#s5}}lines.\n{entry}"));

    // Given back, the entry goes with the markers.
    let Caret { node, .. } = caret;
    let watched = inline_ids(&doc);
    let other = run(&doc, "line.");
    let all = [Reach { node: other, start: 0, end: 5 }, Reach { node, start: 0, end: 4 }];
    keys::erase_across(&mut doc, &all, true).unwrap();
    assert!(prune(&doc, &mut metadata, &watched));
    assert_eq!(metadata.ids(None), Vec::<String>::new());
}

const NOTE: &str = "---\ntitle: Rollout plan\n# the agent keeps this one in sync\nstatus: \"draft\"\nowner: 'Ana'\npriority: 2\npublished: false\ntags: [launch, q3]\nreviewers:\n  - Ana\n  - Bo\ndue:\nlinks:\n  - { href: a }\nsummary: |\n  two\n  lines\n---\n# Rollout\n\nBody.\n";

fn yaml() -> &'static str {
    let front = frontmatter::find(NOTE).unwrap();
    &NOTE[front.yaml_start..front.yaml_end]
}

#[test]
fn finds_the_properties() {
    assert_eq!(&NOTE[frontmatter::find(NOTE).unwrap().end..], "# Rollout\n\nBody.\n");
    let end = |text| frontmatter::find(text).map(|f| f.end);
    assert_eq!(end("---\n---\nBody\n"), Some(8));
    assert_eq!(end("---\na: 1\n...\nBody\n"), Some(13));
    let text = "\u{feff}---\nmeeting: \"Sync\"\n---\nBody\n";
    assert_eq!(&text[end(text).unwrap()..], "Body\n");
    for text in [
        "---\nJust a heading\n---\n",
        "Text\n---\n",
        "---\nno: end\n",
        "---\n- a\n- b\n---\n",
        "---\na: [unclosed\n---\n",
    ] {
        assert_eq!(end(text), None, "{text:?}");
    }
    let prose = frontmatter::blanked(NOTE);
    assert_eq!(prose.len(), NOTE.len());
    let doc = parse(&prose);
    let span = doc[doc.children(ROOT)[0]].span.unwrap();
    assert_eq!(&NOTE[span.start..span.end], "# Rollout");
}

#[test]
fn types_each_property() {
    let text = |t: &str| Field::Text(t.into());
    let expected = [
        ("title", text("Rollout plan")),
        ("status", text("draft")),
        ("owner", text("Ana")),
        ("priority", Field::Number("2".into())),
        ("published", Field::Bool(false)),
        ("tags", Field::List("launch, q3".into())),
        ("reviewers", Field::List("Ana, Bo".into())),
        ("due", text("")),
        ("links", Field::Other("- { href: a }".into())),
        ("summary", Field::Other("two\nlines\n".into())),
    ];
    assert_eq!(frontmatter::fields(yaml()), expected.map(|(k, f)| (k.to_owned(), f)));
}

#[test]
fn sets_a_property_and_moves_nothing_else() {
    for (key, value, from, to) in [
        ("title", "Launch plan", "title: Rollout plan", "title: Launch plan"),
        ("status", "final \"v2\"", "status: \"draft\"", "status: \"final \\\"v2\\\"\""),
        ("owner", "Ana's", "owner: 'Ana'", "owner: 'Ana''s'"),
        ("title", "true", "title: Rollout plan", "title: \"true\""),
        ("title", "a: b", "title: Rollout plan", "title: \"a: b\""),
        ("priority", "3", "priority: 2", "priority: 3"),
        ("priority", "not a number", "", ""),
        ("published", "true", "published: false", "published: true"),
        ("tags", "launch, q4, ops", "tags: [launch, q3]", "tags: [ launch, q4, ops ]"),
        ("reviewers", "Ana", "  - Ana\n  - Bo\n", "  - Ana\n"),
        ("due", "", "", ""),
        ("due", "2026-11-01", "due:\n", "due: 2026-11-01\n"),
        ("title", "Rollout plan", "", ""),
        ("tags", "launch,q3", "", ""),
        ("missing", "x", "", ""),
    ] {
        assert_eq!(frontmatter::set(yaml(), key, value), yaml().replacen(from, to, 1), "{key}: {value}");
    }
}

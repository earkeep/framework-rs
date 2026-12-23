//! Earkeep's tests of its markdown parser and printer: `spec`, `roundtrip`, `block`, `print` and
//! `render_markdown`. `fixtures/corpus.json` holds its corpus (the 652 examples of CommonMark
//! 0.31.2, GitHub's extensions, CriticMarkup and notes) with what markdown-it makes of each.

use std::collections::BTreeMap;

use markdown::md::{
    Doc, Id, Kind,
    html::render,
    node::{Fence, ROOT},
    opened, parse, parse_blocks,
    print::{collect_edits, print},
    splice,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Case {
    name: String,
    src: String,
    html: Option<String>,
}
fn corpus() -> Vec<Case> {
    serde_json::from_str(include_str!("fixtures/corpus.json")).unwrap()
}
fn note(name: &str) -> String {
    let notes: BTreeMap<String, String> = serde_json::from_str(include_str!("fixtures/notes.json")).unwrap();
    notes[name].clone()
}

/// Collects what fails, so that one run shows all of it.
#[track_caller]
fn each(what: &str, check: impl Fn(&Case) -> Result<(), String>) {
    let cases = corpus();
    let failed: Vec<String> =
        cases.iter().filter_map(|c| check(c).err().map(|e| format!("{}: {:?}\n{e}", c.name, c.src))).collect();
    assert!(failed.is_empty(), "{what}: {} of {} fail\n\n{}", failed.len(), cases.len(), failed.join("\n\n"));
}

/// What a reader would notice: a newline after a tag shows nothing.
fn comparable(html: &str) -> String {
    let mut out = String::new();
    for (i, part) in html.replace(">\n", ">").split('>').enumerate() {
        if i > 0 {
            out.push('>');
        }
        let trimmed = part.trim_start();
        out.push_str(if i > 0 && trimmed.starts_with('<') { trimmed } else { part });
    }
    out.trim().to_owned()
}

#[test]
fn reads_what_markdown_it_reads() {
    each("parity", |case| {
        let Some(html) = &case.html else { return Ok(()) };
        // Remote pictures are links in Earkeep's app and pictures here.
        let (ours, theirs) = (comparable(&render(&parse(&case.src))), comparable(html));
        if ours == theirs { Ok(()) } else { Err(format!("  ours   {ours:?}\n  theirs {theirs:?}")) }
    });
}

#[test]
fn prints_back_byte_for_byte() {
    each("round trip", |case| {
        let doc = parse(&case.src);
        for id in doc.walk(ROOT) {
            if doc[id].span.is_none() || doc[id].dirty {
                return Err(format!("{} is dirty or from nowhere", doc.kind(id).name()));
            }
        }
        let printed = print(&doc);
        if printed == case.src { Ok(()) } else { Err(format!("{printed:?}")) }
    });
}

#[test]
fn spans_lie_in_their_parents_in_order() {
    fn check(doc: &Doc, id: Id) -> Result<(), String> {
        let own = doc[id].span.ok_or("no span")?;
        let mut end = own.start;
        for child in doc.children(id) {
            let span = doc[*child].span.ok_or("no span")?;
            if span.start < end || span.end > own.end || span.end < span.start {
                return Err(format!("{} {span:?} in {} {own:?}", doc.kind(*child).name(), doc.kind(id).name()));
            }
            end = span.end;
            check(doc, *child)?;
        }
        Ok(())
    }
    each("spans", |case| check(&parse_blocks(&case.src), ROOT));
}

fn shape(doc: &Doc, id: Id) -> String {
    let inner: Vec<String> = doc.children(id).iter().map(|c| shape(doc, *c)).collect();
    match (doc.kind(id), inner.join(" ")) {
        (Kind::Document, inner) => inner,
        (kind, inner) if inner.is_empty() => kind.name().to_owned(),
        (kind, inner) => format!("{}({inner})", kind.name()),
    }
}

#[test]
fn block_shapes() {
    for (name, src, expected) in [
        ("a paragraph", "one two\n", "paragraph"),
        ("two paragraphs", "one\n\ntwo\n", "paragraph paragraph"),
        ("a lazy continuation stays one paragraph", "one\ntwo\n", "paragraph"),
        ("an ATX heading", "# Title\n", "heading"),
        ("a setext heading", "Title\n=====\n", "heading"),
        ("a setext underline of dashes beats a thematic break", "Title\n---\n", "heading"),
        ("a thematic break with no paragraph above it", "---\n", "thematicBreak"),
        ("a fenced code block", "```ts\ncode\n```\n", "codeBlock"),
        ("an indented code block", "    code\n", "codeBlock"),
        ("a blockquote", "> quoted\n", "blockquote(paragraph)"),
        ("a nested blockquote", "> > deep\n", "blockquote(blockquote(paragraph))"),
        ("a bullet list", "- one\n- two\n", "list(listItem(paragraph) listItem(paragraph))"),
        ("an ordered list", "1. one\n2. two\n", "list(listItem(paragraph) listItem(paragraph))"),
        ("a list holding a blockquote", "- > q\n", "list(listItem(blockquote(paragraph)))"),
        ("a paragraph after a list", "- one\n\ntwo\n", "list(listItem(paragraph)) paragraph"),
        ("raw HTML is a paragraph, not a block", "<div>\nraw\n</div>\n", "paragraph"),
        ("a heading between paragraphs", "a\n\n## b\n\nc\n", "paragraph heading paragraph"),
    ] {
        assert_eq!(shape(&parse_blocks(src), ROOT), expected, "{name}");
    }
}

#[test]
fn blocks_keep_how_they_were_written() {
    let first = |src: &str| {
        let doc = parse_blocks(src);
        doc.kind(doc.children(ROOT)[0]).clone()
    };
    assert_eq!(first("## Title ##\n"), Kind::Heading { level: 2, setext: false, closing: "##".into() });
    assert_eq!(first("Title\n-----\n"), Kind::Heading { level: 2, setext: true, closing: String::new() });
    let fence = Some(Fence { char: '~', length: 4, indent: 0 });
    assert_eq!(first("~~~~ts\ncode\n~~~~\n"), Kind::CodeBlock { fence, info: "ts".into(), value: "code\n".into() });
    assert_eq!(first("3. three\n4. four\n"), Kind::List { ordered: true, start: 3, tight: true });
    assert_eq!(first("- one\n\n- two\n"), Kind::List { ordered: false, start: 1, tight: false });
    assert_eq!(first("- one\n- two\n"), Kind::List { ordered: false, start: 1, tight: true });
    let doc = parse_blocks("+ one\n");
    let item = doc.children(doc.children(ROOT)[0])[0];
    assert!(matches!(doc.kind(item), Kind::ListItem { marker: '+', .. }));
}

#[test]
fn renders_html_for_what_the_agent_says() {
    for (src, html) in [
        ("Hello world.", "<p>Hello world.</p>\n"),
        ("First paragraph.\n\nSecond paragraph.", "<p>First paragraph.</p>\n<p>Second paragraph.</p>\n"),
        ("## Decisions", "<h2>Decisions</h2>\n"),
        ("**bold** and *italic*", "<p><strong>bold</strong> and <em>italic</em></p>\n"),
        ("- one\n- two", "<ul>\n<li>one</li>\n<li>two</li>\n</ul>\n"),
        ("1. first\n2. second", "<ol>\n<li>first</li>\n<li>second</li>\n</ol>\n"),
        ("Run `notes.md` now.", "<p>Run <code>notes.md</code> now.</p>\n"),
        ("```\nconst x = 1;\n```", "<pre><code>const x = 1;\n</code></pre>\n"),
        ("<script>alert(\"x\")</script>", "<p>&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt;</p>\n"),
        ("[E](https://example.com/e)", "<p><a href=\"https://example.com/e\">E</a></p>\n"),
        (
            "See https://example.com/notes for details.",
            "<p>See <a href=\"https://example.com/notes\">https://example.com/notes</a> for details.</p>\n",
        ),
        ("- [ ] Call the accountant", "<ul>\n<li>[ ] Call the accountant</li>\n</ul>\n"),
    ] {
        assert_eq!(render(&parse(src)), html);
    }
}

fn text_with(doc: &Doc, phrase: &str) -> Id {
    let found = doc.walk(ROOT).into_iter().find(|id| doc.text(*id).contains(phrase));
    found.unwrap_or_else(|| panic!("no text contains {phrase}"))
}
fn retype(doc: &mut Doc, phrase: &str, with: &str) {
    let id = text_with(doc, phrase);
    let text = doc.text(id).replace(phrase, with);
    doc.set_text(id, text);
    doc.mark_dirty(id);
}
fn commit(file: &str, doc: &Doc) -> String {
    splice::apply(file, &collect_edits(doc)).unwrap()
}

#[test]
fn prints_only_what_changed() {
    let file = note("AGENT_NOTE");
    let mut doc = parse(&file);
    retype(&mut doc, "Launch", "Liftoff");
    let edits = collect_edits(&doc);
    assert_eq!(edits.len(), 1);
    assert!(edits[0].text.contains("Liftoff"));
    assert!(edits[0].end - edits[0].start < file.len() / 2);
    let after = commit(&file, &doc);
    assert_eq!(after, file.replacen("Launch", "Liftoff", 1));
    let changed = file.split('\n').zip(after.split('\n')).filter(|(a, b)| a != b).count();
    assert_eq!((changed, after.split('\n').count()), (1, file.split('\n').count()));
}

#[test]
fn prints_everything_from_its_fields_to_the_same_document() {
    for name in ["AGENT_NOTE", "REVIEWED_NOTE"] {
        let file = note(name);
        let mut doc = parse(&file);
        for id in doc.walk(ROOT) {
            doc.mark_dirty(id);
        }
        assert_eq!(render(&parse(&print(&doc))), render(&parse(&file)));
    }
}

#[test]
fn a_marker_keeps_its_id_when_its_text_is_edited() {
    let file = note("REVIEWED_NOTE");
    let mut doc = parse(&file);
    assert_eq!(collect_edits(&doc), []);
    retype(&mut doc, "continuously", "always");
    let out = commit(&file, &doc);
    assert!(out.contains("{--always--}") && out.contains("{#s2}"), "{out}");
}

#[test]
fn an_empty_first_item_of_a_nested_list_is_left_out() {
    for (file, kept) in [
        ("- One\n  - x\n", "- One\n"),
        ("1. One\n   1. x\n", "1. One\n"),
        ("- One\n  - x\n  - y\n", "- One\n  - y\n"),
        ("- [ ] One\n  - [ ] x\n", "- [ ] One\n"),
        ("- Parent\n  1. x\n  2. One\n  3. Two\n", "- Parent\n  1. One\n  2. Two\n"),
    ] {
        let mut doc = parse(file);
        retype(&mut doc, "x", "");
        assert_eq!(commit(file, &doc), kept, "{file:?}");
    }
}

#[test]
fn a_nested_list_is_written_once_it_has_words() {
    let file = "1. One\n2. Two\n";
    let mut doc = parse(file);
    let owner = doc.children(doc.children(ROOT)[0])[0];
    let item = opened::nested_list(&mut doc, owner, opened::Like { ordered: false, marker: '-', task: false });
    assert_eq!(commit(file, &doc), file);
    let run = doc.children(doc.children(item)[0])[0];
    doc.set_text(run, "Sub".into());
    assert_eq!(commit(file, &doc), "1. One\n   - Sub\n2. Two\n");

    let file = "- Parent\n  1. One\n  2. Two\n";
    let mut doc = parse(file);
    let nested = doc.children(doc.children(doc.children(ROOT)[0])[0])[1];
    let first = doc.children(nested)[0];
    let item = opened::item_before(&mut doc, first).unwrap();
    assert_eq!(commit(file, &doc), file);
    let run = doc.children(doc.children(item)[0])[0];
    doc.set_text(run, "Zero".into());
    assert_eq!(commit(file, &doc), "- Parent\n  1. Zero\n  1. One\n  2. Two\n");
}

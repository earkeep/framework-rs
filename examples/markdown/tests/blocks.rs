//! Earkeep's `blocks` tests: blocks that Enter opens, and what of them reaches the file.

use markdown::md::{
    Doc, Id, Kind,
    edit::rewrite,
    node::ROOT,
    opened::{self, is_blank, is_opened},
    parse,
    print::{collect_edits, print},
    splice,
};

fn nth(doc: &Doc, name: &str, n: usize) -> Id {
    doc.walk(ROOT).into_iter().filter(|id| doc.kind(*id).name() == name).nth(n).unwrap()
}
/// Types into an opened block.
fn fill(doc: &mut Doc, block: Id, text: &str) {
    let run = doc.walk(block).into_iter().find(|n| doc.kind(*n).is_text()).unwrap();
    rewrite(doc, run, text.into());
}
fn written(doc: &Doc) -> String {
    splice::apply(&doc.source, &collect_edits(doc)).unwrap()
}

#[test]
fn a_paragraph_is_written_once_it_has_words() {
    for (src, name, n, wanted) in [
        ("A\n\nB\n", "paragraph", 0, "A\n\nx\n\nB\n"),
        ("A\n\nB\n", "paragraph", 1, "A\n\nB\n\nx\n"),
        ("# Title", "heading", 0, "# Title\n\nx"),
        // The blank line after a list stays there: before metadata, it is what makes that metadata.
        ("- a\n- b\n\n", "list", 0, "- a\n- b\n\nx\n\n"),
        ("- a\n- b\n", "list", 0, "- a\n- b\n\nx\n"),
    ] {
        let mut doc = parse(src);
        let after = nth(&doc, name, n);
        let block = opened::paragraph_after(&mut doc, after).unwrap();
        assert!(is_opened(&doc, block) && is_blank(&doc, block));
        assert_eq!(written(&doc), src);
        fill(&mut doc, block, "x");
        assert_eq!(written(&doc), wanted, "{src:?}");
    }
    let mut doc = parse("A\n");
    let block = opened::paragraph_at(&mut doc, 0);
    fill(&mut doc, block, "x");
    assert_eq!(written(&doc), "x\n\nA\n");
    opened::remove(&mut doc, block);
    assert_eq!((doc.children(ROOT).len(), written(&doc).as_str()), (1, "A\n"));
}

#[test]
fn an_item_is_written_like_the_one_before_it() {
    for (src, n, wanted) in [
        ("- one\n- two\n", 0, "- one\n- x\n- two\n"),
        ("- one\n\n", 0, "- one\n- x\n\n"),
        ("1. a\n2. b\n", 1, "1. a\n2. b\n3. x\n"),
        ("- [x] a\n", 0, "- [x] a\n- [ ] x\n"),
        ("- a\n\n- b\n", 0, "- a\n\n- x\n\n- b\n"),
        ("- a\n  - b\n", 1, "- a\n  - b\n  - x\n"),
    ] {
        let mut doc = parse(src);
        let after = nth(&doc, "listItem", n);
        let item = opened::item_after(&mut doc, after).unwrap();
        assert_eq!(written(&doc), src);
        fill(&mut doc, item, "x");
        assert_eq!(written(&doc), wanted, "{src:?}");
    }
}

#[test]
fn an_empty_block_can_be_typed_into() {
    let mut doc = parse("```\n```\n");
    let code = nth(&doc, "codeBlock", 0);
    fill(&mut doc, code, "x");
    assert_eq!(written(&doc), "```\nx\n```\n");
    for (src, name, paragraph, wanted) in [
        ("#\n", "heading", false, "# x\n"),
        ("## \n", "heading", false, "## x\n"),
        ("-\n", "listItem", true, "- x\n"),
        ("- \n", "listItem", true, "- x\n"),
        (">\n", "blockquote", true, "> x\n"),
        ("> [!NOTE]\n", "blockquote", true, "> [!NOTE]\n> x\n"),
        ("- [ ]\n", "paragraph", false, "- [ ] x\n"),
        ("- [ ] \n", "paragraph", false, "- [ ] x\n"),
    ] {
        let mut doc = parse(src);
        let into = nth(&doc, name, 0);
        let mut words = doc.create(Kind::text("x"), vec![]);
        if paragraph {
            words = doc.create(Kind::Paragraph, vec![words]);
        }
        let end = doc.children(into).len();
        doc.splice(into, end, 0, &[words]);
        assert_eq!(written(&doc), wanted, "{src:?}");
    }
}

#[test]
fn an_emptied_paragraph_takes_a_blank_line_with_it() {
    for (src, n, wanted) in [("A\n\nB\n\nC\n", 1, "A\n\nC\n"), ("A\n\nB\n", 1, "A\n"), ("A\n\nB\n", 0, "B\n")] {
        let mut doc = parse(src);
        let paragraph = nth(&doc, "paragraph", n);
        fill(&mut doc, paragraph, "");
        assert_eq!(written(&doc), wanted, "{src:?}");
    }
}

#[test]
fn the_spaces_that_end_a_block_can_be_kept() {
    let runs = |src: &str| {
        let mut doc = parse(src);
        opened::keep_final_spaces(&mut doc);
        assert_eq!(print(&doc), src);
        let texts = doc.walk(ROOT).into_iter().filter(|n| doc.kind(*n).is_text());
        texts.map(|n| doc.text(n).to_owned()).collect::<Vec<_>>()
    };
    assert_eq!(runs("We ship more \n"), ["We ship more "]);
    assert_eq!(runs("# Plan \n\n- one  \n- two\t\n"), ["Plan ", "one  ", "two\t"]);
    assert_eq!(runs("> quoted \n"), ["quoted "]);
    // Not the block's words: closing hashes, a format at the end, a hard break.
    assert_eq!(runs("# Plan # \n"), ["Plan"]);
    assert_eq!(runs("a **b** \n"), ["a ", "b"]);
    assert_eq!(runs("a  \nb\n"), ["a", "b"]);
}

//! Source to document: blocks first, then link definitions, then the text in the blocks.

use super::{
    block::{self, Content, join},
    inline::parse_inline,
    node::{Alert, Doc, Id, Kind, ROOT, Span},
    print::before_code,
};

/// Only the blocks.
pub fn parse_blocks(source: &str) -> Doc {
    block::read(source).0
}

/// A place in a block's text to one in the source.
fn place(parts: &[Content], offset: usize, stays: bool) -> usize {
    let mut at = 0;
    for (i, part) in parts.iter().enumerate() {
        let length = part.end - part.start + part.pad;
        // What a tab stands for is not in the file: it is where the tab is.
        if offset < at + part.pad {
            return part.start;
        }
        if offset < at + length || (offset == at + length && stays) {
            return part.start + (offset - at - part.pad).min(length - part.pad);
        }
        if offset == at + length {
            return parts.get(i + 1).map_or(part.end, |next| next.start);
        }
        at += length + 1;
    }
    parts.last().map_or(0, |p| p.end)
}

/// `source` has `\n` at the end of its lines and nothing else.
pub fn parse(source: &str) -> Doc {
    let (mut doc, content) = block::read(source);
    let blocks = doc.walk(ROOT);
    for block in &blocks {
        let words = matches!(doc[*block].kind, Kind::Paragraph | Kind::Heading { .. } | Kind::TableCell { .. });
        if let Some(parts) = content.get(block).filter(|_| words) {
            let text = join(source, parts);
            let nodes = parse_inline(&text, &|offset, stays| place(parts, offset, stays), &mut doc);
            doc.set_children(*block, nodes);
        }
    }
    for block in blocks {
        match &doc[block].kind {
            Kind::ListItem { .. } => find_task(&mut doc, block),
            Kind::Blockquote { .. } => find_alert(&mut doc, block),
            Kind::CodeBlock { .. } => editable_code(&mut doc, block),
            _ => {}
        }
    }
    doc
}

/// The first run of the first paragraph in a block, if its characters are its bytes.
fn first_run(doc: &Doc, block: Id) -> Option<(Id, Id)> {
    let paragraph = *doc[block].children.first().filter(|p| doc[**p].kind == Kind::Paragraph)?;
    let run = *doc[paragraph].children.first().filter(|r| doc[**r].kind.is_text())?;
    (doc.slice(run) == doc.text(run)).then_some((paragraph, run))
}

/// `[ ] ` or `[x] ` at the start of an item. markdown-it knows no tasks, so the text stays what it
/// was, and only the box is cut off from it.
fn find_task(doc: &mut Doc, item: Id) {
    let Some((paragraph, run)) = first_run(doc, item) else { return };
    let (value, span) = (doc.text(run).to_owned(), doc[run].span.expect("it was read"));
    let checked = match value.get(..3) {
        Some("[ ]") => false,
        Some("[x]" | "[X]") => true,
        _ => return,
    };
    let width = match value[3..].chars().next() {
        Some(' ') => 4,
        None => 3,
        _ => return,
    };
    let raw = value[..width].to_owned();
    let mut children = vec![doc.add(Kind::TaskMarker { checked, raw }, span.start, span.start + width)];
    if value.len() > width {
        children.push(doc.add(Kind::text(&value[width..]), span.start + width, span.end));
    }
    children.extend_from_slice(&doc[paragraph].children[1..]);
    doc.set_children(paragraph, children);
    if let Kind::ListItem { task, .. } = &mut doc[item].kind {
        *task = Some(checked);
    }
}

/// `[!NOTE]` alone on the first line of a quote.
fn find_alert(doc: &mut Doc, quote: Id) {
    let Some((paragraph, run)) = first_run(doc, quote) else { return };
    if doc[paragraph].children.get(1).is_some_and(|next| doc[*next].kind != Kind::SoftBreak) {
        return;
    }
    let raw = doc.text(run).to_owned();
    let name = raw.strip_prefix("[!").and_then(|r| r.strip_suffix(']')).unwrap_or_default().to_lowercase();
    let Some(kind) = Alert::EACH.into_iter().find(|a| a.name() == name) else { return };
    let Span { start, end } = doc[run].span.expect("it was read");
    let marker = doc.add(Kind::AlertMarker { alert: kind, raw }, start, end);
    let mut children = doc[paragraph].children.clone();
    children[0] = marker;
    doc.set_children(paragraph, children);
    doc[quote].kind = Kind::Blockquote { alert: Some(kind) };
}

/// Code can be typed into. In a list, in a quote or behind an indent its lines are the ends of the
/// file's, and what is before them there is written again when it changes. Lines that begin in the
/// middle of a tab cannot be written back, so such code only shows.
fn editable_code(doc: &mut Doc, code: Id) {
    let Kind::CodeBlock { fence, value, .. } = &doc[code].kind else { return };
    let (source, span) = (doc.source.clone(), doc[code].span.expect("it was read"));
    let (is_fenced, count) = (fence.is_some(), value.matches('\n').count());
    let start = if is_fenced {
        source[span.start..].find('\n').map(|line| span.start + line + 1).filter(|start| *start <= span.end)
    } else {
        Some(span.start)
    };
    let Some(start) = start else {
        // Only the fence is there. What is typed gets a line below it.
        let run = doc.add(Kind::text(""), span.end, span.end);
        return doc.set_children(code, vec![run]);
    };
    let end = source[start..].split_inclusive('\n').take(count).map(str::len).sum::<usize>() + start;
    // Without a fence after it the last newline is not the code's own.
    let is_closed = is_fenced && end < span.end;
    let (mut end, mut value) = (end, value.clone());
    if !is_closed && value.ends_with('\n') {
        value.pop();
        end -= usize::from(source[..end].ends_with('\n'));
    }
    if end > span.end || start > end || !is_fenced && value.is_empty() {
        return;
    }
    // Of a line of spaces in a list Markdown has nothing, but it is the indent of what is typed next.
    let before = before_code(doc, code);
    let own = |(line, own): (&str, &str)| {
        let spaces = line.strip_prefix(&*before).filter(|rest| own.is_empty() && rest.trim().is_empty());
        spaces.unwrap_or(own).to_owned()
    };
    if source[start..end].split('\n').count() == value.split('\n').count() {
        value = source[start..end].split('\n').zip(value.split('\n')).map(own).collect::<Vec<_>>().join("\n");
    }
    let (mut lines, mut own) = (source[start..end].split('\n'), value.split('\n'));
    if !lines.by_ref().zip(own.by_ref()).all(|(line, own)| line.ends_with(own)) || lines.next().is_some() {
        return;
    }
    let run = doc.add(Kind::text(value), start, end);
    doc.set_children(code, vec![run]);
}

//! A document back to markdown.
//!
//! What nobody changed is copied from the source byte by byte. Only text and CriticMarkup are ever
//! spelled out; everything else puts its children back into the gaps that its own source left
//! between them, so the printer never has to know how a heading or a list was written.

use super::{
    inline::entity,
    node::{Doc, Fence, Id, Kind, Mark, ROOT, Span, Tag},
    opened::{cannot_be_empty, is_blank, is_opened},
    splice::Edit,
};

pub fn print(doc: &Doc) -> String {
    print_node(doc, ROOT)
}

pub fn print_node(doc: &Doc, id: Id) -> String {
    if !doc.has_dirty(id) {
        return doc.slice(id).to_owned();
    }
    let children = || doc.children(id).iter().map(|c| print_node(doc, *c)).collect::<String>();
    let suffix = |tag: &Tag| tag.id.as_ref().map(|id| format!("{{#{id}}}")).unwrap_or_default();
    match doc.kind(id) {
        Kind::Text { value, original } => {
            if is_in_code(doc, id) {
                // It has to end its line, or the closing fence would join it.
                let ends = value.is_empty() || value.ends_with('\n') || !is_before_fence(doc, id);
                let value = if ends { value.clone() } else { format!("{value}\n") };
                let mut text = respell_code(doc, id, original.as_ref().unwrap_or(&value), &value);
                // At the end of a file that ends without a newline, the first one would be the file's.
                if doc[id].span.is_some_and(|s| s.end == doc.source.len()) && value.ends_with('\n') {
                    text.push('\n');
                }
                return text;
            }
            match original {
                Some(original) if doc[id].span.is_some() => respell(doc.slice(id), original, value),
                _ => value.clone(),
            }
        }
        Kind::CodeSpan { fence, value } => format!("{0}{value}{0}", "`".repeat(*fence)),
        Kind::Critic { mark, tag } => {
            let (open, close) = match mark {
                Mark::Ins => ("{++", "++}"),
                Mark::Del => ("{--", "--}"),
                Mark::Highlight => ("{==", "==}"),
            };
            format!("{open}{}{close}{}", unclosed(&children(), close), suffix(tag))
        }
        Kind::Comment { value, tag, .. } => format!("{{>>{value}<<}}{}", suffix(tag)),
        Kind::Substitution { tag } => {
            let half = |c: &Id| unclosed(&print_node(doc, *c), "~~}").replace("~>", "~\\>");
            let halves: Vec<String> = doc.children(id).iter().map(half).collect();
            format!("{{~~{}~~}}{}", halves.join("~>"), suffix(tag))
        }
        Kind::SubOld | Kind::SubNew => children(),
        Kind::TaskMarker { raw, .. } => raw.clone(),
        // A heading read without words has nothing that says where they go: after its `#`s.
        Kind::Heading { level, .. }
            if doc[id].span.is_some()
                && !doc.children(id).is_empty()
                && doc.children(id).iter().all(|c| doc[*c].span.is_none()) =>
        {
            let words = children();
            if words.is_empty() { doc.slice(id).to_owned() } else { format!("{} {words}", "#".repeat(*level as usize)) }
        }
        Kind::CodeBlock { fence: Some(fence), .. } if doc[id].span.is_some() => fenced(doc, id, fence),
        _ => print_spanned(doc, id),
    }
}

/// The length of the closing fence that a line of code would be, or 0.
pub fn closing_fence(line: &str, char: char) -> usize {
    let rest = line.trim_start_matches(' ');
    let length = rest.len() - rest.trim_start_matches(char).len();
    let is_end = line.len() - rest.len() < 4 && rest[length..].trim_matches([' ', '\t', '\r']).is_empty();
    if is_end { length } else { 0 }
}

/// Code with a line that would end it gets a longer fence.
fn fenced(doc: &Doc, code: Id, fence: &Fence) -> String {
    let block = print_spanned(doc, code);
    let texts = doc.children(code).iter().map(|run| doc.text(*run));
    let longest =
        texts.flat_map(|text| text.split('\n')).map(|line| closing_fence(line, fence.char)).max().unwrap_or(0);
    if longest < fence.length {
        return block;
    }
    let is_closed = doc.children(code).last().is_some_and(|run| is_before_fence(doc, *run));
    let mut lines: Vec<String> = block.split('\n').map(str::to_owned).collect();
    let last = lines.iter().rposition(|line| !line.is_empty()).filter(|last| is_closed && *last > 0);
    let more = fence.char.to_string().repeat(longest + 1 - fence.length);
    for line in [Some(0), last].into_iter().flatten() {
        let at = lines[line].find(fence.char).unwrap_or(0);
        lines[line].insert_str(at, &more);
    }
    lines.join("\n")
}

/// What someone typed may look like the end of the marker that it is in.
fn unclosed(inside: &str, close: &str) -> String {
    inside.replace(close, &format!("{}\\}}", &close[..2]))
}

/// What a line of code has before it: the `>` of the quotes and the indent of the items that it is
/// in, and its own indent.
pub fn before_code(doc: &Doc, code: Id) -> String {
    let start = doc[code].span.map_or(0, |s| s.start);
    let before = &doc.source[line_start(&doc.source, start)..start];
    before.chars().map(|c| if matches!(c, '>' | ' ' | '\t') { c } else { ' ' }).collect()
}

/// Whether a run is where the first line of code goes that has only its opening fence.
pub fn is_on_fence(doc: &Doc, run: Id) -> bool {
    let is_fenced = doc.parent(run).is_some_and(|p| matches!(doc.kind(p), Kind::CodeBlock { fence: Some(_), .. }));
    is_fenced && doc[run].span.is_some_and(|s| line_start(&doc.source, s.start) != s.start)
}

/// Code with the changed lines behind what is before them in the file. The others stay as they are.
fn respell_code(doc: &Doc, run: Id, original: &str, value: &str) -> String {
    let code = doc.parent(run).filter(|_| doc[run].span.is_some());
    if let Some(code) = code.filter(|_| is_on_fence(doc, run) && !value.is_empty()) {
        let before = before_code(doc, code);
        let line =
            |line: &str| if line.is_empty() { format!("\n{}", before.trim_end()) } else { format!("\n{before}{line}") };
        return value.split('\n').map(line).collect();
    }
    let Some(before) = code.map(|code| before_code(doc, code)).filter(|b| !b.is_empty()) else { return value.into() };
    // The newline before the fence ends the last line, and starts none.
    let end = if is_before_fence(doc, run) { "\n" } else { "" };
    if value.is_empty() {
        return String::new();
    }
    let split = |text: &str| {
        let own = text.strip_suffix(end).map(|text| text.split('\n').map(str::to_owned).collect::<Vec<_>>());
        own.unwrap_or_default()
    };
    let (old, new, mut lines) = (split(original), split(value), split(doc.slice(run)));
    if old.len() != lines.len() {
        return value.into();
    }
    let most = old.len().min(new.len());
    let head = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let tail = old.iter().rev().zip(new.iter().rev()).take_while(|(a, b)| a == b).count().min(most - head);
    // Code without a fence starts behind what is before its first line, which may become another one.
    let is_behind = doc[run].span.is_some_and(|s| line_start(&doc.source, s.start) != s.start);
    if let Some(first) = lines.first_mut().filter(|_| is_behind) {
        first.insert_str(0, &before);
    }
    let changed = |line: &String| match () {
        _ if line.is_empty() => before.trim_end().to_owned(),
        _ => format!("{before}{line}"),
    };
    let middle = new[head..new.len() - tail].iter().map(changed);
    let (first, last) = (lines[..head].iter().cloned(), lines[lines.len() - tail..].iter().cloned());
    let mut all: Vec<String> = first.chain(middle).chain(last).collect();
    if is_behind {
        all[0].clone_from(&new[0]);
    }
    all.join("\n") + end
}

/// Where the lines of a run of code are in the source, as it was read.
pub fn code_lines(doc: &Doc, run: Id, original: &str) -> Vec<Span> {
    let mut at = doc[run].span.map_or(0, |s| s.start);
    let lines = doc.slice(run).split('\n').zip(original.split('\n'));
    lines
        .map(|(line, own)| {
            let end = at + line.len();
            at = end + 1;
            Span { start: end - own.len().min(line.len()), end }
        })
        .collect()
}

/// [`places`] of a run that was read as `original`.
pub fn places_of(doc: &Doc, run: Id, original: &str) -> Option<Vec<(usize, usize)>> {
    if !is_in_code(doc, run) {
        return places(doc.slice(run), original);
    }
    let start = doc[run].span?.start;
    let mut seen = 0;
    let mut out = vec![];
    for line in code_lines(doc, run, original) {
        let text = &doc.source[line.start..line.end];
        let ends = text.char_indices().map(|(i, _)| i).chain([text.len()]);
        out.extend(ends.map(|i| (seen + i, line.start - start + i)));
        seen += text.len() + 1;
    }
    Some(out)
}

/// Pairs of places, in what a run shows and in the bytes it was read from, where one character ends
/// and the next begins. `None` if the one was not read from the other.
pub fn places(source: &str, original: &str) -> Option<Vec<(usize, usize)>> {
    let mut at = vec![];
    let (mut i, mut j) = (0, 0);
    while i < source.len() {
        at.push((j, i));
        let (from, to) = (&source[i..], original.get(j..)?);
        let escaped = from.strip_prefix('\\').and_then(|r| r.chars().next()).filter(char::is_ascii_punctuation);
        let decoded = if from.starts_with('&') { entity(from) } else { None };
        if let Some(c) = escaped.filter(|c| to.starts_with(*c)) {
            i += 1 + c.len_utf8();
            j += c.len_utf8();
        } else if let Some((text, length)) = decoded.filter(|(text, _)| to.starts_with(text.as_str())) {
            i += length;
            j += text.len();
        } else {
            let c = from.chars().next()?;
            if !to.starts_with(c) {
                return None;
            }
            i += c.len_utf8();
            j += c.len_utf8();
        }
    }
    at.push((j, i));
    (j == original.len()).then_some(at)
}

/// A run changed in place, by changing the bytes it was read from, so that `\*` and `&amp;` beside
/// the change stay as they were.
pub fn respell(source: &str, original: &str, value: &str) -> String {
    if original == value {
        return source.to_owned();
    }
    let Some(at) = places(source, original) else { return value.to_owned() };
    let change = super::splice::diff(original, value, "respell");
    let head = at.iter().rfind(|(o, _)| *o <= change.start).expect("the first is 0");
    let tail = at.iter().find(|(o, _)| *o >= change.end).expect("the last is the end");
    // What one entity stands for is changed as a whole, and may be shared by both ends.
    let kept = original.len() - tail.0;
    let start = head.0.min(value.len());
    let end = value.len().saturating_sub(kept).max(start);
    format!("{}{}{}", &source[..head.1], &value[start..end], &source[tail.1..])
}

fn blank_end(source: &str, start: usize, end: usize) -> usize {
    start + source[start..end].trim_end().len()
}
fn skip_spaces(source: &str, start: usize, end: usize) -> usize {
    end - source[start..end].trim_start_matches([' ', '\t']).len()
}
fn line_start(source: &str, at: usize) -> usize {
    source[..at].rfind('\n').map_or(0, |i| i + 1)
}
/// The end of a range without the newlines it ends with.
fn last_char(source: &str, start: usize, end: usize) -> usize {
    start + source[start..end].trim_end_matches('\n').len()
}

fn print_spanned(doc: &Doc, id: Id) -> String {
    let source = &doc.source;
    let children = doc.children(id);
    if !doc.kind(id).is_parent() {
        return doc.slice(id).to_owned();
    }
    let Some(span) = doc[id].span else { return children.iter().map(|c| print_node(doc, *c)).collect() };
    let mut out = String::new();
    let mut cursor = span.start;
    for (i, child) in children.iter().enumerate() {
        if let Some(own) = doc[*child].span {
            if own.start >= cursor {
                out.push_str(&source[cursor..own.start]);
            }
            cursor = cursor.max(own.end);
        }
        let item = matches!(doc.kind(id), Kind::ListItem { .. });
        if item && matches!(doc.kind(*child), Kind::List { .. }) && doc[*child].span.is_none() {
            out.push_str(&opened_list(doc, id, *child));
            continue;
        }
        if is_opened(doc, *child) {
            // Opened after all that an item or a quote held, it goes after their bytes, and its
            // words take the place of the spaces after the bullet or the `>`.
            let last = !children[i + 1..].iter().any(|c| doc[*c].span.is_some());
            if last && (item || matches!(doc.kind(id), Kind::Blockquote { .. })) {
                let end = blank_end(source, cursor, span.end);
                out.push_str(&source[cursor..end]);
                cursor = skip_spaces(source, end, span.end);
            }
            let more = opened(doc, id, *child, &out);
            out.push_str(&more);
            continue;
        }
        let printed = print_node(doc, *child);
        // Words after a box that had none.
        let after_box = i > 0 && matches!(doc.kind(children[i - 1]), Kind::TaskMarker { .. });
        if after_box && doc[*child].span.is_none() && !printed.is_empty() {
            cursor = skip_spaces(source, cursor, span.end);
            if !out.ends_with(' ') {
                out.push(' ');
            }
        }
        out.push_str(&printed);
    }
    out + &source[cursor..span.end]
}

fn number(doc: &Doc, list: Id, index: usize, marker: char) -> String {
    match doc.kind(list) {
        Kind::List { ordered: true, start, .. } => format!("{}{marker}", *start as usize + index),
        _ => marker.to_string(),
    }
}
fn marker_of(doc: &Doc, item: Id) -> char {
    match doc.kind(item) {
        Kind::ListItem { marker, .. } => *marker,
        _ => '-',
    }
}

/// Whether `text` ends in a bullet, a number or a `>` at the start of a line.
fn ends_in_prefix(text: &str) -> bool {
    let line = text[line_start(text, text.len())..].trim_matches([' ', '\t']);
    let digits = line.trim_end_matches(['.', ')']);
    let numbered = digits.len() + 1 == line.len() && (1..=9).contains(&digits.len());
    line.ends_with('>') || matches!(line, "-" | "*" | "+") || (numbered && digits.bytes().all(|b| b.is_ascii_digit()))
}

/// A block an edit opened, with what has to stand between it and what is before it.
fn opened(doc: &Doc, parent: Id, block: Id, before: &str) -> String {
    if is_blank(doc, block) {
        return String::new();
    }
    let source = &doc.source;
    let body = print_node(doc, block);
    let siblings = doc.children(parent);
    let index = siblings.iter().position(|c| *c == block).unwrap_or(0);
    let prior = siblings[..index].iter().rev().copied().find(|c| doc[*c].span.is_some());
    match doc.kind(parent) {
        Kind::ListItem { .. } | Kind::Blockquote { .. } if ends_in_prefix(before) => {
            if before.ends_with(' ') {
                body
            } else {
                format!(" {body}")
            }
        }
        Kind::ListItem { .. } => format!("\n\n  {body}"),
        Kind::Blockquote { .. } => {
            // Its own paragraph, except right after `[!NOTE]`, where an alert's words go.
            let only_kind = prior.is_some_and(|p| {
                *doc.kind(p) == Kind::Paragraph
                    && doc.children(p).len() == 1
                    && matches!(doc.kind(doc.children(p)[0]), Kind::AlertMarker { .. })
            });
            if only_kind { format!("\n> {body}") } else { format!("\n>\n> {body}") }
        }
        Kind::List { tight, .. } => {
            let marker = number(doc, parent, index, marker_of(doc, block));
            let next = siblings[index + 1..].iter().copied().find_map(|c| doc[c].span);
            if let (None, Some(next)) = (prior, next) {
                // Before every item of the file: on a line in front of them.
                let start = line_start(source, next.start);
                return format!("{marker} {body}\n{}", &source[start..next.start]);
            }
            let prefix = prior.and_then(|p| doc[p].span).map_or("", |s| &source[line_start(source, s.start)..s.start]);
            let line = format!("{prefix}{marker} {body}");
            let ended = before.ends_with('\n');
            let blank = if *tight { String::new() } else { format!("{}\n", prefix.trim_end()) };
            if ended { format!("{blank}{line}\n") } else { format!("\n{blank}{line}") }
        }
        _ if before.trim().is_empty() => body,
        _ => format!("\n\n{body}"),
    }
}

/// A list in an item that is not in the file: its items with words, at the column of the item's.
fn opened_list(doc: &Doc, owner: Id, list: Id) -> String {
    let Some(span) = doc[owner].span else { return String::new() };
    let Kind::ListItem { padding, .. } = doc.kind(owner) else { return String::new() };
    let words = doc.children(owner).iter().find_map(|c| doc[*c].span).map_or(span.start + 1 + padding, |s| s.start);
    let indent = " ".repeat(words - line_start(&doc.source, span.start));
    let mut out = String::new();
    for (i, item) in doc.children(list).iter().enumerate().filter(|(_, item)| !is_blank(doc, **item)) {
        let body: String = doc.children(*item).iter().map(|c| print_node(doc, *c)).collect();
        out.push_str(&format!("\n{indent}{} {body}", number(doc, list, i, marker_of(doc, *item))));
    }
    out
}

/// What to change in the file: one edit for each outermost node that changed, so each is as small
/// as the change.
pub fn collect_edits(doc: &Doc) -> Vec<Edit> {
    let mut edits = vec![];
    // The document is never printed whole: that edit would lie over the metadata at its end, which
    // has edits of its own. Each opened block is put in after the one before it.
    let source = &doc.source;
    // Past the blank lines at the start, which front matter is replaced with before parsing.
    let blank = source.len() - source.trim_start_matches([' ', '\t', '\n']).len();
    let mut at = source[..blank].rfind('\n').map_or(0, |i| i + 1);
    if blank == source.len() && (&**source == "\n" || source.ends_with("\n\n")) {
        // Nothing but blank lines is left. What is written goes before the last one, which then ends it.
        at -= 1;
    }
    let mut pending = String::new();
    // What is before a place and stays: nothing, after paragraphs at the start that were emptied.
    let mut is_top = true;
    let stays = |is_top: bool, at: usize| if is_top { "" } else { &source[..at] };
    let flush = |pending: &mut String, at: usize, is_top: bool, followed: bool, edits: &mut Vec<Edit>| {
        if !pending.is_empty() {
            if followed && stays(is_top, at).trim().is_empty() {
                pending.push_str("\n\n");
            } else if followed && source[at..].strip_prefix('\n').is_some_and(|rest| !rest.starts_with('\n')) {
                // Without a blank line they would go on in what is below, or it would underline them.
                pending.push('\n');
            }
            edits.push(Edit { start: at, end: at, text: std::mem::take(pending), label: "opened" });
        }
    };
    let children = doc.children(ROOT);
    let is_emptied = |id: Id| *doc.kind(id) == Kind::Paragraph && doc.has_dirty(id) && is_blank(doc, id);
    for (i, child) in children.iter().enumerate() {
        if is_opened(doc, *child) {
            let more = opened(doc, ROOT, *child, &format!("{}{pending}", stays(is_top, at)));
            pending.push_str(&more);
            continue;
        }
        let Some(span) = doc[*child].span else { continue };
        let followed = children[i..].iter().any(|c| doc[*c].span.is_some() && !is_emptied(*c));
        flush(&mut pending, at, is_top, followed, &mut edits);
        if is_emptied(*child) {
            // An emptied paragraph goes with the blank line before it, or after it if nothing before it stays.
            let next = children[i + 1..].iter().find_map(|c| doc[*c].span);
            let (start, end) = if is_top { (span.start, next.map_or(span.end, |n| n.start)) } else { (at, span.end) };
            edits.push(Edit { start, end, text: String::new(), label: "emptied" });
            at = end;
            continue;
        }
        is_top = false;
        collect(doc, *child, &mut edits);
        // A list's range takes in the blank line after it, which has to stay after what is opened.
        at = last_char(source, span.start, span.end);
    }
    flush(&mut pending, at, is_top, false, &mut edits);
    edits
}

fn is_in_code(doc: &Doc, run: Id) -> bool {
    doc.parent(run).is_some_and(|p| matches!(doc.kind(p), Kind::CodeBlock { .. }))
}

/// Whether code goes on after a run, with the fence that closes it.
pub fn is_before_fence(doc: &Doc, run: Id) -> bool {
    let end = |id: Id| doc[id].span.map(|s| s.end);
    let code = doc.parent(run).filter(|p| matches!(doc.kind(*p), Kind::CodeBlock { fence: Some(_), .. }));
    code.is_some_and(|code| end(run) < end(code))
}

fn collect(doc: &Doc, id: Id, edits: &mut Vec<Edit>) {
    let source = &doc.source;
    if let Some(span) = doc[id].span {
        if cannot_be_empty(doc, id) {
            let start = source[..span.start].rfind('\n').unwrap_or(0);
            let end = last_char(source, span.start, span.end);
            edits.push(Edit { start, end, text: String::new(), label: "unwritten" });
            // Only a `1.` starts a list under words, so the items after it are numbered from its.
            let list = doc.parent(id).expect("an item is in a list");
            if let Kind::List { ordered: true, start, .. } = doc.kind(list) {
                let digits = |at: usize| source[at..].bytes().take_while(u8::is_ascii_digit).count();
                let first = source[span.start..span.start + digits(span.start)].parse().unwrap_or(*start as usize);
                for (k, item) in doc.children(list)[1..].iter().enumerate() {
                    let Some(own) = doc[*item].span.filter(|_| !doc[*item].dirty) else { continue };
                    let (end, number) = (own.start + digits(own.start), (first + k).to_string());
                    if end > own.start && source[own.start..end] != number {
                        edits.push(Edit { start: own.start, end, text: number, label: "renumbered" });
                    }
                }
            }
            return;
        }
        // Words that would end the code change its fence too, which is not a part of them.
        let is_code = matches!(doc.kind(id), Kind::CodeBlock { fence: Some(_), .. }) && doc.has_dirty(id);
        if doc[id].dirty || is_code && print_node(doc, id) != print_spanned(doc, id) {
            // The newlines at its end stay: the metadata's edit may start there.
            let mut end = last_char(source, span.start, span.end);
            let mut text = print_node(doc, id);
            let stay = span.end - end;
            let has = text.len() - text.trim_end_matches('\n').len();
            text.truncate(text.len() - has.min(stay));
            if has < stay && is_in_code(doc, id) {
                // Each of the others would be an empty line of the code.
                end = span.end - has;
            }
            edits.push(Edit { start: span.start, end, text, label: doc.kind(id).name() });
            return;
        }
    }
    for child in doc.children(id) {
        collect(doc, *child, edits);
    }
}

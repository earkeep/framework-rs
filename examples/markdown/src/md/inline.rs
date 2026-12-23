//! A leaf block's text to inline nodes: CommonMark's algorithm with its stack of delimiters.
//!
//! CriticMarkup is read here too, at its `{` and so before `~~` could claim the tildes of
//! `{~~old~>new~~}`. Markers do not nest: `{==a {++x++} b==}` is a highlight of literal text.

use std::{collections::HashSet, sync::LazyLock};

use super::{
    links,
    node::{Doc, Id, Kind, Link, LinkStyle, Mark, Span, Tag},
};
use fancy_regex::Regex;

/// A place in the text to one in the source. At the end of a line, `true` stays on it and `false`
/// goes to the next.
pub type Mapper<'a> = &'a dyn Fn(usize, bool) -> usize;

struct Delim {
    char: char,
    length: usize,
    node: Id,
    start: usize,
    end: usize,
    opens: bool,
    closes: bool,
    active: bool,
}
struct Bracket {
    index: usize,
    start: usize,
    image: bool,
    active: bool,
    delims: usize,
}

struct Scanner<'a> {
    text: &'a str,
    pos: usize,
    nodes: Vec<Id>,
    delims: Vec<Delim>,
    brackets: Vec<Bracket>,
    doc: &'a mut Doc,
    map: Mapper<'a>,
    /// Text out of an escape or an entity, over which no bare address is put together.
    special: HashSet<Id>,
    in_marker: bool,
}

static PUNCTUATION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\p{P}\p{S}]$").unwrap());
static DEFINITION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"^ {0,3}\[((?:[^\]\[\\]|\\.)+)\]:[ \t]*\n?[ \t]*(?:<((?:[^<>\n\\]|\\.)*)>|(?!<)(\S+))",
        r#"(?:(?:[ \t]*\n[ \t]*|[ \t]+)("(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'|\((?:[^)\\]|\\.)*\)))?[ \t]*(?:\n|$)"#
    ))
    .unwrap()
});
static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"^<([a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?",
        r"(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*)>"
    ))
    .unwrap()
});
static AUTOLINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^<([A-Za-z][A-Za-z0-9+.-]{1,31}:[^<>\x00-\x20]*)>").unwrap());

fn is_punctuation(c: Option<char>) -> bool {
    c.is_some_and(|c| {
        c.is_ascii_punctuation() || (!c.is_ascii() && PUNCTUATION.is_match(&c.to_string()).unwrap_or(false))
    })
}

/// The entity at the start of `text`, and how long it is.
pub fn entity(text: &str) -> Option<(String, usize)> {
    let end = text.char_indices().take(34).find(|(_, c)| *c == ';')?.0;
    let name = text[..end].strip_prefix('&')?;
    if let Some(number) = name.strip_prefix('#') {
        let hex = number.strip_prefix(['x', 'X']);
        let (digits, radix, most) = hex.map_or((number, 10, 7), |h| (h, 16, 6));
        if digits.is_empty() || digits.len() > most || !digits.chars().all(|c| c.is_digit(radix)) {
            return None;
        }
        let code = u32::from_str_radix(digits, radix).ok()?;
        let c = char::from_u32(code).filter(|c| *c != '\0').unwrap_or('\u{fffd}');
        return Some((c.to_string(), end + 1));
    }
    let whole = &text[..=end];
    let found = entities::ENTITIES.iter().find(|e| e.entity == whole)?;
    Some((found.characters.to_owned(), end + 1))
}

/// Escapes and entities to what they stand for.
pub fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let next = rest[c.len_utf8()..].chars().next();
        if c == '\\'
            && let Some(next) = next.filter(char::is_ascii_punctuation)
        {
            out.push(next);
            rest = &rest[2..];
        } else if let Some((decoded, length)) = (c == '&').then(|| entity(rest)).flatten() {
            out.push_str(&decoded);
            rest = &rest[length..];
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

pub fn normalize_label(label: &str) -> String {
    label.split([' ', '\t', '\n']).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ").to_lowercase().to_uppercase()
}

/// Up to and with the first `close` that is not escaped; `text` starts after the opening.
fn until(text: &str, close: char, stops: &[char]) -> Option<usize> {
    let mut chars = text.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '\\' => {
                chars.next().filter(|(_, c)| *c != '\n')?;
            }
            c if c == close => return Some(i),
            c if stops.contains(&c) => return None,
            _ => {}
        }
    }
    None
}

struct Destination {
    url: String,
    title: Option<String>,
    end: usize,
}

fn destination(text: &str, at: usize) -> Option<Destination> {
    let blank = |i: usize| i + (text[i..].len() - text[i..].trim_start_matches([' ', '\t', '\n']).len());
    if !text[at..].starts_with('(') {
        return None;
    }
    let mut i = blank(at + 1);
    let url;
    if text[i..].starts_with('<') {
        let length = until(&text[i + 1..], '>', &['<', '\n'])?;
        url = &text[i + 1..i + 1 + length];
        i += length + 2;
    } else {
        let from = i;
        let mut depth = 0;
        let mut chars = text[i..].char_indices().peekable();
        let mut length = text.len() - i;
        while let Some((n, c)) = chars.next() {
            match c {
                '\\' if chars.peek().is_some_and(|(_, c)| c.is_ascii_punctuation()) => _ = chars.next(),
                '(' => depth += 1,
                ')' if depth == 0 => {
                    length = n;
                    break;
                }
                ')' => depth -= 1,
                c if c <= ' ' => {
                    length = n;
                    break;
                }
                _ => {}
            }
        }
        i += length;
        url = &text[from..i];
    }
    i = blank(i);
    let mut title = None;
    let close = match text[i..].chars().next() {
        Some(quote @ ('"' | '\'')) => Some(quote),
        Some('(') => Some(')'),
        _ => None,
    };
    if let Some(length) = close.and_then(|c| until(&text[i + 1..], c, &[])) {
        title = Some(unescape(&text[i + 1..i + 1 + length]));
        i = blank(i + length + 2);
    }
    text[i..].starts_with(')').then(|| Destination { url: links::normalize(&unescape(url)), title, end: i + 1 })
}

/// `{#id}` at the start of `text`.
fn suffix(text: &str) -> Option<(String, usize)> {
    let end = text.strip_prefix("{#")?.find('}')?;
    let id = &text[2..2 + end];
    let ok = (1..=32).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    ok.then(|| (id.to_owned(), end + 3))
}

impl Scanner<'_> {
    fn node(&mut self, kind: Kind, start: usize, end: usize, children: Vec<Id>) -> Id {
        let id = self.doc.add(kind, (self.map)(start, false), (self.map)(end, true));
        self.doc.set_children(id, children);
        id
    }
    fn push(&mut self, kind: Kind, start: usize, end: usize) -> Id {
        let id = self.node(kind, start, end, vec![]);
        self.nodes.push(id);
        self.pos = end;
        id
    }
    /// Literal text up to `end`.
    fn literal(&mut self, end: usize) -> Id {
        self.push(Kind::text(&self.text[self.pos..end]), self.pos, end)
    }
    fn rest(&self) -> &str {
        &self.text[self.pos..]
    }

    fn critic(&mut self) -> bool {
        const OPEN: [(&str, &str); 5] =
            [("{>>", "<<}"), ("{++", "++}"), ("{--", "--}"), ("{~~", "~~}"), ("{==", "==}")];
        let start = self.pos;
        let Some((open, close)) = OPEN.into_iter().find(|(open, _)| self.rest().starts_with(open)) else {
            return false;
        };
        if self.in_marker {
            return false;
        }
        let from = start + 3;
        let Some(length) = self.text[from..].find(close) else { return false };
        let to = from + length;
        let mut end = to + 3;
        let id = suffix(&self.text[end..]).map(|(id, length)| {
            end += length;
            id
        });
        let tag = Tag { id, ..Tag::default() };
        let id = match open {
            "{>>" => {
                let anchor = self.nodes.last().copied().filter(|n| self.doc[*n].kind.is_mark(Mark::Highlight));
                self.node(Kind::Comment { value: self.text[from..to].to_owned(), anchor, tag }, start, end, vec![])
            }
            "{~~" => {
                let Some(middle) = self.text[from..to].find("~>").map(|i| from + i) else { return false };
                let old = self.nested(from, middle);
                let old = self.node(Kind::SubOld, from, middle, old);
                let new = self.nested(middle + 2, to);
                let new = self.node(Kind::SubNew, middle + 2, to, new);
                self.node(Kind::Substitution { tag }, start, end, vec![old, new])
            }
            _ => {
                let mark = match open {
                    "{++" => Mark::Ins,
                    "{--" => Mark::Del,
                    _ => Mark::Highlight,
                };
                let children = self.nested(from, to);
                self.node(Kind::Critic { mark, tag }, start, end, children)
            }
        };
        self.nodes.push(id);
        self.pos = end;
        true
    }

    fn nested(&mut self, from: usize, to: usize) -> Vec<Id> {
        let mut inner = Scanner {
            text: &self.text[..to],
            pos: from,
            nodes: vec![],
            delims: vec![],
            brackets: vec![],
            doc: self.doc,
            map: self.map,
            special: HashSet::new(),
            in_marker: true,
        };
        inner.run();
        inner.nodes
    }

    fn backslash(&mut self) {
        let start = self.pos;
        match self.text[start + 1..].chars().next() {
            Some('\n') => _ = self.push(Kind::HardBreak { backslash: true }, start, start + 2),
            Some(c) if c.is_ascii_punctuation() => {
                let id = self.push(Kind::text(c), start, start + 2);
                self.special.insert(id);
            }
            _ => _ = self.literal(start + 1),
        }
    }

    fn entity(&mut self) -> bool {
        let Some((decoded, length)) = entity(self.rest()) else { return false };
        let id = self.push(Kind::text(decoded), self.pos, self.pos + length);
        self.special.insert(id);
        true
    }

    fn backticks(&mut self) {
        let start = self.pos;
        let run = |at: usize| self.text[at..].len() - self.text[at..].trim_start_matches('`').len();
        let fence = run(start);
        let mut at = start + fence;
        while let Some(next) = self.text[at..].find('`').map(|i| at + i) {
            let length = run(next);
            at = next + length;
            // Only as many close it.
            if length != fence {
                continue;
            }
            let mut value = self.text[start + fence..next].replace('\n', " ");
            // A space at each end is taken off, so that code may start with a backtick.
            if value.len() >= 2 && value.starts_with(' ') && value.ends_with(' ') && value.contains(|c| c != ' ') {
                value = value[1..value.len() - 1].to_owned();
            }
            self.push(Kind::CodeSpan { fence, value }, start, next + fence);
            return;
        }
        self.literal(start + fence);
    }

    fn autolink(&mut self) -> bool {
        let start = self.pos;
        let find = |pattern: &Regex| {
            pattern.captures(self.rest()).ok().flatten().map(|c| c.get(1).unwrap().as_str().to_owned())
        };
        let (address, url) = match find(&AUTOLINK) {
            Some(url) => (url.clone(), url),
            None => match find(&EMAIL) {
                Some(address) => (address.clone(), format!("mailto:{address}")),
                None => return false,
            },
        };
        let end = start + address.len() + 2;
        let text = self.node(Kind::text(unescape_entities(&address)), start + 1, end - 1, vec![]);
        let link = Link { url: links::normalize(&url), title: None, style: LinkStyle::Autolink, label: None };
        let id = self.node(Kind::Link(link), start, end, vec![text]);
        self.nodes.push(id);
        self.pos = end;
        true
    }

    fn newline(&mut self) {
        let start = self.pos;
        let back = self.text[..start].trim_end_matches(' ').len();
        let spaces = start - back;
        let after = &self.text[start + 1..];
        let end = start + 1 + (after.len() - after.trim_start_matches([' ', '\t']).len());
        if spaces > 0
            && let Some(last) = self.nodes.last().copied()
            && let Kind::Text { value, .. } = &mut self.doc[last].kind
        {
            let keep = value.len().saturating_sub(spaces);
            value.truncate(keep);
            let empty = value.is_empty();
            if let Some(span) = &mut self.doc[last].span {
                span.end = span.start.max(span.end.saturating_sub(spaces));
            }
            if empty {
                self.nodes.pop();
            }
        }
        let kind = if spaces >= 2 { Kind::HardBreak { backslash: false } } else { Kind::SoftBreak };
        self.push(kind, back, end);
    }

    fn delimiters(&mut self, char: char) {
        let start = self.pos;
        let length = self.rest().len() - self.rest().trim_start_matches(char).len();
        let end = start + length;
        let before = self.text[..start].chars().next_back();
        let after = self.text[end..].chars().next();
        let space = |c: Option<char>| c.is_none_or(char::is_whitespace);
        let left = !space(after) && (!is_punctuation(after) || space(before) || is_punctuation(before));
        let right = !space(before) && (!is_punctuation(before) || space(after) || is_punctuation(after));
        let word = char == '_';
        let opens = left && (!word || !right || is_punctuation(before));
        let closes = right && (!word || !left || is_punctuation(after));
        let node = self.literal(end);
        // Only two tildes strike.
        if char != '~' || length == 2 {
            self.delims.push(Delim { char, length, node, start, end, opens, closes, active: true });
        }
    }

    fn emphasis(&mut self, floor: usize) {
        let slot = |d: &Delim| {
            let kind = match d.char {
                '*' => 0,
                '_' => 1,
                _ => 2,
            };
            kind * 3 + d.length % 3
        };
        let mut bottoms = [floor; 9];
        let mut at = floor;
        while at < self.delims.len() {
            let closer = &self.delims[at];
            if !closer.active || !closer.closes || closer.length == 0 {
                at += 1;
                continue;
            }
            let bottom = slot(closer);
            let opener = (bottoms[bottom]..at).rev().find(|i| {
                let o = &self.delims[*i];
                // Runs that both open and close do not pair when their sum is a multiple of three.
                let odd = (closer.opens || o.closes)
                    && !closer.length.is_multiple_of(3)
                    && (o.length + closer.length).is_multiple_of(3);
                o.active && o.char == closer.char && o.opens && o.length > 0 && !odd
            });
            let Some(opener) = opener else {
                bottoms[bottom] = at;
                if !self.delims[at].opens {
                    self.delims[at].active = false;
                }
                at += 1;
                continue;
            };
            let strike = self.delims[at].char == '~';
            let both = self.delims[opener].length >= 2 && self.delims[at].length >= 2;
            self.wrap(opener, at, if strike || both { 2 } else { 1 });
            if self.delims[at].length == 0 {
                at += 1;
            }
        }
        self.delims.truncate(floor);
    }

    fn wrap(&mut self, opener: usize, closer: usize, using: usize) {
        let place = |s: &Self, delim: usize| s.nodes.iter().position(|n| *n == s.delims[delim].node);
        let (Some(from), Some(to)) = (place(self, opener), place(self, closer)) else {
            self.delims[opener].active = false;
            self.delims[closer].active = false;
            return;
        };
        let children: Vec<Id> = self.nodes[from + 1..to].to_vec();
        let marker = self.delims[opener].char;
        let kind = match (marker, using) {
            ('~', _) => Kind::Strike,
            (_, 2) => Kind::Strong { marker },
            _ => Kind::Emphasis { marker },
        };
        // What is inside can no longer pair with anything.
        for delim in &mut self.delims[opener + 1..closer] {
            delim.active = false;
        }
        let (start, end) = (self.delims[opener].end - using, self.delims[closer].start + using);
        let wrapper = self.node(kind, start, end, children);
        self.nodes.splice(from + 1..to, [wrapper]);

        let open = &mut self.delims[opener];
        open.length -= using;
        open.end -= using;
        let (node, at, left) = (open.node, open.end, open.length);
        self.shrink(node, left, |span, map| span.end = map(at, true));
        let close = &mut self.delims[closer];
        close.length -= using;
        close.start += using;
        let (node, at, left) = (close.node, close.start, close.length);
        self.shrink(node, left, |span, map| span.start = map(at, false));
        for delim in [opener, closer] {
            if self.delims[delim].length == 0 {
                self.delims[delim].active = false;
            }
        }
    }
    fn shrink(&mut self, node: Id, left: usize, change: impl Fn(&mut Span, Mapper)) {
        if let Kind::Text { value, .. } = &mut self.doc[node].kind {
            value.truncate(left);
        }
        if let Some(span) = &mut self.doc[node].span {
            change(span, self.map);
        }
        if left == 0 {
            self.nodes.retain(|n| *n != node);
        }
    }

    fn open_bracket(&mut self, image: bool) {
        let start = self.pos;
        self.literal(start + 1 + usize::from(image));
        let (index, delims) = (self.nodes.len() - 1, self.delims.len());
        self.brackets.push(Bracket { index, start, image, active: true, delims });
    }

    fn close_bracket(&mut self) {
        let start = self.pos;
        let Some(opener) = self.brackets.pop().filter(|b| b.active) else {
            self.literal(start + 1);
            return;
        };
        let label = &self.text[opener.start + 1 + usize::from(opener.image)..start];
        let after = start + 1;
        let (link, end) = if let Some(found) = destination(self.text, after) {
            (Link { url: found.url, title: found.title, style: LinkStyle::Inline, label: None }, found.end)
        } else {
            let bracket =
                self.text[after..].strip_prefix('[').and_then(|t| t.find(']')).map(|n| &self.text[after + 1..][..n]);
            let (label, style, end) = match bracket {
                Some(own) if !own.trim().is_empty() => (own, LinkStyle::Reference, after + own.len() + 2),
                Some(own) => (label, LinkStyle::Collapsed, after + own.len() + 2),
                None => (label, LinkStyle::Shortcut, after),
            };
            let Some((url, title)) = self.doc.definitions.get(&normalize_label(label)).cloned() else {
                self.literal(after);
                return;
            };
            (Link { url, title, style, label: Some(label.to_owned()) }, end)
        };
        self.emphasis(opener.delims);
        let inner = self.nodes.split_off(opener.index);
        let inner = inner[1..].to_vec();
        let id = if opener.image {
            let alt = plain_text(self.doc, &inner);
            self.node(Kind::Image { link, alt }, opener.start, end, vec![])
        } else {
            // A link holds no link.
            self.brackets.iter_mut().filter(|b| !b.image).for_each(|b| b.active = false);
            self.node(Kind::Link(link), opener.start, end, inner)
        };
        self.nodes.push(id);
        self.pos = end;
    }

    fn run(&mut self) {
        while let Some(c) = self.rest().chars().next() {
            let handled = match c {
                '\\' => {
                    self.backslash();
                    true
                }
                '&' => self.entity(),
                '`' => {
                    self.backticks();
                    true
                }
                '<' => self.autolink(),
                '\n' => {
                    self.newline();
                    true
                }
                '{' => self.critic(),
                '*' | '_' | '~' => {
                    self.delimiters(c);
                    true
                }
                '[' => {
                    self.open_bracket(false);
                    true
                }
                '!' if self.rest().starts_with("![") => {
                    self.open_bracket(true);
                    true
                }
                ']' => {
                    self.close_bracket();
                    true
                }
                _ => false,
            };
            if !handled {
                let from = self.pos + c.len_utf8();
                let more = self.text[from..].find(['\\', '&', '`', '<', '\n', '{', '*', '_', '~', '[', ']', '!']);
                self.literal(more.map_or(self.text.len(), |n| from + n));
            }
        }
        self.emphasis(0);
        // Before texts are joined, or an address would be found across an escape.
        let nodes = std::mem::take(&mut self.nodes);
        let mut nodes = self.link_bare(nodes);
        merge(self.doc, &mut nodes);
        self.nodes = nodes;
    }

    fn link_bare(&mut self, nodes: Vec<Id>) -> Vec<Id> {
        let mut out = vec![];
        for id in nodes {
            match &self.doc[id].kind {
                Kind::Text { value, .. } if !self.special.contains(&id) => {
                    let found = links::find(value);
                    if found.is_empty() {
                        out.push(id);
                        continue;
                    }
                    let (value, span) = (value.clone(), self.doc[id].span.expect("it was read"));
                    let mut at = 0;
                    for link in found {
                        let (start, end) = (link.range.start, link.range.end);
                        if start > at {
                            out.push(self.doc.add(Kind::text(&value[at..start]), span.start + at, span.start + start));
                        }
                        let text = self.doc.add(Kind::text(&value[start..end]), span.start + start, span.start + end);
                        let url = links::normalize(&link.url);
                        let kind = Kind::Link(Link { url, title: None, style: LinkStyle::Bare, label: None });
                        let link = self.doc.add(kind, span.start + start, span.start + end);
                        self.doc.set_children(link, vec![text]);
                        out.push(link);
                        at = end;
                    }
                    if at < value.len() {
                        out.push(self.doc.add(Kind::text(&value[at..]), span.start + at, span.end));
                    }
                }
                Kind::Link(_) => out.push(id),
                _ => {
                    let children = std::mem::take(&mut self.doc[id].children);
                    let children = self.link_bare(children);
                    self.doc.set_children(id, children);
                    out.push(id);
                }
            }
        }
        out
    }
}

fn unescape_entities(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let (decoded, length) = entity(&rest[at..]).unwrap_or(("&".to_owned(), 1));
        out.push_str(&decoded);
        rest = &rest[at + length..];
    }
    out + rest
}

pub fn plain_text(doc: &Doc, nodes: &[Id]) -> String {
    let mut out = String::new();
    for id in nodes {
        match &doc[*id].kind {
            Kind::Text { value, .. } | Kind::CodeSpan { value, .. } => out.push_str(value),
            Kind::Image { alt, .. } => out.push_str(alt),
            Kind::SoftBreak | Kind::HardBreak { .. } => out.push('\n'),
            _ => out.push_str(&plain_text(doc, &doc[*id].children)),
        }
    }
    out
}

/// Texts beside each other become one.
fn merge(doc: &mut Doc, nodes: &mut Vec<Id>) {
    let mut out: Vec<Id> = vec![];
    for id in nodes.drain(..) {
        if let (Some(last), Kind::Text { value, .. }) = (out.last().copied(), &doc[id].kind)
            && doc[last].kind.is_text()
        {
            let (value, end) = (value.clone(), doc[id].span.map(|s| s.end));
            if let Kind::Text { value: before, .. } = &mut doc[last].kind {
                before.push_str(&value);
            }
            if let (Some(span), Some(end)) = (&mut doc[last].span, end) {
                span.end = end;
            }
            continue;
        }
        out.push(id);
        let mut children = std::mem::take(&mut doc[id].children);
        merge(doc, &mut children);
        doc[id].children = children;
    }
    *nodes = out;
}

pub fn parse_inline(text: &str, map: Mapper, doc: &mut Doc) -> Vec<Id> {
    let mut scanner = Scanner {
        text,
        pos: 0,
        nodes: vec![],
        delims: vec![],
        brackets: vec![],
        doc,
        map,
        special: HashSet::new(),
        in_marker: false,
    };
    scanner.run();
    scanner.nodes
}

/// Link definitions at the start of a paragraph, and how much of it they are. They are known
/// before any inline text is read, since a link may come before its definition.
pub fn take_definitions(content: &str, map: &dyn Fn(usize) -> usize, doc: &mut Doc) -> (usize, Vec<Id>) {
    let mut out = vec![];
    let mut consumed = 0;
    while let Ok(Some(found)) = DEFINITION.captures(&content[consumed..]) {
        let label = found.get(1).unwrap().as_str();
        let key = normalize_label(label);
        if key.is_empty() {
            break;
        }
        let url = found.get(2).or(found.get(3)).map_or("", |m| m.as_str());
        let url = links::normalize(&unescape(url));
        let title = found.get(4).map(|t| unescape(&t.as_str()[1..t.as_str().len() - 1]));
        let whole = found.get(0).unwrap().as_str();
        let end = consumed + whole.strip_suffix('\n').unwrap_or(whole).len();
        let kind = Kind::LinkDefinition { label: label.to_owned(), url: url.clone(), title: title.clone() };
        out.push(doc.add(kind, map(consumed), map(end)));
        // The first one counts.
        doc.definitions.entry(key).or_insert((url, title));
        consumed += whole.len();
    }
    (consumed, out)
}

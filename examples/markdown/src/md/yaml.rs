//! As much YAML as a note's metadata needs: what is where in the text, so that a change can replace
//! those bytes and leave comments, quoting and order alone.

use saphyr_parser::{Event, Parser, ScalarStyle};

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub value: Value,
    /// Bytes. A block list or mapping may run on over the blank lines after it.
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Scalar { text: String, style: ScalarStyle },
    List(Vec<Node>),
    Map(Vec<(Node, Node)>),
    Alias,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Typed {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
}

/// `None` for a text that holds nothing.
pub fn parse(source: &str) -> Result<Option<Node>, String> {
    // The parser counts characters.
    let mut bytes: Vec<usize> = source.char_indices().map(|(i, _)| i).collect();
    bytes.push(source.len());
    let at = |index: usize| bytes[index.min(bytes.len() - 1)];

    enum Open {
        List(usize, Vec<Node>),
        Map(usize, Vec<(Node, Node)>, Option<Node>),
    }
    let mut open: Vec<Open> = vec![];
    let mut root = None;
    let mut documents = 0;
    for event in Parser::new_from_str(source) {
        let (event, span) = event.map_err(|e| e.info().to_owned())?;
        let (start, end) = (at(span.start.index()), at(span.end.index()));
        let node = match event {
            Event::Scalar(text, style, ..) => {
                Node { value: Value::Scalar { text: text.into_owned(), style }, start, end }
            }
            Event::Alias(_) => Node { value: Value::Alias, start, end },
            Event::SequenceStart(..) => {
                open.push(Open::List(start, vec![]));
                continue;
            }
            Event::MappingStart(..) => {
                open.push(Open::Map(start, vec![], None));
                continue;
            }
            Event::SequenceEnd | Event::MappingEnd => match open.pop() {
                Some(Open::List(start, items)) => Node { value: Value::List(items), start, end },
                Some(Open::Map(start, pairs, _)) => Node { value: Value::Map(pairs), start, end },
                None => return Err("a list ends that did not begin".into()),
            },
            Event::DocumentStart(_) => {
                documents += 1;
                if documents > 1 {
                    return Err("more than one document".into());
                }
                continue;
            }
            _ => continue,
        };
        match open.last_mut() {
            None => root = Some(node),
            Some(Open::List(_, items)) => items.push(node),
            Some(Open::Map(_, pairs, key)) => match key.take() {
                None => *key = Some(node),
                Some(key) => {
                    // A value that is not written is right after the colon.
                    let mut node = node;
                    if node.start == node.end
                        && let Some(colon) = source[key.end..].find(':')
                    {
                        (node.start, node.end) = (key.end + colon + 1, key.end + colon + 1);
                    }
                    if key.typed() == Some(Typed::Null) {
                        return Err("a key without a name".into());
                    }
                    if key.text().is_some() && pairs.iter().any(|(k, _)| k.text() == key.text()) {
                        return Err(format!("the key {} stands twice", key.text().unwrap_or_default()));
                    }
                    pairs.push((key, node));
                }
            },
        }
    }
    Ok(root.filter(|r| r.start < r.end || !matches!(r.value, Value::Scalar { .. })))
}

impl Node {
    pub fn text(&self) -> Option<&str> {
        match &self.value {
            Value::Scalar { text, .. } => Some(text),
            _ => None,
        }
    }
    pub fn pairs(&self) -> &[(Node, Node)] {
        match &self.value {
            Value::Map(pairs) => pairs,
            _ => &[],
        }
    }
    pub fn get(&self, key: &str) -> Option<&Node> {
        self.pairs().iter().find(|(k, _)| k.text() == Some(key)).map(|(_, v)| v)
    }
    /// What a scalar is: `2` is a number, `"2"` a text.
    pub fn typed(&self) -> Option<Typed> {
        let Value::Scalar { text, style } = &self.value else { return None };
        if *style != ScalarStyle::Plain {
            return Some(Typed::Text(text.clone()));
        }
        Some(match text.as_str() {
            "" | "~" | "null" | "Null" | "NULL" => Typed::Null,
            "true" | "True" | "TRUE" => Typed::Bool(true),
            "false" | "False" | "FALSE" => Typed::Bool(false),
            text => number(text).map_or_else(|| Typed::Text(text.to_owned()), Typed::Number),
        })
    }
}

fn number(text: &str) -> Option<f64> {
    for (prefix, radix) in [("0x", 16), ("0o", 8)] {
        if let Some(digits) = text.strip_prefix(prefix) {
            return u64::from_str_radix(digits, radix).ok().map(|n| n as f64);
        }
    }
    let digits = text.trim_start_matches(['-', '+']);
    match digits {
        ".inf" | ".Inf" | ".INF" => return Some(if text.starts_with('-') { f64::NEG_INFINITY } else { f64::INFINITY }),
        ".nan" | ".NaN" | ".NAN" => return Some(f64::NAN),
        _ => {}
    }
    // What Rust reads and YAML does not are words such as `inf`.
    digits.starts_with(|c: char| c.is_ascii_digit() || c == '.').then(|| text.parse().ok()).flatten()
}

/// A text on one line, quoted only when it would be read as something else without.
pub fn spell(text: &str) -> String {
    let plain = || {
        let node = parse(text).ok()??;
        let same = node.typed()? == Typed::Text(text.to_owned());
        let style = matches!(node.value, Value::Scalar { style: ScalarStyle::Plain, .. });
        // `,` and brackets mean something in `[a, b]`.
        Some(same && style && !text.contains(['\n', ',', '[', ']', '{', '}', '#']) && !text.contains(": "))
    };
    if plain().unwrap_or(false) { text.to_owned() } else { quote(text) }
}

/// In double quotes.
pub fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out + "\""
}

//! The properties at the top of a file, between two `---` lines. They are not markdown: the app
//! shows them as fields, and a changed one replaces only its own bytes.

use saphyr_parser::ScalarStyle;

use super::yaml::{self, Node, Typed, Value, quote, spell};

#[derive(Clone, Debug, PartialEq)]
pub struct Frontmatter {
    /// Where the YAML starts and ends in the file.
    pub yaml_start: usize,
    pub yaml_end: usize,
    /// Where the markdown starts.
    pub end: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Field {
    Text(String),
    Number(String),
    Bool(bool),
    /// Separated by commas.
    List(String),
    /// What one field cannot hold. It is only shown.
    Other(String),
}

pub fn find(text: &str) -> Option<Frontmatter> {
    // Windows tools put a byte order mark first.
    let bom = if text.starts_with('\u{feff}') { 3 } else { 0 };
    text[bom..].strip_prefix("---\n")?;
    let yaml_start = bom + 4;
    let mut at = yaml_start;
    for line in text[yaml_start..].split_inclusive('\n') {
        if matches!(line.trim_end_matches('\n'), "---" | "...") {
            let node = yaml::parse(&text[yaml_start..at]).ok()?;
            let properties = node.is_none_or(|n| matches!(n.value, Value::Map(_)));
            return properties.then_some(Frontmatter { yaml_start, yaml_end: at, end: at + line.len() });
        }
        at += line.len();
    }
    None
}

/// The file with spaces for the properties, so that every place in it stays the same.
pub fn blanked(text: &str) -> String {
    let Some(front) = find(text) else { return text.to_owned() };
    let blank: String = text[..front.end].bytes().map(|b| if b == b'\n' { '\n' } else { ' ' }).collect();
    blank + &text[front.end..]
}

fn show(typed: &Typed) -> String {
    match typed {
        Typed::Null => "null".into(),
        Typed::Bool(b) => b.to_string(),
        Typed::Number(n) => n.to_string(),
        Typed::Text(text) => text.clone(),
    }
}

/// All properties, in the order of the file.
pub fn fields(yaml: &str) -> Vec<(String, Field)> {
    let Ok(Some(root)) = yaml::parse(yaml) else { return vec![] };
    let field = |node: &Node| match &node.value {
        Value::Scalar { text, style } => match node.typed() {
            Some(Typed::Null) | None => Field::Text(String::new()),
            Some(Typed::Bool(b)) => Field::Bool(b),
            Some(n @ Typed::Number(_)) => Field::Number(show(&n)),
            Some(Typed::Text(_)) if is_block(*style) || text.contains('\n') => Field::Other(text.clone()),
            Some(Typed::Text(text)) => Field::Text(text),
        },
        Value::List(items) if items.iter().all(|i| i.text().is_some()) => {
            Field::List(items.iter().filter_map(Node::typed).map(|i| show(&i)).collect::<Vec<_>>().join(", "))
        }
        _ => Field::Other(yaml[node.start..node.end].trim().to_owned()),
    };
    root.pairs().iter().filter_map(|(k, v)| Some((k.text()?.to_owned(), field(v)))).collect()
}

fn is_block(style: ScalarStyle) -> bool {
    matches!(style, ScalarStyle::Literal | ScalarStyle::Folded)
}

/// The YAML with one property set to what was typed into its field: `true` and `false` for a
/// box. Unchanged where that says nothing new, or is not what the property holds.
pub fn set(yaml: &str, key: &str, to: &str) -> String {
    let change = || {
        let root = yaml::parse(yaml).ok()??;
        let node = root.get(key)?;
        let (start, end, text) = match &node.value {
            Value::List(items) => list(yaml, node, items, to)?,
            Value::Scalar { style, .. } if !is_block(*style) => {
                // Nothing after the colon: the value needs a space before it.
                let gap = if node.start == node.end && yaml[..node.start].ends_with(':') { " " } else { "" };
                (node.start, node.end, format!("{gap}{}", scalar(node, *style, to)?))
            }
            _ => return None,
        };
        Some(format!("{}{text}{}", &yaml[..start], &yaml[end..]))
    };
    change().unwrap_or_else(|| yaml.to_owned())
}

/// In the quotes it had.
fn scalar(node: &Node, style: ScalarStyle, to: &str) -> Option<String> {
    match node.typed()? {
        Typed::Bool(b) => (to != b.to_string() && matches!(to, "true" | "false")).then(|| to.to_owned()),
        Typed::Number(n) => {
            let read: f64 = to.trim().parse().ok()?;
            (read.is_finite() && read != n).then(|| to.trim().to_owned())
        }
        Typed::Null => (!to.is_empty()).then(|| spell(to)),
        Typed::Text(text) if text == to => None,
        Typed::Text(_) => Some(match style {
            ScalarStyle::DoubleQuoted => quote(to),
            ScalarStyle::SingleQuoted => format!("'{}'", to.replace('\'', "''")),
            _ => spell(to),
        }),
    }
}

/// In brackets or on lines, as it was.
fn list(yaml: &str, node: &Node, items: &[Node], to: &str) -> Option<(usize, usize, String)> {
    let new: Vec<&str> = to.split(',').map(str::trim).filter(|i| !i.is_empty()).collect();
    let old: Vec<String> = items.iter().map(|i| i.typed().map(|t| show(&t))).collect::<Option<_>>()?;
    if new == old {
        return None;
    }
    let spelled: Vec<String> = new.iter().map(|i| spell(i)).collect();
    if yaml[node.start..].starts_with('[') {
        let text = if new.is_empty() { "[]".into() } else { format!("[ {} ]", spelled.join(", ")) };
        return Some((node.start, node.end, text));
    }
    let start = yaml[..node.start].rfind('\n').map_or(0, |i| i + 1);
    let last = items.last()?.end;
    let end = yaml[last..].find('\n').map_or(yaml.len(), |i| last + i);
    if new.is_empty() {
        return Some((start - 1, end, " []".into()));
    }
    let indent = &yaml[start..node.start];
    Some((start, end, spelled.iter().map(|i| format!("{indent}- {i}")).collect::<Vec<_>>().join("\n")))
}

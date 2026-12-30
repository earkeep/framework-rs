//! The metadata at the end of a file: who suggested what and when, and the replies to notes.
//!
//! ```yaml
//! ---
//! comments:
//!   c1: { by, at, re?, status?, resolved?, body? }
//! suggestions:
//!   s1: { by, at, status?, resolved? }
//! ```
//!
//! `---` is also a rule and the line under a heading. So this is only what follows the last `---`
//! after a blank line, and only if it is a mapping with nothing but these two keys. What starts as
//! one and is broken is reported, and nothing is written over it.

use std::collections::BTreeSet;

use super::{
    splice::Edit,
    yaml::{self, Node, spell},
};

pub const COMMENTS: &str = "comments";
pub const SUGGESTIONS: &str = "suggestions";
pub const ROOTS: [&str; 2] = [COMMENTS, SUGGESTIONS];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Endmatter {
    /// Where its `---` is.
    pub start: usize,
    /// Whether it is in the file yet.
    pub present: bool,
    pub yaml: String,
}

/// The label of [`Endmatter::edit`].
pub const METADATA: &str = "metadata";

#[derive(Clone, Debug, PartialEq)]
pub enum Found {
    None,
    Ok(Endmatter),
    Unreadable { start: usize, reason: String },
}

/// What is known of a suggestion, a note or a reply, as key and value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry(pub Vec<(String, String)>);
impl Entry {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }
}

/// `from` is where the text begins after any front matter, which also ends with a `---`.
pub fn find(text: &str, from: usize) -> Found {
    let mut candidates = vec![];
    let mut at = 0;
    let mut before: Option<&str> = None;
    for line in text.split('\n') {
        if line == "---" && before.is_some_and(|b| b.trim().is_empty()) && at >= from {
            candidates.push(at);
        }
        at += line.len() + 1;
        before = Some(line);
    }
    for start in candidates.into_iter().rev() {
        let yaml = text.get(start + 4..).unwrap_or_default();
        let node = match yaml::parse(yaml) {
            Ok(Some(node)) => node,
            Ok(None) => continue,
            // Text after a rule is seldom YAML. It is broken metadata only if it begins as such.
            Err(reason) => {
                let first = yaml.lines().find(|l| !l.trim().is_empty()).unwrap_or_default();
                let opens = |root: &str| first.strip_prefix(root).is_some_and(|r| r.trim_start().starts_with(':'));
                if ROOTS.iter().any(|r| opens(r)) {
                    return Found::Unreadable { start, reason };
                }
                continue;
            }
        };
        let keys: Vec<&str> = node.pairs().iter().filter_map(|(k, _)| k.text()).collect();
        let (ours, foreign): (Vec<&str>, Vec<&str>) = keys.iter().partition(|k| ROOTS.contains(k));
        if ours.is_empty() {
            continue;
        }
        if !foreign.is_empty() {
            return Found::Unreadable { start, reason: format!("unexpected root key(s): {}", foreign.join(", ")) };
        }
        return Found::Ok(Endmatter { start, present: true, yaml: yaml.to_owned() });
    }
    Found::None
}

fn line_start(text: &str, at: usize) -> usize {
    text[..at].rfind('\n').map_or(0, |i| i + 1)
}

impl Endmatter {
    fn root(&self, root: &str) -> Option<Node> {
        yaml::parse(&self.yaml).ok()??.get(root).cloned()
    }

    /// The ids it has, of notes and replies, of suggestions or of both.
    pub fn ids(&self, only: Option<&str>) -> Vec<String> {
        let roots = ROOTS.iter().filter(|r| only.is_none_or(|o| o == **r)).filter_map(|r| self.root(r));
        roots
            .flat_map(|r| r.pairs().iter().filter_map(|(k, _)| k.text().map(str::to_owned)).collect::<Vec<_>>())
            .collect()
    }

    pub fn get(&self, root: &str, id: &str) -> Option<Entry> {
        let root = self.root(root)?;
        let pairs = root.get(id)?.pairs().iter();
        Some(Entry(pairs.filter_map(|(k, v)| Some((k.text()?.to_owned(), v.text()?.to_owned()))).collect()))
    }

    /// Adds an entry, or replaces it.
    pub fn upsert(&mut self, root: &str, id: &str, values: &[(&str, &str)]) {
        if !self.yaml.is_empty() && !self.yaml.ends_with('\n') {
            self.yaml.push('\n');
        }
        self.spread(root);
        let value = self.root(root);
        let entries = value.as_ref().map_or(&[][..], Node::pairs);
        let indent = entries.first().map_or(2, |(k, _)| k.start - line_start(&self.yaml, k.start));
        let pad = " ".repeat(indent);
        let mut text = format!("{pad}{}:\n", spell(id));
        for (key, value) in values {
            text.push_str(&format!("{pad}  {key}: {}\n", spell(value)));
        }
        let place = match self.lines_of(root, Some(id)) {
            Some(place) => place,
            None if entries.is_empty() => {
                text = format!("{root}:\n{text}");
                self.lines_of(root, None).unwrap_or((self.yaml.len(), self.yaml.len()))
            }
            None => {
                let (_, end) = self.lines_of(root, None).expect("it has entries");
                (end, end)
            }
        };
        self.yaml.replace_range(place.0..place.1, &text);
    }

    /// Takes an entry out, and its root with the last one.
    pub fn remove(&mut self, root: &str, id: &str) {
        self.spread(root);
        let Some(value) = self.root(root) else { return };
        if value.get(id).is_none() {
            return;
        }
        let only = value.pairs().len() == 1;
        if let Some((start, end)) = self.lines_of(root, if only { None } else { Some(id) }) {
            self.yaml.replace_range(start..end, "");
        }
    }

    /// `comments: { c1: … }` on one line has no lines of its own to change, so it gets them.
    fn spread(&mut self, root: &str) {
        let Some(value) = self.root(root).filter(|v| self.yaml[v.start..].starts_with('{')) else { return };
        let Some((start, end)) = self.lines_of(root, None) else { return };
        let mut text = format!("{root}:\n");
        for (key, entry) in value.pairs() {
            text.push_str(&format!("  {}: {}\n", &self.yaml[key.start..key.end], &self.yaml[entry.start..entry.end]));
        }
        self.yaml.replace_range(start..end, if value.pairs().is_empty() { "" } else { &text });
    }

    /// The whole lines of an entry, or of a root: up to the next one, or to the comment over it.
    fn lines_of(&self, root: &str, id: Option<&str>) -> Option<(usize, usize)> {
        let all = yaml::parse(&self.yaml).ok()??;
        let range = |pairs: &[(Node, Node)], key: &str, limit: usize| {
            let at = pairs.iter().position(|(k, _)| k.text() == Some(key))?;
            let start = line_start(&self.yaml, pairs[at].0.start);
            let mut end = pairs.get(at + 1).map_or(limit, |(k, _)| line_start(&self.yaml, k.start));
            while end > start {
                let before = line_start(&self.yaml, end - 1);
                let line = self.yaml[before..end].trim();
                if before <= start || !(line.is_empty() || line.starts_with('#')) {
                    break;
                }
                end = before;
            }
            Some((start, end))
        };
        let (start, end) = range(all.pairs(), root, self.yaml.len())?;
        match id {
            None => Some((start, end)),
            Some(id) => range(all.get(root)?.pairs(), id, end),
        }
    }

    /// The replies to a note, the replies to those, and so on.
    pub fn replies(&self, id: &str) -> BTreeSet<String> {
        let entries: Vec<(String, String)> = self
            .ids(Some(COMMENTS))
            .into_iter()
            .filter_map(|key| Some((key.clone(), self.get(COMMENTS, &key)?.get("re")?.to_owned())))
            .collect();
        let mut out = BTreeSet::new();
        loop {
            let before = out.len();
            for (key, parent) in &entries {
                if key != id && (parent == id || out.contains(parent)) {
                    out.insert(key.clone());
                }
            }
            if out.len() == before {
                return out;
            }
        }
    }

    pub fn serialize(&self) -> String {
        format!("---\n{}", self.yaml)
    }

    /// [`edit`](Self::edit) beside the changes of the words, which may take the newlines at their end.
    pub fn edit_after(&self, text: &str, words: &[Edit]) -> Edit {
        let edit = self.edit(text);
        let end = words.iter().map(|words| words.end).max().unwrap_or(0);
        Edit { start: edit.start.max(end), ..edit }
    }
    /// What to change in the file to write it.
    pub fn edit(&self, text: &str) -> Edit {
        let edit = |start: usize, text_: String| Edit { start, end: text.len(), text: text_, label: METADATA };
        if self.ids(None).is_empty() {
            // An empty block would be read as a rule. It goes, with the blank line before it.
            if !self.present {
                return edit(text.len(), String::new());
            }
            let body = text[..self.start].trim_end_matches('\n');
            return edit(body.len(), if body.is_empty() { "" } else { "\n" }.to_owned());
        }
        if self.present {
            return edit(self.start, self.serialize());
        }
        // Without a blank line before it, it would underline the last line.
        edit(text.trim_end_matches('\n').len(), format!("\n\n{}", self.serialize()))
    }
}

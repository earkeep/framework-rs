//! Giving what was typed its ids and its entries in the metadata.
//!
//! Until then a marker is provisional, so typing something and taking it back leaves nothing
//! behind. Only at this moment is it known which ids are taken, too: someone else may have
//! written to the file since it was read.

use std::collections::{HashMap, HashSet};

use super::{
    edit::commit_marker,
    endmatter::{COMMENTS, Endmatter, ROOTS, SUGGESTIONS},
    node::{Doc, Kind, Mark, ROOT},
};

/// Every id in the text.
pub fn inline_ids(doc: &Doc) -> HashSet<String> {
    doc.walk(ROOT).into_iter().filter_map(|n| doc.kind(n).tag()?.id.clone()).collect()
}

/// One more than the highest, so that no id is used twice: a reply may still name a resolved one.
pub fn next_id(prefix: char, used: &HashSet<String>) -> String {
    let numbers = used.iter().filter_map(|id| id.strip_prefix(prefix)?.parse::<u64>().ok());
    format!("{prefix}{}", numbers.max().unwrap_or(0) + 1)
}

pub fn commit_provisional(doc: &mut Doc, metadata: &mut Endmatter, by: &str, at: &str) {
    let mut used = inline_ids(doc);
    used.extend(metadata.ids(None));
    // What one press did in several blocks is one suggestion.
    let mut groups: HashMap<String, String> = HashMap::new();
    let nodes = doc.walk(ROOT);
    let entry = [("by", by), ("at", at)];
    for node in &nodes {
        let kind = doc.kind(*node);
        let (root, prefix, anchor) = match kind {
            Kind::Comment { anchor, .. } => (COMMENTS, 'c', *anchor),
            Kind::Critic { mark: Mark::Ins | Mark::Del, .. } | Kind::Substitution { .. } => (SUGGESTIONS, 's', None),
            _ => continue,
        };
        let Some(tag) = kind.tag().filter(|t| t.provisional).cloned() else { continue };
        let shared = tag.group.as_ref().and_then(|g| groups.get(g)).cloned();
        let id = shared.clone().unwrap_or_else(|| next_id(prefix, &used));
        used.insert(id.clone());
        commit_marker(doc, *node, &id);
        if let Some(tag) = anchor.and_then(|a| doc[a].kind.tag_mut()) {
            tag.provisional = false;
        }
        if shared.is_none() {
            metadata.upsert(root, &id, &entry);
        }
        if let Some(group) = tag.group {
            groups.insert(group, id);
        }
    }
    // The highlights of a note in several blocks come before the note, and have its id.
    for node in nodes {
        let Kind::Critic { mark: Mark::Highlight, tag } = doc.kind(node) else { continue };
        if let Some(id) = tag.group.as_ref().filter(|_| tag.provisional).and_then(|g| groups.get(g)).cloned() {
            commit_marker(doc, node, &id);
        }
    }
}

/// Drops the entries of markers that went. Only of those that were there when the file was read
/// (`watched`): whoever else writes to it may add an entry a moment before its marker. A reply has
/// no marker, and goes with the note it answers. Returns whether anything went.
pub fn prune(doc: &Doc, metadata: &mut Endmatter, watched: &HashSet<String>) -> bool {
    let live = inline_ids(doc);
    let mut removed = false;
    for root in ROOTS {
        for id in metadata.ids(Some(root)) {
            let reply = metadata.get(root, &id).is_some_and(|e| e.get("re").is_some());
            if live.contains(&id) || !watched.contains(&id) || reply {
                continue;
            }
            for answer in metadata.replies(&id) {
                metadata.remove(COMMENTS, &answer);
            }
            metadata.remove(root, &id);
            removed = true;
        }
    }
    removed
}

pub fn has_provisional(doc: &Doc) -> bool {
    let waits = |kind: &Kind| !kind.is_mark(Mark::Highlight) && kind.tag().is_some_and(|t| t.provisional);
    doc.walk(ROOT).into_iter().any(|n| waits(doc.kind(n)))
}

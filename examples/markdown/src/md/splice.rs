//! Changing a file by replacing ranges of it, so that every other byte stays.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub start: usize,
    pub end: usize,
    pub text: String,
    /// Names it when something is wrong.
    pub label: &'static str,
}

/// The one edit that makes `to` out of `from`: what they share at each end is left out.
pub fn diff(from: &str, to: &str, label: &'static str) -> Edit {
    let start = from.char_indices().zip(to.chars()).find(|((_, a), b)| a != b).map(|((i, _), _)| i);
    let start = start.unwrap_or(from.len().min(to.len()));
    let (rest_from, rest_to) = (&from[start..], &to[start..]);
    let tail: usize =
        rest_from.chars().rev().zip(rest_to.chars().rev()).take_while(|(a, b)| a == b).map(|(a, _)| a.len_utf8()).sum();
    Edit { start, end: from.len() - tail, text: to[start..to.len() - tail].to_owned(), label }
}

/// Applies them all. Edits that overlap are a mistake of the caller, and picking one of them
/// would write what nobody asked for.
pub fn apply(source: &str, edits: &[Edit]) -> Result<String, String> {
    // Of two at one place an insertion goes first, and insertions keep their order.
    let mut ordered: Vec<(usize, &Edit)> = edits.iter().enumerate().collect();
    ordered.sort_by_key(|(i, e)| (e.start, e.end - e.start.min(e.end), *i));
    let mut out = String::with_capacity(source.len());
    let mut at = 0;
    let mut before: Option<&Edit> = None;
    for (_, edit) in ordered {
        if edit.start > edit.end || edit.end > source.len() {
            return Err(format!(
                "edit out of range: {} {}..{} in {} bytes",
                edit.label,
                edit.start,
                edit.end,
                source.len()
            ));
        }
        if edit.start < at {
            let before = before.expect("something moved `at`");
            return Err(format!(
                "overlapping edits: {} {}..{} and {} {}..{}",
                before.label, before.start, before.end, edit.label, edit.start, edit.end
            ));
        }
        out.push_str(&source[at..edit.start]);
        out.push_str(&edit.text);
        at = edit.end;
        before = Some(edit);
    }
    out.push_str(&source[at..]);
    Ok(out)
}

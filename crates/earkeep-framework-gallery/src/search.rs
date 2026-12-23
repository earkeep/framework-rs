//! The search over every story of the gallery.

/// One story, as the search knows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// The title of its canvas.
    pub title: String,
    pub name: &'static str,
    /// What the canvas calls it, a variant being `Default ↳ v2`.
    pub label: String,
    pub row: Option<&'static str>,
}

impl Entry {
    /// Where it is: `Components · Todo · States`.
    pub fn place(&self) -> String {
        let (group, label) = parts(&self.title);
        [Some(group), Some(label), self.row].into_iter().flatten().collect::<Vec<_>>().join(" · ")
    }
}

/// `Components/Todo list` is `Todo list` in `Components`.
pub fn parts(title: &str) -> (&str, &str) {
    title.split_once('/').unwrap_or(("Other", title))
}

/// Those that hold every word of `query`, in the title, the row or the name. First the ones with a
/// word in their name that starts with the first word, then those that have it anywhere in there.
pub fn matching(entries: &[Entry], query: &str) -> Vec<Entry> {
    let query = query.to_lowercase();
    let words: Vec<_> = query.split_whitespace().collect();
    let holds = |e: &&Entry| {
        let all = format!("{} {} {} {}", e.title, e.row.unwrap_or(""), e.label, e.name).to_lowercase();
        words.iter().all(|w| all.contains(w))
    };
    let rank = |e: &&Entry| {
        let (first, name) = (words.first().copied().unwrap_or(""), e.label.to_lowercase());
        if name.split_whitespace().any(|w| w.starts_with(first)) { 0 } else { 2 - usize::from(name.contains(first)) }
    };
    let mut found: Vec<_> = entries.iter().filter(holds).collect();
    found.sort_by_key(rank);
    found.into_iter().take(100).cloned().collect()
}

/// After `story_search.test.ts`.
#[cfg(test)]
mod tests {
    use super::*;

    fn entry(title: &str, label: &str, row: Option<&'static str>) -> Entry {
        Entry { title: title.into(), name: "a_story", label: label.into(), row }
    }
    fn found(query: &str) -> Vec<String> {
        let all = [
            entry("Screens/Settings", "General", Some("Sections")),
            entry("Screens/Settings", "Agents empty", Some("Sections")),
            entry("Components/Button", "Primary", None),
            entry("Screens/Empty", "Settings long", None),
        ];
        matching(&all, query).into_iter().map(|e| e.label).collect()
    }

    #[test]
    fn needs_every_word_wherever_it_is() {
        assert_eq!(found("  ").len(), 4);
        assert_eq!(found("settings sections"), ["General", "Agents empty"]);
        assert_eq!(found("SCREENS general"), ["General"]);
        assert!(found("settings nothing").is_empty());
    }

    #[test]
    fn names_come_before_titles() {
        assert_eq!(found("settings"), ["Settings long", "General", "Agents empty"]);
        assert_eq!(found("empty"), ["Agents empty", "Settings long"]);
    }

    #[test]
    fn says_where_it_is() {
        assert_eq!(entry("Screens/Settings", "x", Some("Sections")).place(), "Screens · Settings · Sections");
        assert_eq!(entry("App", "x", None).place(), "Other · App");
    }
}

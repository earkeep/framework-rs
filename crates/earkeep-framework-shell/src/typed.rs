//! What the text field of a phone holds, in the units of the page: iOS and Android count in UTF-16, and the page in
//! characters.

use earkeep_framework_tree::AroundCaret;
use unicode_segmentation::UnicodeSegmentation;

/// A stretch of UTF-16, as `NSRange`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stretch {
    pub start: usize,
    pub length: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Typed {
    /// Without what is still being composed.
    pub text: String,
    /// The start and the end of the selection, in characters.
    pub caret: (usize, usize),
    /// What is being composed, as Chinese and Japanese are, and where the caret is in it, in bytes.
    pub composed: Option<(String, usize)>,
}

fn byte_at(text: &str, utf16: usize) -> usize {
    let mut passed = 0;
    for (at, c) in text.char_indices() {
        if passed >= utf16 {
            return at;
        }
        passed += c.len_utf16();
    }
    text.len()
}
/// How many characters a length in UTF-16 is.
pub fn chars_at(text: &str, utf16: usize) -> usize {
    text[..byte_at(text, utf16)].chars().count()
}
/// How far into UTF-16 a character is.
pub fn utf16_at(text: &str, chars: usize) -> usize {
    text.chars().take(chars).map(char::len_utf16).sum()
}

impl Typed {
    /// `marked` is the text that is being composed.
    pub fn new(text: &str, selected: Stretch, marked: Option<Stretch>) -> Self {
        let Some(marked) = marked.filter(|m| m.length > 0) else {
            let caret = [selected.start, selected.start + selected.length].map(|at| chars_at(text, at));
            return Self { text: text.into(), caret: caret.into(), composed: None };
        };
        let (start, end) = (byte_at(text, marked.start), byte_at(text, marked.start + marked.length));
        let composed = &text[start..end];
        let caret = byte_at(composed, (selected.start + selected.length).saturating_sub(marked.start));
        let at = text[..start].chars().count();
        Self {
            text: format!("{}{}", &text[..start], &text[end..]),
            caret: (at, at),
            composed: Some((composed.into(), caret)),
        }
    }

    /// For what is no input and only hears of what is written: how many characters before the caret go since `before`,
    /// how many after it, and what comes instead. Both texts end in `after`, the rest of the word that the caret is in,
    /// unless all of that word is now another.
    pub fn since(&self, before: &str, after: &str) -> (usize, usize, String) {
        let old = before.strip_suffix(after).unwrap_or(before);
        let (new, gone_after) = match self.text.strip_suffix(after) {
            Some(new) => (new, 0),
            None => (&*self.text, after.chars().count()),
        };
        // Not a part of an emoji or an accent: the page takes away letters as people see them.
        let pairs = old.graphemes(true).zip(new.graphemes(true));
        let same = pairs.take_while(|(a, b)| a == b).map(|(a, _)| a.len()).sum::<usize>();
        (old[same..].chars().count(), gone_after, new[same..].to_owned())
    }

    /// Whether this is what the page has around its caret, or the end of that. It is more once much was written, since
    /// the page tells only the last words.
    pub fn is_in_step(&self, around: &AroundCaret) -> bool {
        let AroundCaret { before, is_cut, after, .. } = around;
        let Some(own) = self.text.strip_suffix(&**after) else { return false };
        let at = own.chars().count();
        let is_end = before.ends_with(own) && (before.is_empty() || !own.is_empty());
        self.caret == (at, at) && (is_end || *is_cut && own.ends_with(&**before))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(start: usize, length: usize) -> Stretch {
        Stretch { start, length }
    }

    #[test]
    fn a_selection_is_counted_in_characters() {
        // The emoji takes two in UTF-16, and one character.
        let typed = Typed::new("a😀čb", at(3, 1), None);
        assert_eq!((typed.caret, typed.composed), ((2, 3), None));
        assert_eq!([0, 1, 2, 3, 9].map(|n| utf16_at("a😀čb", n)), [0, 1, 3, 4, 5]);
        assert_eq!(Typed::new("a", at(7, 0), None).caret, (1, 1), "past the end is the end");
    }

    #[test]
    fn what_is_composed_is_told_apart() {
        let typed = Typed::new("😀にほb", at(4, 0), Some(at(2, 2)));
        assert_eq!((&*typed.text, typed.caret), ("😀b", (1, 1)));
        assert_eq!(typed.composed, Some(("にほ".into(), "にほ".len())));
        assert_eq!(Typed::new("ab", at(1, 0), Some(at(1, 0))).composed, None);
    }

    #[test]
    fn a_correction_is_a_few_characters_back() {
        let typed = Typed { text: "say the ".into(), ..Typed::default() };
        assert_eq!(typed.since("say teh", ""), (2, 0, "he ".into()));
        assert_eq!(typed.since("say the", ""), (0, 0, " ".into()));
        assert_eq!(typed.since("say the  ", ""), (1, 0, String::new()));
    }

    #[test]
    fn an_emoji_changes_as_a_whole() {
        let typed = |text: &str| Typed { text: text.into(), ..Typed::default() };
        assert_eq!(typed("c").since("c👍🏽", ""), (2, 0, String::new()));
        assert_eq!(typed("c👍🏾").since("c👍🏽", ""), (2, 0, "👍🏾".into()));
        assert_eq!(typed("ce").since("ce\u{301}", ""), (2, 0, "e".into()));
        assert_eq!(typed("c🇨🇿").since("c", ""), (0, 0, "🇨🇿".into()));
    }

    #[test]
    fn the_rest_of_a_word_stays_unless_it_is_corrected() {
        let typed = |text: &str| Typed { text: text.into(), ..Typed::default() };
        assert_eq!(typed("a phxone").since("a phone", "one"), (0, 0, "x".into()));
        assert_eq!(typed("a pone").since("a phone", "one"), (1, 0, String::new()));
        assert_eq!(typed("a photo").since("a phone", "one"), (0, 3, "oto".into()));
    }

    #[test]
    fn the_field_is_in_step_with_the_words_before_the_caret() {
        let typed = |text: &str, at: usize| Typed { text: text.into(), caret: (at, at), composed: None };
        let around = |before: &str, after: &str| AroundCaret {
            before: before.into(),
            after: after.into(),
            ..AroundCaret::default()
        };
        assert!(typed("the phone", 9).is_in_step(&around("Pair the phone", "")));
        assert!(typed("a phone", 4).is_in_step(&around("a ph", "one")));
        assert!(typed("", 0).is_in_step(&around("", "")));
        // A caret elsewhere, words that are other ones now, and none where the page has some.
        assert!(!typed("the phone", 3).is_in_step(&around("Pair the phone", "")));
        assert!(!typed("teh", 3).is_in_step(&around("Pair the phone", "")));
        assert!(!typed("", 0).is_in_step(&around("Pair the phone", "")));
        assert!(!typed("a phone", 7).is_in_step(&around("a ph", "one")));
        // Much was written, and the page tells only the end of it.
        assert!(!typed("Pair the phone", 14).is_in_step(&around(" phone", "")));
        assert!(typed("Pair the phone", 14).is_in_step(&AroundCaret { is_cut: true, ..around(" phone", "") }));
    }
}

//! What the text field of a phone holds, in the units of the page: iOS and Android count in UTF-16, and the page in
//! characters.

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
    /// and what comes instead.
    pub fn since(&self, before: &str) -> (usize, String) {
        let same = before.chars().zip(self.text.chars()).take_while(|(a, b)| a == b).count();
        (before.chars().count() - same, self.text.chars().skip(same).collect())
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
        assert_eq!(typed.since("say teh"), (2, "he ".into()));
        assert_eq!(typed.since("say the"), (0, " ".into()));
        assert_eq!(typed.since("say the  "), (1, String::new()));
    }
}

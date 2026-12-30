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

/// What the keyboard does at the caret of what is no input: so many characters before and after it go, others come, or
/// the caret goes so many letters on, or back if it is negative.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Edit {
    pub before: usize,
    pub after: usize,
    pub new: String,
    pub steps: isize,
}

#[cfg(any(target_os = "android", test))]
impl Edit {
    /// What of it is right where the page has its caret among other words than `last`. A letter is one anywhere, and so is
    /// Backspace. What takes words away is only for the same words, such as the space that a point comes before.
    pub fn at(self, last: &Typed, around: &AroundCaret) -> Self {
        let (before, after) = last.text.split_at(byte_of(&last.text, last.caret.1));
        let gone = &before[byte_of(before, before.chars().count().saturating_sub(self.before))..];
        let gone_after = &after[..byte_of(after, self.after)];
        if self.steps == 0 && around.before.ends_with(gone) && around.after.starts_with(gone_after) {
            self
        } else if self.after == 0 && self.new.is_empty() && self.before > 0 {
            Self { before: 1, ..Self::default() }
        } else {
            Self::default()
        }
    }
}

fn byte_of(text: &str, chars: usize) -> usize {
    text.char_indices().nth(chars).map_or(text.len(), |(at, _)| at)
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

    /// What is around the caret of what is no input.
    pub fn around(before: &str, after: &str) -> Self {
        let at = before.chars().count();
        Self { text: format!("{before}{after}"), caret: (at, at), composed: None }
    }
    /// With what is being composed as a part of the text.
    pub fn whole(self) -> Self {
        let Some((composed, caret)) = self.composed else { return self };
        let (at, start) = (self.caret.0, byte_of(&self.text, self.caret.0));
        let caret = at + composed[..caret].chars().count();
        Self {
            text: format!("{}{composed}{}", &self.text[..start], &self.text[start..]),
            caret: (caret, caret),
            composed: None,
        }
    }
    /// For what is no input: what to do at its caret, which is where that of `last` was, to have this text.
    pub fn edit_of(&self, last: &Self) -> Edit {
        let at = byte_of(&last.text, last.caret.1);
        let letters = |text: &str| text.graphemes(true).count();
        if self.text == last.text {
            let to = byte_of(&last.text, self.caret.1);
            let steps = letters(&last.text[at.min(to)..at.max(to)]) as isize;
            return Edit { steps: if to < at { -steps } else { steps }, ..Edit::default() };
        }
        // Not a part of an emoji or an accent: the page takes away letters as people see them.
        let same = |a: &mut dyn Iterator<Item = &str>, b: &mut dyn Iterator<Item = &str>, most: usize| {
            let mut length = 0;
            for (a, b) in a.zip(b) {
                if a != b || length + a.len() > most {
                    break;
                }
                length += a.len();
            }
            length
        };
        let (old_before, old_after) = last.text.split_at(at);
        let start = same(&mut old_before.graphemes(true), &mut self.text.graphemes(true), at);
        let new = &self.text[start..];
        let end = same(&mut old_after.graphemes(true).rev(), &mut new.graphemes(true).rev(), old_after.len());
        Edit {
            before: old_before[start..].chars().count(),
            after: old_after[..old_after.len() - end].chars().count(),
            new: new[..new.len() - end].to_owned(),
            steps: 0,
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
        self.ends_as(own, before, *is_cut)
    }
    /// The same, but for the rest of the word after the caret, which grows and goes as spaces are typed before it. The
    /// keyboard would start anew for that, and lose letters that come fast.
    #[cfg(any(target_os = "android", test))]
    pub fn is_near(&self, around: &AroundCaret) -> bool {
        let (own, rest) = self.text.split_at(byte_of(&self.text, self.caret.1));
        let after = &*around.after;
        (rest.starts_with(after) || after.starts_with(rest)) && self.ends_as(own, &around.before, around.is_cut)
    }
    fn ends_as(&self, own: &str, before: &str, is_cut: bool) -> bool {
        let at = own.chars().count();
        let is_end = before.ends_with(own) && (before.is_empty() || !own.is_empty());
        self.caret == (at, at) && (is_end || is_cut && own.ends_with(before))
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
    fn what_a_keyboard_changes_around_the_caret_is_done_at_it() {
        let edit = |before: usize, after: usize, new: &str| Edit { before, after, new: new.into(), steps: 0 };
        let changed =
            |last: (&str, &str), now: (&str, &str)| Typed::around(now.0, now.1).edit_of(&Typed::around(last.0, last.1));
        assert_eq!(changed(("the phone", ""), ("the phones", "")), edit(0, 0, "s"));
        assert_eq!(changed(("say teh", ""), ("say the ", "")), edit(2, 0, "he "));
        assert_eq!(changed(("c👍🏽", ""), ("c", "")), edit(2, 0, ""));
        assert_eq!(changed(("aa", ""), ("a", "")), edit(1, 0, ""));
        // In a word: a letter, one less, the same letter again, and all of it another word.
        assert_eq!(changed(("ph", "one"), ("phx", "one")), edit(0, 0, "x"));
        assert_eq!(changed(("ph", "one"), ("p", "one")), edit(1, 0, ""));
        assert_eq!(changed(("al", "l"), ("all", "l")), edit(0, 0, "l"));
        assert_eq!(changed(("ph", "one"), ("photo", "")), edit(0, 3, "oto"));
        assert_eq!(changed(("ph", "one"), ("ph", "ne")), edit(0, 1, ""));
        // Only the caret goes elsewhere.
        assert_eq!(changed(("a👍🏽b", "c"), ("a", "👍🏽bc")), Edit { steps: -2, ..Edit::default() });
        assert_eq!(changed(("a", "bc"), ("ab", "c")), Edit { steps: 1, ..Edit::default() });
    }

    #[test]
    fn the_rest_of_a_word_does_not_start_the_keyboard_anew() {
        let page = |before: &str, after: &str| AroundCaret {
            before: before.into(),
            after: after.into(),
            ..AroundCaret::default()
        };
        // A space typed in "phone", and one taken away before it.
        assert!(Typed::around("Pair ph ", "one").is_near(&page("Pair ph ", "")));
        assert!(Typed::around("Pair", "").is_near(&page("Pair", "phone")));
        assert!(!Typed::around("Pair ph ", "one").is_in_step(&page("Pair ph ", "")));
        // Elsewhere, or with a selection, it does.
        assert!(!Typed::around("Pair ", "one").is_near(&page("Pair ", "two")));
        assert!(!Typed::around("Pair ", "").is_near(&page("Top ", "")));
        assert!(!Typed { caret: (0, 4), ..Typed::around("Pair", "") }.is_near(&page("Pair", "")));
    }

    #[test]
    fn a_correction_is_only_for_the_words_it_is_about() {
        let edit = |before: usize, new: &str, steps: isize| Edit { before, after: 0, new: new.into(), steps };
        let (last, around) = (Typed::around("say teh ", ""), |before: &str| AroundCaret {
            before: before.into(),
            ..AroundCaret::default()
        });
        let at = |edit: Edit, before: &str| edit.at(&last, &around(before));
        assert_eq!(at(edit(3, "he ", 0), "The qui"), Edit::default());
        assert_eq!(at(edit(0, "x", 0), "The qui"), edit(0, "x", 0));
        assert_eq!(at(edit(5, "", 0), "The qui"), edit(1, "", 0));
        assert_eq!(at(edit(0, "", -2), "The qui"), Edit::default());
        // Two spaces make a point, also where the first of them has just come.
        assert_eq!(at(edit(1, ". ", 0), "The qui "), edit(1, ". ", 0));
        assert_eq!(at(edit(1, ". ", 0), "The qui"), Edit::default());
        // The rest of a word goes only where it is.
        let rest = Edit { after: 3, ..edit(0, "oto", 0) };
        assert_eq!(rest.clone().at(&Typed::around("ph", "one"), &around("The qui")), Edit::default());
        let other = AroundCaret { after: "one".into(), ..around("a ph") };
        assert_eq!(rest.clone().at(&Typed::around("ph", "one"), &other), rest);
    }

    #[test]
    fn what_is_composed_is_a_part_of_the_whole() {
        let typed = Typed { text: "say b".into(), caret: (4, 4), composed: Some(("čau ".into(), "ča".len())) };
        assert_eq!(typed.whole(), Typed { text: "say čau b".into(), caret: (6, 6), composed: None });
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

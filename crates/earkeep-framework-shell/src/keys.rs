use earkeep_framework_style::Cursor;
use earkeep_framework_tree::{KeyPress, Modifiers};
use global_hotkey::hotkey::{Code, HotKey, Modifiers as HotkeyModifiers};
use winit::{
    event::KeyEvent,
    keyboard::{Key, NamedKey},
    window::CursorIcon,
};

/// Named as the DOM names keys, which is also what winit calls them.
pub fn press(event: &KeyEvent, modifiers: Modifiers) -> KeyPress {
    let logical = plain(event, modifiers).unwrap_or_else(|| event.logical_key.clone());
    let key = match &logical {
        Key::Named(NamedKey::Space) => " ".to_owned(),
        Key::Named(NamedKey::Super) => "Meta".to_owned(),
        Key::Named(named) => format!("{named:?}"),
        Key::Character(text) => typed(text).to_owned(),
        Key::Dead(_) => "Dead".to_owned(),
        Key::Unidentified(_) => "Unidentified".to_owned(),
    };
    KeyPress { key: key.into(), text: event.text.as_ref().map(|t| t.as_str().into()), modifiers, repeat: event.repeat }
}

/// winit takes these for letters on Android, since the keys there have a character.
fn typed(text: &str) -> &str {
    match text {
        "\n" | "\r" => "Enter",
        "\t" => "Tab",
        text => text,
    }
}

/// The button or the gesture that goes back.
#[cfg(target_os = "android")]
pub fn is_back(event: &KeyEvent) -> bool {
    event.logical_key == Key::Named(NamedKey::BrowserBack)
}

/// With Option a Mac key is another letter: `µ` for `m`. In a shortcut it means the letter on it.
#[cfg(target_os = "macos")]
fn plain(event: &KeyEvent, modifiers: Modifiers) -> Option<Key> {
    use winit::platform::modifier_supplement::KeyEventExtModifierSupplement;
    (modifiers.alt && modifiers.meta).then(|| event.key_without_modifiers())
}
#[cfg(not(target_os = "macos"))]
fn plain(_: &KeyEvent, _: Modifiers) -> Option<Key> {
    None
}

/// For what the system listens to itself: where the key is, and what is held with it.
pub fn code(press: &KeyPress) -> Result<(HotkeyModifiers, Code), String> {
    let name = if &*press.key == " " { "Space" } else { &press.key };
    let key: HotKey = name.parse().map_err(|_| format!("there is no key `{name}`"))?;
    let Modifiers { shift, ctrl, alt, meta } = press.modifiers;
    let mut held = HotkeyModifiers::empty();
    held.set(HotkeyModifiers::SHIFT, shift);
    held.set(HotkeyModifiers::CONTROL, ctrl);
    held.set(HotkeyModifiers::ALT, alt);
    held.set(HotkeyModifiers::META, meta);
    Ok((held, key.key))
}

pub fn cursor(cursor: Cursor) -> CursorIcon {
    match cursor {
        Cursor::Auto | Cursor::Default => CursorIcon::Default,
        Cursor::Pointer => CursorIcon::Pointer,
        Cursor::Text => CursorIcon::Text,
        other => icon(other),
    }
}

/// The rest share their CSS names.
fn icon(cursor: Cursor) -> CursorIcon {
    let name: String = format!("{cursor:?}")
        .chars()
        .enumerate()
        .flat_map(|(i, c)| (i > 0 && c.is_uppercase()).then_some('-').into_iter().chain(c.to_lowercase()))
        .collect();
    name.parse().unwrap_or(CursorIcon::Default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_with_a_character_that_is_not_seen_keeps_its_name() {
        assert_eq!(["\n", "\r", "\t", " ", "a", "ř"].map(typed), ["Enter", "Enter", "Tab", " ", "a", "ř"]);
    }
}

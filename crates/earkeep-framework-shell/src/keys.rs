use earkeep_framework_style::Cursor;
use earkeep_framework_tree::{KeyPress, Modifiers};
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
        Key::Character(text) => text.to_string(),
        Key::Dead(_) => "Dead".to_owned(),
        Key::Unidentified(_) => "Unidentified".to_owned(),
    };
    KeyPress { key: key.into(), text: event.text.as_ref().map(|t| t.as_str().into()), modifiers, repeat: event.repeat }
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

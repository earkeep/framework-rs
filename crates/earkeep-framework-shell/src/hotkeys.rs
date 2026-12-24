//! Keys that work while another app is in front.

use std::{collections::HashSet, rc::Rc};

use earkeep_framework_tree::KeyPress;
use global_hotkey::{Error, GlobalHotKeyManager, hotkey::HotKey};

use crate::keys;

/// Keys that work while another app is in front, for [`App::hotkeys`](crate::App::hotkeys).
#[derive(Clone)]
pub struct Hotkey {
    keys: String,
    action: Rc<dyn Fn()>,
    failed: Option<Rc<dyn Fn(&str)>>,
}
impl Hotkey {
    /// `cmd+shift+k`, `ctrl+alt+Space`, `F9`: named as in a `shortcut` of the page, and `cmd` is Ctrl where there is no
    /// Cmd. Letters are where they are on an American keyboard. Keys that one types with need `cmd`, `ctrl` or `alt`.
    pub fn new(keys: impl Into<String>, action: impl Fn() + 'static) -> Self {
        Self { keys: keys.into(), action: Rc::new(action), failed: None }
    }
    /// When the keys cannot be had, because another app has them or because there are none of that name. Without this
    /// it is written to the terminal.
    pub fn on_failed(mut self, tell: impl Fn(&str) + 'static) -> Self {
        self.failed = Some(Rc::new(tell));
        self
    }

    fn native(&self) -> Result<HotKey, String> {
        let press = KeyPress::parse(&self.keys)?;
        let (modifiers, code) = keys::code(&press)?;
        let m = press.modifiers;
        if types(&press.key) && !(m.ctrl || m.alt || m.meta) {
            return Err("without cmd, ctrl or alt no other app could be typed in".into());
        }
        Ok(HotKey::new(Some(modifiers), code))
    }
    fn tell(&self, error: &str) {
        let error = format!("`{}` does not work in other apps: {error}", self.keys);
        match &self.failed {
            Some(tell) => tell(&error),
            None => eprintln!("{error}"),
        }
    }
}

/// Whether the key is needed to write and to move in what is written.
fn types(key: &str) -> bool {
    const NAMED: [&str; 10] =
        ["enter", "tab", "backspace", "delete", "escape", "space", "home", "end", "pageup", "pagedown"];
    let key = key.to_lowercase();
    key.chars().count() == 1 || key.starts_with("arrow") || NAMED.contains(&key.as_str())
}

/// Where keys are asked for: the system, or a test.
pub trait Keys {
    fn take(&self, key: HotKey) -> Result<(), String>;
    fn give_back(&self, key: HotKey);
}
impl Keys for GlobalHotKeyManager {
    fn take(&self, key: HotKey) -> Result<(), String> {
        self.register(key).map_err(|error| match error {
            Error::AlreadyRegistered(_) => "another app has these keys".into(),
            other => other.to_string(),
        })
    }
    fn give_back(&self, key: HotKey) {
        // It fails only for keys that are not taken.
        drop(self.unregister(key));
    }
}

/// The keys that the app has, and those that it could not get.
pub struct Held<K> {
    system: K,
    held: Vec<(HotKey, Hotkey)>,
    /// They are not asked for again until they were left out once.
    failed: HashSet<String>,
}
impl<K: Keys> Held<K> {
    pub fn new(system: K) -> Self {
        Self { system, held: Vec::new(), failed: HashSet::new() }
    }

    pub fn follow(&mut self, wanted: Vec<Hotkey>) {
        self.failed.retain(|keys| wanted.iter().any(|w| w.keys == *keys));
        let natives: Vec<_> = wanted.iter().map(Hotkey::native).collect();
        let before = std::mem::take(&mut self.held);
        // First all that goes, so that keys can change hands.
        let (mut kept, gone): (Vec<_>, Vec<_>) =
            before.into_iter().map(|(key, _)| key).partition(|key| natives.contains(&Ok(*key)));
        gone.into_iter().for_each(|key| self.system.give_back(key));
        for (hotkey, native) in wanted.into_iter().zip(natives) {
            let taken = native.and_then(|key| {
                if self.held.iter().any(|(held, _)| *held == key) {
                    return Err("this app has them twice".into());
                }
                match kept.iter().position(|k| *k == key) {
                    Some(at) => drop(kept.swap_remove(at)),
                    None if self.failed.contains(&hotkey.keys) => return Ok(None),
                    None => self.system.take(key)?,
                }
                Ok(Some(key))
            });
            match taken {
                Ok(Some(key)) => self.held.push((key, hotkey)),
                Ok(None) => {}
                Err(error) => {
                    if self.failed.insert(hotkey.keys.clone()) {
                        hotkey.tell(&error);
                    }
                }
            }
        }
    }

    pub fn pressed(&self, id: u32) -> Option<Rc<dyn Fn()>> {
        self.held.iter().find(|(key, _)| key.id() == id).map(|(_, hotkey)| hotkey.action.clone())
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    /// Another app has F9.
    #[derive(Default)]
    struct Fake(Rc<RefCell<Vec<String>>>);
    impl Keys for Fake {
        fn take(&self, key: HotKey) -> Result<(), String> {
            self.0.borrow_mut().push(format!("take {key}"));
            if key.to_string() == "F9" { Err("another app has these keys".into()) } else { Ok(()) }
        }
        fn give_back(&self, key: HotKey) {
            self.0.borrow_mut().push(format!("give back {key}"));
        }
    }

    #[test]
    fn keys_are_taken_once_and_given_back() {
        let log = Rc::default();
        let mut held = Held::new(Fake(Rc::clone(&log)));
        let said = Rc::new(RefCell::new(Vec::<String>::new()));
        let told = said.clone();
        let on = |keys: &str| {
            let told = told.clone();
            Hotkey::new(keys, || {}).on_failed(move |e| told.borrow_mut().push(e.into()))
        };
        held.follow(vec![on("ctrl+alt+k"), on("F9")]);
        held.follow(vec![on("ctrl+alt+k"), on("F9")]);
        assert_eq!(log.take(), ["take control+alt+KeyK", "take F9"]);
        assert_eq!(said.take(), ["`F9` does not work in other apps: another app has these keys"]);

        held.follow(vec![on("F8"), on("F8")]);
        assert_eq!(log.take(), ["give back control+alt+KeyK", "take F8"]);
        assert_eq!(said.take(), ["`F8` does not work in other apps: this app has them twice"]);

        held.follow(vec![on("F9")]);
        assert_eq!(log.take(), ["give back F8", "take F9"], "asked again, as it was left out once");
    }

    #[test]
    fn the_newest_action_runs() {
        let mut held = Held::new(Fake::default());
        let ran = Rc::new(RefCell::new(Vec::new()));
        let to = |n: i32| {
            let ran = ran.clone();
            Hotkey::new("ctrl+Space", move || ran.borrow_mut().push(n))
        };
        held.follow(vec![to(1)]);
        held.follow(vec![to(2)]);
        let id = to(0).native().expect("valid").id();
        held.pressed(id).expect("held")();
        assert!(held.pressed(id + 1).is_none());
        assert_eq!(ran.take(), [2]);
    }

    #[test]
    fn keys_for_typing_need_a_modifier() {
        let is_valid = |keys: &str| Hotkey::new(keys, || {}).native().is_ok();
        for keys in ["cmd+shift+k", "alt+Space", "F9", "shift+F9", "ctrl+ArrowUp", "cmd+,"] {
            assert!(is_valid(keys), "{keys}");
        }
        for keys in ["k", "shift+k", "Space", "Enter", "shift+ArrowUp", "cmd+Nothing", "hyper+k", "cmd+", ""] {
            assert!(!is_valid(keys), "{keys}");
        }
    }
}

//! Menus that the system draws: of the tray, and at the top of the screen on macOS.

use std::rc::Rc;

use earkeep_framework_reactive::Value;
use earkeep_framework_tree::KeyPress;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use tray_icon::menu::{
    CheckMenuItem, IsMenuItem, Menu, MenuId, MenuItem, PredefinedMenuItem as Predefined, Submenu,
    accelerator::Accelerator,
};

use crate::keys;

/// A line of a menu that the system draws, in a [`Tray`](crate::Tray) or a [`MainMenu`](crate::MainMenu).
#[derive(Clone)]
pub struct MenuEntry {
    kind: Kind,
    label: String,
    keys: Option<KeyPress>,
    is_disabled: bool,
    is_checked: bool,
    act: Act,
    inside: Vec<MenuEntry>,
}

impl MenuEntry {
    pub fn new(label: impl Into<String>, action: impl Fn() + 'static) -> Self {
        Self::of(Kind::Plain, label, Act::Run(Rc::new(action)))
    }
    /// Turns something on or off.
    pub fn check(label: impl Into<String>, on: Value<bool>) -> Self {
        let is_checked = on.get();
        let act = Act::Run(Rc::new(move || on.toggle()));
        Self { is_checked, ..Self::of(Kind::Check, label, act) }
    }
    /// One of those that share the value.
    pub fn radio<T: Clone + PartialEq + 'static>(label: impl Into<String>, chosen: Value<T>, this: T) -> Self {
        let is_checked = chosen.get() == this;
        let act = Act::Run(Rc::new(move || chosen.set(this.clone())));
        Self { is_checked, ..Self::of(Kind::Check, label, act) }
    }
    /// Does what these keys do in the page, such as a `shortcut` of a button there: `cmd+n`. They are shown beside it.
    pub fn press(label: impl Into<String>, keys: &str) -> Self {
        let entry = Self::of(Kind::Plain, label, Act::None).keys(keys);
        Self { act: entry.keys.clone().map_or(Act::None, Act::Press), ..entry }
    }
    /// Opens another menu beside this one.
    pub fn sub(label: impl Into<String>, entries: impl IntoIterator<Item = MenuEntry>) -> Self {
        Self { inside: entries.into_iter().collect(), ..Self::of(Kind::Sub, label, Act::None) }
    }
    pub fn separator() -> Self {
        Self::of(Kind::Separator, "", Act::None)
    }

    /// Shown beside the label: `cmd+shift+s`. In a [`MainMenu`](crate::MainMenu) they also choose the entry, before the
    /// page gets them. For keys that work in other apps there is [`Hotkey`](crate::Hotkey).
    pub fn keys(mut self, keys: &str) -> Self {
        match KeyPress::parse(keys).and_then(|k| keys::code(&k).map(|_| k)) {
            Ok(keys) => self.keys = Some(keys),
            Err(error) => eprintln!("the menu entry `{}` has no keys: {error}", self.label),
        }
        self
    }
    pub fn disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    fn of(kind: Kind, label: impl Into<String>, act: Act) -> Self {
        let label = label.into();
        Self { kind, label, keys: None, is_disabled: false, is_checked: false, act, inside: Vec::new() }
    }
    pub(crate) fn system(kind: System, label: impl Into<String>) -> Self {
        Self::of(Kind::System(kind), label, Act::None)
    }
    /// The menu to which the system adds the windows.
    pub(crate) fn windows(label: &str, entries: Vec<MenuEntry>) -> Self {
        Self { kind: Kind::Windows, ..Self::sub(label, entries) }
    }
}

/// What happens when an entry is chosen.
#[derive(Clone)]
pub enum Act {
    None,
    Run(Rc<dyn Fn()>),
    Press(KeyPress),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Plain,
    Check,
    Sub,
    Windows,
    Separator,
    System(System),
}

/// What macOS does itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    About,
    Services,
    Hide,
    HideOthers,
    ShowAll,
    Minimize,
    Zoom,
    CloseWindow,
}

/// An entry without what is in it, which are the deeper lines after it.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    kind: Kind,
    depth: usize,
    label: String,
    keys: Option<KeyPress>,
    is_enabled: bool,
    is_checked: bool,
}
impl Line {
    /// Whether one can become the other without a new menu.
    fn is_like(&self, other: &Line) -> bool {
        (self.kind, self.depth, &self.keys) == (other.kind, other.depth, &other.keys)
    }
}

pub fn lines(entries: Vec<MenuEntry>) -> Vec<(Line, Act)> {
    fn add(entries: Vec<MenuEntry>, depth: usize, to: &mut Vec<(Line, Act)>) {
        for entry in entries {
            let MenuEntry { kind, label, keys, is_disabled, is_checked, act, inside } = entry;
            to.push((Line { kind, depth, label, keys, is_enabled: !is_disabled, is_checked }, act));
            add(inside, depth + 1, to);
        }
    }
    let mut all = Vec::new();
    add(entries, 0, &mut all);
    all
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
enum Item {
    Plain(MenuItem),
    Check(CheckMenuItem),
    Sub(Submenu),
    Fixed(Predefined),
}
#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl Item {
    fn new(line: &Line, id: String) -> Self {
        let (id, label) = (MenuId::new(id), escaped(&line.label));
        let keys = line.keys.as_ref().and_then(|k| keys::code(k).ok()).map(|(m, code)| Accelerator::new(m, code));
        match line.kind {
            Kind::Plain => Item::Plain(MenuItem::with_id(id, label, line.is_enabled, keys)),
            Kind::Check => Item::Check(CheckMenuItem::with_id(id, label, line.is_enabled, line.is_checked, keys)),
            Kind::Sub | Kind::Windows => Item::Sub(Submenu::with_id(id, label, line.is_enabled)),
            Kind::Separator => Item::Fixed(Predefined::separator()),
            Kind::System(system) => {
                let label = Some(label.as_str());
                Item::Fixed(match system {
                    System::About => Predefined::about(label, None),
                    System::Services => Predefined::services(label),
                    System::Hide => Predefined::hide(label),
                    System::HideOthers => Predefined::hide_others(label),
                    System::ShowAll => Predefined::show_all(label),
                    System::Minimize => Predefined::minimize(label),
                    System::Zoom => Predefined::maximize(label),
                    System::CloseWindow => Predefined::close_window(label),
                })
            }
        }
    }
    fn native(&self) -> &dyn IsMenuItem {
        match self {
            Item::Plain(item) => item,
            Item::Check(item) => item,
            Item::Sub(item) => item,
            Item::Fixed(item) => item,
        }
    }
    fn follow(&self, old: &Line, new: &Line) {
        let label = (old.label != new.label).then(|| escaped(&new.label));
        let enabled = (old.is_enabled != new.is_enabled).then_some(new.is_enabled);
        match self {
            Item::Plain(item) => {
                label.inspect(|l| item.set_text(l));
                enabled.inspect(|e| item.set_enabled(*e));
            }
            Item::Check(item) => {
                label.inspect(|l| item.set_text(l));
                enabled.inspect(|e| item.set_enabled(*e));
                // The system toggles it by itself when it is chosen, whatever became of the value.
                if item.is_checked() != new.is_checked {
                    item.set_checked(new.is_checked);
                }
            }
            Item::Sub(item) => {
                label.inspect(|l| item.set_text(l));
                enabled.inspect(|e| item.set_enabled(*e));
            }
            Item::Fixed(item) => _ = label.inspect(|l| item.set_text(l)),
        }
    }
}

/// A single `&` marks the letter to press on Windows.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn escaped(label: &str) -> String {
    label.replace('&', "&&")
}

/// A menu of the system that follows its entries. While it is open, lines change in place.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub struct Native {
    /// Tells its entries from those of other menus.
    name: &'static str,
    /// An entry chosen in a menu that is no longer there is nothing of this one.
    generation: u32,
    menu: Menu,
    items: Vec<Item>,
    lines: Vec<Line>,
    acts: Vec<Act>,
}
#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl Native {
    pub fn new(name: &'static str) -> Self {
        Self { name, generation: 0, menu: Menu::new(), items: Vec::new(), lines: Vec::new(), acts: Vec::new() }
    }
    pub fn menu(&self) -> &Menu {
        &self.menu
    }
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// Returns whether there is a new menu, which has to be put where the old one was.
    pub fn show(&mut self, wanted: Vec<(Line, Act)>) -> bool {
        let (lines, acts): (Vec<_>, Vec<_>) = wanted.into_iter().unzip();
        let is_like = lines.len() == self.lines.len() && lines.iter().zip(&self.lines).all(|(a, b)| a.is_like(b));
        if is_like {
            for ((item, old), new) in self.items.iter().zip(&self.lines).zip(&lines) {
                item.follow(old, new);
            }
        } else {
            self.generation += 1;
            self.menu = Menu::new();
            self.items = lines.iter().enumerate().map(|(i, line)| Item::new(line, self.id(i))).collect();
            self.fill(&lines);
        }
        (self.lines, self.acts) = (lines, acts);
        !is_like
    }
    fn fill(&self, lines: &[Line]) {
        let mut around: Vec<&Submenu> = Vec::new();
        for (item, line) in self.items.iter().zip(lines) {
            around.truncate(line.depth);
            let added = match around.last() {
                Some(sub) => sub.append(item.native()),
                None => self.menu.append(item.native()),
            };
            if let Err(error) = added {
                eprintln!("the menu entry `{}` is missing: {error}", line.label);
            }
            if let Item::Sub(sub) = item {
                around.push(sub);
            }
        }
    }
    /// Puts back the marks that the system has changed by itself.
    pub fn settle(&self) {
        self.items.iter().zip(&self.lines).for_each(|(item, line)| item.follow(line, line));
    }

    fn id(&self, index: usize) -> String {
        format!("{}.{}.{index}", self.name, self.generation)
    }
    pub fn chosen(&self, id: &str) -> Option<Act> {
        let index = id.rsplit('.').next()?.parse().ok()?;
        (self.id(index) == id).then(|| self.acts.get(index).cloned()).flatten()
    }

    #[cfg(target_os = "macos")]
    pub fn put_on_top(&self) {
        self.menu.init_for_nsapp();
        for (item, line) in self.items.iter().zip(&self.lines) {
            if let (Kind::Windows, Item::Sub(sub)) = (line.kind, item) {
                sub.set_as_windows_menu_for_nsapp();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(entries: Vec<MenuEntry>) -> Vec<(usize, String, bool)> {
        lines(entries).into_iter().map(|(l, _)| (l.depth, l.label, l.is_checked)).collect()
    }

    #[test]
    fn entries_become_lines_with_a_depth() {
        let (on, size) = (Value::new(true), Value::new(2));
        let menu = vec![
            MenuEntry::check("On", on),
            MenuEntry::sub("Size", [MenuEntry::radio("S", size.clone(), 1), MenuEntry::radio("L", size, 2)]),
            MenuEntry::separator(),
        ];
        let line = |depth, label: &str, is_checked| (depth, label.to_owned(), is_checked);
        let wanted =
            [line(0, "On", true), line(0, "Size", false), line(1, "S", false), line(1, "L", true), line(0, "", false)];
        assert_eq!(shape(menu), wanted);
    }

    #[test]
    fn choosing_changes_the_value() {
        let (on, size) = (Value::new(true), Value::new(2));
        let menu = vec![MenuEntry::check("On", on.clone()), MenuEntry::radio("S", size.clone(), 1)];
        for (_, act) in lines(menu) {
            let Act::Run(act) = act else { panic!("it does something") };
            act();
        }
        assert_eq!((on.get(), size.get()), (false, 1));
    }

    #[test]
    fn a_menu_is_only_made_anew_if_its_shape_or_keys_change() {
        let like = |a: MenuEntry, b: MenuEntry| lines(vec![a])[0].0.is_like(&lines(vec![b])[0].0);
        let entry = |label: &str| MenuEntry::new(label, || {});
        assert!(like(entry("1 left"), entry("Done").disabled(true)));
        assert!(!like(entry("Save"), entry("Save").keys("cmd+s")));
        assert!(!like(entry("Save"), MenuEntry::separator()));
    }

    #[test]
    fn wrong_keys_are_left_out() {
        assert!(MenuEntry::press("Save", "hyper+s").keys.is_none());
        assert!(matches!(MenuEntry::press("Save", "cmd+s").act, Act::Press(_)));
    }
}

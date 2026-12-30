use std::{rc::Rc, time::Duration};

use earkeep_framework_scene::Point;
use earkeep_framework_tree::{Button, KeyPress, Modifiers, NodeId, Role, Semantics, Tree};

/// What [`Story::after`](crate::Story::after) does, or why it could not.
pub type Step = Result<(), String>;
pub type After = Rc<dyn Fn(&Page<'_>) -> Step>;

/// Between two steps, so that two taps are not a double one, and what a tap opened has come to its place.
#[doc(hidden)]
pub const PAUSE: Duration = Duration::from_millis(500);
/// How long a step is tried again.
#[doc(hidden)]
pub const PATIENCE: Duration = Duration::from_secs(5);

/// The page of a story, for one step of [`Story::after`](crate::Story::after): it is tapped and typed into as on a
/// phone.
pub struct Page<'a>(&'a Tree);

impl<'a> Page<'a> {
    #[doc(hidden)]
    pub fn new(tree: &'a Tree) -> Self {
        tree.update();
        Self(tree)
    }
    pub fn tree(&self) -> &Tree {
        self.0
    }

    /// Taps the one element with this role and name.
    pub fn tap(&self, role: Role, name: &str) -> Step {
        self.tap_at(self.by_role(role, name)?)
    }
    /// Taps the one text that is this, or else the one with this in it.
    pub fn tap_text(&self, text: &str) -> Step {
        let what = format!("text {text:?}");
        let whole = self.find(|s| s.role == Role::Text && s.name == text);
        let found = if whole.is_empty() { self.find(|s| s.role == Role::Text && s.name.contains(text)) } else { whole };
        self.tap_at(self.one(&what, &found)?)
    }
    /// Gives the focus to the one element with this role and name, without a tap.
    pub fn focus(&self, role: Role, name: &str) -> Step {
        let id = self.by_role(role, name)?;
        self.0.focus(Some(id));
        self.0.scroll_into_view(id);
        let has_it = self.0.focused() == Some(id);
        has_it.then_some(()).ok_or_else(|| format!("{} {name:?} does not take the focus", role.name()))
    }
    /// Types where the focus is, letter by letter, as the keyboard of a phone does. A line break is Enter.
    pub fn type_text(&self, text: &str) -> Step {
        if self.0.focused().is_none() {
            return Err("nothing has the focus, so that nothing can be typed".into());
        }
        for c in text.chars() {
            match c {
                '\n' => self.press("Enter")?,
                c => self.0.commit(c.encode_utf8(&mut [0; 4])),
            }
        }
        Ok(())
    }
    /// Presses a key wherever the focus is: `Enter`, `Escape`, `cmd+z`.
    pub fn press(&self, keys: &str) -> Step {
        let press = KeyPress::parse(keys)?;
        self.0.key_pressed(press.clone());
        self.0.key_released(press);
        Ok(())
    }

    fn find(&self, fits: impl Fn(&Semantics) -> bool) -> Vec<NodeId> {
        let mut found = Vec::new();
        self.0.semantics().walk(&mut |s| {
            if fits(s) {
                found.push(s.id);
            }
        });
        found
    }
    fn one(&self, what: &str, found: &[NodeId]) -> Result<NodeId, String> {
        let page = || self.0.semantics().to_text();
        match found {
            [id] => Ok(*id),
            [] => Err(format!("there is no {what} on the page:\n{}", page())),
            _ => Err(format!("there are {} of {what} on the page:\n{}", found.len(), page())),
        }
    }
    fn by_role(&self, role: Role, name: &str) -> Result<NodeId, String> {
        self.one(&format!("{} {name:?}", role.name()), &self.find(|s| s.role == role && s.name == name))
    }
    fn tap_at(&self, id: NodeId) -> Step {
        self.0.scroll_into_view(id);
        self.0.update();
        let at: Point = self.0.bounds(id).ok_or("the element is gone")?.center();
        let hit = self.0.hit_test(at);
        // A text takes no taps itself. What it is in does.
        let is_text = self.find(|s| s.id == id && s.role == Role::Text).len() == 1;
        if !is_text && !std::iter::successors(hit, |id| self.0.parent(*id)).any(|on| on == id) {
            return Err("what is to be tapped is covered by something, or outside of the window".into());
        }
        self.0.finger_pressed(at);
        self.0.pointer_released(at, Button::Left, Modifiers::NONE);
        self.0.pointer_left();
        Ok(())
    }
}

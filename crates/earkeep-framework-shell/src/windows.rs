//! Which windows an app has.

use std::{cell::Cell, rc::Rc};

use earkeep_framework_reactive::{Value, untracked};
use earkeep_framework_view::{Template, View, component};

use crate::Window;

/// The windows of an app that has several, for [`App::run_windows`](crate::App::run_windows): one for each `T`, such as
/// the folder or document that it shows.
///
/// Cloning gives another handle to the same windows, for whoever opens and closes them. When a person closes a window it
/// goes from here, and the app ends with the last one.
///
/// ```
/// use earkeep_framework_shell::Windows;
///
/// let windows = Windows::new(["notes"]);
/// windows.open("letters");
/// windows.open("notes"); // It is there, and comes to the front.
/// assert_eq!(windows.all(), ["notes", "letters"]);
/// windows.close(&"notes");
/// assert_eq!(windows.all(), ["letters"]);
/// ```
pub struct Windows<T>(Rc<Inner<T>>);

struct Inner<T> {
    all: Value<Vec<(u64, T)>>,
    next: Cell<u64>,
    front: Cell<Option<u64>>,
}

impl<T> Clone for Windows<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T: Clone + PartialEq + 'static> Windows<T> {
    /// The windows that the app starts with.
    pub fn new(first: impl IntoIterator<Item = T>) -> Self {
        let windows = Self(Rc::new(Inner { all: Value::default(), next: Cell::new(1), front: Cell::default() }));
        first.into_iter().for_each(|of| windows.open(of));
        windows.0.front.set(None);
        windows
    }
    /// Opens a window, or brings the one that there is for an equal `T` to the front.
    pub fn open(&self, of: T) {
        let there = untracked(|| self.0.all.with(|all| all.iter().find(|(_, one)| *one == of).map(|(id, _)| *id)));
        let id = there.unwrap_or_else(|| {
            let id = self.0.next.replace(self.0.next.get() + 1);
            self.0.all.update(|all| all.push((id, of)));
            id
        });
        self.0.front.set(Some(id));
    }
    pub fn close(&self, of: &T) {
        self.0.all.update(|all| all.retain(|(_, one)| one != of));
    }
    /// In the order they were opened. Reading it subscribes, as reading a `Value` does.
    pub fn all(&self) -> Vec<T> {
        self.0.all.with(|all| all.iter().map(|(_, of)| of.clone()).collect())
    }
}

/// The same without the type, for the event loop. Each window has a number that no other one ever gets.
pub(crate) trait Wanted {
    fn all(&self) -> Vec<u64>;
    /// How the window is to be now.
    fn window(&self, id: u64) -> Option<Window>;
    fn page(&self, id: u64) -> Option<(Window, Template)>;
    fn closed(&self, id: u64);
    /// The one that was asked to the front, once.
    fn front(&self) -> Option<u64>;
}

type Each<V, T> = dyn Fn(&T) -> (Window, <V as View>::Props);

pub(crate) struct Pages<V: View, T> {
    windows: Windows<T>,
    each: Box<Each<V, T>>,
}
impl<V: View, T: Clone + PartialEq + 'static> Pages<V, T> {
    pub fn new(windows: Windows<T>, each: impl Fn(&T) -> (Window, V::Props) + 'static) -> Self {
        Self { windows, each: Box::new(each) }
    }
    fn say(&self, id: u64) -> Option<(Window, V::Props)> {
        let of = untracked(|| self.windows.0.all.with(|all| all.iter().find(|w| w.0 == id).map(|w| w.1.clone())))?;
        Some((self.each)(&of))
    }
}
impl<V: View, T: Clone + PartialEq + 'static> Wanted for Pages<V, T> {
    fn all(&self) -> Vec<u64> {
        self.windows.0.all.with(|all| all.iter().map(|w| w.0).collect())
    }
    fn window(&self, id: u64) -> Option<Window> {
        self.say(id).map(|said| said.0)
    }
    fn page(&self, id: u64) -> Option<(Window, Template)> {
        self.say(id).map(|(window, props)| (window, component::<V>(props)))
    }
    fn closed(&self, id: u64) {
        self.windows.0.all.update(|all| all.retain(|w| w.0 != id));
    }
    fn front(&self) -> Option<u64> {
        self.windows.0.front.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_keeps_its_number_and_no_other_gets_it() {
        let windows = Windows::new(["a", "b"]);
        let ids = || windows.0.all.with(|all| all.iter().map(|w| w.0).collect::<Vec<_>>());
        assert_eq!((ids(), windows.0.front.take()), (vec![1, 2], None), "the first ones open as they are");
        windows.close(&"a");
        windows.open("a");
        assert_eq!((ids(), windows.0.front.take()), (vec![2, 3], Some(3)));
        windows.open("b");
        assert_eq!((ids(), windows.0.front.take()), (vec![2, 3], Some(2)));
    }
}

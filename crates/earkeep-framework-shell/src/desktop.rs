//! What an app has outside of its window: an icon in the tray, keys that work everywhere, menus at the top of the
//! screen, and a place in the Dock.

use std::cell::RefCell;

#[cfg(any(target_os = "android", target_os = "ios"))]
pub use none::Desktop;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub use there::Desktop;

use crate::{hotkeys::Hotkey, main_menu::MainMenu, tray::Tray};

/// What the app says about it. Each is asked again when a value that it read has changed.
#[derive(Default)]
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub struct Wanted {
    pub tray: Option<Box<dyn Fn() -> Option<Tray>>>,
    pub hotkeys: Option<Box<dyn Fn() -> Vec<Hotkey>>>,
    pub main_menu: Option<Box<dyn Fn() -> MainMenu>>,
    pub dock: Option<Box<dyn Fn() -> bool>>,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod there {
    use std::{cell::RefCell, rc::Rc};

    use earkeep_framework_reactive::{Effect, effect};
    use global_hotkey::GlobalHotKeyManager;

    use super::{Wanted, set_dock, show_main_menu};
    use crate::{
        hotkeys::{Held, Hotkey},
        main_menu::MainMenu,
        menus::{Act, Native},
        tray::{self, Tray},
    };

    /// The newest answer, until it is used.
    struct Slot<T> {
        next: Rc<RefCell<Option<T>>>,
        _effect: Option<Effect>,
    }
    impl<T: 'static> Slot<T> {
        fn new(ask: Option<Box<dyn Fn() -> T>>) -> Self {
            let next = Rc::new(RefCell::new(None));
            let to = next.clone();
            let _effect = ask.map(|ask| effect(move || _ = to.replace(Some(ask()))));
            Self { next, _effect }
        }
        fn take(&self) -> Option<T> {
            self.next.take()
        }
    }

    /// What is there now.
    pub struct Desktop {
        wanted_tray: Slot<Option<Tray>>,
        wanted_hotkeys: Slot<Vec<Hotkey>>,
        wanted_main_menu: Slot<MainMenu>,
        wanted_dock: Slot<bool>,
        tray: Option<tray::Shown>,
        hotkeys: Option<Held<GlobalHotKeyManager>>,
        main_menu: Native,
        is_dark: bool,
    }
    impl Desktop {
        pub fn new(wanted: Wanted) -> Self {
            Self {
                wanted_tray: Slot::new(wanted.tray),
                wanted_hotkeys: Slot::new(wanted.hotkeys),
                wanted_main_menu: Slot::new(wanted.main_menu),
                wanted_dock: Slot::new(wanted.dock),
                tray: None,
                hotkeys: None,
                main_menu: Native::new("top"),
                is_dark: false,
            }
        }
        /// Before the app has started, so that nothing flashes in the Dock.
        #[cfg(target_os = "macos")]
        pub fn first_dock(&self) -> Option<bool> {
            self.wanted_dock.take()
        }

        /// Makes the desktop follow. To be called once the event loop runs, outside of effects: what it calls may change
        /// values.
        pub fn follow(&mut self, is_dark: bool) -> bool {
            let (tray, hotkeys) = (self.wanted_tray.take(), self.wanted_hotkeys.take());
            let (main_menu, dock) = (self.wanted_main_menu.take(), self.wanted_dock.take());
            let has_news = tray.is_some() || hotkeys.is_some() || main_menu.is_some() || dock.is_some();
            if let Some(is_in_dock) = dock {
                set_dock(is_in_dock);
            }
            if let Some(bar) = main_menu {
                show_main_menu(&mut self.main_menu, bar);
            }
            if let Some(wanted) = hotkeys {
                self.follow_hotkeys(wanted);
            }
            let done = match (tray, &mut self.tray) {
                (Some(Some(tray)), Some(shown)) => shown.follow(tray, is_dark),
                (Some(Some(tray)), slot) => tray::Shown::new(tray, is_dark).map(|shown| *slot = Some(shown)),
                (Some(None), slot) => {
                    *slot = None;
                    Ok(())
                }
                (None, Some(shown)) if self.is_dark != is_dark => shown.set_dark(is_dark),
                _ => Ok(()),
            };
            if let Err(error) = done {
                eprintln!("the icon in the tray cannot be shown: {error}");
            }
            self.is_dark = is_dark;
            has_news
        }

        fn follow_hotkeys(&mut self, wanted: Vec<Hotkey>) {
            if self.hotkeys.is_none() && !wanted.is_empty() {
                match GlobalHotKeyManager::new() {
                    Ok(system) => self.hotkeys = Some(Held::new(system)),
                    Err(error) => return eprintln!("this system has no keys that work in other apps: {error}"),
                }
            }
            if let Some(held) = &mut self.hotkeys {
                held.follow(wanted);
            }
        }

        pub fn chosen(&self, id: &str) -> Option<Act> {
            let act = self.main_menu.chosen(id).or_else(|| self.tray.as_ref()?.menu().chosen(id));
            self.main_menu.settle();
            self.tray.iter().for_each(|t| t.menu().settle());
            act
        }
        pub fn clicked(&self) -> Option<Rc<dyn Fn()>> {
            self.tray.as_ref()?.click()
        }
        pub fn pressed(&self, id: u32) -> Option<Rc<dyn Fn()>> {
            self.hotkeys.as_ref()?.pressed(id)
        }
    }
}

/// A phone has none of this. What the app says about it is not asked for.
#[cfg(any(target_os = "android", target_os = "ios"))]
mod none {
    use std::rc::Rc;

    use super::Wanted;
    use crate::menus::Act;

    pub struct Desktop;
    impl Desktop {
        pub fn new(_: Wanted) -> Self {
            Self
        }
        pub fn follow(&mut self, _: bool) -> bool {
            false
        }
        pub fn chosen(&self, _: &str) -> Option<Act> {
            None
        }
        pub fn clicked(&self) -> Option<Rc<dyn Fn()>> {
            None
        }
        pub fn pressed(&self, _: u32) -> Option<Rc<dyn Fn()>> {
            None
        }
    }
}

/// What was asked of the window from anywhere in the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Show,
    Hide,
    Toggle,
    Quit,
}

thread_local! {
    static ASKED: RefCell<Vec<Ask>> = const { RefCell::new(Vec::new()) };
}

/// Shows the window if it is hidden or minimised, and brings it to the front. As the others here, it is for the thread
/// of the window, on which views, services and tasks run.
pub fn show_window() {
    ask(Ask::Show);
}
/// Hides the window. The app goes on, and on macOS the app that was in front before gets the focus back.
pub fn hide_window() {
    ask(Ask::Hide);
}
/// Hides the window if it has the focus, and shows it otherwise.
pub fn toggle_window() {
    ask(Ask::Toggle);
}
/// Ends the app: views first, then services.
pub fn quit() {
    ask(Ask::Quit);
}

fn ask(what: Ask) {
    ASKED.with_borrow_mut(|a| a.push(what));
}
pub fn asked() -> Vec<Ask> {
    ASKED.take()
}

#[cfg(target_os = "macos")]
use mac::show_main_menu;
#[cfg(target_os = "macos")]
pub use mac::{hide_app, is_app_hidden, set_dock, show_app};

#[cfg(target_os = "macos")]
mod mac {
    use objc2::{MainThreadMarker, rc::Retained};
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy as Policy};
    use objc2_foundation::NSProcessInfo;

    use crate::{
        main_menu::MainMenu,
        menus::{Native, lines},
    };

    fn app() -> Option<Retained<NSApplication>> {
        MainThreadMarker::new().map(NSApplication::sharedApplication)
    }

    /// The whole app is hidden and not only its window: this gives the focus back, and a click in the Dock shows it.
    pub fn hide_app() {
        app().inspect(|app| app.hide(None));
    }
    pub fn is_app_hidden() -> bool {
        app().is_some_and(|app| app.isHidden())
    }
    pub fn show_app() {
        let Some(app) = app() else { return };
        app.unhide(None);
        // `activate` only asks, and a key pressed in another app is no reason for macOS to agree.
        #[allow(deprecated)]
        app.activateIgnoringOtherApps(true);
    }

    pub fn set_dock(is_in_dock: bool) {
        let Some(app) = app() else { return };
        let was_active = app.isActive();
        app.setActivationPolicy(if is_in_dock { Policy::Regular } else { Policy::Accessory });
        // Leaving the Dock takes the focus away, and the menus only come with a new one.
        if was_active {
            show_app();
        }
    }

    pub fn show_main_menu(native: &mut Native, bar: MainMenu) {
        let name = NSProcessInfo::processInfo().processName().to_string();
        if native.show(lines(bar.entries(&name))) {
            native.put_on_top();
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "android", target_os = "ios")))]
fn set_dock(_: bool) {}
#[cfg(not(any(target_os = "macos", target_os = "android", target_os = "ios")))]
fn show_main_menu(native: &mut crate::menus::Native, bar: MainMenu) {
    // Kept, so that the same is checked on every system, but not shown.
    drop((native, crate::menus::lines(bar.entries(""))));
}

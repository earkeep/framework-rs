//! The menus at the top of the screen on macOS.

use crate::{
    desktop::quit,
    menus::{MenuEntry, System},
};

/// The menus at the top of the screen on macOS, for [`App::main_menu`](crate::App::main_menu).
///
/// The first is that of the app. It has what every app has there: About, Services, Hide and Quit.
#[derive(Clone, Default)]
pub struct MainMenu {
    app: Vec<MenuEntry>,
    menus: Vec<MenuEntry>,
}
impl MainMenu {
    pub fn new() -> Self {
        Self::default()
    }
    /// More entries for the menu of the app, below About: its settings, for example.
    pub fn app(mut self, entries: impl IntoIterator<Item = MenuEntry>) -> Self {
        self.app.extend(entries);
        self
    }
    pub fn menu(mut self, label: impl Into<String>, entries: impl IntoIterator<Item = MenuEntry>) -> Self {
        self.menus.push(MenuEntry::sub(label, entries));
        self
    }
    /// Undo, Redo, Cut, Copy, Paste and Select All, for the field that has the focus.
    pub fn edit(self) -> Self {
        self.menu(
            "Edit",
            [
                MenuEntry::press("Undo", "cmd+z"),
                MenuEntry::press("Redo", "cmd+shift+z"),
                MenuEntry::separator(),
                MenuEntry::press("Cut", "cmd+x"),
                MenuEntry::press("Copy", "cmd+c"),
                MenuEntry::press("Paste", "cmd+v"),
                MenuEntry::press("Select All", "cmd+a"),
            ],
        )
    }
    /// Minimize, Zoom and Close, and what macOS adds there.
    pub fn window(mut self) -> Self {
        let entries = vec![
            MenuEntry::system(System::Minimize, "Minimize"),
            MenuEntry::system(System::Zoom, "Zoom"),
            MenuEntry::separator(),
            MenuEntry::system(System::CloseWindow, "Close"),
        ];
        self.menus.push(MenuEntry::windows("Window", entries));
        self
    }

    pub(crate) fn entries(self, name: &str) -> Vec<MenuEntry> {
        let mut app = vec![MenuEntry::system(System::About, format!("About {name}")), MenuEntry::separator()];
        if !self.app.is_empty() {
            app.extend(self.app);
            app.push(MenuEntry::separator());
        }
        app.extend([
            MenuEntry::system(System::Services, "Services"),
            MenuEntry::separator(),
            MenuEntry::system(System::Hide, format!("Hide {name}")),
            MenuEntry::system(System::HideOthers, "Hide Others"),
            MenuEntry::system(System::ShowAll, "Show All"),
            MenuEntry::separator(),
            // Not the system's, which would end the process before views and services have.
            MenuEntry::new(format!("Quit {name}"), quit).keys("cmd+q"),
        ]);
        let mut all = vec![MenuEntry::sub(name, app)];
        all.extend(self.menus);
        all
    }
}

# The tray, shortcuts and menus of the system

What an app has outside of its window is said on `App`, in closures. Each is asked again when a `Value` that it read has changed, so there is nothing to update by hand.

```no_run
use earkeep_framework::{prelude::*, shell::{quit, show_window, toggle_window}};

#[derive(Default)]
struct Page;
#[component]
impl View for Page {
    fn render(&self) -> Template {
        view! { <text>"Syncing"</text> }
    }
}

fn main() {
    let (paused, in_dock) = (Value::new(false), Value::new(true));
    let (tray, menus, dock) = (paused.clone(), in_dock.clone(), in_dock);
    App::new(())
        .window(Window::titled("Sync").hides_when_closed())
        .tray(move || {
            Tray::new(svg!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 8 8'><rect width='8' height='8' fill='#0f766e'/></svg>"))
                .mac_icon(svg!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 8 8'><circle cx='4' cy='4' r='3'/></svg>"))
                .tooltip(if tray.get() { "Paused" } else { "Syncing" })
                .menu([
                    MenuEntry::new("Open", show_window),
                    MenuEntry::check("Paused", tray.clone()),
                    MenuEntry::separator(),
                    MenuEntry::new("Quit", quit),
                ])
        })
        .hotkeys(|| [Hotkey::new("cmd+shift+y", toggle_window)])
        .main_menu(move || {
            MainMenu::new().app([MenuEntry::check("Show in the Dock", menus.clone())]).edit().window()
        })
        .dock(move || dock.get())
        .run::<Page>();
}
```

## The tray

- The icon is an SVG. `currentColor` in it becomes black or white, whichever is seen.
- `mac_icon` is another one for macOS, a template: only its shape counts, and the system colours it. `mac_icon_in_color` keeps its colours. The closure can return a different icon for each state.
- `title` is text beside the icon, on macOS.
- With `on_click`, the left button does that and the right one opens the menu.
- `None` instead of a `Tray` takes the icon away.

## Hotkeys

They work while another app is in front, and are named as in a `shortcut` of the page. `on_failed` says when another app has the keys already, which is worth showing where the user picks them. On Linux they need X11.

## The window

`hides_when_closed` keeps the app running without its window, and `starts_hidden` starts it so. `show_window`, `hide_window`, `toggle_window` and `quit` in `earkeep_framework::shell` can be called from any view, service or task.

## Only on macOS

- `main_menu` is what is at the top of the screen. The menu of the app, with About, Hide and Quit, is always there; `app` adds to it. `edit` and `window` are the usual menus of those names, and `menu` is one of your own. Entries with `keys` are chosen by them, before the page gets the keys. `MenuEntry::press("New", "cmd+n")` does what the page does for these keys.
- `dock` says whether the app is in the Dock. An app that is not has no menus at the top either.

`examples/tray` is a timer with all of this.

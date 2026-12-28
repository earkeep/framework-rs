# Windows, the tray, shortcuts and menus of the system

What an app has outside of its windows is said on `App`, in closures. Each is asked again when a `Value` that it read has changed, so there is nothing to update by hand.

```no_run
use earkeep_framework::{prelude::*, shell::{quit, show_window, toggle_window}};

#[derive(Default)]
struct Page;
#[view]
impl View for Page {
    fn render(&self) -> Template {
        template! { <text>"Syncing"</text> }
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

## Several windows

`run_windows` opens a window for each item of a `Windows`, such as the folder or document that it shows. Whoever has a handle opens and closes them: a view, a service, a menu.

```no_run
use earkeep_framework::{prelude::*, shell::Windows};

#[derive(Props)]
struct NoteProps {
    name: String,
}
#[derive(Default)]
struct Note;
#[view]
impl View for Note {
    type Props = NoteProps;
    fn render(&self, props: Props<NoteProps>) -> Template {
        template! { <text>{props.name()}</text> }
    }
}

fn main() {
    let windows = Windows::new(["Shopping".to_owned()]);
    let menus = windows.clone();
    App::new(())
        .main_menu(move || {
            let windows = menus.clone();
            MainMenu::new().menu("File", [MenuEntry::new("Ideas", move || windows.open("Ideas".to_owned()))]).window()
        })
        .run_windows::<Note, _>(windows, |name| (Window::titled(name), NoteProps { name: name.clone() }));
}
```

- `open` with an item that has a window brings that one to the front.
- A window that a person closes goes from `Windows`. `all` can be read in views and effects as any `Value`, so an app can open another window when the last one goes. When there is none left, the app ends.
- Services from `App::new(…)` are shared by all windows. The container of the view is made for each.
- The title follows the values that the closure reads. `show_window` and `hide_window` are for all windows at once.

`examples/markdown` has a window for each folder.

## Only on macOS

- `main_menu` is what is at the top of the screen. The menu of the app, with About, Hide and Quit, is always there; `app` adds to it. `edit` and `window` are the usual menus of those names, and `menu` is one of your own. Entries with `keys` are chosen by them, before the page gets the keys. `MenuEntry::press("New", "cmd+n")` does what the page does for these keys.
- `dock` says whether the app is in the Dock. An app that is not has no menus at the top either.

`examples/tray` is a timer with all of this.

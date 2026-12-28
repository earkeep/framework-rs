use std::{fs, path::PathBuf, rc::Rc};

use earkeep_framework::prelude::*;
use markdown::{
    app::{MarkdownApp, MarkdownProps, Outside},
    document::titlebar,
    folders::{ThisComputer, name},
    theme::token,
    workbench::{Place, Workbench},
};

/// `cargo run -p markdown -- notes other/letter.md`: a window for each folder, and for the folder of each file.
fn main() {
    let folders = Rc::new(ThisComputer::in_home());
    let workbench = Rc::new(Workbench::new(folders.clone()));
    for path in std::env::args_os().skip(1).map(PathBuf::from) {
        let full = fs::canonicalize(&path).or_else(|_| std::path::absolute(&path)).unwrap_or(path);
        match full.parent().filter(|_| !full.is_dir()) {
            // A file that is not there yet is made when something is written.
            Some(folder) if folder.is_dir() => workbench.open(folder.to_owned(), Some(full.clone())),
            None => workbench.open(full, None),
            Some(_) => eprintln!("{} is not there", full.display()),
        }
    }
    if workbench.windows.all().is_empty() {
        workbench.welcome();
    }
    let (windows, menus) = (workbench.windows.clone(), workbench.clone());
    App::new(Outside { folders, workbench })
        .themes(token::light, token::dark)
        .tokens(token::find)
        .main_menu(move || main_menu(&menus))
        .run_windows::<MarkdownApp, _>(windows, |place| (window(place), MarkdownProps { place: place.clone() }));
}

fn window(place: &Place) -> Window {
    let window = Window::titled(&place.title()).min_size(420.0, 320.0).titlebar_height(titlebar());
    match place {
        Place::Welcome => window.size(620.0, 560.0),
        Place::Folder { .. } => window.size(1180.0, 780.0),
    }
}

fn main_menu(workbench: &Rc<Workbench>) -> MainMenu {
    let (new, open) = (workbench.clone(), workbench.clone());
    let recent = workbench.recent.get().into_iter().map(|path| {
        let workbench = workbench.clone();
        MenuEntry::new(name(&path), move || workbench.open(path.clone(), None))
    });
    MainMenu::new()
        .menu(
            "File",
            [
                MenuEntry::new("New Window", move || new.welcome()).keys("cmd+n"),
                MenuEntry::new("Open Folder…", move || open.pick()).keys("cmd+o"),
                MenuEntry::sub("Open Recent", recent),
            ],
        )
        .edit()
        .menu("View", [MenuEntry::press("Show or Hide Sidebar", "cmd+alt+s")])
        .window()
}

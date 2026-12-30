//! The gallery: every story of an app, each in a frame of its own.
//!
//! It is an app like any other, built with the framework it shows.

mod camera;
mod card;
pub mod comments;
mod finder;
mod frame;
mod grid;
mod icons;
mod keyboard;
pub mod memory;
mod page;
mod phone;
pub mod reload;
mod search;
mod stage;
mod theme;
mod vm;

pub use camera::{Camera, Sight};
pub use page::Gallery;
pub use stage::{StageStub, StageViewModel, StageVm};
pub use theme::token::{dark, light};
pub use vm::{GalleryStub, GalleryViewModel, GalleryVm, Kit, Look, Platform, Target, TextSize, Themes};

use std::sync::OnceLock;

use comments::{CommentStore, Folder};
use earkeep_framework::{prelude::*, shell, style::AnyToken};
use memory::{Memory, PicksFile};
use reload::Reload;

container! {
    /// What the gallery needs is how the app looks, and where to keep what is said and picked.
    pub GalleryContainer {
        needs: [Themes, dyn CommentStore, dyn Memory, Reload],
        provides: [GalleryVm => dyn GalleryViewModel, StageVm => dyn StageViewModel],
    }
}

#[derive(Boundary)]
struct Outside {
    themes: Rc<Themes>,
    comments: Rc<dyn CommentStore>,
    memory: Rc<dyn Memory>,
    reload: Rc<Reload>,
}

/// Opens the gallery with the app's themes: `run(token::light, token::dark, token::find)`.
pub fn run(light: fn() -> Theme, dark: fn() -> Theme, find: fn(&str) -> Option<AnyToken>) {
    run_themes(Rc::new(Themes { find, ..Themes::of(light, dark) }));
}

static KITS: OnceLock<&'static [Kit]> = OnceLock::new();

/// Opens the gallery with a switch between UI kits. The canvases of a kit are those in the group of
/// its name: `Apple/Buttons` and `Material/Buttons` are the same canvas in two kits.
pub fn run_kits(kits: &'static [Kit]) {
    run_kits_with(kits, "", |_| {});
}

/// [`run_kits`] for an app whose stories are the same in every kit, such as one made with
/// `earkeep-framework-native`. It starts with the kit named `first`, and `chosen` is told the name of the kit
/// at the start and on each change.
pub fn run_kits_with(kits: &'static [Kit], first: &'static str, chosen: fn(&str)) {
    run_themes(Rc::new(Themes { kits, first, chosen, ..Themes::new() }));
}

/// [`run_kits_with`] and all else that [`Themes`] can say, such as which canvases to leave out, or that the app
/// is only made for the desktop. Stories that hold on
/// to `themes` can follow what is chosen in the gallery, and choose it.
pub fn run_themes(themes: Rc<Themes>) {
    if themes.kits.is_empty() {
        let find = themes.find;
        return open(themes, find);
    }
    KITS.get_or_init(|| themes.kits);
    open(themes, |name| KITS.get()?.iter().find_map(|k| (k.find)(name)));
}

fn open(themes: Rc<Themes>, find: fn(&str) -> Option<AnyToken>) {
    // The gallery around the stories is light or dark as they are.
    let look = |system_is_dark: bool| {
        let themes = themes.clone();
        move || {
            themes.system_is_dark.set(system_is_dark);
            if themes.is_dark() { theme::token::dark() } else { theme::token::light() }
        }
    };
    let (light, dark) = (look(false), look(true));
    let comments = Folder::of_project();
    // An agent that this gallery joins hears of new comments there.
    if let Ok(path) = std::path::absolute(comments.path()) {
        shell::line::tell("comments", path.to_string_lossy().into_owned());
    }
    let outside = Outside {
        themes,
        comments: Rc::new(comments),
        memory: Rc::new(PicksFile::of_project()),
        reload: Rc::new(Reload::of_this_program()),
    };
    App::new(outside)
        .window(
            Window::titled("Gallery")
                .size(1280.0, 860.0)
                .min_size(480.0, 320.0)
                .titlebar_height(58.0)
                .icon(icons::mark()),
        )
        .themes(light, dark)
        .tokens(find)
        .run::<Gallery>();
}

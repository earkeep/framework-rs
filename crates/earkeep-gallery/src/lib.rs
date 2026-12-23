//! The gallery: every story of an app, each in a frame of its own.
//!
//! It is an app like any other, built with the framework it shows.

mod frame;
mod page;
mod vm;

pub use page::Gallery;
pub use vm::{GalleryStub, GalleryViewModel, GalleryVm, Themes};

use earkeep_framework::{prelude::*, style::AnyToken};

container! {
    /// What the gallery needs is only how the app looks.
    pub GalleryContainer {
        needs: [Themes],
        provides: [GalleryVm => dyn GalleryViewModel],
    }
}

#[derive(Boundary)]
struct Outside {
    themes: Rc<Themes>,
}

/// Opens the gallery with the app's themes: `run(token::light, token::dark, token::find)`.
pub fn run(light: fn() -> Theme, dark: fn() -> Theme, find: fn(&str) -> Option<AnyToken>) {
    App::new(Outside { themes: Rc::new(Themes { light, dark }) })
        .window(Window::titled("Gallery").size(1180.0, 800.0).min_size(480.0, 320.0))
        .tokens(find)
        .run::<Gallery>();
}

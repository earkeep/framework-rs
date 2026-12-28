use std::rc::Rc;

use earkeep_framework::prelude::*;
use markdown::{
    app::{MarkdownApp, Outside, TITLEBAR},
    files::Disk,
    theme::token,
};

/// `cargo run -p markdown -- notes.md`
fn main() {
    let path = std::env::args_os().nth(1).unwrap_or_else(|| {
        // Not the sample itself, which the tests and the gallery show.
        let copy = std::env::temp_dir().join("earkeep-markdown-sample.md");
        if !copy.exists()
            && let Err(e) = std::fs::write(&copy, include_str!("../sample.md"))
        {
            eprintln!("{} cannot be written: {e}", copy.display());
        }
        copy.into()
    });
    App::new(Outside { files: Rc::new(Disk::new(path)) })
        .window(Window::titled("Markdown").size(1080.0, 760.0).min_size(420.0, 320.0).titlebar_height(TITLEBAR))
        .themes(token::light, token::dark)
        .tokens(token::find)
        .run::<MarkdownApp>();
}

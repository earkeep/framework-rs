use std::{path::PathBuf, rc::Rc};

use disks::{
    app::{DiskApp, Outside},
    disk::ThisComputer,
    theme::token,
};
use earkeep_framework::prelude::*;

/// `disks [folder]`
fn main() {
    let folder = std::env::args_os().nth(1).map(PathBuf::from);
    if let Some(folder) = folder.as_ref().filter(|f| !f.is_dir()) {
        eprintln!("{} is not a folder", folder.display());
        std::process::exit(2);
    }
    App::new(Outside { disk: Rc::new(ThisComputer::new(folder)) })
        .window(Window::titled("Disk").size(1080.0, 720.0).min_size(420.0, 420.0).without_titlebar())
        .themes(token::light, token::dark)
        .tokens(token::find)
        .run::<DiskApp>();
}

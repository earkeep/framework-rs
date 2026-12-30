//! `cargo run -p disks --bin disks-gallery`

use std::rc::Rc;

use disks::theme::token;
use earkeep_framework_gallery::{Kit, Target, Themes, run_themes};

static KITS: [Kit; 3] = earkeep_framework_native::kits!(token);

fn main() {
    run_themes(Rc::new(Themes {
        kits: &KITS,
        first: earkeep_framework_native::kit().name(),
        chosen: earkeep_framework_native::set_kit_named,
        targets: &[Target::Desktop],
        ..Themes::new()
    }));
}

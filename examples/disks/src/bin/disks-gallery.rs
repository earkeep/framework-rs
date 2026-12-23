//! `cargo run -p disks --bin disks-gallery`

use disks::theme::token;
use earkeep_framework_gallery::{Kit, run_kits_with};

static KITS: [Kit; 3] = earkeep_framework_native::kits!(token);

fn main() {
    run_kits_with(&KITS, earkeep_framework_native::kit().name(), earkeep_framework_native::set_kit_named);
}

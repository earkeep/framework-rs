//! `cargo run -p markdown --bin markdown-gallery`

use earkeep_framework_gallery::{Kit, run_kits_with};
use markdown::theme::token;

static KITS: [Kit; 3] = earkeep_framework_native::kits!(token);

fn main() {
    run_kits_with(&KITS, earkeep_framework_native::kit().name(), earkeep_framework_native::set_kit_named);
}

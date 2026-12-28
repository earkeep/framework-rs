//! `scripts/ios.sh run -p kits --bin kits-gallery`

#[path = "../src/bin/kits-gallery.rs"]
mod program;

earkeep_framework::ios_main!(program::main);

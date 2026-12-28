//! `scripts/ios.sh run -p todos --bin todos-gallery`

#[path = "../src/bin/todos-gallery.rs"]
mod program;

earkeep_framework::ios_main!(program::main);

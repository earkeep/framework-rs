//! `scripts/ios.sh run -p todos`

#[path = "../src/main.rs"]
mod program;

earkeep_framework::ios_main!(program::main);

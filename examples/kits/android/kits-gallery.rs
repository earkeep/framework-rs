//! `scripts/android.sh run -p kits --bin kits-gallery`

#[path = "../src/bin/kits-gallery.rs"]
mod program;

earkeep_framework::android_main!(program::main);

//! `scripts/android.sh run -p todos --bin todos-gallery`

#[path = "../src/bin/todos-gallery.rs"]
mod program;

earkeep_framework::android_main!(program::main);

//! `scripts/android.sh run -p todos`

#[path = "../src/main.rs"]
mod program;

earkeep_framework::android_main!(program::main);

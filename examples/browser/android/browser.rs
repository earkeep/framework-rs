//! `scripts/android.sh run -p browser`

#[path = "../src/main.rs"]
mod program;

earkeep_framework::android_main!(program::main);

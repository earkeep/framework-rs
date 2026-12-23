//! `cargo run -p kits --bin kits-gallery`: every component of every kit. The switch in the bar, or
//! `k`, shows the same canvas in another kit.

fn main() {
    earkeep_framework_gallery::run_kits(&kits::KITS);
}

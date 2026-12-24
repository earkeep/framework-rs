//! `cargo run -p kits --bin kits-gallery`: every component of every kit. The switch in the bar, or
//! `k`, shows the same canvas in another kit. On Android it starts with Material.

pub fn main() {
    let first = if cfg!(target_os = "android") { "Material" } else { "" };
    earkeep_framework_gallery::run_kits_with(&kits::KITS, first, |_| {});
}

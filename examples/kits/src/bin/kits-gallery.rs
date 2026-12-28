//! `cargo run -p kits --bin kits-gallery`: the window, the navigation and the pages of the app. The components are in the
//! app itself. The switch in the bar, or `k`, shows the same in another kit. On Android it starts with Material.

pub fn main() {
    let themes = kits::gallery::themes(if cfg!(target_os = "android") { "Material" } else { "" });
    kits::gallery::follow(&themes);
    earkeep_framework_gallery::run_themes(themes);
}

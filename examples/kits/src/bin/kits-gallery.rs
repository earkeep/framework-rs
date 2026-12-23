//! `cargo run -p kits --bin kits-gallery -- material`

use std::process::exit;

fn main() {
    let _ = kits::settings::KITS;
    match std::env::args().nth(1).as_deref() {
        None | Some("apple") => {
            use earkeep_apple::token;
            earkeep_gallery::run_titled("Apple", token::light, token::dark, token::find)
        }
        Some("material") => {
            use earkeep_material::token;
            earkeep_gallery::run_titled("Material", token::light, token::dark, token::find)
        }
        Some("fluent" | "windows") => {
            use earkeep_fluent::token;
            earkeep_gallery::run_titled("Windows", token::light, token::dark, token::find)
        }
        Some(other) => {
            eprintln!("no kit `{other}`; there are apple, material and fluent");
            exit(2);
        }
    }
}

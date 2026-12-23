//! `cargo run -p markdown --bin markdown-gallery`

use markdown::theme::token;

fn main() {
    earkeep_gallery::run(token::light, token::dark, token::find);
}

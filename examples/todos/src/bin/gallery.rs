//! `cargo run -p todos --bin gallery`

use todos::theme::token;

fn main() {
    earkeep_gallery::run(token::light, token::dark, token::find);
}

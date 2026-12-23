//! `cargo run -p disks --bin disks-gallery`

use disks::theme::token;

fn main() {
    earkeep_gallery::run(token::light, token::dark, token::find);
}

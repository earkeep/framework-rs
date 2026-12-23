//! The components that only the shadcn kit has, or has in more ways, grouped as in the other kits.

mod actions;
mod display;
mod input;
mod navigation;
mod overlay;

use earkeep_framework::prelude::*;

fn texts<const N: usize>(all: [&str; N]) -> Vec<String> {
    all.map(str::to_owned).to_vec()
}

const ROW: Style = css! { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 16px; };
const TOP: Style = css! { display: flex; flex-wrap: wrap; align-items: flex-start; gap: 16px; };

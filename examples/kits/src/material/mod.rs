//! Each component of the Material kit in each of its states, grouped as m3.material.io groups them.

mod actions;
mod communication;
mod containment;
mod navigation;
mod selection;
mod text_inputs;

use earkeep_framework::prelude::*;

fn texts<const N: usize>(all: [&str; N]) -> Vec<String> {
    all.map(str::to_owned).to_vec()
}

const ROW: Style = css! { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 16px; };
const TOP: Style = css! { display: flex; flex-wrap: wrap; align-items: flex-start; gap: 16px; };
const COLUMN: Style = css! { display: flex; flex-direction: column; gap: 12px; };
const WIDE: Style = css! { width: 240px; };

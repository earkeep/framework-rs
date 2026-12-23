//! `components!` of the shared crate is for kits of one's own, and none of ours takes it whole.
//! Expanding it here with the looks of this kit keeps it compiling.

mod every {
    earkeep_framework_kit::components!(earkeep_framework_shadcn::looks);
}

#[test]
fn the_shared_components_are_all_made() {
    let _: (every::Button, every::Switch, every::Slider, every::Tooltip) = Default::default();
    let _: (every::NumberField, every::TimeField, every::TimePicker, every::ComboBox) = Default::default();
    let _: (every::TokenField, every::MenuBar, every::ContextMenu, every::Calendar) = Default::default();
}

//! Every control of the Windows kit, grouped as the Windows docs group them.

mod collections;
mod input;
mod menus;
mod navigation;
mod pickers;
mod status;

use earkeep_framework::prelude::*;

/// Something colourful to see Acrylic over: what opens is in front of this.
fn stage(height: f32, children: impl Fn() -> Template + 'static) -> Template {
    let children = Children::new(children);
    let tall = css! { min-height: {height - 40.0}px; };
    template! { <box style={[STAGE, tall.clone()]}>{children.clone().into_template()}</box> }
}
const STAGE: Style = css! {
    display: flex; flex-direction: column; align-items: flex-start; gap: 16px; padding: 16px;
    background: linear-gradient(115deg, #ff9a3d 0%, #ff4f8b 30%, #7b5cff 60%, #19b5c9 100%);
};
/// The same behind, for a control whose label would not be read on colour.
const PANEL: Style = css! {
    display: flex; flex-wrap: wrap; align-items: flex-start; gap: 16px; padding: 12px; border-radius: $radius; background: $paper;
};

use earkeep_framework::prelude::*;
use earkeep_framework_native::{Button, Dialog, Kind, Kit, Navigation, Place, Switch, floating, kit};

use crate::{
    icons::{circle, circle_check, list, settings},
    model::{Appearance, Filter, TodoModel},
    theme::token,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilterRow {
    pub filter: Filter,
    pub count: usize,
    pub chosen: bool,
}

#[view_model]
pub trait SidebarViewModel {
    fn filters(&self) -> Vec<FilterRow>;
    fn dark(&self) -> bool;
    fn choose(&self, filter: Filter);
    fn toggle_theme(&self);
}

pub struct SidebarVm {
    model: Rc<TodoModel>,
    appearance: Rc<Appearance>,
}
#[service]
impl SidebarVm {
    pub fn new(model: Rc<TodoModel>, appearance: Rc<Appearance>) -> Self {
        Self { model, appearance }
    }
}
impl SidebarViewModel for SidebarVm {
    #[computed]
    fn filters(&self) -> Vec<FilterRow> {
        let chosen = self.model.filter.get();
        Filter::EACH
            .map(|filter| FilterRow { filter, count: self.model.count(filter), chosen: filter == chosen })
            .into()
    }
    fn dark(&self) -> bool {
        self.appearance.is_dark()
    }
    fn choose(&self, filter: Filter) {
        self.model.filter.set(filter);
    }
    fn toggle_theme(&self) {
        self.appearance.toggle();
    }
}

/// Beside the list, and a bar below it on a phone.
#[derive(Default)]
pub struct Sidebar {
    settings: Value<bool>,
}

#[view]
impl View for Sidebar {
    type Vm = dyn SidebarViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        template! {
            // The window is also moved by the room around a sidebar that floats.
            <box style={AROUND}>
                <box style={SIDE.then(&floating())}>
                    <box style={UNDER_BAR} />
                    <Navigation
                        label="Lists" style={PLACES} places={places(&vm.filters())}
                        bind={Value::new(vm.filters().iter().position(|f| f.chosen).unwrap_or(0))}
                        on:change={|i: usize| vm.choose(Filter::EACH[i])}
                    />
                    <button label="Settings" style={[SETTINGS, like_a_place().item]} on:click={|_| self.settings.set(true)}>
                        <icon src={settings()} style={like_a_place().icon} />
                        <text style={like_a_place().text}>"Settings"</text>
                    </button>
                </box>
                <Dialog title="Settings" style={PANEL} open={self.settings.clone()} actions={close(&self.settings)}>
                    <box style={LINE}>
                        <text style={NAME} decorative>"Dark colours"</text>
                        <Switch label="Dark colours" bind={Value::new(vm.dark())} on:change={|_| vm.toggle_theme()} />
                    </box>
                </Dialog>
            </box>
        }
    }
}

fn close(settings: &Value<bool>) -> Children {
    let settings = settings.clone();
    Children::new(move || {
        let settings = settings.clone();
        template! { <Button kind={Kind::Primary} on:click={|_| settings.set(false)}>"Close"</Button> }
    })
}

/// How the button for the settings looks: as the kit's own places above it, though it is not one of them.
struct Look {
    item: Style,
    icon: Style,
    text: Style,
}
fn like_a_place() -> Look {
    match kit() {
        Kit::Material => Look { item: RAIL_ITEM, icon: RAIL_ICON, text: RAIL_TEXT },
        Kit::Apple => Look { item: APPLE_ITEM, icon: APPLE_ICON, text: LINE_TEXT },
        Kit::Windows => Look { item: WINDOWS_ITEM, icon: LINE_ICON, text: LINE_TEXT },
    }
}

fn places(filters: &[FilterRow]) -> Vec<Place> {
    let icon = |filter| match filter {
        Filter::All => list(),
        Filter::Open => circle(),
        Filter::Done => circle_check(),
    };
    filters.iter().map(|f| Place::new(f.filter.title(), icon(f.filter)).count(f.count)).collect()
}

const AROUND: Style = css! { display: flex; flex-direction: column; min-height: 0; app-region: drag;
    @media (max-width: 560px) { grid-row: 2; }
};
const SIDE: Style = css! {
    display: flex; flex-direction: column; flex: 1; gap: 8px; min-height: 0; app-region: drag;
    padding: 18px 0 12px; padding-top: max(18px, env(titlebar-height));
    padding-bottom: max(12px, env(safe-area-inset-bottom)); padding-left: env(safe-area-inset-left);
    background: $soft; border-right: 1px solid $border;
    @media (max-width: 560px) {
        flex-direction: row; align-items: center; gap: 0; padding: 6px 4px; padding-bottom: max(6px, env(safe-area-inset-bottom));
        border-right: none; border-top: 1px solid $border;
    }
};
/// The room of the bar at the top of a phone or tablet. At the bottom of a phone there is none.
const UNDER_BAR: Style = css! {
    flex-shrink: 0; height: env(safe-area-inset-top); margin-bottom: -8px;
    @media (max-width: 560px) { display: none; }
};
/// The kit's sidebar, rail or pane, on the surface of this box.
const PLACES: Style = css! {
    flex: 1; min-height: 0; background: transparent; border-right: 0px solid $border;
    // A kit's navigation may float by itself. Here it is all of the sidebar that does.
    margin: 0; box-shadow: none; backdrop-filter: none; glass: none;
    @media (max-width: 560px) { flex-direction: row; justify-content: space-around; gap: 0; width: auto; min-width: 0; padding: 0; }
};
const SETTINGS: Style = css! {
    display: flex; align-items: center; flex-shrink: 0; cursor: default;
    &:hover { background: $border; } &:focus-visible { outline: 2px solid $accent; outline-offset: -2px; }
};
const RAIL_ITEM: Style = css! {
    flex-direction: column; justify-content: center; align-self: center; gap: 4px; width: 80px; height: 64px; border-radius: 12px;
    @media (max-width: 560px) { width: 72px; }
};
const RAIL_ICON: Style = css! { width: 24px; height: 24px; margin: 4px 0; color: $text-2; };
const RAIL_TEXT: Style = css! {
    font-family: $sans; font-size: 12px; line-height: 16px; font-weight: 500; letter-spacing: 0.5px; color: $text-2;
    white-space: nowrap;
};
const APPLE_ITEM: Style = css! {
    justify-content: flex-start; gap: 8px; height: 28px; margin: 0 8px; padding: 0 8px; border-radius: 10px;
    @media (max-width: 560px) { margin: 0; }
};
const APPLE_ICON: Style = css! { width: 16px; height: 16px; color: $accent; };
const WINDOWS_ITEM: Style = css! {
    justify-content: flex-start; gap: 14px; height: 36px; margin: 0 4px; padding: 0 12px; border-radius: 4px;
    @media (max-width: 560px) { margin: 0; padding: 0 8px; }
};
const LINE_ICON: Style = css! { width: 16px; height: 16px; color: $ink; };
/// Beside the icon there is no room for it on a phone.
const LINE_TEXT: Style = css! {
    font-family: $sans; font-size: $text-size; color: $ink; white-space: nowrap;
    @media (max-width: 560px) { display: none; }
};
const PANEL: Style = css! { width: 320px; };
const LINE: Style =
    css! { display: flex; align-items: center; justify-content: space-between; gap: 16px; margin-top: 12px; };
const NAME: Style = css! { font-family: $sans; font-size: $text-size; color: $ink; };

stories! { title: "Components/All", rows: { "Sidebar": [some_done] } }

#[story]
fn some_done() -> Story<Sidebar> {
    let row = |filter, count, chosen| FilterRow { filter, count, chosen };
    Story::of(SidebarStub {
        filters: vec![row(Filter::All, 5, false), row(Filter::Open, 3, true), row(Filter::Done, 2, false)].into(),
        ..Default::default()
    })
    .size(200.0, 320.0)
}

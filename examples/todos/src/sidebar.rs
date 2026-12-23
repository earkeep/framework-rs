use earkeep_framework::prelude::*;
use earkeep_framework_native::{Button, Kind, Navigation, Place, floating};

use crate::{
    icons::{circle, circle_check, list, moon, sun},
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

#[derive(Default)]
pub struct Sidebar;

#[component]
impl View for Sidebar {
    type Vm = dyn SidebarViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        view! {
            // The window is also moved by the room around a sidebar that floats.
            <box style={AROUND}>
                <box style={SIDE.then(&floating())}>
                    <text style={BRAND} role="heading">"Todos"</text>
                    <Navigation
                        label="Lists" style={PLACES} places={places(&vm.filters())}
                        bind={Value::new(vm.filters().iter().position(|f| f.chosen).unwrap_or(0))}
                        on:change={|i: usize| vm.choose(Filter::EACH[i])}
                    />
                    <Button
                        kind={Kind::Plain} style={THEME} icon={if vm.dark() { sun() } else { moon() }}
                        label={if vm.dark() { "Use light colours" } else { "Use dark colours" }}
                        on:click={vm.toggle_theme}
                    >
                        {if vm.dark() { "Light" } else { "Dark" }}
                    </Button>
                </box>
            </box>
        }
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

const AROUND: Style = css! { display: flex; flex-direction: column; min-height: 0; app-region: drag; };
const SIDE: Style = css! {
    display: flex; flex-direction: column; flex: 1; gap: 8px; min-height: 0; app-region: drag;
    padding: 18px 0 12px; padding-top: max(18px, env(titlebar-height));
    background: $soft; border-right: 1px solid $border;
    @media (max-width: 560px) {
        flex-direction: row; flex-wrap: wrap; align-items: center; justify-content: space-between; padding: 6px 12px;
        min-height: env(titlebar-height);
        padding-left: max(12px, env(titlebar-inset-left)); padding-right: max(12px, env(titlebar-inset-right));
        border-right: none; border-bottom: 1px solid $border;
    }
};
const BRAND: Style = css! {
    padding: 0 18px; font-family: $sans; font-size: $title-size; font-weight: 700;
    @media (max-width: 560px) { display: none; }
};
/// The kit's sidebar, rail or pane, on the surface of this box.
const PLACES: Style = css! {
    flex: 1; min-height: 0; background: transparent; border-right: 0px solid $border;
    // A kit's navigation may float by itself. Here it is all of the sidebar that does.
    margin: 0; box-shadow: none; backdrop-filter: none; glass: none;
    @media (max-width: 560px) { flex: none; flex-direction: row; width: auto; padding: 0; }
};
const THEME: Style = css! {
    align-self: flex-start; margin: 0 8px;
    @media (max-width: 560px) { margin: 0; margin-left: auto; }
};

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

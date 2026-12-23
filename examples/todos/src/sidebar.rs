use earkeep_framework::prelude::*;

use crate::{
    icons::{MOON, SUN},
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
            <box style={SIDE} role="navigation" label="Lists">
                <text style={BRAND} role="heading">"Todos"</text>
                <box style={FILTERS}>
                    {repeat(vm.filters(), |f| f.filter, |f| view! {
                        <button
                            label={format!("{}, {}", f.filter.title(), f.count)}
                            style={[FILTER, if f.chosen { CHOSEN } else { Style::NONE }]}
                            on:click={|_| vm.choose(f.filter)}
                        >
                            <text>{f.filter.title()}</text>
                            <text style={COUNT}>{f.count}</text>
                        </button>
                    })}
                </box>
                <button
                    style={THEME}
                    label={if vm.dark() { "Use light colours" } else { "Use dark colours" }}
                    on:click={vm.toggle_theme}
                >
                    <icon path={if vm.dark() { SUN } else { MOON }} stroke={2.0} />
                    <text>{if vm.dark() { "Light" } else { "Dark" }}</text>
                </button>
            </box>
        }
    }
}

const SIDE: Style = css! {
    display: flex; flex-direction: column; gap: 14px; padding: 18px 12px; app-region: drag;
    padding-top: max(18px, env(titlebar-height));
    background: $soft; border-right: 1px solid $border;
    @media (max-width: 560px) {
        flex-direction: row; align-items: center; padding: 8px 12px; min-height: env(titlebar-height);
        padding-left: max(12px, env(titlebar-inset-left)); padding-right: max(12px, env(titlebar-inset-right));
        border-right: none; border-bottom: 1px solid $border;
    }
};
const BRAND: Style = css! {
    padding: 0 10px; font-size: 18px; font-weight: 700;
    @media (max-width: 560px) { display: none; }
};
const FILTERS: Style = css! {
    display: flex; flex-direction: column; gap: 2px; flex: 1;
    @media (max-width: 560px) { flex-direction: row; }
};
const FILTER: Style = css! {
    justify-content: space-between; padding: 8px 10px; border-radius: $radius; font-weight: 400;
    transition: background 120ms ease-out;
    &:hover { background: $border; }
};
const CHOSEN: Style = css! {
    background: $accent-soft; color: $accent; font-weight: 600;
    &:hover { background: $accent-soft; }
};
const COUNT: Style = css! { color: $text-2; font-size: 12px; };
const THEME: Style = css! {
    justify-content: flex-start; padding: 8px 10px; border-radius: $radius; color: $text-2; font-weight: 400;
    &:hover { background: $border; }
};

stories! { title: "Components/Sidebar" }

#[story]
fn some_done() -> Story<Sidebar> {
    let row = |filter, count, chosen| FilterRow { filter, count, chosen };
    Story::of(SidebarStub {
        filters: vec![row(Filter::All, 5, false), row(Filter::Open, 3, true), row(Filter::Done, 2, false)].into(),
        ..Default::default()
    })
    .size(200.0, 320.0)
}

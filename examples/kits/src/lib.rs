//! The same page in three kits, and what a few tokens do to each.

#[path = "apple/mod.rs"]
mod apple_components;
mod catalog;
pub mod icons;
#[path = "material/mod.rs"]
mod material_components;
pub mod page;
pub mod settings;
mod windows;

use earkeep_framework::prelude::*;
use earkeep_framework_apple::{SearchField, Stepper};
use earkeep_framework_fluent::{Checkbox, Expander};
use earkeep_framework_gallery::Kit;
use earkeep_framework_material::{Chip, Fab};
use page::{LINE, WIDE};
use settings::Settings;

page::page!(apple, earkeep_framework_apple, "Apple", "Apple/Pages", AppleExtras);
page::page!(material, earkeep_framework_material, "Material", "Material/Pages", MaterialExtras);
page::page!(fluent, earkeep_framework_fluent, "Windows", "Windows/Pages", WindowsExtras);

/// For the switch in the gallery.
pub static KITS: [Kit; 3] = [
    Kit {
        name: "Apple",
        light: earkeep_framework_apple::token::light,
        dark: earkeep_framework_apple::token::dark,
        find: earkeep_framework_apple::token::find,
    },
    Kit {
        name: "Material",
        light: earkeep_framework_material::token::light,
        dark: earkeep_framework_material::token::dark,
        find: earkeep_framework_material::token::find,
    },
    Kit {
        name: "Windows",
        light: earkeep_framework_fluent::token::light,
        dark: earkeep_framework_fluent::token::dark,
        find: earkeep_framework_fluent::token::find,
    },
];

pub struct AppleExtras {
    copies: Value<i32>,
    text: Value<String>,
}
impl Default for AppleExtras {
    fn default() -> Self {
        Self { copies: Value::new(2), text: Value::new("invoices".into()) }
    }
}
#[component]
impl View for AppleExtras {
    fn render(self: Rc<Self>) -> Template {
        view! {
            <box style={LINE}>
                <Stepper label="Copies" bind={self.copies.clone()} max={9} />
                <SearchField bind={self.text.clone()} style={WIDE} />
            </box>
        }
    }
}

pub struct MaterialExtras {
    unread: Value<bool>,
    with_files: Value<bool>,
}
impl Default for MaterialExtras {
    fn default() -> Self {
        Self { unread: Value::new(true), with_files: Value::default() }
    }
}
#[component]
impl View for MaterialExtras {
    fn render(self: Rc<Self>) -> Template {
        view! {
            <box style={LINE}>
                <Fab icon={icons::plus()} label="Compose" />
                <Fab icon={icons::form()} label="Write" extended />
                <Chip label="Unread" bind={self.unread.clone()} />
                <Chip label="With files" bind={self.with_files.clone()} />
            </box>
        }
    }
}

pub struct WindowsExtras {
    is_open: Value<bool>,
    logs: Value<bool>,
}
impl Default for WindowsExtras {
    fn default() -> Self {
        Self { is_open: Value::new(true), logs: Value::default() }
    }
}
#[component]
impl View for WindowsExtras {
    fn render(self: Rc<Self>) -> Template {
        view! {
            <Expander title="Advanced" detail="For those who know" icon={icons::sliders()} open={self.is_open.clone()}>
                <Checkbox label="Write a log" bind={self.logs.clone()} />
            </Expander>
        }
    }
}

#[view_model]
pub trait KitsViewModel {
    fn settings(&self) -> Settings;
}
pub struct KitsVm {
    settings: Rc<Settings>,
}
#[service]
impl KitsVm {
    pub fn new(settings: Rc<Settings>) -> Self {
        Self { settings }
    }
}
impl KitsViewModel for KitsVm {
    fn settings(&self) -> Settings {
        (*self.settings).clone()
    }
}
container! {
    pub Kits { needs: [Settings], provides: [KitsVm => dyn KitsViewModel] }
}

/// The window: the page of the chosen kit.
#[derive(Default)]
pub struct KitsApp {
    place: Value<usize>,
}
#[component(container = Kits)]
impl View for KitsApp {
    type Vm = dyn KitsViewModel;
    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        view! {
            {match vm.settings().kit.get() {
                0 => view! { <apple::Page settings={vm.settings()} place={self.place.clone()} /> },
                1 => view! { <material::Page settings={vm.settings()} place={self.place.clone()} /> },
                _ => view! { <fluent::Page settings={vm.settings()} place={self.place.clone()} /> },
            }}
        }
    }
}

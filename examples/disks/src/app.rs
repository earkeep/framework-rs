use earkeep_framework::prelude::*;

use crate::{
    disk::{Disk, FakeDisk},
    list::{PartList, PartsViewModel, PartsVm},
    map::Map,
    model::DiskModel,
    top::{Top, TopViewModel, TopVm},
};

container! {
    pub DiskAppContainer {
        needs: [dyn Disk],
        provides: [DiskModel, TopVm => dyn TopViewModel, PartsVm => dyn PartsViewModel],
    }
}

/// What the app gets from outside.
#[derive(Boundary)]
pub struct Outside {
    pub disk: Rc<dyn Disk>,
}

container! {
    /// The same for stories and tests.
    pub TestOutside { provides: [FakeDisk => dyn Disk] }
}

#[derive(Default)]
pub struct DiskApp;

#[component(container = DiskAppContainer)]
impl View for DiskApp {
    type Vm = dyn TopViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        view! {
            <box style={SHELL} on:keydown$window={|e| if &*e.key.key == "Backspace" { vm.up() }}>
                <Top />
                <box style={BODY}>
                    <PartList />
                    <Map />
                </box>
            </box>
        }
    }
}

const SHELL: Style = css! { display: flex; flex-direction: column; height: 100%; };
const BODY: Style = css! {
    flex: 1; min-height: 0; display: grid; grid-template-columns: 320px minmax(0, 1fr); grid-template-rows: minmax(0, 1fr);
    @media (max-width: 640px) {
        grid-template-columns: minmax(0, 1fr); grid-template-rows: minmax(0, 2fr) minmax(0, 3fr);
    }
};

stories! { title: "App" }

#[story]
pub fn whole_app() -> Story<DiskApp> {
    Story::real::<TestOutside>().size(980.0, 640.0)
}
#[story]
fn narrow_window() -> Story<DiskApp> {
    whole_app().size(440.0, 680.0)
}

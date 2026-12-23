use earkeep_framework::prelude::*;

use crate::{
    edit::{EditDialog, EditViewModel, EditVm},
    item::{TodoItemViewModel, TodoItemVm},
    list::{TodoList, TodoListViewModel, TodoListVm},
    model::{Appearance, TodoModel},
    sidebar::{Sidebar, SidebarViewModel, SidebarVm},
    storage::{FakeStorage, Storage},
};

container! {
    pub TodoAppContainer {
        needs: [dyn Storage, Appearance],
        provides: [
            TodoModel,
            TodoAppVm => dyn TodoAppViewModel,
            SidebarVm => dyn SidebarViewModel,
            TodoListVm => dyn TodoListViewModel,
            TodoItemVm => dyn TodoItemViewModel,
            EditVm => dyn EditViewModel,
        ],
    }
}

/// What the app gets from outside.
#[derive(Boundary)]
pub struct Outside {
    pub storage: Rc<dyn Storage>,
    pub appearance: Rc<Appearance>,
}

container! {
    /// The same for stories and tests.
    pub TestOutside { provides: [FakeStorage => dyn Storage, Appearance] }
}

#[view_model]
pub trait TodoAppViewModel {
    fn editing(&self) -> Option<u32>;
}
pub struct TodoAppVm {
    model: Rc<TodoModel>,
}
#[service]
impl TodoAppVm {
    pub fn new(model: Rc<TodoModel>) -> Self {
        Self { model }
    }
}
impl TodoAppViewModel for TodoAppVm {
    fn editing(&self) -> Option<u32> {
        self.model.editing.get()
    }
}

#[derive(Default)]
pub struct TodoApp;

#[component(container = TodoAppContainer)]
impl View for TodoApp {
    type Vm = dyn TodoAppViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        view! {
            <box style={SHELL}>
                <Sidebar />
                <TodoList />
                {vm.editing().map(|id| view! { <EditDialog id={id} /> })}
            </box>
        }
    }
}

const SHELL: Style = css! {
    display: grid; height: 100%;
    grid-template-columns: 200px minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    @media (max-width: 560px) {
        grid-template-columns: minmax(0, 1fr);
        grid-template-rows: auto minmax(0, 1fr);
    }
};

stories! { title: "App" }

/// Everything real except the file.
#[story]
pub fn whole_app() -> Story<TodoApp> {
    Story::real::<TestOutside>().size(760.0, 480.0)
}

#[story]
fn narrow_window() -> Story<TodoApp> {
    whole_app().size(400.0, 560.0)
}

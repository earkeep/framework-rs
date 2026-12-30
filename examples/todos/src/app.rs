use earkeep_framework::prelude::*;

use crate::{
    edit::{EditDialog, EditStub, EditViewModel, EditVm},
    item::{TodoItem, TodoItemStub, TodoItemViewModel, TodoItemVm},
    list::{TodoList, TodoListStub, TodoListViewModel, TodoListVm},
    model::{Appearance, Filter, Todo, TodoModel},
    sidebar::{FilterRow, Sidebar, SidebarStub, SidebarViewModel, SidebarVm},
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

#[view(container = TodoAppContainer)]
impl View for TodoApp {
    type Vm = ();

    fn render(self: Rc<Self>, _: Rc<()>) -> Template {
        template! { <Page /> }
    }
}

/// All of the window. The app only adds what it needs, so stories can show it in any state.
#[derive(Default)]
pub struct Page;

#[view(needs(dyn SidebarViewModel, dyn TodoListViewModel, dyn TodoItemViewModel, dyn EditViewModel))]
impl View for Page {
    type Vm = dyn TodoAppViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        template! {
            <box style={SHELL}>
                <Sidebar />
                <TodoList />
                {vm.editing().map(|id| template! { <EditDialog id={id} /> })}
            </box>
        }
    }
}

const SHELL: Style = css! {
    display: grid; height: 100%;
    grid-template-columns: auto minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    @media (max-width: 560px) {
        grid-template-columns: minmax(0, 1fr);
        // The list, and the bar with the filters below it.
        grid-template-rows: minmax(0, 1fr) auto;
    }
};

stories! {
    title: "Screens/Todos",
    rows: {
        "The app": [whole_app, one_left_to_do, editing],
        "On a phone": [typing],
        "Nothing to show": [empty, being_read, damaged],
    },
}

/// Everything real except the file.
#[story]
pub fn whole_app() -> Story<TodoApp> {
    Story::real::<TestOutside>().size(760.0, 480.0).without_titlebar()
}

/// With the keyboard open on a phone, and something written.
#[story]
pub fn typing() -> Story<TodoApp> {
    whole_app()
        .with_keyboard()
        .under_keyboard()
        .size(393.0, 852.0)
        .after(|page| page.tap(Role::TextBox, "New todo"))
        .after(|page| page.type_text("Call the bank"))
}

/// The window over made-up todos, in a state that one would have to wait or click for.
fn screen(filter: Filter, todos: &[(&str, bool)], loaded: Op<()>, editing: Option<u32>) -> Story<Page> {
    let todos: Vec<_> = todos.iter().zip(1..).map(|((title, done), id)| Todo::titled(id, title, *done)).collect();
    let count = |f: Filter| todos.iter().filter(|t| f.takes(t)).count();
    let filters: Vec<_> = Filter::EACH.map(|f| FilterRow { filter: f, count: count(f), chosen: f == filter }).into();
    let items: Vec<_> = todos.iter().filter(|t| filter.takes(t)).cloned().collect();
    let left = count(Filter::Open);
    let has_done = count(Filter::Done) > 0;
    let title = match filter {
        Filter::All => "Everything",
        Filter::Open => "Still to do",
        Filter::Done => "Done",
    };
    Story::of(TodoAppStub { editing: editing.into() })
        .nested::<Sidebar, _>(move |_| SidebarStub { filters: filters.clone().into(), ..Default::default() })
        .nested::<TodoList, _>(move |_| TodoListStub {
            title: title.into(),
            items: items.clone().into(),
            left: left.into(),
            has_done: has_done.into(),
            loaded: loaded.clone().into(),
            ..Default::default()
        })
        .nested::<TodoItem, _>(|p| {
            let todo = p.todo();
            TodoItemStub { title: todo.title.get().into(), done: todo.done.get().into(), ..Default::default() }
        })
        .nested::<EditDialog, _>(|_| EditStub {
            title: Value::new("Buy milk".to_owned()),
            notes: Value::new("Two litres.".to_owned()),
            can_save: true.into(),
            ..Default::default()
        })
        .size(760.0, 480.0)
        .without_titlebar()
}

const SOME: &[(&str, bool)] = &[("Buy milk", false), ("Water the plants", true), ("Write to Alex", false)];

#[story]
fn one_left_to_do() -> Story<Page> {
    screen(Filter::Open, SOME, Op::Done(()), None)
}
#[story]
fn editing() -> Story<Page> {
    screen(Filter::All, SOME, Op::Done(()), Some(1))
}
#[story]
fn empty() -> Story<Page> {
    screen(Filter::All, &[], Op::Done(()), None)
}
#[story]
fn being_read() -> Story<Page> {
    screen(Filter::All, &[], Op::Running, None)
}
#[story]
fn damaged() -> Story<Page> {
    let error = "todos.json is damaged: expected value at line 1".to_owned();
    screen(Filter::All, &[], Op::Failed(error), None)
}

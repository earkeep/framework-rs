use earkeep_framework::prelude::*;
use earkeep_framework_native::{Banner, Button, Kind, Rows, Spinner, TextField, Tone};

use crate::{
    item::{TodoItem, TodoItemStub, TodoItemViewModel},
    model::{Filter, Todo, TodoModel},
    theme::token,
};

#[view_model]
pub trait TodoListViewModel {
    fn title(&self) -> &'static str;
    fn items(&self) -> Vec<Rc<Todo>>;
    fn left(&self) -> usize;
    fn has_done(&self) -> bool;
    fn loaded(&self) -> Op<()>;
    fn save_error(&self) -> Option<String>;
    fn draft(&self) -> &Value<String>;
    fn add(&self);
    fn clear_done(&self);
}

pub struct TodoListVm {
    draft: Value<String>,
    model: Rc<TodoModel>,
}
#[service]
impl TodoListVm {
    pub fn new(model: Rc<TodoModel>) -> Self {
        Self { draft: Value::default(), model }
    }
}
impl TodoListViewModel for TodoListVm {
    fn title(&self) -> &'static str {
        match self.model.filter.get() {
            Filter::All => "Everything",
            Filter::Open => "Still to do",
            Filter::Done => "Done",
        }
    }
    fn items(&self) -> Vec<Rc<Todo>> {
        let filter = self.model.filter.get();
        self.model.todos.snapshot().into_iter().filter(|t| filter.takes(t)).collect()
    }
    #[computed]
    fn left(&self) -> usize {
        self.model.count(Filter::Open)
    }
    #[computed]
    fn has_done(&self) -> bool {
        self.model.count(Filter::Done) > 0
    }
    fn loaded(&self) -> Op<()> {
        self.model.loaded.get()
    }
    fn save_error(&self) -> Option<String> {
        self.model.save_error.get()
    }
    fn draft(&self) -> &Value<String> {
        &self.draft
    }
    fn add(&self) {
        let title = self.draft.get().trim().to_owned();
        if !title.is_empty() {
            self.model.add(&title);
            self.draft.set(String::new());
        }
    }
    fn clear_done(&self) {
        self.model.clear_done();
    }
}

#[derive(Default)]
pub struct TodoList;

#[view(needs(dyn TodoItemViewModel))]
impl View for TodoList {
    type Vm = dyn TodoListViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        template! {
            <box style={MAIN} role="main" label={vm.title()}>
                <box style={HEAD}>
                    <text style={TITLE} role="heading">{vm.title()}</text>
                    {vm.has_done().then(|| template! {
                        <Button kind={Kind::Plain} on:click={vm.clear_done}>"Clear done"</Button>
                    })}
                </box>
                <form style={FORM} on:submit={vm.add}>
                    <TextField
                        label="New todo" bare placeholder="What is there to do?" style={FIELD}
                        bind={vm.draft().clone()} autofocus shortcut="cmd+n"
                    />
                    <Button kind={Kind::Primary} style={ADD} disabled={vm.draft().get().trim().is_empty()} on:click={vm.add}>"Add"</Button>
                </form>
                {match vm.loaded() {
                    Op::Idle | Op::Running => template! {
                        <box style={WAIT}><Spinner /><text style={EMPTY}>"Loading…"</text></box>
                    },
                    Op::Failed(error) => template! { <Banner title={error} tone={Tone::Danger} /> },
                    Op::Done(()) => template! {
                        <box style={ROWS}>
                            <Rows label="Todos">
                                {repeat(vm.items(), |t| t.id, |t| template! { <TodoItem todo={t} /> })}
                            </Rows>
                            {vm.items().is_empty().then(|| template! { <text style={EMPTY}>"Nothing here."</text> })}
                        </box>
                        <text style={FOOT} role="status">
                            {match vm.left() { 0 => "All done".to_owned(), 1 => "1 left".to_owned(), n => format!("{n} left") }}
                        </text>
                    },
                }}
                {vm.save_error().map(|error| template! { <Banner title={error} tone={Tone::Danger} /> })}
            </box>
        }
    }
}

const MAIN: Style = css! {
    display: flex; flex-direction: column; gap: 14px; padding: 0 24px 14px; min-width: 0; min-height: 0;
    padding-top: env(safe-area-inset-top); padding-right: max(24px, env(safe-area-inset-right));
    padding-bottom: max(14px, env(safe-area-inset-bottom));
    // Below it is the bar with the filters, which leaves the room.
    @media (max-width: 560px) { grid-row: 1; padding-bottom: 14px; }
};
const HEAD: Style = css! {
    display: flex; align-items: center; justify-content: space-between; min-height: 52px; padding-top: 20px; app-region: drag;
    // Beside the buttons of the window, and below them when it is narrow.
    @media (min-width: 561px) { padding-right: env(titlebar-inset-right); }
    @media (max-width: 560px) { padding-top: max(20px, env(titlebar-height)); }
};
const TITLE: Style = css! { font-family: $sans; font-size: 24px; font-weight: 700; letter-spacing: -0.2px; };
const FORM: Style = css! { display: flex; align-items: center; gap: 8px; };
const FIELD: Style = css! { flex: 1; min-width: 0; };
/// As high as the field, which differs between the kits.
const ADD: Style = css! { align-self: stretch; height: auto; };
const ROWS: Style = css! {
    display: flex; flex-direction: column; flex: 1; min-height: 0; overflow-y: auto;
    // Room for the focus ring, which the list would cut off.
    margin: -4px; padding: 4px;
    // The keyboard lies over what is below, and over the end of the list.
    padding-bottom: max(4px, env(keyboard-inset-height));
};
const WAIT: Style = css! { display: flex; flex-direction: column; align-items: center; flex: 1; padding-top: 40px; };
const EMPTY: Style =
    css! { padding: 40px 0; font-family: $sans; font-size: $text-size; color: $text-2; text-align: center; };
const FOOT: Style = css! { font-family: $sans; font-size: $text-size; color: $text-2; };

stories! {
    title: "Components/All",
    rows: {
        "With todos": [with_items, many],
        "Nothing to show": [nothing, loading, cannot_be_read],
    },
}

fn rows(items: Vec<Rc<Todo>>) -> Story<TodoList> {
    Story::of(TodoListStub {
        title: "Everything".into(),
        left: items.iter().filter(|t| !t.done.get()).count().into(),
        items: items.into(),
        loaded: Op::Done(()).into(),
        ..Default::default()
    })
    .nested::<TodoItem, _>(|p| {
        let todo = p.todo();
        TodoItemStub { title: todo.title.get().into(), done: todo.done.get().into(), ..Default::default() }
    })
}

#[story]
pub fn with_items() -> Story<TodoList> {
    rows(vec![Todo::titled(1, "Buy milk", false), Todo::titled(2, "Water the plants", true)])
}
#[story]
fn nothing() -> Story<TodoList> {
    rows(vec![])
}
#[story]
fn many() -> Story<TodoList> {
    rows((1..=30).map(|i| Todo::titled(i, &format!("Todo number {i}"), i % 3 == 0)).collect())
}
#[story]
fn loading() -> Story<TodoList> {
    Story::of(TodoListStub { title: "Everything".into(), loaded: Op::Running.into(), ..Default::default() })
}
#[story]
fn cannot_be_read() -> Story<TodoList> {
    let loaded = Op::Failed("todos.json is damaged: expected value at line 1".to_owned());
    Story::of(TodoListStub { title: "Everything".into(), loaded: loaded.into(), ..Default::default() })
}

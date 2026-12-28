use earkeep_framework::prelude::*;
use earkeep_framework_native::{Checkbox, IconButton, Row};

use crate::{
    icons::{pencil, trash},
    model::{Todo, TodoModel},
    theme::token,
};

#[derive(Props)]
pub struct TodoItemProps {
    pub todo: Rc<Todo>,
}

#[view_model]
pub trait TodoItemViewModel {
    fn title(&self) -> String;
    fn has_notes(&self) -> bool;
    fn done(&self) -> bool;
    fn toggle(&self);
    fn edit(&self);
    fn delete(&self);
}

/// Each row has one of its own, made from the row's props.
pub struct TodoItemVm {
    props: Props<TodoItemProps>,
    model: Rc<TodoModel>,
}
#[service]
impl TodoItemVm {
    pub fn new(props: Props<TodoItemProps>, model: Rc<TodoModel>) -> Self {
        Self { props, model }
    }
}
impl TodoItemViewModel for TodoItemVm {
    fn title(&self) -> String {
        self.props.todo().title.get()
    }
    fn has_notes(&self) -> bool {
        !self.props.todo().notes.get().trim().is_empty()
    }
    fn done(&self) -> bool {
        self.props.todo().done.get()
    }
    fn toggle(&self) {
        self.props.todo().done.toggle();
    }
    fn edit(&self) {
        self.model.editing.set(Some(self.props.todo().id));
    }
    fn delete(&self) {
        self.model.delete(self.props.todo().id);
    }
}

#[derive(Default)]
pub struct TodoItem {
    hovered: Value<bool>,
}

#[view]
impl View for TodoItem {
    type Vm = dyn TodoItemViewModel;
    type Props = TodoItemProps;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        template! {
            <box
                style={ITEM}
                on:pointerenter={|_| self.hovered.set(true)}
                on:pointerleave={|_| self.hovered.set(false)}
                on:dblclick={vm.edit}
            >
                <Row
                    title={vm.title()} detail={if vm.has_notes() { "has notes" } else { "" }}
                    title_style={if vm.done() { TITLE.then(&DONE) } else { TITLE }} leading={tick(&vm)}
                >
                    <box style={[ACTIONS, if self.hovered.get() { SHOWN } else { Style::NONE }]}>
                        <IconButton icon={pencil()} label="Edit" on:click={vm.edit} />
                        <IconButton icon={trash()} label="Delete" on:click={vm.delete} />
                    </box>
                </Row>
            </box>
        }
    }
}

fn tick(vm: &Rc<dyn TodoItemViewModel>) -> Children {
    let vm = vm.clone();
    Children::new(move || {
        let vm = vm.clone();
        template! {
            <Checkbox
                label="Done" bare bind={Value::new(vm.done())} on:change={|_: bool| vm.toggle()}
            />
        }
    })
}

const ITEM: Style = css! {
    display: flex; flex-direction: column; flex-shrink: 0; min-height: $row;
    transition: opacity 160ms ease-out, transform 160ms ease-out;
    @starting { opacity: 0; transform: translateY(-6px); }
};
const TITLE: Style = css! { max-width: 100%; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; };
const DONE: Style = css! { color: $text-2; text-decoration: line-through; };
/// Faded and not hidden, so that Tab and a screen reader find the buttons without a mouse.
const ACTIONS: Style = css! { display: flex; gap: 2px; opacity: 0.35; transition: opacity 120ms; };
const SHOWN: Style = css! { opacity: 1; };
stories! { title: "Components/All", rows: { "A todo": [open, open_plain, done, long_title] } }

fn story(stub: TodoItemStub) -> Story<TodoItem> {
    Story::of(stub).props(TodoItemProps { todo: Todo::titled(1, "", false) }).size(420.0, 76.0)
}
#[story]
fn open() -> Story<TodoItem> {
    story(TodoItemStub { title: "Buy milk".into(), has_notes: true.into(), ..Default::default() })
}
/// Another way to show the same.
#[story(variant_of = open, label = "Without a hint")]
fn open_plain() -> Story<TodoItem> {
    story(TodoItemStub { title: "Buy milk".into(), ..Default::default() })
}
#[story]
fn done() -> Story<TodoItem> {
    story(TodoItemStub { title: "Water the plants".into(), done: true.into(), ..Default::default() })
}
#[story]
fn long_title() -> Story<TodoItem> {
    let title = "A title that goes on for longer than there is room for in a row of this width";
    story(TodoItemStub { title: title.into(), ..Default::default() })
}

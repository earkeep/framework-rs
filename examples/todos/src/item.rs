use earkeep_framework::prelude::*;

use crate::{
    icons::{PENCIL, TRASH},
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

#[component]
impl View for TodoItem {
    type Vm = dyn TodoItemViewModel;
    type Props = TodoItemProps;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        view! {
            <box
                style={ROW}
                role="listitem"
                label={vm.title()}
                on:pointerenter={|_| self.hovered.set(true)}
                on:pointerleave={|_| self.hovered.set(false)}
                on:dblclick={vm.edit}
            >
                <checkbox label="Done" checked={vm.done()} on:change={vm.toggle} />
                <text style={[TITLE, if vm.done() { DONE } else { Style::NONE }]}>{vm.title()}</text>
                {vm.has_notes().then(|| view! { <text style={NOTES}>"has notes"</text> })}
                <box style={[ACTIONS, if self.hovered.get() { SHOWN } else { Style::NONE }]}>
                    <button style={ACTION} label="Edit" on:click={vm.edit}><icon path={PENCIL} stroke={2.0} /></button>
                    <button style={[ACTION, DANGER]} label="Delete" on:click={vm.delete}>
                        <icon path={TRASH} stroke={2.0} />
                    </button>
                </box>
            </box>
        }
    }
}

const ROW: Style = css! {
    display: flex; align-items: center; gap: 12px; min-height: $row; padding: 0 8px 0 14px; flex-shrink: 0;
    border-radius: $radius; background: $card; border: 1px solid $border;
    transition: border-color 120ms, opacity 160ms ease-out, transform 160ms ease-out;
    &:hover { border-color: $text-3; }
    @starting { opacity: 0; transform: translateY(-6px); }
};
const TITLE: Style = css! {
    flex: 1; min-width: 0; font-size: 15px;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
};
const DONE: Style = css! { color: $text-2; text-decoration: line-through; };
const NOTES: Style = css! { color: $text-2; font-size: 12px; };
/// Faded and not hidden, so that Tab and a screen reader find the buttons without a mouse.
const ACTIONS: Style = css! { display: flex; gap: 2px; opacity: 0.35; transition: opacity 120ms; };
const SHOWN: Style = css! { opacity: 1; };
const ACTION: Style = css! {
    width: 30px; height: 30px; border-radius: 7px; color: $text-2;
    &:hover { background: $soft; color: $ink; }
};
const DANGER: Style = css! { &:hover { color: $danger; } };

stories! { title: "Components/Todo" }

fn story(stub: TodoItemStub) -> Story<TodoItem> {
    Story::of(stub).props(TodoItemProps { todo: Todo::titled(1, "", false) }).size(420.0, 60.0)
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

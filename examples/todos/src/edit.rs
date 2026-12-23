use earkeep_framework::prelude::*;

use crate::{
    model::{Todo, TodoModel},
    theme::token,
};

#[derive(Props)]
pub struct EditProps {
    pub id: u32,
}

#[view_model]
pub trait EditViewModel {
    fn title(&self) -> &Value<String>;
    fn notes(&self) -> &Value<String>;
    fn can_save(&self) -> bool;
    fn save(&self);
    fn cancel(&self);
}

/// Edits a copy, so that Cancel has nothing to undo.
pub struct EditVm {
    title: Value<String>,
    notes: Value<String>,
    todo: Option<Rc<Todo>>,
    model: Rc<TodoModel>,
}
#[service]
impl EditVm {
    pub fn new(props: Props<EditProps>, model: Rc<TodoModel>) -> Self {
        let todo = model.todos.snapshot().into_iter().find(|t| t.id == props.id());
        let copy = |pick: fn(&Todo) -> String| Value::new(todo.as_deref().map(pick).unwrap_or_default());
        Self { title: copy(|t| t.title.get()), notes: copy(|t| t.notes.get()), todo, model }
    }
}
impl EditViewModel for EditVm {
    fn title(&self) -> &Value<String> {
        &self.title
    }
    fn notes(&self) -> &Value<String> {
        &self.notes
    }
    fn can_save(&self) -> bool {
        !self.title.get().trim().is_empty()
    }
    fn save(&self) {
        if let Some(todo) = self.todo.as_ref().filter(|_| self.can_save()) {
            todo.title.set(self.title.get().trim().to_owned());
            todo.notes.set(self.notes.get());
            self.model.editing.set(None);
        }
    }
    fn cancel(&self) {
        self.model.editing.set(None);
    }
}

#[derive(Default)]
pub struct EditDialog;

#[component]
impl View for EditDialog {
    type Vm = dyn EditViewModel;
    type Props = EditProps;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        view! {
            <layer modal label="Edit todo" style={BACKDROP} on:dismiss={vm.cancel}>
                <form style={DIALOG} on:submit={vm.save}>
                    <text role="heading" style={TITLE}>"Edit todo"</text>
                    <text style={NAME}>"Title"</text>
                    <input label="Title" bind={vm.title()} autofocus />
                    <text style={NAME}>"Notes"</text>
                    <textarea label="Notes" style={AREA} bind={vm.notes()} />
                    <box style={BUTTONS}>
                        <button style={CANCEL} on:click={vm.cancel}>"Cancel"</button>
                        <button style={SAVE} disabled={!vm.can_save()}>"Save"</button>
                    </box>
                </form>
            </layer>
        }
    }
}

const BACKDROP: Style = css! {
    display: flex; align-items: center; justify-content: center; padding: 20px; background: $backdrop;
    transition: opacity 140ms ease-out;
    @starting { opacity: 0; }
};
const DIALOG: Style = css! {
    display: flex; flex-direction: column; gap: 6px; width: 380px; max-width: 100%; padding: 20px;
    background: $paper; border: 1px solid $border; border-radius: 14px; box-shadow: 0 16px 48px rgba(0, 0, 0, 0.25);
    transition: transform 180ms ease-out;
    @starting { transform: translateY(10px) scale(0.98); }
};
const TITLE: Style = css! { font-size: 17px; font-weight: 700; };
const NAME: Style = css! { margin-top: 8px; color: $text-2; font-size: 12px; };
const AREA: Style = css! { height: 96px; };
const BUTTONS: Style = css! { display: flex; justify-content: flex-end; gap: 8px; margin-top: 12px; };
const CANCEL: Style = css! { padding: 8px 14px; border-radius: $radius; &:hover { background: $soft; } };
const SAVE: Style = css! {
    padding: 8px 18px; border-radius: $radius; background: $accent; color: $on-accent;
    &:hover { background: $accent-strong; }
    &:disabled { opacity: 0.45; }
};

stories! { title: "Components/Edit dialog" }

#[story]
fn filled() -> Story<EditDialog> {
    Story::of(EditStub {
        title: Value::new("Buy milk".to_owned()),
        notes: Value::new("Two litres.\nThe blue one.".to_owned()),
        can_save: true.into(),
        ..Default::default()
    })
    .props(EditProps { id: 1 })
    .size(480.0, 400.0)
}

use earkeep_framework::prelude::*;
use earkeep_framework_native::{Button, Dialog, Kind, TextField, dialog_actions};

use crate::model::{Todo, TodoModel};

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

#[view]
impl View for EditDialog {
    type Vm = dyn EditViewModel;
    type Props = EditProps;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        template! {
            <Dialog
                title="Edit todo" style={PANEL} open={Value::new(true)} on:dismiss={vm.cancel} actions={buttons(&vm)}
            >
                <form style={FIELDS} on:submit={vm.save}>
                    <TextField label="Title" bind={vm.title().clone()} autofocus />
                    <TextField label="Notes" bind={vm.notes().clone()} multiline />
                </form>
            </Dialog>
        }
    }
}

fn buttons(vm: &Rc<dyn EditViewModel>) -> Children {
    let vm = vm.clone();
    Children::new(move || {
        let (cancel, save, can) = (vm.clone(), vm.clone(), vm.clone());
        dialog_actions([
            template! { <Button on:click={|_| cancel.cancel()}>"Cancel"</Button> },
            template! {
                <Button kind={Kind::Primary} disabled={!can.can_save()} on:click={|_| save.save()}>"Save"</Button>
            },
        ])
    })
}

const PANEL: Style = css! { width: 380px; };
const FIELDS: Style = css! { display: flex; flex-direction: column; gap: 14px; margin-top: 12px; };

stories! { title: "Components/All", rows: { "Edit dialog": [filled] } }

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

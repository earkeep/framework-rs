//! The properties at the top of the file.

use earkeep_framework::prelude::*;
use earkeep_framework_native::{Card, Checkbox, TextField};

use crate::{editor::Mode, md::frontmatter::Field, model::DocModel, theme::token};

#[view_model]
pub trait PropertiesViewModel {
    fn fields(&self) -> Vec<(String, Field)>;
    /// Only while editing: a property cannot hold a suggestion.
    fn can_change(&self) -> bool;
    fn set(&self, key: String, to: String);
}
pub struct PropertiesVm {
    model: Rc<DocModel>,
}
#[service]
impl PropertiesVm {
    pub fn new(model: Rc<DocModel>) -> Self {
        Self { model }
    }
}
impl PropertiesViewModel for PropertiesVm {
    #[computed]
    fn fields(&self) -> Vec<(String, Field)> {
        self.model.read(|e| e.fields()).unwrap_or_default()
    }
    #[computed]
    fn can_change(&self) -> bool {
        self.model.read(|e| e.mode() == Mode::Edit && e.can_change()).unwrap_or(false)
    }
    fn set(&self, key: String, to: String) {
        self.model.change(|e| e.set_field(&key, &to));
        self.model.write();
    }
}

#[derive(Default)]
pub struct Properties;

#[view]
impl View for Properties {
    type Vm = dyn PropertiesViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        template! {
            {(!vm.fields().is_empty()).then(|| template! {
                <box style={GROUP} role="group" label="Properties">
                    <Card style={GRID}>
                        {repeat(vm.fields(), |(key, _)| key.clone(), |(key, field)| template! {
                            <text style={KEY}>{key.clone()}</text>
                            {value(&key, &field, &vm)}
                        })}
                    </Card>
                </box>
            })}
        }
    }
}

fn value(key: &str, field: &Field, vm: &Rc<dyn PropertiesViewModel>) -> Template {
    let (key, vm) = (key.to_owned(), vm.clone());
    match field.clone() {
        Field::Bool(on) => template! {
            <Checkbox
                label={key.clone()} bare disabled={!vm.can_change()} bind={Value::new(on)}
                on:change={|on: bool| vm.set(key.clone(), on.to_string())}
            />
        },
        Field::Text(text) | Field::Number(text) | Field::List(text) if vm.can_change() => template! {
            <TextField
                label={key.clone()} bare bind={Value::new(text.clone())} on:change={|to: String| vm.set(key.clone(), to)}
            />
        },
        Field::Text(text) | Field::Number(text) | Field::List(text) | Field::Other(text) => {
            template! { <text style={VALUE}>{text}</text> }
        }
    }
}

const GROUP: Style = css! { display: flex; flex-direction: column; margin-bottom: 18px; };
const GRID: Style = css! {
    display: grid; grid-template-columns: max-content minmax(0, 1fr); align-items: center; gap: 4px 18px; padding: 10px 14px;
};
const KEY: Style = css! { font-family: $sans; font-size: $text-size; color: $text-2; };
const VALUE: Style = css! { padding: 5px 0; font-family: $sans; font-size: $text-size; };

stories! { title: "Components/All", rows: { "Properties": [shown, editable] } }

fn story(can_change: bool) -> Story<Properties> {
    let fields = vec![
        ("title".to_owned(), Field::Text("Launch notes".into())),
        ("tags".to_owned(), Field::List("beta, importer".into())),
        ("draft".to_owned(), Field::Bool(true)),
    ];
    Story::of(PropertiesStub { fields: fields.into(), can_change: can_change.into(), ..Default::default() })
        .size(420.0, 160.0)
}
#[story]
fn shown() -> Story<Properties> {
    story(false)
}
#[story]
fn editable() -> Story<Properties> {
    story(true)
}

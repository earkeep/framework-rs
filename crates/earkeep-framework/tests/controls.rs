//! What controls need of the tree: a mixed checkbox, a masked input, and the roles of menus,
//! trees and grids.

use std::{cell::RefCell, rc::Rc as Shared};

use earkeep_framework::{
    prelude::*,
    testing::mount_plain,
    tree::{Host, Range, Sort},
};

macro_rules! page {
    ($name:ident, $vm:ident, $($view:tt)*) => {
        #[derive(Default)]
        struct $name;
        #[component]
        impl View for $name {
            fn render(&self) -> Template {
                let $vm = Shared::new(State::default());
                view! { $($view)* }
            }
        }
    };
}

#[derive(Default)]
struct State {
    all: Value<bool>,
    some: Value<bool>,
    secret: Value<String>,
    masked: Value<bool>,
}

page! { Mixed, vm,
    <box>
        <checkbox label="All" checked={vm.all.get()} indeterminate={vm.some.get()} on:change={move |e| {
            vm.all.set(e.checked());
            vm.some.set(false);
        }} />
        <button role="checkbox" label="Kit" checked={true} indeterminate={true} />
    </box>
}

#[test]
fn a_checkbox_can_be_neither() {
    let ui = mount_plain::<Mixed>(());
    ui.by_role(Role::Checkbox, "All").click();
    assert!(ui.by_role(Role::Checkbox, "All").is_checked());
    let kit = ui.by_role(Role::Checkbox, "Kit");
    assert!(kit.is_mixed() && !kit.is_checked());
    assert!(ui.semantics().to_text().contains("checkbox \"Kit\" (mixed)"));
}

#[derive(Default)]
struct Once;
#[component]
impl View for Once {
    fn render(&self) -> Template {
        let (all, some) = (Value::new(false), Value::new(true));
        view! {
            <checkbox label="All" checked={all.get()} indeterminate={some.get()} on:change={move |e| {
                all.set(e.checked());
                some.set(false);
            }} />
        }
    }
}

#[test]
fn a_click_on_a_mixed_checkbox_checks_it() {
    let ui = mount_plain::<Once>(());
    let boxed = ui.by_role(Role::Checkbox, "All");
    assert!(boxed.is_mixed());
    let text = ui.scene().to_text();
    assert!(text.contains("M6 12h12"), "a dash: {text}");
    boxed.click();
    let boxed = ui.by_role(Role::Checkbox, "All");
    assert!(boxed.is_checked() && !boxed.is_mixed());
}

#[derive(Default)]
struct Clipboard(RefCell<Vec<String>>);
impl Host for Clipboard {
    fn request_frame(&self) {}
    fn copy(&self, text: &str) {
        self.0.borrow_mut().push(text.into());
    }
    fn paste(&self) -> Option<String> {
        Some("pa ss".into())
    }
}

thread_local! {
    static SAID: Shared<State> = Shared::default();
}

#[derive(Default)]
struct Password;
#[component]
impl View for Password {
    fn render(&self) -> Template {
        let vm = SAID.with(Shared::clone);
        vm.masked.set(true);
        view! {
            <input label="Password" bind={vm.secret} masked={vm.masked.get()} style={css! { width: 300px; }} />
        }
    }
}

#[test]
fn a_masked_input_keeps_its_text_to_itself() {
    let ui = mount_plain::<Password>(());
    let vm = SAID.with(Shared::clone);
    let clipboard = Shared::new(Clipboard::default());
    ui.tree().set_host(clipboard.clone());
    let field = || ui.by_role(Role::TextBox, "Password");
    let shown = || (field().value(), ui.scene().to_text());
    field().type_text("hunter2 x");
    assert_eq!(vm.secret.get(), "hunter2 x");
    let (value, scene) = shown();
    assert_eq!(value, "•".repeat(9));
    assert!(!scene.contains("hunter") && scene.contains(&"•".repeat(9)), "{scene}");
    assert!(!ui.semantics().to_text().contains("hunter") && field().semantics().masked);
    assert!(!format!("{:?}", ui.semantics()).contains("hunter"));
    assert!(!ui.tree().text_of(field().id()).contains("hunter"));

    // Nothing is copied or cut, and words are not told apart.
    let cmd = "cmd";
    for keys in ["a", "c", "x"] {
        ui.press(&format!("{cmd}+{keys}"));
    }
    assert!(clipboard.0.borrow().is_empty());
    assert_eq!(vm.secret.get(), "hunter2 x");
    ui.press("End");
    ui.press("ArrowLeft");
    ui.press("Backspace");
    assert_eq!(vm.secret.get(), "hunter2x");
    ui.press("Delete");
    assert_eq!(vm.secret.get(), "hunter2");
    let words = if cfg!(target_vendor = "apple") { "alt" } else { "ctrl" };
    ui.press(&format!("{words}+Backspace"));
    assert_eq!(vm.secret.get(), "", "no word is shorter than all of it");
    ui.press(&format!("{cmd}+z"));
    assert_eq!(vm.secret.get(), "hunter2");
    // Pasted over a selection in the middle.
    ui.press("Home");
    ui.press("ArrowRight");
    ui.press("shift+ArrowRight");
    ui.press(&format!("{cmd}+v"));
    assert_eq!(vm.secret.get(), "hpa ssnter2");

    // Shown, and hidden again, with the caret where it was.
    vm.masked.set(false);
    ui.settle();
    assert_eq!(field().value(), "hpa ssnter2");
    assert!(ui.scene().to_text().contains("hpa ssnter2"));
    ui.press("Backspace");
    assert_eq!(vm.secret.get(), "hpa snter2");
    vm.masked.set(true);
    ui.settle();
    ui.press("Backspace");
    assert_eq!(vm.secret.get(), "hpa nter2");
    assert_eq!(field().value(), "•".repeat(9));
}

page! { Roles, _vm,
    <box>
        <box role="menubar" label="Bar">
            <button role="menuitemcheckbox" label="Ruler" checked={true} />
            <button role="menuitemradio" label="List" checked={false} />
        </box>
        <box role="spinbutton" label="Copies" focusable={true} range={Some(Range { now: 2.0, min: 1.0, max: 9.0 })} />
        <box role="tree" label="Files">
            <box role="treeitem" level={1} expanded={true} chosen={false}><text>"src"</text></box>
            <box role="treeitem" level={2} chosen={true}><text>"lib.rs"</text></box>
        </box>
        <box role="grid" label="Sizes">
            <box role="row">
                <box role="columnheader" sort={Sort::Ascending}><text>"Name"</text></box>
            </box>
            <box role="row" chosen={true}><box role="gridcell"><text>"core"</text></box></box>
        </box>
    </box>
}

#[test]
fn menus_trees_and_grids_have_their_roles_and_states() {
    let ui = mount_plain::<Roles>(());
    let expected = r#"window
  menubar "Bar"
    menuitemcheckbox "Ruler" (checked)
    menuitemradio "List"
  spinbutton "Copies"
  tree "Files"
    treeitem "src" (expanded) (level 1)
    treeitem "lib.rs" (selected) (level 2)
  grid "Sizes"
    row
      columnheader "Name" (sorted ascending)
    row (selected)
      gridcell "core"
"#;
    assert_eq!(ui.semantics().to_text(), expected);
    assert!(ui.by_role(Role::TreeItem, "src").is_expanded());
    assert_eq!(ui.by_role(Role::SpinButton, "Copies").semantics().range.unwrap().max, 9.0);
}

#[derive(Default)]
struct Field {
    has_button: Value<bool>,
}
#[component]
impl View for Field {
    fn render(self: Rc<Self>) -> Template {
        view! {
            <box style={css! { &:focus-within { background: #123456; } }}>
                <box>{(!self.has_button.get()).then(|| view! { <button label="In" on:click={|_| self.has_button.set(true)}>"In"</button> })}</box>
            </box>
            <button label="Out">"Out"</button>
        }
    }
}

#[test]
fn a_box_knows_that_the_focus_is_in_it() {
    let ui = mount_plain::<Field>(());
    let is_marked = || {
        ui.advance(Duration::from_millis(16));
        ui.scene().to_text().contains("#123456")
    };
    assert!(!is_marked());
    ui.press("Tab");
    assert!(is_marked());
    ui.press("Tab");
    assert!(!is_marked(), "the focus is outside");
    ui.press("Tab");
    assert!(is_marked());
    // What had the focus goes away.
    ui.press("Enter");
    assert!(!ui.has_role(Role::Button, "In") && !is_marked());
}

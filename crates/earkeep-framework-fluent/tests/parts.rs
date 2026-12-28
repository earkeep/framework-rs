//! What the parts shared with the other kits do, through the components of this one.

use earkeep_framework::{
    prelude::*,
    scene::Point,
    testing::{Ui, mount_plain},
    tree::{Button as Mouse, Modifiers},
};
use earkeep_framework_fluent::*;

#[derive(Default)]
struct Form {
    number: Value<Option<f64>>,
    time: Value<Option<Time>>,
    fruit: Value<String>,
    chosen: Value<String>,
    tokens: Value<Vec<String>>,
    zoom: Value<usize>,
    said: Value<String>,
}

fn fruit() -> Vec<String> {
    ["Apple", "Apricot", "Banana", "Cherry"].map(str::to_owned).to_vec()
}

#[derive(Props)]
struct FormProps {
    out: Rc<Form>,
    part: &'static str,
}

#[derive(Default)]
struct Page;

#[view]
impl View for Page {
    type Props = FormProps;
    fn render(&self, props: Props<FormProps>) -> Template {
        let out = props.out();
        let say = out.said.clone();
        let entries = move || {
            let (a, b, c) = (say.clone(), say.clone(), say.clone());
            vec![
                Entry::item("Copy", move || a.set("copy".into())),
                Entry::item("Paste", move || b.set("paste".into())),
                Entry::Separator,
                Entry::sub("Share", vec![Entry::item("By mail", move || c.set("mail".into()))]),
                Entry::check("Wrap", out_wrap()),
            ]
        };
        thread_local!(static WRAP: Value<bool> = Value::default());
        fn out_wrap() -> Value<bool> {
            WRAP.with(Clone::clone)
        }
        match props.part() {
            "number" => template! {
                <NumberField label="Count" bind={out.number.clone()} min={0.0} max={100.0} step={2.0} />
            },
            "time" => template! { <TimeField label="Start" bind={out.time.clone()} /> },
            "picker" => template! { <TimePicker label="End" bind={out.time.clone()} minute_step={15} /> },
            "combo" => template! {
                <ComboBox label="Fruit" bind={out.fruit.clone()} options={fruit()} strict on:choose={|t| out.chosen.set(t)} />
            },
            "tokens" => template! { <TokenField label="Tags" bind={out.tokens.clone()} options={fruit()} /> },
            "bar" => template! {
                <MenuBar label="Menu" menus={vec![
                    ("File".to_owned(), entries()),
                    ("Edit".to_owned(), vec![Entry::radio("Small", out.zoom.clone(), 0), Entry::radio("Large", out.zoom.clone(), 1)]),
                ]} />
            },
            _ => template! {
                <ContextMenu label="Actions" entries={entries()}><Button>"Target"</Button></ContextMenu>
            },
        }
    }
}

fn open(part: &'static str) -> (Ui, Rc<Form>) {
    let form = Rc::new(Form::default());
    let ui = mount_plain::<Page>(FormProps { out: form.clone(), part });
    (ui, form)
}

#[test]
fn a_number_is_typed_and_stepped() {
    let (ui, form) = open("number");
    ui.by_role(Role::TextBox, "Count").type_text("2*(3+4)");
    assert_eq!(form.number.get(), None, "nothing is read while typing");
    ui.press("Enter");
    assert_eq!(form.number.get(), Some(14.0));
    ui.press("ArrowUp");
    assert_eq!(form.number.get(), Some(16.0));
    ui.press("PageDown");
    assert_eq!(form.number.get(), Some(6.0));
    ui.by_role(Role::Button, "Increase Count").click();
    assert_eq!(form.number.get(), Some(8.0));
    ui.by_role(Role::TextBox, "Count").click();
    ui.by_role(Role::TextBox, "Count").fill("500");
    ui.press("Enter");
    assert_eq!(form.number.get(), Some(100.0));
    assert!(ui.by_role(Role::Button, "Increase Count").is_disabled());
}

#[test]
fn a_held_button_repeats() {
    let (ui, form) = open("number");
    form.number.set(Some(0.0));
    ui.settle();
    let at = ui.by_role(Role::Button, "Increase Count").semantics().bounds.center();
    ui.tree().pointer_pressed(at, Mouse::Left, Modifiers::NONE);
    ui.advance(Duration::from_millis(700));
    ui.tree().pointer_released(at, Mouse::Left, Modifiers::NONE);
    let after = form.number.get().unwrap();
    assert!(after > 6.0, "{after}");
    ui.advance(Duration::from_millis(700));
    assert_eq!(form.number.get(), Some(after), "it stops when let go");
}

#[test]
fn a_time_is_typed_into_segments() {
    let (ui, form) = open("time");
    ui.by_role(Role::SpinButton, "Start, hour, --").click();
    for key in ["0", "9", "4", "5"] {
        ui.press(key);
    }
    assert_eq!(form.time.get(), Some(Time::new(9, 45)));
    ui.press("p");
    assert_eq!(form.time.get(), Some(Time::new(21, 45)));
    ui.press("ArrowLeft");
    ui.press("ArrowUp");
    assert_eq!(form.time.get(), Some(Time::new(21, 46)));
}

#[test]
fn a_time_is_picked_from_columns() {
    let (ui, form) = open("picker");
    ui.by_role(Role::Button, "End, not set").click();
    ui.press("ArrowDown");
    ui.press("Tab");
    ui.press("ArrowDown");
    assert_eq!(form.time.get(), None, "nothing before it is accepted");
    ui.press("Enter");
    assert_eq!(form.time.get(), Some(Time::new(13, 15)));
    ui.by_role(Role::Button, "End, 1:15 PM").click();
    ui.press("ArrowDown");
    ui.press("Escape");
    assert_eq!(form.time.get(), Some(Time::new(13, 15)));
}

#[test]
fn a_combo_box_filters_and_takes() {
    let (ui, form) = open("combo");
    ui.by_role(Role::ComboBox, "Fruit").type_text("ap");
    assert!(ui.has_role(Role::Option, "Apricot"));
    assert!(!ui.has_role(Role::Option, "Banana"));
    ui.press("ArrowDown");
    ui.press("ArrowDown");
    assert!(ui.by_role(Role::ComboBox, "Fruit").is_focused(), "the focus stays in the field");
    ui.press("Enter");
    assert_eq!((form.fruit.get(), form.chosen.get()), ("Apricot".into(), "Apricot".into()));
    assert!(!ui.has_role(Role::ListBox, "Fruit"));
    // Strict: what is no option goes back.
    ui.by_role(Role::ComboBox, "Fruit").click();
    ui.by_role(Role::ComboBox, "Fruit").fill("kiwi");
    ui.press("Enter");
    assert_eq!(form.fruit.get(), "Apricot");
    ui.by_role(Role::Button, "Show options").click();
    assert_eq!(ui.all_by_role(Role::Option).len(), 4, "the button shows all");
    ui.by_role(Role::Option, "Cherry").click();
    assert_eq!(form.fruit.get(), "Cherry");
}

#[test]
fn tokens_are_added_and_removed() {
    let (ui, form) = open("tokens");
    ui.by_role(Role::ComboBox, "Tags").type_text("one,");
    ui.by_role(Role::ComboBox, "Tags").type_text("two");
    ui.press("Enter");
    ui.by_role(Role::ComboBox, "Tags").type_text("ban");
    ui.press("ArrowDown");
    ui.press("Enter");
    assert_eq!(form.tokens.get(), ["one", "two", "Banana"]);
    ui.press("Backspace");
    assert!(ui.by_role(Role::Button, "Banana").is_focused());
    ui.press("ArrowLeft");
    ui.press("Delete");
    assert_eq!(form.tokens.get(), ["one", "Banana"]);
    ui.by_role(Role::Button, "Remove one").click();
    assert_eq!(form.tokens.get(), ["Banana"]);
}

#[test]
fn a_menu_bar_follows_the_keyboard() {
    let (ui, form) = open("bar");
    ui.press("Tab");
    assert!(ui.by_role(Role::MenuItem, "File").is_focused());
    ui.press("ArrowRight");
    assert!(ui.by_role(Role::MenuItem, "Edit").is_focused());
    ui.press("ArrowDown");
    assert!(ui.by_role(Role::MenuItemRadio, "Small").is_focused());
    ui.press("ArrowDown");
    ui.press("Enter");
    assert_eq!(form.zoom.get(), 1);
    assert!(!ui.has_role(Role::Menu, "Edit"));
    assert!(ui.by_role(Role::MenuItem, "Edit").is_focused(), "the focus comes back");
    ui.press("ArrowDown");
    ui.press("ArrowRight");
    assert!(ui.has_role(Role::Menu, "File"), "right goes to the next menu");
    ui.press("End");
    ui.press("ArrowUp");
    assert!(ui.by_role(Role::MenuItem, "Share").is_focused());
    ui.press("ArrowRight");
    assert!(ui.by_role(Role::MenuItem, "By mail").is_focused());
    ui.press("ArrowLeft");
    assert!(ui.by_role(Role::MenuItem, "Share").is_focused());
    assert!(!ui.has_role(Role::MenuItem, "By mail"));
    ui.press("ArrowRight");
    ui.press("Escape");
    assert!(ui.has_role(Role::Menu, "File"), "escape closes one level");
    ui.press("Escape");
    assert!(!ui.has_role(Role::Menu, "File"));
    ui.press("Enter");
    ui.press("p");
    assert!(ui.by_role(Role::MenuItem, "Paste").is_focused());
    ui.press("Enter");
    assert_eq!(form.said.get(), "paste");
}

#[test]
fn a_menu_bar_follows_the_pointer() {
    let (ui, _) = open("bar");
    let edit = ui.by_role(Role::MenuItem, "Edit").semantics().bounds.center();
    let click_at = |p: Point| {
        ui.tree().pointer_pressed(p, Mouse::Left, Modifiers::NONE);
        ui.tree().pointer_released(p, Mouse::Left, Modifiers::NONE);
        ui.settle();
    };
    ui.by_role(Role::MenuItem, "File").click();
    assert!(ui.has_role(Role::Menu, "File"));
    ui.move_pointer(edit.x, edit.y);
    assert!(ui.has_role(Role::Menu, "Edit"));
    click_at(edit);
    assert!(!ui.has_role(Role::Menu, "Edit"), "a press on its title closes it");
    ui.by_role(Role::MenuItem, "File").click();
    ui.by_role(Role::MenuItem, "Share").hover();
    ui.advance(Duration::from_millis(300));
    ui.by_role(Role::MenuItem, "By mail").click();
    assert!(!ui.has_role(Role::Menu, "File"));
}

#[test]
fn a_context_menu_opens_at_the_pointer() {
    let (ui, form) = open("context");
    let at = ui.by_role(Role::Button, "Target").semantics().bounds.center();
    ui.tree().pointer_pressed(at, Mouse::Right, Modifiers::NONE);
    ui.tree().pointer_released(at, Mouse::Right, Modifiers::NONE);
    ui.settle();
    let menu = ui.by_role(Role::Menu, "Actions").semantics().bounds;
    assert!((Point::new(menu.x, menu.y) - at).x.abs() < 2.0, "{menu:?} {at:?}");
    // The pointer rests on the first line, so take it away.
    ui.move_pointer(1.0, 1.0);
    ui.press("Home");
    ui.press("Enter");
    assert_eq!(form.said.get(), "copy");
    ui.by_role(Role::Button, "Target").click();
    ui.press("shift+F10");
    assert!(ui.by_role(Role::MenuItem, "Copy").is_focused());
    ui.press("Escape");
    assert!(!ui.has_role(Role::Menu, "Actions"));
    assert!(ui.by_role(Role::Button, "Target").is_focused());
}

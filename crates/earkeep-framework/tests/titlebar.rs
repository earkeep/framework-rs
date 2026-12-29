//! Pages that go up to the top edge of their window.

use std::cell::RefCell;

use earkeep_framework::{
    container::Store,
    prelude::*,
    scene::Point,
    shell::titlebar::{Control, Shown, controls, drawn_area},
    view::component,
};

#[derive(Default)]
struct Page {
    is_asking: Value<bool>,
    text: Value<String>,
}
#[view]
impl View for Page {
    fn render(self: Rc<Self>) -> Template {
        template! {
            <box role="toolbar" label="Bar" style={BAR}>
                <text role="heading">"Notes"</text>
                <button on:click={|_| self.is_asking.set(true)}>"Ask"</button>
                <input label="Search" bind={self.text} />
                <box role="status" label="Still" style={STILL}></box>
            </box>
            <box role="main" style={REST}></box>
            {self.is_asking.get().then(|| template! { <layer modal label="Sure?" style={DIALOG}><button>"Yes"</button></layer> })}
        }
    }
}
const BAR: Style = css! {
    display: flex; align-items: center; gap: 8px; height: env(titlebar-height); app-region: drag;
    padding-left: max(16px, env(titlebar-inset-left)); padding-right: env(titlebar-inset-right);
};
const STILL: Style = css! { width: 20px; height: 20px; app-region: no-drag; };
const REST: Style = css! { height: 200px; };
const DIALOG: Style = css! { position: absolute; inset: 0; background: #00000040; padding: 60px; };

fn page(extra: Option<Template>) -> Ui {
    let template = Template::Fragment(std::iter::once(component::<Page>(())).chain(extra).collect());
    Ui::new(Store::root("test", |_| ()), template, None, (640.0, 300.0))
}
fn middle(ui: &Ui, role: Role, name: &str) -> Point {
    let b = ui.by_role(role, name).semantics().bounds;
    Point::new(b.x + b.w / 2.0, b.y + b.h / 2.0)
}

#[test]
fn styles_know_what_the_buttons_take() {
    let ui = page(None);
    let bar = || ui.by_role(Role::Toolbar, "Bar").semantics().bounds;
    let start = || ui.by_role(Role::Heading, "Notes").semantics().bounds.x;
    assert_eq!((bar().h, start()), (0.0, 16.0), "a window with a title bar has nothing to leave free");
    ui.set_titlebar(52.0, 90.0, 0.0);
    assert_eq!((bar().h, start()), (52.0, 90.0));
    ui.set_titlebar(40.0, 0.0, 138.0);
    assert_eq!((bar().h, start()), (40.0, 16.0), "at least what is asked for");
}

#[test]
fn the_window_moves_by_the_bar_and_not_by_its_controls() {
    let ui = page(None);
    ui.set_titlebar(52.0, 90.0, 0.0);
    let drags = |p: Point| ui.tree().drags_window(p);
    assert!(drags(Point::new(20.0, 10.0)));
    assert!(drags(middle(&ui, Role::Heading, "Notes")), "a text in the bar is part of it");
    assert!(!drags(middle(&ui, Role::Button, "Ask")));
    assert!(!drags(middle(&ui, Role::TextBox, "Search")));
    assert!(!drags(middle(&ui, Role::Status, "Still")));
    assert!(!drags(Point::new(300.0, 120.0)), "below the bar");
    ui.by_role(Role::Button, "Ask").click();
    assert!(!drags(Point::new(20.0, 10.0)), "a dialog lies over it");
}

#[test]
fn drawn_buttons_work_even_over_a_dialog() {
    let (shown, done) = (Value::new(Shown::default()), Rc::new(RefCell::new(vec![])));
    let acted = done.clone();
    let ui = page(Some(controls(shown.clone(), Rc::new(move |c| acted.borrow_mut().push(c)))));
    assert!(ui.all_by_role(Role::Button).iter().all(|b| b.name() != "Close"));
    let area = drawn_area(Some(44.0));
    ui.set_titlebar(area.height, area.left, area.right);
    shown.set(Shown { height: area.height, ..Default::default() });
    ui.settle();
    ui.by_role(Role::TextBox, "Search").click();
    ui.by_role(Role::Button, "Minimize").click();
    assert!(ui.by_role(Role::TextBox, "Search").is_focused(), "they leave the focus where it is");
    ui.by_role(Role::Button, "Ask").click();
    ui.by_role(Role::Button, "Close").click();
    assert_eq!(*done.borrow(), [Control::Minimize, Control::Close]);
    let close = ui.by_role(Role::Button, "Close").semantics().bounds;
    assert_eq!((close.right(), close.y, close.w, close.h), (640.0, 0.0, 46.0, 44.0));
    shown.update(|s| s.maximized = true);
    ui.settle();
    ui.by_role(Role::Button, "Restore").click();
    shown.update(|s| s.fullscreen = true);
    ui.settle();
    assert!(ui.all_by_role(Role::Button).iter().all(|b| b.name() != "Close"));
}

/// Fields in a page that scrolls, on a phone.
#[derive(Default)]
struct Form {
    texts: [Value<String>; 2],
    last: ElementRef,
}
#[view]
impl View for Form {
    fn render(self: Rc<Self>) -> Template {
        template! {
            <box style={FORM}>
                <input label="First" bind={self.texts[0].clone()} />
                <button on:click={|_| self.last.scroll_into_view()}>"Go"</button>
                <box style={BETWEEN} />
                <input label="Last" ref={self.last} bind={self.texts[1].clone()} />
            </box>
        }
    }
}
const FORM: Style = css! {
    display: flex; flex-direction: column; height: 100%; overflow-y: auto; padding-bottom: env(keyboard-inset-height);
};
const BETWEEN: Style = css! { flex-shrink: 0; height: 400px; };

#[test]
fn what_is_scrolled_to_is_above_the_keyboard() {
    use earkeep_framework::tree::Covered;
    let ui = Ui::new(Store::root("test", |_| ()), component::<Form>(()), None, (400.0, 600.0));
    let last = || ui.by_role(Role::TextBox, "Last").semantics().bounds;
    ui.set_covered(Covered { keyboard: 300.0, ..Default::default() });
    assert_eq!(earkeep_framework::shell::keyboard_height(), 300.0, "as an app asks for it");
    assert!(last().bottom() > 300.0);
    ui.by_role(Role::Button, "Go").click();
    assert!(last().bottom() <= 300.0 && last().y > 0.0, "{:?}", last());
}

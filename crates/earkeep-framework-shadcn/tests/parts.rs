//! What the components that only this kit has do.

use earkeep_framework::{
    prelude::*,
    testing::{Ui, mount_plain},
};
use earkeep_framework_shadcn::{token, *};

#[derive(Default)]
struct Out {
    is_on: Value<bool>,
    is_open: Value<bool>,
    many: Value<Vec<usize>>,
    page: Value<usize>,
    text: Value<String>,
    said: Value<String>,
    day: Value<Option<Date>>,
}

#[derive(Props)]
struct TestProps {
    out: Rc<Out>,
    part: &'static str,
}

#[derive(Default)]
struct Page;
#[view]
impl View for Page {
    type Props = TestProps;
    fn render(&self, props: Props<TestProps>) -> Template {
        let out = props.out();
        let says = |word: &'static str| {
            let said = out.said.clone();
            move || said.set(word.into())
        };
        let options = || ["Bold", "Italic", "Underline"].map(str::to_owned).to_vec();
        match props.part() {
            "toggle" => template! { <Toggle label="Bold" bind={out.is_on.clone()} /> },
            "toggles" => template! { <ToggleGroup label="Format" options={options()} bind={out.many.clone()} /> },
            "accordion" | "several" => template! {
                <Accordion open={out.many.clone()} multiple={props.part() == "several"} items={vec![
                    ("First".to_owned(), Children::new(|| template! { <text>"One"</text> })),
                    ("Second".to_owned(), Children::new(|| template! { <text>"Two"</text> })),
                ]} />
            },
            "command" => {
                let off = MenuItem::new("Calculator", says("calculator")).disabled(true);
                let groups = vec![
                    CommandGroup::new("Suggestions", vec![MenuItem::new("Calendar", says("calendar")), off]),
                    CommandGroup::new("Settings", vec![MenuItem::new("Profile", says("profile"))]),
                ];
                template! { <CommandDialog label="Commands" open={out.is_open.clone()} groups={groups.clone()} /> }
            }
            "alert" => template! {
                <AlertDialog
                    title="Delete it?" text="This cannot be undone." action="Delete" danger open={out.is_open.clone()}
                    on:confirm={|_| out.said.set("deleted".into())}
                />
            },
            "otp" => template! {
                <InputOtp label="Code" length={6usize} group={3usize} bind={out.text.clone()} on:complete={|code| out.said.set(code)} />
            },
            "pages" => template! { <Pagination label="Pages" pages={10usize} bind={out.page.clone()} /> },
            "crumbs" => template! {
                <Breadcrumb
                    label="Path" places={["Home", "Work", "Plan"].map(str::to_owned).to_vec()}
                    on:choose={|i| out.page.set(i + 10)}
                />
            },
            "date" => template! {
                <DatePicker label="Due" bind={out.day.clone()} open={out.is_open.clone()} today={Date::new(2026, 3, 10)} />
            },
            other => panic!("no {other}"),
        }
    }
}

fn show(part: &'static str) -> (Ui, Rc<Out>) {
    let out = Rc::new(Out::default());
    let ui = mount_plain::<Page>(TestProps { out: out.clone(), part });
    ui.set_theme(token::light());
    ui.advance(Duration::from_millis(300));
    (ui, out)
}

#[test]
fn a_toggle_stays_pressed() {
    let (ui, out) = show("toggle");
    ui.by_role(Role::Switch, "Bold").click();
    assert!(out.is_on.get() && ui.by_role(Role::Switch, "Bold").is_checked());
    ui.press("Space");
    assert!(!out.is_on.get());
}

#[test]
fn any_number_of_a_toggle_group_are_on() {
    let (ui, out) = show("toggles");
    ui.by_role(Role::Switch, "Bold").click();
    ui.by_role(Role::Switch, "Underline").click();
    assert_eq!(out.many.get(), [0, 2]);
    ui.by_role(Role::Switch, "Bold").click();
    assert_eq!(out.many.get(), [2]);
}

#[test]
fn an_accordion_has_one_open_unless_told_otherwise() {
    for (part, both) in [("accordion", vec![1]), ("several", vec![0, 1])] {
        let (ui, out) = show(part);
        ui.by_role(Role::Button, "First").click();
        assert!(ui.has_text("One") && ui.by_role(Role::Button, "First").is_expanded(), "{part}");
        ui.by_role(Role::Button, "Second").click();
        assert_eq!(out.many.get(), both, "{part}");
        ui.by_role(Role::Button, "Second").click();
        assert!(!out.many.get().contains(&1), "{part}");
    }
}

#[test]
fn a_command_is_found_and_run_from_the_keyboard() {
    let (ui, out) = show("command");
    out.is_open.set(true);
    ui.advance(Duration::from_millis(300));
    // Past the one that cannot be run.
    ui.press("ArrowDown");
    ui.press("Enter");
    assert_eq!(out.said.get(), "profile");
    assert!(!out.is_open.get());

    out.is_open.set(true);
    ui.advance(Duration::from_millis(300));
    ui.by_role(Role::TextBox, "Commands").fill("calen");
    assert!(!ui.has_role(Role::Option, "Profile"));
    ui.press("Enter");
    assert_eq!(out.said.get(), "calendar");
}

#[test]
fn an_alert_does_it_only_after_a_yes() {
    let (ui, out) = show("alert");
    for no in ["Cancel", "Escape"] {
        out.is_open.set(true);
        ui.advance(Duration::from_millis(400));
        if no == "Escape" {
            ui.press(no)
        } else {
            ui.by_role(Role::Button, no).click()
        }
        assert!(!out.is_open.get() && out.said.get().is_empty(), "{no}");
        ui.advance(Duration::from_millis(400));
    }
    out.is_open.set(true);
    ui.advance(Duration::from_millis(400));
    ui.by_role(Role::Button, "Delete").click();
    assert_eq!(out.said.get(), "deleted");
}

#[test]
fn a_code_is_told_once_it_is_whole() {
    let (ui, out) = show("otp");
    ui.by_role(Role::TextBox, "Code").type_text("12-34 5");
    assert_eq!((out.text.get().as_str(), out.said.get().as_str()), ("12345", ""));
    ui.by_role(Role::TextBox, "Code").type_text("6");
    assert_eq!(out.said.get(), "123456");
}

#[test]
fn pages_stop_at_their_ends() {
    let (ui, out) = show("pages");
    assert!(ui.by_role(Role::Button, "Previous page").is_disabled());
    ui.by_role(Role::Button, "Next page").click();
    assert_eq!(out.page.get(), 1);
    ui.by_role(Role::Button, "Page 10").click();
    assert_eq!(out.page.get(), 9);
    assert!(ui.by_role(Role::Button, "Next page").is_disabled());
}

#[test]
fn a_breadcrumb_goes_back_but_not_to_where_one_is() {
    let (ui, out) = show("crumbs");
    ui.by_role(Role::Button, "Work").click();
    assert_eq!(out.page.get(), 11);
    assert!(!ui.has_role(Role::Button, "Plan"));
}

#[test]
fn a_date_is_picked_from_a_calendar() {
    let (ui, out) = show("date");
    ui.all_by_role(Role::Button)[0].click();
    assert!(out.is_open.get());
    ui.advance(Duration::from_millis(300));
    // The calendar has the focus, at today.
    ui.press("ArrowRight");
    ui.press("Enter");
    assert_eq!(out.day.get(), Some(Date::new(2026, 3, 11)));
    assert!(!out.is_open.get());
}

//! Keyboard, pointer, roles and names of the components that are Material's own.

use std::{cell::Cell, rc::Rc, time::Duration};

use earkeep_framework::{prelude::*, testing::mount_plain};
use earkeep_framework_material::token;
use earkeep_framework_material::*;

fn plus() -> Svg {
    svg!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor'><path d='M5 12h14M12 5v14'/></svg>"
    )
}

#[derive(Props)]
pub struct HostProps {
    pub children: Children,
}
#[derive(Default)]
pub struct Host;
#[view]
impl View for Host {
    type Props = HostProps;
    fn render(&self, props: Props<HostProps>) -> Template {
        template! { <box style={css! { display: flex; flex-direction: column; align-items: flex-start; gap: 12px; padding: 16px; height: 100%; background: $paper; }}>{props.children()}</box> }
    }
}

fn mount(f: impl Fn() -> Template + 'static) -> Ui {
    let ui = mount_plain::<Host>(HostProps { children: Children::new(f) });
    ui.set_theme(token::light());
    ui.resize(700.0, 800.0);
    ui.settle();
    ui
}
fn later(ui: &Ui) {
    ui.advance(Duration::from_millis(700));
}

#[test]
fn buttons_are_pressed_by_pointer_and_keys() {
    let count = Value::new(0);
    let shown = count.clone();
    let ui = mount(move || {
        let count = shown.clone();
        template! {
            <Button on:click={move |_| count.update(|n| *n += 1)}>"Save"</Button>
            <Button disabled>"Off"</Button>
            <FilledIconButton label="Add" icon={plus()} />
        }
    });
    ui.by_role(Role::Button, "Save").click();
    ui.press("Enter");
    ui.press("Space");
    assert_eq!(count.get(), 3);
    assert!(ui.by_role(Role::Button, "Off").is_disabled());
    assert!(ui.has_role(Role::Button, "Add"));
}

#[test]
fn a_toggle_button_and_chips_stay_chosen() {
    let (bold, unread, removed) = (Value::new(false), Value::new(false), Value::new(0));
    let (a, b, c) = (bold.clone(), unread.clone(), removed.clone());
    let ui = mount(move || {
        let removed = c.clone();
        template! {
            <ToggleButton label="Bold" bind={a.clone()} />
            <Chip label="Unread" bind={b.clone()} />
            <InputChip label="Alex" on_remove={Callback::new(move |()| removed.update(|n| *n += 1))} />
        }
    });
    ui.by_role(Role::Button, "Bold").click();
    assert!(bold.get() && ui.by_role(Role::Button, "Bold").is_checked());
    ui.by_role(Role::Checkbox, "Unread").click();
    assert!(unread.get());
    ui.by_role(Role::Button, "Alex").click();
    ui.press("Delete");
    ui.by_role(Role::Button, "Remove Alex").click();
    assert_eq!(removed.get(), 2);
}

#[test]
fn radios_and_segments_follow_the_arrows() {
    let (size, view_) = (Value::new(0), Value::new(0));
    let (a, b) = (size.clone(), view_.clone());
    let ui = mount(move || {
        template! {
            <RadioGroup label="Size" options={vec!["S".to_owned(), "M".to_owned(), "L".to_owned()]} bind={a.clone()} />
            <Segmented label="View" options={vec!["Day".to_owned(), "Week".to_owned()]} bind={b.clone()} />
        }
    });
    ui.by_role(Role::Radio, "S").click();
    ui.press("ArrowDown");
    assert_eq!(size.get(), 1);
    assert!(ui.by_role(Role::Radio, "M").is_focused());
    ui.press("End");
    assert_eq!(size.get(), 2);
    ui.by_role(Role::Radio, "Day").click();
    ui.press("ArrowRight");
    assert_eq!(view_.get(), 1);
    assert!(ui.by_role(Role::Radio, "Week").is_focused());
}

/// Whether each option is round on its left and on its right.
fn rounds(ui: &Ui) -> [[bool; 2]; 3] {
    ui.settle();
    let picture = ui.screenshot();
    // 4 px in from a corner is outside of a round one and inside of the others.
    ["Day", "Week", "Month"].map(|name| {
        let at = ui.by_role(Role::Radio, name).semantics().bounds;
        let color = |x: f32| picture.pixel((x * 2.0) as u32, ((at.y + 4.0) * 2.0) as u32);
        let middle = color(at.x + at.w / 2.0);
        [color(at.x + 4.0) != middle, color(at.x + at.w - 4.0) != middle]
    })
}

#[test]
fn segmented_buttons_are_round_at_the_ends_and_a_connected_group_where_it_is_chosen() {
    let options = || ["Day", "Week", "Month"].map(str::to_owned).to_vec();
    for (chosen, expected) in [[true, false], [false, false], [false, true]].into_iter().enumerate() {
        // Only the chosen one is filled, so that its shape shows.
        let segmented =
            mount(move || template! { <Segmented label="View" options={options()} bind={Value::new(chosen)} /> });
        assert_eq!(rounds(&segmented)[chosen], expected, "{chosen} is chosen");
    }
    let connected =
        mount(move || template! { <ConnectedButtonGroup label="View" options={options()} bind={Value::new(1)} /> });
    assert_eq!(rounds(&connected), [[true, false], [true, true], [false, true]]);
}

#[test]
fn switches_and_checkboxes_flip() {
    let on = Value::new(false);
    let shown = on.clone();
    let ui = mount(
        move || template! { <Switch label="Sync" bind={shown.clone()} /><Checkbox label="Log" bind={shown.clone()} /> },
    );
    ui.by_role(Role::Switch, "Sync").click();
    assert!(on.get() && ui.by_role(Role::Checkbox, "Log").is_checked());
    ui.press("Space");
    assert!(!on.get());
}

#[test]
fn a_mixed_checkbox_turns_all_on() {
    let (on, mixed) = (Value::new(false), Value::new(true));
    let (a, b) = (on.clone(), mixed.clone());
    let ui = mount(move || template! { <Checkbox label="Some" bind={a.clone()} indeterminate={b.clone()} /> });
    ui.by_role(Role::Checkbox, "Some").click();
    assert!(on.get() && !mixed.get());
}

#[test]
fn sliders_move_by_keys_and_pointer() {
    let (volume, low, high) = (Value::new(0.0), Value::new(20.0), Value::new(80.0));
    let (a, b, c) = (volume.clone(), low.clone(), high.clone());
    let ui = mount(move || {
        template! {
            <Slider label="Volume" bind={a.clone()} style={css! { width: 300px; }} />
            <RangeSlider label="Price" low={b.clone()} high={c.clone()} max={100.0} step={10.0} style={css! { width: 300px; }} />
        }
    });
    ui.by_role(Role::Slider, "Volume").click();
    assert!((volume.get() - 0.5).abs() < 0.02);
    ui.press("Home");
    assert_eq!(volume.get(), 0.0);
    ui.press("End");
    assert_eq!(volume.get(), 1.0);
    ui.by_role(Role::Slider, "Price, from").click();
    ui.press("End");
    assert_eq!((low.get(), high.get()), (80.0, 80.0), "one end cannot pass the other");
    ui.press("Home");
    assert_eq!(low.get(), 0.0);
}

#[test]
fn a_split_button_has_two_halves() {
    let (sent, later_) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let (a, b) = (sent.clone(), later_.clone());
    let ui = mount(move || {
        let (a, b) = (a.clone(), b.clone());
        template! {
            <SplitButton
                text="Send" items={vec![MenuItem::new("Send later", { let b = b.clone(); move || b.set(b.get() + 1) })]}
                on_click={Callback::new(move |()| a.set(a.get() + 1))}
            />
        }
    });
    ui.by_role(Role::Button, "Send").click();
    ui.by_role(Role::Button, "More: Send").click();
    ui.by_role(Role::MenuItem, "Send later").click();
    assert_eq!((sent.get(), later_.get()), (1, 1));
}

#[test]
fn a_fab_menu_opens_beside_its_button_and_closes() {
    let chosen = Rc::new(Cell::new(0));
    let seen = chosen.clone();
    let ui = mount(move || {
        let seen = seen.clone();
        let items = vec![MenuItem::new("Note", || {}), MenuItem::new("Meeting", move || seen.set(1))];
        template! {
            <box style={css! { display: flex; justify-content: flex-end; align-items: flex-end; width: 100%; height: 100%; }}>
                <FabMenu label="Create" icon={plus()} items={items.clone()} />
            </box>
        }
    });
    ui.by_role(Role::Button, "Create").click();
    later(&ui);
    assert!(ui.by_role(Role::MenuItem, "Note").is_focused());
    ui.press("ArrowDown");
    ui.press("Enter");
    assert_eq!(chosen.get(), 1);
    assert!(!ui.has_role(Role::MenuItem, "Note"));
    ui.by_role(Role::Button, "Create").click();
    later(&ui);
    ui.press("Escape");
    assert!(!ui.has_role(Role::MenuItem, "Note"));
}

#[test]
fn progress_says_how_far_it_is() {
    let ui = mount(|| {
        template! {
            <Progress label="Upload" value={Some(0.4)} />
            <CircularWavyProgress label="Sync" />
            <Spinner label="Loading" />
        }
    });
    for name in ["Upload", "Sync", "Loading"] {
        assert!(ui.has_role(Role::Progress, name), "{name}");
    }
}

#[test]
fn a_snackbar_shows_one_at_a_time_and_goes() {
    let toasts = Toasts::new(1);
    let shown = toasts.clone();
    let ui = mount(move || template! { <Toaster toasts={shown.clone()} /> });
    toasts.show(Toast::new("Saved"));
    toasts.show(Toast::new("Sent"));
    ui.settle();
    assert!(ui.has_text("Saved") && !ui.has_text("Sent"));
    ui.advance(Duration::from_secs(5));
    assert!(ui.has_text("Sent"));
    ui.advance(Duration::from_secs(5));
    assert!(!ui.has_text("Sent"));
}

#[test]
fn a_rich_tooltip_shows_on_focus_and_goes_with_escape() {
    let ui = mount(|| template! { <RichTooltip label="About sync" text="Copied everywhere" action="Learn more" /> });
    ui.press("Tab");
    assert!(ui.has_text("Copied everywhere"));
    ui.press("Escape");
    assert!(!ui.has_text("Copied everywhere"));
    ui.press("Enter");
    ui.press("Tab");
    assert!(ui.by_role(Role::Button, "Learn more").is_focused(), "pinned, so that the action can be reached");
}

#[test]
fn sheets_and_drawers_close() {
    let (bottom, side) = (Value::new(true), Value::new(false));
    let (a, b) = (bottom.clone(), side.clone());
    let ui = mount(move || {
        template! {
            <BottomSheet title="Share" open={a.clone()}><text>"Who with"</text></BottomSheet>
            <SideSheet title="Details" open={b.clone()}><text>"Made today"</text></SideSheet>
        }
    });
    later(&ui);
    assert!(ui.has_role(Role::Dialog, "Share"));
    ui.press("Escape");
    assert!(!bottom.get());
    side.set(true);
    ui.settle();
    later(&ui);
    ui.by_role(Role::Button, "Close").click();
    assert!(!side.get());
}

#[test]
fn a_search_bar_offers_and_searches() {
    let text = Value::new(String::new());
    let found = Rc::new(std::cell::RefCell::new(String::new()));
    let (a, b) = (text.clone(), found.clone());
    let ui = mount(move || {
        let found = b.clone();
        template! {
            <SearchBar
                label="Mail" bind={a.clone()} options={vec!["Invoices".to_owned(), "Meetings".to_owned()]}
                on_search={Callback::new(move |value| *found.borrow_mut() = value)}
            />
        }
    });
    ui.by_role(Role::TextBox, "Mail").type_text("me");
    assert!(ui.has_role(Role::Option, "Meetings") && !ui.has_role(Role::Option, "Invoices"));
    ui.press("ArrowDown");
    ui.press("Enter");
    assert_eq!((text.get().as_str(), found.borrow().as_str()), ("Meetings", "Meetings"));
}

/// An empty one leaves Escape to what it is in.
#[test]
fn escape_in_a_search_bar_empties_it_and_then_closes_the_drawer() {
    let (text, open) = (Value::new("me".to_owned()), Value::new(true));
    let (a, b) = (text.clone(), open.clone());
    let ui = mount(move || {
        template! {
            <Drawer label="Mail" open={b.clone()}><SearchBar label="Find" bind={a.clone()} /></Drawer>
        }
    });
    ui.by_role(Role::TextBox, "Find").click();
    ui.press("Escape");
    assert!(text.with(String::is_empty) && open.get());
    ui.press("Escape");
    assert!(!open.get());
}

#[test]
fn a_carousel_moves_along() {
    let at = Value::new(0);
    let shown = at.clone();
    let ui = mount(move || {
        let items = ["One", "Two", "Three", "Four"].map(|n| (n.to_owned(), css! { background: $soft; })).to_vec();
        template! { <Carousel label="Photos" items={items.clone()} at={shown.clone()} style={css! { width: 500px; }} /> }
    });
    ui.by_role(Role::Button, "Two").click();
    assert_eq!(at.get(), 1);
    ui.press("Tab");
    ui.by_role(Role::Button, "Two").click();
    ui.press("ArrowRight");
    assert_eq!(at.get(), 2);
    assert!(ui.by_role(Role::Button, "Three").is_focused());
    ui.press("End");
    assert_eq!(at.get(), 3);
}

#[test]
fn a_date_is_typed_or_picked() {
    assert_eq!(read("2/28/2026"), Some(Date::new(2026, 2, 28)));
    assert_eq!(read("02/29/2026"), None);
    assert_eq!(read("13/01/2026"), None);
    let date = Value::new(None);
    let shown = date.clone();
    let ui =
        mount(move || template! { <DatePicker label="Start" bind={shown.clone()} today={Date::new(2026, 12, 23)} /> });
    ui.by_role(Role::TextBox, "Start").type_text("12/24/2026");
    assert_eq!(date.get(), Some(Date::new(2026, 12, 24)));
    ui.by_role(Role::Button, "Choose a date").click();
    later(&ui);
    ui.by_role(Role::Button, "Thursday 31 December 2026").click();
    assert_eq!(date.get(), Some(Date::new(2026, 12, 31)));
    assert!(!ui.has_role(Role::Button, "Thursday 31 December 2026"));
    assert_eq!(ui.by_role(Role::TextBox, "Start").value(), "12/31/2026");
}

#[test]
fn a_date_dialog_hands_over_only_on_ok() {
    let (date, open) = (Value::new(None), Value::new(true));
    let (a, b) = (date.clone(), open.clone());
    let ui = mount(move || {
        template! { <DatePickerDialog title="Select date" bind={a.clone()} open={b.clone()} today={Date::new(2026, 12, 23)} /> }
    });
    later(&ui);
    ui.by_role(Role::Button, "Thursday 24 December 2026").click();
    assert_eq!(date.get(), None);
    ui.by_role(Role::Button, "OK").click();
    assert_eq!((date.get(), open.get()), (Some(Date::new(2026, 12, 24)), false));
}

#[test]
fn the_time_dial_takes_keys_and_the_pointer() {
    let (time, open) = (Value::new(Some(Time { hour: 7, minute: 15 })), Value::new(true));
    let (a, b) = (time.clone(), open.clone());
    let ui = mount(move || template! { <TimePickerDialog title="Select time" bind={a.clone()} open={b.clone()} /> });
    later(&ui);
    ui.by_role(Role::Radio, "PM").click();
    // A press on the dial takes an hour, and the minutes are next.
    ui.by_role(Role::Slider, "Hour").click();
    assert!(ui.has_role(Role::Slider, "Minute"));
    ui.press("Home");
    ui.press("ArrowUp");
    ui.by_role(Role::Button, "OK").click();
    let got = time.get().unwrap();
    assert_eq!(got.minute, 1);
    assert!(got.hour >= 12);
    assert!(!open.get());
}

#[test]
fn navigation_and_app_bars_are_named() {
    let at = Value::new(0);
    let shown = at.clone();
    let ui = mount(move || {
        let places = vec![Place::new("Inbox", plus()), Place::new("Sent", plus())];
        template! {
            <AppBar title="Mail" size={AppBarSize::Large} />
            <NavigationBar label="Main" places={places.clone()} bind={shown.clone()} />
            <Toolbar label="Format"><IconButton label="Bold" icon={plus()} /></Toolbar>
            <Divider />
        }
    });
    assert!(ui.has_text("Mail"));
    ui.by_role(Role::Button, "Sent").click();
    assert_eq!(at.get(), 1);
    assert!(ui.has_role(Role::Navigation, "Main") && ui.has_role(Role::Toolbar, "Format"));
}

#[test]
fn a_bottom_sheet_drags() {
    use earkeep_framework::{
        scene::Point,
        tree::{Button, Modifiers},
    };
    let (open, half) = (Value::new(true), true);
    let a = open.clone();
    let ui = mount(move || {
        template! { <BottomSheet title="Share" open={a.clone()} half={half}><text>"Who with"</text></BottomSheet> }
    });
    later(&ui);
    let drag = |ui: &Ui, name: &str, by: f32| {
        let at = ui.by_role(Role::Button, name).semantics().bounds.center();
        ui.tree().pointer_pressed(at, Button::Left, Modifiers::NONE);
        ui.tree().pointer_moved(Point::new(at.x, at.y + by), Modifiers::NONE);
        ui.settle();
        ui.tree().pointer_released(Point::new(at.x, at.y + by), Button::Left, Modifiers::NONE);
        later(ui);
    };
    let top = |ui: &Ui, name: &str| ui.by_role(Role::Button, name).semantics().bounds.y;
    let halfway = top(&ui, "Show all of the sheet");
    drag(&ui, "Show all of the sheet", -200.0);
    let whole = top(&ui, "Show half of the sheet");
    assert!(whole < halfway - 100.0, "{whole} {halfway}");
    drag(&ui, "Show half of the sheet", 100.0);
    assert!(open.get() && ui.has_role(Role::Button, "Show all of the sheet"));
    drag(&ui, "Show all of the sheet", 100.0);
    assert!(!open.get(), "pulled down from half, it closes");
}

#[test]
fn a_carousel_is_dragged_and_turned() {
    use earkeep_framework::{
        scene::Point,
        tree::{Button, Modifiers},
    };
    let at = Value::new(0);
    let bind = at.clone();
    let ui = mount(move || {
        let items: Vec<_> = ["One", "Two", "Three", "Four"].map(|n| (n.to_owned(), Style::NONE)).to_vec();
        template! { <Carousel label="Photos" items={items.clone()} at={bind.clone()} /> }
    });
    later(&ui);
    let middle = ui.by_role(Role::Group, "Photos").semantics().bounds.center();
    let drag = |by: f32| {
        ui.tree().pointer_pressed(middle, Button::Left, Modifiers::NONE);
        ui.tree().pointer_moved(Point::new(middle.x + by, middle.y), Modifiers::NONE);
        ui.tree().pointer_released(Point::new(middle.x + by, middle.y), Button::Left, Modifiers::NONE);
        // The frame in which the items start to move.
        ui.settle();
        later(&ui);
    };
    drag(-100.0);
    assert_eq!(at.get(), 1);
    drag(100.0);
    assert_eq!(at.get(), 0);
    let width = |name| ui.by_role(Role::Button, name).semantics().bounds.w;
    assert_eq!((width("Two"), width("Three")), (120.0, 56.0));
    // From one place to another on the same wide item is no press on it.
    ui.resize(1000.0, 400.0);
    drag(-100.0);
    drag(100.0);
    assert_eq!(at.get(), 0);
    ui.tree().wheel(middle, Point::new(0.0, 50.0), Modifiers::NONE);
    ui.settle();
    assert_eq!(at.get(), 1);
}

#[test]
fn a_full_screen_dialog_acts_and_closes() {
    let (open, saved) = (Value::new(true), Rc::new(Cell::new(false)));
    let (a, b) = (open.clone(), saved.clone());
    let ui = mount(move || {
        let saved = b.clone();
        template! { <FullScreenDialog title="New event" action="Save" open={a.clone()} on_action={Callback::new(move |()| saved.set(true))}><text>"Body"</text></FullScreenDialog> }
    });
    later(&ui);
    ui.by_role(Role::Button, "Save").click();
    assert!(saved.get() && !open.get());
}

#[test]
fn an_app_bar_is_small_once_its_page_has_scrolled() {
    use earkeep_framework::{scene::Point, tree::Modifiers};
    let ui = mount(|| {
        template! {
            <CollapsingAppBar title="Inbox" style={css! { height: 400px; }}>
                <box style={css! { height: 1200px; flex-shrink: 0; }}><text>"Page"</text></box>
            </CollapsingAppBar>
        }
    });
    later(&ui);
    let height = || ui.by_role(Role::Heading, "Inbox").semantics().bounds.h;
    let tall = height();
    ui.tree().wheel(Point::new(60.0, 300.0), Point::new(0.0, 200.0), Modifiers::NONE);
    later(&ui);
    assert!(height() < tall, "{} {tall}", height());
    ui.tree().wheel(Point::new(60.0, 300.0), Point::new(0.0, -400.0), Modifiers::NONE);
    later(&ui);
    assert_eq!(height(), tall);
}

#[test]
fn a_tooltip_shows_for_keyboard_focus() {
    let ui = mount(|| {
        template! {
            <Tooltip text="Writes a note"><Button>"Write"</Button></Tooltip>
            <Button>"Other"</Button>
        }
    });
    later(&ui);
    ui.press("Tab");
    later(&ui);
    assert!(ui.has_text("Writes a note"));
    ui.press("Tab");
    later(&ui);
    assert!(!ui.has_text("Writes a note"));
}

#[test]
fn a_time_is_typed_instead_of_dialled() {
    let time = Value::new(Some(Time { hour: 7, minute: 15 }));
    let open = Value::new(true);
    let (a, b) = (time.clone(), open.clone());
    let ui =
        mount(move || template! { <TimePickerDialog title="Select time" bind={a.clone()} open={b.clone()} is_24h /> });
    later(&ui);
    ui.by_role(Role::Button, "Type the time").click();
    later(&ui);
    ui.by_role(Role::TextBox, "Minute").fill("45");
    later(&ui);
    ui.by_role(Role::Button, "OK").click();
    later(&ui);
    assert_eq!(time.get(), Some(Time { hour: 7, minute: 45 }));
}

#[test]
fn a_date_is_typed_instead_of_picked() {
    let date = Value::new(Some(Date::new(2026, 12, 17)));
    let open = Value::new(true);
    let (a, b) = (date.clone(), open.clone());
    let ui = mount(move || {
        template! { <DatePickerDialog title="Select date" bind={a.clone()} open={b.clone()} today={Date::new(2026, 12, 23)} /> }
    });
    later(&ui);
    ui.by_role(Role::Button, "Type the date").click();
    later(&ui);
    ui.by_role(Role::TextBox, "Date").fill("12/24/2026");
    later(&ui);
    ui.by_role(Role::Button, "OK").click();
    later(&ui);
    assert_eq!(date.get(), Some(Date::new(2026, 12, 24)));
}

#[test]
fn the_text_of_a_field_is_clear_of_its_label_and_in_the_middle_without_one() {
    let ui = mount(|| {
        template! {
            <TextField label="Notes" multiline bind={Value::new("Two litres.".to_owned())} />
            <TextField label="New todo" bare bind={Value::new("Milk".to_owned())} />
        }
    });
    later(&ui);
    let field = ui.by_role(Role::TextBox, "Notes");
    field.click();
    ui.press("Home");
    later(&ui);
    // The label that has moved up is a line of 16 pixels, 7 below the top.
    let caret = ui.tree().caret_area().unwrap();
    assert!(caret.y >= field.semantics().bounds.y + 23.0, "{caret:?} {:?}", field.semantics().bounds);

    // Where the text is drawn: the first and the last row with something dark in it, above the line at the bottom.
    let at = ui.by_role(Role::TextBox, "New todo").semantics().bounds;
    let image = ui.screenshot();
    let is_dark = |x: usize, y: usize| image.rgba()[(y * image.width() as usize + x) * 4] < 90;
    let (across, down) =
        ((at.x as usize + 16) * 2..(at.x as usize + 60) * 2, at.y as usize * 2 + 8..at.bottom() as usize * 2 - 8);
    let rows: Vec<_> = down.filter(|y| across.clone().any(|x| is_dark(x, *y))).collect();
    let middle = (rows[0] + rows[rows.len() - 1]) as f32 / 4.0;
    assert!((middle - at.center().y).abs() <= 2.0, "{middle} in {at:?}");
}

#[test]
fn a_field_with_large_text_keeps_clear_of_its_label() {
    let ui = mount(|| {
        template! {
            <TextField label="Filled" bind={Value::new("Text".to_owned())} />
            <OutlinedTextField label="Outlined" bind={Value::new("Text".to_owned())} />
        }
    });
    let heights = |scale| {
        ui.set_theme(Theme { text_scale: Some(scale), ..token::light() });
        later(&ui);
        ["Filled", "Outlined"].map(|name| ui.by_role(Role::TextBox, name).semantics().bounds.h)
    };
    assert_eq!(heights(1.0), [56.0, 56.0], "as Material has it");
    assert_eq!(heights(2.0), [96.0, 96.0], "it grows with the text");
}

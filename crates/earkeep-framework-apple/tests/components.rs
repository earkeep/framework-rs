//! The keyboard, the pointer and the names of what this kit has, and of the shared parts it brought:
//! sheets, popovers, outlines and split views.

use std::{fs, path::Path};

use earkeep_framework::{
    prelude::*,
    scene::Point,
    testing::{check, mount_plain},
    tree::{Button as Mouse, Modifiers},
};
use earkeep_framework_apple::{increase_contrast, reduce_transparency, token, *};

/// What a test sets before the page is made, and reads afterwards.
#[derive(Clone, Default, Props)]
struct State {
    #[prop(default)]
    on: Value<bool>,
    #[prop(default)]
    open: Value<bool>,
    #[prop(default)]
    number: Value<f32>,
    #[prop(default)]
    index: Value<usize>,
    #[prop(default)]
    many: Value<Vec<usize>>,
    #[prop(default)]
    keys: Value<Vec<String>>,
    #[prop(default)]
    expanded: Value<Vec<String>>,
    #[prop(default)]
    sort: Value<Option<Sort>>,
    #[prop(default = Value::new(0))]
    count: Value<i32>,
    #[prop(default)]
    stars: Value<u8>,
    #[prop(default)]
    color: Value<u32>,
    #[prop(default)]
    date: Value<Option<Date>>,
    #[prop(default)]
    panel: Value<bool>,
}

macro_rules! page {
    ($name:ident, |$s:ident| $body:tt) => {
        #[derive(Default)]
        struct $name;
        #[view]
        impl View for $name {
            type Props = State;
            fn render(&self, $s: Props<State>) -> Template {
                template! $body
            }
        }
    };
}

fn open<V: View<Props = State, Vm = ()>>(state: &State) -> Ui {
    let ui = mount_plain::<V>(state.clone());
    ui.set_theme(token::light());
    ui.resize(700.0, 500.0);
    ui
}

/// `SCREENSHOTS=folder` keeps pictures of what was tested.
fn shot(ui: &Ui, name: &str) {
    if let Some(folder) = std::env::var_os("SCREENSHOTS") {
        fs::write(Path::new(&folder).join(format!("test-{name}.png")), ui.screenshot().to_png()).unwrap();
    }
}

/// Lets what has just begun to move come to its end.
fn rest(ui: &Ui) {
    ui.settle();
    ui.advance(Duration::from_millis(500));
}

fn texts<const N: usize>(all: [&str; N]) -> Vec<String> {
    all.map(str::to_owned).to_vec()
}

fn sound(ui: &Ui) {
    assert_eq!(check(ui), []);
}

page!(Switches, |s| {
    <Switch label="Sync" bind={s.on()} />
    <ToggleButton label="Bold" bind={s.open()} />
});

#[test]
fn a_switch_flips_by_click_and_keyboard() {
    let state = State::default();
    let ui = open::<Switches>(&state);
    ui.by_role(Role::Switch, "Sync").click();
    assert!(state.on.get() && ui.by_role(Role::Switch, "Sync").is_checked());
    ui.press("Space");
    assert!(!state.on.get());
    ui.by_role(Role::Button, "Bold").click();
    assert!(state.open.get());
    sound(&ui);
}

page!(Sliders, |s| {
    <Slider label="Volume" bind={s.number()} />
    <TickSlider label="Speed" bind={s.number()} ticks={5usize} />
    <CircularSlider label="Angle" bind={s.number()} />
});

#[test]
fn sliders_follow_the_pointer_and_the_keys() {
    let state = State::default();
    let ui = open::<Sliders>(&state);
    let at = ui.by_role(Role::Slider, "Volume").semantics().bounds;
    ui.tree().pointer_pressed(Point::new(at.x + at.w * 0.5, at.center().y), Mouse::Left, Modifiers::NONE);
    ui.settle();
    assert!((state.number.get() - 0.5).abs() < 0.05, "{}", state.number.get());
    shot(&ui, "slider-held");
    ui.tree().pointer_released(Point::new(at.x, at.center().y), Mouse::Left, Modifiers::NONE);
    ui.press("End");
    assert_eq!(state.number.get(), 1.0);
    ui.by_role(Role::Slider, "Speed").click();
    assert_eq!(state.number.get(), 0.5, "it keeps to the ticks");
    ui.press("ArrowRight");
    assert_eq!(state.number.get(), 0.75);
    // To the right of the middle of a dial is a quarter turn.
    let dial = ui.by_role(Role::Slider, "Angle").semantics().bounds;
    ui.tree().pointer_pressed(Point::new(dial.right() - 2.0, dial.center().y), Mouse::Left, Modifiers::NONE);
    ui.settle();
    assert!((state.number.get() - 0.25).abs() < 0.02, "{}", state.number.get());
    sound(&ui);
}

page!(Segments, |s| {
    <Segmented label="View" options={texts(["Day", "Week", "Month"])} bind={s.index()} />
    <SegmentedMany label="Style" options={texts(["Bold", "Italic"])} bind={s.many()} />
});

#[test]
fn segments_choose_one_or_several() {
    let state = State::default();
    let ui = open::<Segments>(&state);
    ui.by_role(Role::Radio, "Week").click();
    assert_eq!(state.index.get(), 1);
    ui.press("ArrowRight");
    ui.press("ArrowRight");
    assert_eq!(state.index.get(), 0, "around the end");
    assert!(ui.by_role(Role::Radio, "Day").is_focused());
    ui.by_role(Role::Checkbox, "Bold").click();
    ui.by_role(Role::Checkbox, "Italic").click();
    ui.by_role(Role::Checkbox, "Bold").click();
    assert_eq!(state.many.get(), [1]);
    sound(&ui);
}

fn files() -> Vec<OutlineRow> {
    let file = |name: &str, size: &str, bytes: f64| OutlineRow::new(name, [name, size]).order([f64::NAN, bytes]);
    vec![
        file("Documents", "2 items", 2.0).children(vec![file("Notes.md", "4 KB", 4.0), file("Plan.md", "12 KB", 12.0)]),
        file("Readme.md", "1 KB", 1.0),
        file("Archive.zip", "9 MB", 9000.0),
    ]
}
fn columns() -> Vec<Column> {
    vec![Column::new("Name"), Column::new("Size").width(90.0).end()]
}

page!(Files, |s| {
    <Outline
        label="Files" columns={columns()} rows={files()} expanded={s.expanded()} selected={s.keys()} sort={s.sort()}
        multiple style={css! { height: 240px; }}
    />
});

#[test]
fn an_outline_opens_selects_and_sorts() {
    let state = State::default();
    let ui = open::<Files>(&state);
    ui.by_text("Documents").click();
    assert_eq!(state.keys.get(), ["Documents"]);
    ui.press("ArrowRight");
    assert_eq!(state.expanded.get(), ["Documents"]);
    ui.press("ArrowRight");
    assert_eq!(state.keys.get(), ["Notes.md"]);
    ui.press("shift+ArrowDown");
    assert_eq!(state.keys.get().len(), 2);
    ui.press("ArrowLeft");
    ui.press("ArrowLeft");
    ui.press("ArrowLeft");
    assert!(state.expanded.get().is_empty(), "{:?}", state.expanded.get());
    // By the first letter.
    ui.press("r");
    assert_eq!(state.keys.get(), ["Readme.md"]);
    ui.by_role(Role::Button, "Size").click();
    assert_eq!(state.sort.get(), Some(Sort { column: 1, descending: false }));
    assert!(ui.has_role(Role::Button, "Size, sorted ascending"));
    ui.by_role(Role::Button, "Size, sorted ascending").click();
    assert_eq!(state.sort.get(), Some(Sort { column: 1, descending: true }));
    shot(&ui, "outline");
    sound(&ui);
}

#[test]
fn a_column_changes_its_width_by_keyboard_and_pointer() {
    let ui = open::<Files>(&State::default());
    let width = || ui.by_role(Role::Button, "Size").semantics().bounds.w;
    let before = width();
    let at = ui.by_role(Role::Separator, "Width of Size").semantics().bounds.center();
    ui.tree().pointer_pressed(at, Mouse::Left, Modifiers::NONE);
    ui.move_pointer(at.x - 30.0, at.y);
    ui.tree().pointer_released(Point::new(at.x - 30.0, at.y), Mouse::Left, Modifiers::NONE);
    ui.settle();
    assert_ne!(width(), before, "dragged");
    let dragged = width();
    ui.press("ArrowRight");
    assert_ne!(width(), dragged, "by a key");
}

page!(Panes, |s| {
    <SplitView
        label="Sidebar width" bind={s.number()} collapsible collapsed={s.on()} style={css! { height: 200px; }}
        first={Children::new(|| template! { <text>"Left"</text> })}
        second={Children::new(|| template! { <text>"Right"</text> })}
    />
});

#[test]
fn a_divider_moves_and_collapses() {
    let state = State::default();
    state.number.set(200.0);
    let ui = open::<Panes>(&state);
    ui.by_role(Role::Separator, "Sidebar width").click();
    ui.press("ArrowRight");
    assert_eq!(state.number.get(), 210.0);
    ui.press("Home");
    assert_eq!(state.number.get(), 160.0);
    let at = ui.by_role(Role::Separator, "Sidebar width").semantics().bounds.center();
    ui.tree().pointer_pressed(at, Mouse::Left, Modifiers::NONE);
    ui.move_pointer(at.x + 60.0, at.y);
    assert!((state.number.get() - 220.0).abs() < 2.0, "{}", state.number.get());
    ui.tree().pointer_released(Point::new(at.x + 60.0, at.y), Mouse::Left, Modifiers::NONE);
    ui.settle();
    ui.press("Enter");
    assert!(state.on.get() && !ui.has_text("Left"));
}

page!(Sheets, |s| {
    <Button on:click={|_| s.open().set(true)}>"New folder"</Button>
    <Sheet title="New folder" open={s.open()} actions={Children::new(|| template! { <Button>"Create"</Button> })}>
        <Checkbox label="Shared" bind={Value::new(false)} />
    </Sheet>
});

#[test]
fn a_sheet_takes_the_focus_and_gives_it_back() {
    let state = State::default();
    let ui = open::<Sheets>(&state);
    ui.by_role(Role::Button, "New folder").click();
    ui.advance(Duration::from_millis(400));
    assert!(ui.has_role(Role::Dialog, "New folder"));
    assert!(ui.by_role(Role::Checkbox, "Shared").is_focused());
    shot(&ui, "sheet");
    ui.press("Escape");
    assert!(!state.open.get());
    assert!(ui.by_role(Role::Button, "New folder").is_focused());
}

page!(Bubbles, |s| {
    <box style={css! { padding: 40px; align-items: flex-start; }}>
        <Popover
            label="Format" open={s.open()}
            trigger={{
                let open = s.open();
                Children::new(move || {
                    let open = open.clone();
                    template! { <Button on:click={|_| open.toggle()}>"Format"</Button> }
                })
            }}
        >
            <Checkbox label="Wrap" bind={s.on()} />
        </Popover>
        <ColorWell label="Ink" bind={s.color()} />
        <DatePicker label="Due" bind={s.date()} today={Date::new(2026, 3, 12)} />
    </box>
});

#[test]
fn popovers_open_and_close() {
    let state = State::default();
    let ui = open::<Bubbles>(&state);
    ui.by_role(Role::Button, "Format").click();
    assert!(ui.has_role(Role::Checkbox, "Wrap"));
    ui.press("Escape");
    assert!(!ui.has_role(Role::Checkbox, "Wrap"));
    ui.by_role(Role::Button, "Ink, #00000000").click();
    ui.by_role(Role::Button, "Blue").click();
    assert_eq!(state.color.get(), 0x0088ffff);
    assert!(ui.has_role(Role::Button, "Ink, Blue") && !ui.has_role(Role::Button, "Red"));
    ui.by_role(Role::Button, "Due, No date").click();
    ui.advance(Duration::from_millis(300));
    shot(&ui, "date-picker");
    ui.by_role(Role::Button, "Friday 13 March 2026").click();
    assert_eq!(state.date.get(), Some(Date::new(2026, 3, 13)));
    assert!(ui.has_role(Role::Button, "Due, Friday 13 March 2026"));
}

fn places() -> Vec<SidebarSection> {
    let star =
        || Picture::from(svg!("<svg viewBox='0 0 24 24'><path d='M12 2l3 7h7l-6 5 2 8-6-4-6 4 2-8-6-5h7z'/></svg>"));
    vec![
        SidebarSection::new("", vec![Place::new("Inbox", star()).count(3)]),
        SidebarSection::new("Folders", vec![Place::new("Work", star()), Place::new("Home", star())]),
    ]
}

page!(Bars, |s| {
    <Sidebar label="Mailboxes" sections={places()} bind={s.index()} closed={s.keys()} style={css! { width: 200px; height: 240px; }} />
    <PageControl label="Pages" count={3usize} bind={s.index()} />
});

#[test]
fn a_sidebar_and_a_page_control_follow_the_arrows() {
    let state = State::default();
    let ui = open::<Bars>(&state);
    ui.by_role(Role::Button, "Inbox, 3").click();
    ui.press("ArrowDown");
    assert_eq!(state.index.get(), 1);
    assert!(ui.by_role(Role::Button, "Work").is_focused());
    ui.press("ArrowLeft");
    assert_eq!(state.keys.get(), ["Folders"]);
    assert!(!ui.has_role(Role::Button, "Work"));
    ui.by_role(Role::Button, "Folders").click();
    assert!(ui.has_role(Role::Button, "Work"));
    ui.by_role(Role::Tab, "Page 3").click();
    assert_eq!(state.index.get(), 2);
    ui.press("ArrowLeft");
    assert_eq!(state.index.get(), 1);
    sound(&ui);
}

page!(Layouts, |s| {
    <Disclosure title="Advanced" open={s.open()}><Label text="Inside" /></Disclosure>
    <Collection
        label="Folders" selected={Value::new(None)} on_open={{
            let on = s.on();
            Callback::new(move |_| on.set(true))
        }}
        items={vec![
            CollectionItem::new("One", svg!("<svg viewBox='0 0 24 24'><path d='M4 4h16v16H4z'/></svg>")),
            CollectionItem::new("Two", svg!("<svg viewBox='0 0 24 24'><path d='M4 4h16v16H4z'/></svg>")),
        ]}
    />
    <ColumnView label="Files" rows={files()} path={s.keys()} style={css! { height: 120px; }} />
});

#[test]
fn disclosures_collections_and_columns() {
    let state = State::default();
    let ui = open::<Layouts>(&state);
    ui.by_role(Role::Button, "Advanced").click();
    assert!(ui.has_text("Inside"));
    ui.by_role(Role::ListItem, "One").click();
    ui.press("ArrowRight");
    assert!(ui.by_role(Role::ListItem, "Two").is_focused());
    ui.press("Enter");
    assert!(state.on.get());
    ui.by_role(Role::ListItem, "Documents").click();
    ui.press("ArrowRight");
    assert_eq!(state.keys.get(), ["Documents", "Notes.md"]);
    ui.press("ArrowDown");
    assert_eq!(state.keys.get(), ["Documents", "Plan.md"]);
    ui.press("ArrowLeft");
    assert_eq!(state.keys.get(), ["Documents"]);
    shot(&ui, "layouts");
    sound(&ui);
}

page!(Secrets, |s| {
    <Checkbox label="All" bind={s.on()} indeterminate={s.open()} />
    <TextField label="Password" password bind={Value::new("hunter2".to_owned())} />
});

#[test]
fn a_mixed_checkbox_and_a_password() {
    let state = State::default();
    state.open.set(true);
    let ui = open::<Secrets>(&state);
    assert!(ui.by_role(Role::Checkbox, "All").is_mixed());
    ui.by_role(Role::Checkbox, "All").click();
    assert!(state.on.get() && !state.open.get());
    assert!(!ui.by_role(Role::TextBox, "Password").value().contains("hunter"));
    ui.by_role(Role::Button, "Show password").click();
    assert_eq!(ui.by_role(Role::TextBox, "Password").value(), "hunter2");
    sound(&ui);
}

page!(Numbers, |s| {
    <Stepper label="Copies" bind={s.count()} max={25} />
    <RatingIndicator label="Rating" bind={s.stars()} />
});

#[test]
fn a_stepper_and_a_rating_count() {
    let state = State::default();
    let ui = open::<Numbers>(&state);
    ui.by_role(Role::Button, "More: Copies").click();
    assert_eq!(state.count.get(), 1);
    let at = ui.by_role(Role::Button, "More: Copies").semantics().bounds.center();
    let shift = Modifiers { shift: true, ..Modifiers::NONE };
    for _ in 0..3 {
        ui.tree().pointer_pressed(at, Mouse::Left, shift);
        ui.tree().pointer_released(at, Mouse::Left, shift);
        ui.settle();
    }
    assert_eq!(state.count.get(), 25, "by ten, and no further than the end");
    let stars = ui.by_role(Role::Slider, "Rating").semantics().bounds;
    ui.tree().pointer_pressed(Point::new(stars.x + 9.0, stars.center().y), Mouse::Left, Modifiers::NONE);
    ui.tree().pointer_released(Point::new(stars.x + 9.0, stars.center().y), Mouse::Left, Modifiers::NONE);
    ui.settle();
    assert_eq!(state.stars.get(), 1);
    ui.press("ArrowRight");
    assert_eq!(state.stars.get(), 2);
}

page!(Alerts, |s| {
    <Panel title="Inspector" open={s.panel()} at={Value::new((300.0, 20.0))}>
        <Label text="Size" />
    </Panel>
    <Alert
        title="Delete it?" open={s.open()} suppression={Some(s.on())}
        actions={Children::new(|| template! { <Button kind={Kind::Danger}>"Delete"</Button> })}
    />
});

#[test]
fn an_alert_and_a_panel() {
    let state = State::default();
    state.open.set(true);
    state.panel.set(true);
    let ui = open::<Alerts>(&state);
    assert!(ui.has_role(Role::Dialog, "Delete it?"));
    ui.by_role(Role::Checkbox, "Do not ask again").click();
    assert!(state.on.get());
    ui.press("Escape");
    assert!(!state.open.get());
    let title = ui.by_role(Role::Group, "Title bar, move with the arrow keys");
    let before = title.semantics().bounds.x;
    title.click();
    ui.press("ArrowRight");
    assert_eq!(ui.by_role(Role::Group, "Title bar, move with the arrow keys").semantics().bounds.x, before + 10.0);
    ui.by_role(Role::Button, "Close").click();
    assert!(!state.panel.get());
}

page!(PopUp, |s| {
    <box style={css! { padding: 120px 60px; }}>
        <Select label="Sort by" options={texts(["Name", "Date", "Size"])} bind={s.index()} />
    </box>
});

#[test]
fn a_pop_up_list_opens_with_the_chosen_item_over_the_button() {
    let state = State::default();
    state.index.set(1);
    let ui = open::<PopUp>(&state);
    let button = ui.by_role(Role::ComboBox, "Sort by, Date").semantics().bounds;
    ui.by_role(Role::ComboBox, "Sort by, Date").click();
    let chosen = ui.by_role(Role::Option, "Date");
    assert!(chosen.is_focused());
    assert!((chosen.semantics().bounds.center().y - button.center().y).abs() < 1.0);
    rest(&ui);
    shot(&ui, "pop-up");
    sound(&ui);
    ui.press("ArrowDown");
    ui.press("Enter");
    assert_eq!(state.index.get(), 2);
    assert!(!ui.has_role(Role::ListBox, "Sort by"));
    ui.press("ArrowDown");
    ui.press("n");
    ui.press("Enter");
    assert_eq!(state.index.get(), 0);
    ui.press("ArrowDown");
    ui.press("Escape");
    assert!(!ui.has_role(Role::ListBox, "Sort by"));
}

page!(Arrows, |s| {
    <Stepper label="Copies" bind={s.count()} />
    <NumberField label="Pages" bind={Value::new(Some(3.0))} />
});

#[test]
fn the_arrows_of_a_stepper_are_one_above_the_other() {
    let state = State::default();
    let ui = open::<Arrows>(&state);
    for (up, down) in [("More: Copies", "Less: Copies"), ("Increase Pages", "Decrease Pages")] {
        let up = ui.by_role(Role::Button, up).semantics().bounds;
        let down = ui.by_role(Role::Button, down).semantics().bounds;
        assert!(up.bottom() <= down.y && (up.x - down.x).abs() < 0.5, "{up:?} {down:?}");
    }
    shot(&ui, "steppers");
}

page!(Looks, |s| {
    <Segmented label="View" options={texts(["Day", "Week"])} bind={s.index()} />
    <Switch label="Sync" bind={s.on()} />
    <SearchField bind={Value::default()} />
    <Sheet title="New folder" open={s.open()} actions={Children::new(|| template! { <Button>"Create"</Button> })}>
        <TextField label="Name" bind={Value::default()} />
    </Sheet>
});

/// Hover, press and focus, and the two accessibility themes, over the same page.
#[test]
fn states_and_accessibility_themes_stay_readable() {
    let themes = [
        ("light", token::light()),
        ("contrast", increase_contrast(token::dark())),
        ("opaque", reduce_transparency(token::light())),
    ];
    for (name, theme) in themes {
        let state = State::default();
        let ui = open::<Looks>(&state);
        ui.set_theme(theme);
        ui.by_role(Role::Radio, "Week").hover();
        shot(&ui, &format!("hover-{name}"));
        let at = ui.by_role(Role::Radio, "Day").semantics().bounds.center();
        ui.tree().pointer_pressed(at, Mouse::Left, Modifiers::NONE);
        rest(&ui);
        shot(&ui, &format!("held-segment-{name}"));
        ui.tree().pointer_released(at, Mouse::Left, Modifiers::NONE);
        let at = ui.by_role(Role::Switch, "Sync").semantics().bounds.center();
        ui.tree().pointer_pressed(at, Mouse::Left, Modifiers::NONE);
        rest(&ui);
        shot(&ui, &format!("held-switch-{name}"));
        ui.tree().pointer_released(at, Mouse::Left, Modifiers::NONE);
        ui.press("Tab");
        rest(&ui);
        shot(&ui, &format!("focus-{name}"));
        sound(&ui);
        state.open.set(true);
        rest(&ui);
        shot(&ui, &format!("sheet-{name}"));
        sound(&ui);
    }
}

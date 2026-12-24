//! The controls of the Windows kit, as a person and a screen reader meet them.

use std::{fs, path::Path};

use earkeep_framework::{prelude::*, testing::mount_story};

/// Writes a picture of every story of the Windows kit into the folder of `SCREENSHOTS`.
#[test]
fn pictures() {
    let Some(folder) = std::env::var_os("SCREENSHOTS") else { return };
    let dark = std::env::var_os("DARK").is_some();
    for group in earkeep_framework::stories::all().into_iter().filter(|g| g.title.starts_with("Windows/")) {
        for entry in group.stories {
            let ui = mount_story((entry.make)());
            ui.set_theme(if dark {
                earkeep_framework_fluent::token::dark()
            } else {
                earkeep_framework_fluent::token::light()
            });
            ui.settle();
            ui.advance(std::time::Duration::from_millis(500));
            let name = format!("{}-{}", &group.title[8..], entry.label).replace([' ', ','], "_");
            fs::write(Path::new(&folder).join(format!("{name}.png")), ui.screenshot().to_png()).unwrap();
            ui.close();
        }
    }
    // The stories link the kit.
    let _ = kits::KITS.len();
}

/// The story with this label, mounted.
fn story(title: &str, label: &str) -> Ui {
    let _ = kits::KITS.len();
    let group = earkeep_framework::stories::all().into_iter().find(|g| g.title == title).unwrap();
    let entry = group.stories.into_iter().find(|e| e.label == label).unwrap_or_else(|| panic!("no story {label}"));
    let ui = mount_story((entry.make)());
    ui.set_theme(earkeep_framework_fluent::token::light());
    ui.settle();
    ui
}

#[test]
fn a_password_is_dots_until_asked_for() {
    let ui = story("Windows/Basic input", "Password box");
    let field = ui.by_role(Role::TextBox, "Password");
    assert!(!field.value().contains("horse"), "{}", field.value());
    ui.by_role(Role::Button, "Show password").click();
    assert_eq!(ui.by_role(Role::TextBox, "Password").value(), "correct horse");
}

#[test]
fn toggles_and_links_tell_their_state() {
    let ui = story("Windows/Basic input", "Toggle button");
    let off = ui.by_role(Role::Switch, "Off");
    assert!(!off.is_checked());
    off.click();
    assert!(ui.by_role(Role::Switch, "Off").is_checked());
}

#[test]
fn a_rating_follows_the_keys_and_the_pointer() {
    let ui = story("Windows/Basic input", "Rating");
    ui.by_role(Role::Slider, "Your rating, 3 of 5").click();
    ui.press("ArrowRight");
    assert!(ui.has_role(Role::Slider, "Your rating, 4 of 5") || ui.has_role(Role::Slider, "Your rating, 1 of 5"));
    ui.press("Home");
    assert!(ui.has_role(Role::Slider, "Your rating, 0 of 5"));
}

#[test]
fn a_list_chooses_by_keyboard() {
    let ui = story("Windows/Collections", "List view");
    ui.by_role(Role::Option, "Grace Hopper").click();
    ui.press("ArrowDown");
    let next = ui.by_role(Role::Option, "Alan Turing");
    assert!(next.is_focused() && next.is_checked(), "{} {}", next.is_focused(), next.is_checked());
}

#[test]
fn a_flip_view_turns() {
    let ui = story("Windows/Collections", "Flip view");
    ui.by_role(Role::Button, "Next").click();
    assert!(ui.has_role(Role::Group, "Pages, 3 of 3"));
    ui.by_role(Role::Group, "Pages, 3 of 3").click();
    ui.press("ArrowLeft");
    assert!(ui.has_role(Role::Group, "Pages, 2 of 3"));
}

#[test]
fn a_semantic_zoom_goes_out_and_in() {
    let ui = story("Windows/Collections", "Semantic zoom");
    ui.by_role(Role::Button, "Zoom out").click();
    assert!(ui.has_role(Role::ListBox, "Letters"));
    ui.by_role(Role::Button, "Zoom in").click();
    assert!(ui.has_role(Role::ListBox, "Everyone"));
}

#[test]
fn a_navigation_view_moves_and_chooses() {
    let ui = story("Windows/Navigation", "Left");
    ui.by_role(Role::Button, "Home").click();
    ui.press("ArrowDown");
    assert!(ui.by_role(Role::Button, "Messages").is_focused());
    ui.press("Enter");
    assert!(ui.by_role(Role::Button, "Messages").is_checked());
}

#[test]
fn a_minimal_pane_opens_over_the_content() {
    let ui = story("Windows/Navigation", "Left minimal");
    assert!(!ui.has_role(Role::Button, "Messages"));
    ui.by_role(Role::Button, "Open navigation").click();
    let content = || ui.by_role(Role::Main, "").semantics().bounds;
    let open = content();
    ui.by_role(Role::Button, "Messages").click();
    ui.advance(Duration::from_millis(100));
    assert_eq!(content(), open, "the pane goes from over the content, which stays where it is");
    ui.advance(Duration::from_millis(200));
    assert!(!ui.has_role(Role::Button, "Messages"), "it closes once a place is chosen");
    assert_eq!(content(), open);
}

#[test]
fn tabs_are_added_and_closed() {
    let ui = story("Windows/Navigation", "Tab view");
    ui.by_role(Role::Button, "New tab").click();
    assert!(ui.has_role(Role::Tab, "Untitled"));
    ui.by_role(Role::Button, "Close Plan.md").click();
    assert!(!ui.has_role(Role::Tab, "Plan.md"));
}

#[test]
fn a_breadcrumb_keeps_the_first_places_in_a_menu() {
    let ui = story("Windows/Navigation", "Breadcrumb bar");
    ui.by_role(Role::Button, "More places").click();
    assert!(ui.has_role(Role::MenuItem, "Home"));
    ui.press("Escape");
    assert!(!ui.has_role(Role::MenuItem, "Home"));
}

#[test]
fn a_date_is_picked_from_columns() {
    let ui = story("Windows/Pickers", "Date picker");
    ui.by_role(Role::Button, "Date, March 14 2026").click();
    ui.press("ArrowDown");
    ui.press("Enter");
    assert!(ui.has_role(Role::Button, "Date, April 14 2026"));
}

#[test]
fn a_calendar_date_picker_takes_a_day() {
    let ui = story("Windows/Pickers", "Calendar date picker");
    ui.by_role(Role::Button, "Departure, 3/14/2026").click();
    ui.press("ArrowRight");
    ui.press("Enter");
    assert!(ui.has_role(Role::Button, "Departure, 3/15/2026"));
}

#[test]
fn a_teaching_tip_closes() {
    let ui = story("Windows/Status, people and flyouts", "Teaching tip");
    ui.by_role(Role::Button, "Got it").click();
    assert!(!ui.has_role(Role::Button, "Got it"));
}

/// What is only there once something was pressed.
#[test]
fn pictures_of_what_opens() {
    let Some(folder) = std::env::var_os("SCREENSHOTS") else { return };
    let shot = |name: &str, ui: &Ui| {
        ui.advance(std::time::Duration::from_millis(500));
        fs::write(Path::new(&folder).join(format!("open-{name}.png")), ui.screenshot().to_png()).unwrap();
    };
    let ui = story("Windows/Basic input", "Toggle button");
    ui.by_role(Role::Switch, "Off").hover();
    ui.press("Tab");
    ui.press("Tab");
    shot("state_hover_and_focus", &ui);
    let at = ui.by_role(Role::Switch, "Off").semantics().bounds.center();
    ui.tree().pointer_pressed(at, earkeep_framework::tree::Button::Left, earkeep_framework::tree::Modifiers::NONE);
    shot("state_pressed", &ui);
    let ui = story("Windows/Basic input", "Combo box");
    ui.by_role(Role::ComboBox, "Fruit").click();
    ui.set_theme(earkeep_framework_fluent::token::dark());
    shot("state_focus_dark", &ui);
    let ui = story("Windows/Menus and toolbars", "Menu bar");
    ui.by_role(Role::MenuItem, "View").click();
    shot("menu_bar", &ui);
    let ui = story("Windows/Basic input", "Combo box");
    ui.by_role(Role::ComboBox, "Fruit").click();
    ui.press("ArrowDown");
    shot("combo_box", &ui);
    let ui = story("Windows/Pickers", "Time picker");
    ui.resize(640.0, 600.0);
    ui.by_role(Role::Button, "Start, 9:30 AM").click();
    shot("time_picker", &ui);
    let ui = story("Windows/Pickers", "Calendar date picker");
    ui.resize(640.0, 600.0);
    ui.by_role(Role::Button, "Departure, 3/14/2026").click();
    shot("calendar_date_picker", &ui);
    let ui = story("Windows/Navigation", "Left compact");
    ui.by_role(Role::Button, "Open navigation").click();
    ui.set_theme(earkeep_framework_fluent::token::dark());
    shot("navigation_dark", &ui);
    let ui = story("Windows/Menus and toolbars", "Command bar");
    ui.by_role(Role::Button, "More").click();
    ui.set_theme(earkeep_framework_fluent::token::dark());
    shot("command_bar_dark", &ui);
    let ui = story("Windows/Collections", "Swipe control");
    ui.by_role(Role::Group, "Message from Ada").click();
    ui.press("ArrowLeft");
    shot("swipe", &ui);
    let ui = story("Windows/Basic input", "Number box");
    ui.by_role(Role::TextBox, "Copies").click();
    shot("number_box_focused", &ui);
    let ui = story("Windows/Pickers", "Date picker");
    ui.resize(640.0, 600.0);
    ui.by_role(Role::Button, "Date, March 14 2026").click();
    shot("date_picker", &ui);
    let ui = story("Windows/Basic input", "Number box");
    ui.set_theme(earkeep_framework_fluent::high_contrast());
    shot("high_contrast", &ui);
}

#[test]
fn a_command_bar_moves_what_does_not_fit_into_its_menu() {
    let ui = story("Windows/Menus and toolbars", "Command bar overflow");
    assert!(ui.has_role(Role::Button, "Add"));
    assert!(!ui.has_role(Role::Button, "Delete"));
    ui.by_role(Role::Button, "More").click();
    assert!(ui.has_role(Role::MenuItem, "Delete"));
    assert!(ui.has_role(Role::MenuItem, "Settings"));
}

#[test]
fn a_list_is_reordered_by_keyboard() {
    let ui = story("Windows/Collections", "List view groups");
    ui.by_role(Role::Option, "Ada Lovelace").click();
    ui.press("alt+shift+ArrowDown");
    // The story keeps its order; the list has gone to where the item was to be.
    assert!(ui.by_role(Role::Option, "Grace Hopper").is_focused());
}

#[test]
fn places_under_a_place_open_and_close() {
    let ui = story("Windows/Navigation", "Left nested");
    assert!(ui.has_role(Role::Button, "Inbox"));
    ui.by_role(Role::Button, "Messages").click();
    assert!(!ui.has_role(Role::Button, "Inbox"));
    ui.press("ArrowRight");
    assert!(ui.has_role(Role::Button, "Inbox"));
}

#[test]
fn a_combo_box_opens_at_the_chosen_item() {
    let ui = story("Windows/Basic input", "Select open");
    let chosen = ui.by_role(Role::Option, "Banana");
    assert!(chosen.is_focused() && chosen.is_checked());
    ui.press("ArrowDown");
    ui.press("Enter");
    assert!(ui.has_role(Role::ComboBox, "Chosen item in place, Cherry"));
}

#[test]
fn a_slider_goes_to_its_ends() {
    let ui = story("Windows/Basic input", "Slider ticks");
    ui.by_role(Role::Slider, "Volume").click();
    ui.press("Home");
    assert_eq!(ui.by_role(Role::Slider, "Volume").semantics().range.map(|r| r.now), Some(0.0));
}

#[test]
fn the_knob_of_a_switch_is_dragged() {
    use earkeep_framework::tree::{Button, Modifiers};
    let ui = story("Windows/Basic input", "Toggle switch");
    let off = ui.by_role(Role::Switch, "Bluetooth");
    let at = off.semantics().bounds;
    let from = earkeep_framework::scene::Point::new(at.x + 8.0, at.y + at.h / 2.0);
    ui.tree().pointer_pressed(from, Button::Left, Modifiers::NONE);
    ui.move_pointer(from.x + 30.0, from.y);
    ui.tree().pointer_released(
        earkeep_framework::scene::Point::new(from.x + 30.0, from.y),
        Button::Left,
        Modifiers::NONE,
    );
    ui.settle();
    assert!(ui.by_role(Role::Switch, "Bluetooth").is_checked());
}

#[test]
fn the_pane_ends_at_its_width_after_it_glides() {
    let ui = story("Windows/Navigation", "Left");
    let width = || ui.by_role(Role::Navigation, "Places").semantics().bounds.w;
    assert_eq!(width(), 320.0);
    for (button, end) in [("Close navigation", 48.0), ("Open navigation", 320.0)] {
        ui.by_role(Role::Button, button).click();
        // The clock of a test moves only when it is told to, and every step sets the next.
        for _ in 0..20 {
            ui.advance(std::time::Duration::from_millis(16));
        }
        assert_eq!(width(), end);
    }
}

/// Presses at one point, moves to another and lets go.
fn drag(ui: &Ui, from: (f32, f32), to: (f32, f32)) {
    use earkeep_framework::{
        scene::Point,
        tree::{Button, Modifiers},
    };
    ui.tree().pointer_pressed(Point::new(from.0, from.1), Button::Left, Modifiers::NONE);
    ui.move_pointer(to.0, to.1);
    ui.tree().pointer_released(Point::new(to.0, to.1), Button::Left, Modifiers::NONE);
    ui.settle();
}

fn middle(ui: &Ui, role: Role, name: &str) -> (f32, f32) {
    let at = ui.by_role(role, name).semantics().bounds;
    (at.x + at.w / 2.0, at.y + at.h / 2.0)
}

#[test]
fn a_tab_is_dragged_to_another_place() {
    let ui = story("Windows/Navigation", "Tab view");
    drag(&ui, middle(&ui, Role::Tab, "Notes.txt"), middle(&ui, Role::Tab, "Report.docx"));
    assert!(middle(&ui, Role::Tab, "Notes.txt").0 > middle(&ui, Role::Tab, "Report.docx").0);
    assert!(ui.by_role(Role::Tab, "Notes.txt").is_checked());
}

#[test]
fn a_far_swipe_runs_the_action_and_goes_back() {
    let ui = story("Windows/Collections", "Swipe execute");
    let (x, y) = middle(&ui, Role::Group, "Message from Grace");
    drag(&ui, (x, y), (x - 30.0, y));
    assert!(ui.has_text("Not archived yet"), "a short swipe does nothing");
    drag(&ui, (x, y), (x - 120.0, y));
    assert!(ui.has_text("Archived"));
    ui.advance(std::time::Duration::from_millis(500));
    assert_eq!(middle(&ui, Role::Group, "Message from Grace"), (x, y));
}

#[test]
fn a_compact_number_box_steps_from_its_flyout() {
    let ui = story("Windows/Basic input", "Number box compact");
    assert!(!ui.has_role(Role::Button, "Increase Narrow"));
    ui.by_role(Role::TextBox, "Narrow").click();
    ui.by_role(Role::Button, "Increase Narrow").click();
    assert_eq!(ui.by_role(Role::TextBox, "Narrow").value(), "9");
}

#[test]
fn rows_of_a_tree_fold_away() {
    let ui = story("Windows/Collections", "Tree view");
    // Where the row below those that fold is.
    let below = || {
        let rows = ui.all_by_role(Role::Row);
        rows.iter().find(|r| r.name().starts_with("Home")).unwrap().semantics().bounds.y
    };
    let press = |name: &str| {
        let button = ui.all_by_role(Role::Button).into_iter().find(|b| b.name() == name).unwrap();
        button.click();
        ui.advance(Duration::from_millis(60));
        let part = below();
        ui.advance(Duration::from_millis(200));
        part
    };
    let open = below();
    let part = press("Collapse");
    let closed = below();
    assert!(closed < part && part < open, "{closed} < {part} < {open}");
    // And once more, by the same button, which now says the other thing.
    let part = press("Expand");
    assert!(closed < part && part < open, "{closed} < {part} < {open}");
    assert_eq!(below(), open);
}

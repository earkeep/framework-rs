use std::{fs, path::Path};

use earkeep_framework::{
    prelude::*,
    style::{Color, Theme, token},
    testing::{check_stories, mount_plain},
};
use kits::{
    apple, fluent, material,
    settings::{BRANDS, Settings},
    shadcn,
};

fn shot(ui: &Ui, name: &str) {
    if let Some(folder) = std::env::var_os("SCREENSHOTS") {
        fs::write(Path::new(&folder).join(format!("{name}.png")), ui.screenshot().to_png()).unwrap();
    }
}

/// Runs what follows for the page of each kit.
macro_rules! each_kit {
    (|$ui:ident, $settings:ident, $place:ident, $name:ident| $body:block) => {
        each_kit!(@ 0, "apple", apple, $ui, $settings, $place, $name, $body);
        each_kit!(@ 1, "material", material, $ui, $settings, $place, $name, $body);
        each_kit!(@ 2, "windows", fluent, $ui, $settings, $place, $name, $body);
        each_kit!(@ 3, "shadcn", shadcn, $ui, $settings, $place, $name, $body);
    };
    (@ $i:literal, $label:literal, $kit:ident, $ui:ident, $settings:ident, $place:ident, $name:ident, $body:block) => {{
        let ($settings, $place, $name) = (Settings::default(), Value::new(0usize), $label);
        $settings.kit.set($i);
        let $ui = mount_plain::<$kit::Page>($kit::PageProps { settings: $settings.clone(), place: $place.clone() });
        $ui.set_theme($settings.theme());
        $ui.resize(900.0, 860.0);
        $body
        $ui.close();
    }};
}

#[test]
fn apple_stories_are_sound() {
    check_stories("Apple", earkeep_framework_apple::token::light(), earkeep_framework_apple::token::dark());
}
#[test]
fn material_stories_are_sound() {
    check_stories("Material", earkeep_framework_material::token::light(), earkeep_framework_material::token::dark());
}
#[test]
fn windows_stories_are_sound() {
    check_stories("Windows", earkeep_framework_fluent::token::light(), earkeep_framework_fluent::token::dark());
}

#[test]
fn shadcn_stories_are_sound() {
    check_stories("shadcn", earkeep_framework_shadcn::token::light(), earkeep_framework_shadcn::token::dark());
}

#[test]
fn every_kit_looks_like_itself() {
    each_kit!(|ui, settings, place, name| {
        for (i, section) in ["controls", "forms", "messages", "lists"].into_iter().enumerate() {
            place.set(i);
            ui.settle();
            ui.advance(Duration::from_millis(400));
            shot(&ui, &format!("{name}-{section}"));
        }
        place.set(0);
        settings.is_dark.set(true);
        ui.set_theme(settings.theme());
        ui.settle();
        ui.advance(Duration::from_millis(400));
        shot(&ui, &format!("{name}-dark"));
        settings.is_dark.set(false);
        settings.brand.set(1);
        settings.roundness.set(2.0);
        ui.set_theme(settings.theme());
        ui.settle();
        ui.advance(Duration::from_millis(400));
        shot(&ui, &format!("{name}-branded"));
    });
}

#[test]
fn a_select_works_by_keyboard() {
    each_kit!(|ui, settings, _place, name| {
        ui.by_role(Role::ComboBox, "Brand, The kit's own").click();
        assert!(ui.has_role(Role::ListBox, "Brand"), "{name}");
        assert!(ui.by_role(Role::Option, "The kit's own").is_focused());
        ui.press("ArrowDown");
        ui.press("ArrowDown");
        ui.press("Enter");
        assert_eq!(settings.brand.get(), 2, "{name}");
        assert!(ui.by_role(Role::ComboBox, "Brand, Orange").is_focused(), "{name}: the focus comes back");
        ui.press("ArrowDown");
        ui.press("p");
        assert!(ui.by_role(Role::Option, "Pink").is_focused(), "{name}: by its first letter");
        shot(&ui, &format!("{name}-select"));
        ui.press("Escape");
        assert_eq!(settings.brand.get(), 2);
        assert!(!ui.has_role(Role::ListBox, "Brand"));
    });
}

#[test]
fn a_menu_skips_what_is_disabled() {
    each_kit!(|ui, _settings, _place, name| {
        ui.by_role(Role::Button, "More").click();
        assert!(ui.by_role(Role::MenuItem, "Rename").is_focused(), "{name}");
        ui.advance(Duration::from_millis(300));
        shot(&ui, &format!("{name}-menu"));
        ui.press("ArrowDown");
        ui.press("ArrowDown");
        assert!(ui.by_role(Role::MenuItem, "Delete").is_focused(), "{name}: Share is disabled");
        ui.press("Home");
        assert!(ui.by_role(Role::MenuItem, "Rename").is_focused(), "{name}");
        ui.press("Enter");
        assert!(!ui.has_role(Role::Menu, "More"), "{name}");
    });
}

#[test]
fn choices_follow_the_arrow_keys() {
    each_kit!(|ui, settings, _place, name| {
        ui.by_role(Role::Radio, "Medium").click();
        ui.press("ArrowDown");
        assert!(ui.by_role(Role::Radio, "Large").is_checked() && ui.by_role(Role::Radio, "Large").is_focused());
        ui.press("ArrowDown");
        assert!(ui.by_role(Role::Radio, "Small").is_checked(), "{name}: around the end");
        ui.by_role(Role::Tab, "Week").click();
        assert!(ui.by_role(Role::Radio, "Week").is_checked(), "{name}: the segments share the value");
        ui.by_role(Role::Switch, "Dark").click();
        assert!(settings.is_dark.get(), "{name}");
    });
}

#[test]
fn a_slider_drags_and_steps() {
    use earkeep_framework::{
        scene::Point,
        tree::{Button, Modifiers},
    };
    each_kit!(|ui, _settings, _place, name| {
        let now = || ui.by_role(Role::Slider, "Volume").semantics().range.unwrap().now;
        let at = ui.by_role(Role::Slider, "Volume").semantics().bounds;
        let y = at.center().y;
        ui.tree().pointer_pressed(Point::new(at.x + at.w * 0.25, y), Button::Left, Modifiers::NONE);
        ui.settle();
        assert!((now() - 0.25).abs() < 0.03, "{name}: {}", now());
        // Beyond the end, and off the slider.
        ui.move_pointer(at.right() + 500.0, y - 200.0);
        assert_eq!(now(), 1.0, "{name}");
        ui.tree().pointer_released(Point::new(at.right() + 500.0, y), Button::Left, Modifiers::NONE);
        ui.move_pointer(at.x + 5.0, y);
        assert_eq!(now(), 1.0, "{name}: it was let go");
        ui.press("PageDown");
        assert!((now() - 0.9).abs() < 0.001, "{name}: {}", now());
        ui.press("Home");
        assert_eq!(now(), 0.0, "{name}");
    });
}

#[test]
fn a_dialog_asks_and_a_field_complains() {
    each_kit!(|ui, _settings, place, name| {
        place.set(2);
        ui.settle();
        ui.by_role(Role::Button, "Delete the project").click();
        ui.advance(Duration::from_millis(400));
        shot(&ui, &format!("{name}-dialog"));
        assert!(ui.has_role(Role::Dialog, "Delete the project?"), "{name}");
        ui.press("Escape");
        assert!(!ui.has_role(Role::Dialog, "Delete the project?"), "{name}");
        place.set(1);
        ui.settle();
        assert!(ui.has_role(Role::Alert, "This is not a whole address"), "{name}");
        assert!(ui.by_role(Role::Button, "Save").is_disabled());
        ui.by_role(Role::TextBox, "Email").fill("sam@example.com");
        assert!(!ui.has_role(Role::Alert, "This is not a whole address"), "{name}");
        assert!(!ui.by_role(Role::Button, "Save").is_disabled(), "{name}");
    });
}

#[test]
fn a_tooltip_waits_and_a_spinner_goes_on() {
    use earkeep_framework::tree::Next;
    each_kit!(|ui, _settings, place, name| {
        ui.by_role(Role::Button, "Starred").hover();
        ui.advance(Duration::from_millis(1200));
        assert!(ui.has_role(Role::Tooltip, "Only the important ones"), "{name}");
        shot(&ui, &format!("{name}-tooltip"));
        ui.move_pointer(1.0, 1.0);
        assert!(!ui.has_role(Role::Tooltip, "Only the important ones"), "{name}");
        ui.advance(Duration::from_secs(1));
        assert_ne!(ui.tree().frame().next, Next::Now, "{name}: at rest nothing is drawn");
        place.set(2);
        ui.settle();
        assert_eq!(ui.tree().frame().next, Next::Now, "{name}: a spinner needs every frame");
    });
}

/// Every colour in a scene.
fn colors(ui: &Ui) -> Vec<String> {
    let text = format!("{:?}", ui.scene().prims);
    let mut all: Vec<_> = text
        .match_indices('#')
        .map(|(i, _)| text[i..].split(|c: char| c != '#' && !c.is_ascii_hexdigit()).next().unwrap().to_owned())
        .collect();
    all.sort();
    all.dedup();
    all
}

/// What grey tokens make, give or take rounding, or nothing at all.
fn is_grey(color: &str) -> bool {
    let channel = |i: usize| u8::from_str_radix(&color[i..i + 2], 16).unwrap();
    (color.len() == 9 && channel(7) == 0) || [1, 3, 5].into_iter().all(|i| channel(i).abs_diff(0x80) <= 2)
}

/// The point of the kits: with other tokens nothing of the old look is left.
#[test]
fn every_colour_comes_from_a_token() {
    let grey = |theme: Theme| {
        let (mut theme, gray) = (theme, Color::hex(0x808080ff));
        for color in theme.colors.values_mut() {
            *color = Color { a: color.a, ..gray };
        }
        theme.with_color(token::accent, gray).with_color(token::on_accent, gray).with_color(token::paper, gray)
    };
    each_kit!(|ui, settings, place, name| {
        for i in 0..4 {
            place.set(i);
            ui.set_theme(grey(settings.theme()));
            ui.advance(Duration::from_millis(500));
            // Material's roles are tones of the hue of `accent`, so a grey one makes other greys.
            let tones = [4, 6, 10, 12, 17, 20, 22, 24, 30, 40, 50, 60, 80, 87, 90, 92, 94, 95, 96, 98, 100]
                .map(|tone| format!("{:?}", earkeep_framework::style::hct::color(0.0, 0.0, f64::from(tone))));
            let is_tone = |c: &str| name == "material" && tones.iter().any(|tone| tone[..7] == c[..7]);
            let other: Vec<_> = colors(&ui).into_iter().filter(|c| !is_grey(c) && !is_tone(c)).collect();
            assert!(other.is_empty(), "{name}, section {i}: {other:?} are not from tokens");
        }
    });
}

/// `accent` alone changes the colours made from it, such as Material's containers.
#[test]
fn a_brand_carries_through() {
    each_kit!(|ui, settings, _place, name| {
        ui.advance(Duration::from_millis(500));
        let before = colors(&ui);
        settings.brand.set(1);
        ui.set_theme(settings.theme());
        ui.settle();
        ui.advance(Duration::from_millis(500));
        let new: Vec<_> = colors(&ui).into_iter().filter(|c| !before.contains(c)).collect();
        assert!(new.contains(&format!("{:?}", BRANDS[1].light.0)), "{name}: {new:?}");
        assert!(new.len() >= if name == "material" { 3 } else { 1 }, "{name}: {new:?}");
    });
}

/// The window with the browser of components.
fn window() -> (Ui, Rc<Settings>) {
    let ui = earkeep_framework::testing::mount::<kits::KitsApp, Outside>(());
    let settings = ui.get::<Settings>();
    ui.set_theme(settings.theme());
    ui.resize(1340.0, 860.0);
    ui.advance(Duration::from_millis(400));
    (ui, settings)
}

// One test for each kit, so that they run side by side.
#[test]
fn the_window_shows_each_component_of_apple() {
    shows_each_component(0);
}
#[test]
fn the_window_shows_each_component_of_material() {
    shows_each_component(1);
}
#[test]
fn the_window_shows_each_component_of_windows() {
    shows_each_component(2);
}
#[test]
fn the_window_shows_each_component_of_shadcn() {
    shows_each_component(3);
}
fn shows_each_component(kit: usize) {
    let (ui, settings) = window();
    settings.kit.set(kit);
    ui.set_theme(settings.theme());
    ui.settle();
    let kit = kits::settings::KITS[kit];
    let names: Vec<_> = {
        let (page, mut names) = (ui.semantics(), Vec::new());
        page.walk(&mut |s| {
            if s.role == Role::Navigation {
                s.walk(&mut |s| names.extend((s.role == Role::Button).then(|| s.name.clone())));
            }
        });
        names
    };
    assert!(names.len() >= 32, "{kit}: {names:?}");
    for name in names {
        ui.by_role(Role::Button, &name).click();
        ui.advance(Duration::from_millis(500));
        assert!(ui.has_role(Role::Main, &name), "{kit}");
        let is_explained = ["How to use it", "Example"].iter().any(|heading| ui.has_role(Role::Heading, heading));
        assert!(is_explained, "{kit}: {name}");
        if std::env::var_os("SCREENSHOTS").is_some() {
            // High enough to see all of most pages.
            ui.resize(1340.0, 2400.0);
            ui.advance(Duration::from_millis(500));
            shot(&ui, &format!("browser-{kit}-{name}"));
            ui.resize(1340.0, 860.0);
            ui.settle();
        }
    }
}

#[test]
fn a_component_is_found_by_typing() {
    let (ui, _) = window();
    let places = || ui.all_by_role(Role::Button).iter().map(|b| b.name().to_owned()).collect::<Vec<_>>();
    assert!(places().contains(&"Calendar".to_owned()));
    ui.by_role(Role::TextBox, "Find a component").type_text("slid");
    assert!(places().contains(&"Slider".to_owned()) && !places().contains(&"Calendar".to_owned()));
    ui.press("Enter");
    assert!(ui.has_role(Role::Main, "Slider"));
    ui.by_role(Role::TextBox, "Find a component").fill("nothing like it");
    assert!(ui.has_text("Nothing is called that."));
    assert!(ui.has_role(Role::Main, "Slider"));
}

#[test]
fn the_arrow_keys_go_through_the_components() {
    let (ui, _) = window();
    ui.by_role(Role::Button, "Button").click();
    ui.press("ArrowDown");
    assert!(!ui.has_role(Role::Main, "Button"));
    ui.press("ArrowUp");
    assert!(ui.has_role(Role::Main, "Button") && ui.by_role(Role::Button, "Button").is_focused());
}

#[test]
fn a_component_stays_when_the_kit_changes() {
    let (ui, settings) = window();
    ui.by_role(Role::Button, "Switch").click();
    for kit in [3, 1, 2, 0] {
        settings.kit.set(kit);
        ui.settle();
        assert!(ui.has_role(Role::Main, "Switch"), "{kit}");
    }
}

/// Only these have no original, which the page then says with a link to all components.
const WITHOUT_ORIGINAL: [(usize, &str); 4] = [(0, "Banner"), (0, "Badge"), (1, "Banner"), (2, "Card")];

#[test]
fn every_component_links_to_the_documentation_of_its_original() {
    use std::cell::RefCell;
    #[derive(Default)]
    struct Browser(RefCell<Vec<String>>);
    impl earkeep_framework::tree::Host for Browser {
        fn open(&self, url: &str) {
            self.0.borrow_mut().push(url.to_owned());
        }
    }
    let (ui, settings) = window();
    let browser = Rc::new(Browser::default());
    ui.tree().set_host(browser.clone());
    for kit in 0..4 {
        settings.kit.set(kit);
        ui.settle();
        let mut names = Vec::new();
        ui.semantics().walk(&mut |s| {
            if s.role == Role::Navigation {
                s.walk(&mut |s| names.extend((s.role == Role::Button).then(|| s.name.clone())));
            }
        });
        assert!(names.len() > 30);
        for name in names {
            let has_none = kits::links::links(kit, &name).is_empty();
            let is_example = ["Controls together", "A form", "Messages", "Settings"].contains(&&*name);
            let is_expected = is_example || WITHOUT_ORIGINAL.contains(&(kit, &*name));
            assert_eq!(has_none, is_expected, "{}: {name}", kits::settings::KITS[kit]);
        }
        ui.by_role(Role::Button, "Slider").click();
        ui.settle();
        ui.by_role(Role::Link, kits::links::links(kit, "Slider")[0].title).click();
        assert_eq!(browser.0.borrow().last().unwrap(), kits::links::links(kit, "Slider")[0].url);
    }
}

#[test]
fn the_keyboard_of_a_phone_lies_over_the_settings_in_the_menu() {
    use earkeep_framework::{
        scene::Point,
        tree::{Covered, Modifiers},
    };
    let (ui, _) = window();
    ui.resize(400.0, 840.0);
    let bars = Covered { top: 50.0, bottom: 24.0, ..Default::default() };
    ui.set_covered(bars);
    ui.by_role(Role::Button, "Components").click();
    ui.advance(Duration::from_millis(400));
    let settings = || ui.by_role(Role::Group, "Settings").semantics().bounds;
    let before = settings();
    ui.by_role(Role::TextBox, "Find a component").click();
    ui.set_covered(Covered { keyboard: 330.0, ..bars });
    assert_eq!(settings(), before);
    ui.tree().wheel(Point::new(100.0, 300.0), Point::new(0.0, 9000.0), Modifiers::NONE);
    ui.settle();
    // The last component there is.
    let last = ui.by_role(Role::Button, "Settings").semantics().bounds;
    assert!(last.bottom() < 840.0 - 330.0, "the end of the list can be seen above it: {last:?}");
}

/// Those of macOS are over the navigation, those of Windows over the page. The other side begins at the top.
#[test]
fn only_the_side_with_the_buttons_leaves_them_room() {
    use earkeep_framework::shell::titlebar::System;
    let (ui, _) = window();
    let tops = || {
        let find = ui.by_role(Role::TextBox, "Find a component").semantics().bounds;
        (find.y, ui.all_by_role(Role::Main)[0].semantics().bounds.y)
    };
    let (find, page) = tops();
    assert_eq!(page, 0.0);
    for (system, left, right) in [(System::MacOs, kits::TITLEBAR, 0.0), (System::Windows, 0.0, kits::TITLEBAR)] {
        let area = system.area(Some(kits::TITLEBAR));
        ui.set_titlebar(area.height, area.left, area.right);
        assert_eq!(tops(), (find + left, page + right), "{system:?}");
        assert!(ui.tree().drags_window(earkeep_framework::scene::Point::new(600.0, 10.0)), "{system:?}");
        // With the navigation in a menu, the page is under both.
        ui.resize(700.0, 600.0);
        let menu = ui.by_role(Role::Button, "Components").semantics().bounds;
        assert!(menu.x >= area.left && menu.bottom() <= ui.all_by_role(Role::Main)[0].semantics().bounds.y);
        ui.resize(1340.0, 860.0);
    }
}

/// By the width of the window, on a desktop as on a phone.
#[test]
fn the_navigation_is_in_a_menu_where_there_is_no_room_beside_the_page() {
    let (ui, _) = window();
    let has = |role: Role, name: &str| ui.has_role(role, name);
    assert!(has(Role::Navigation, "Components") && has(Role::Group, "Settings"));
    assert!(!has(Role::Button, "Components"));
    for (width, height) in [(780.0, 700.0), (360.0, 740.0)] {
        ui.resize(width, height);
        assert!(!has(Role::Navigation, "Components") && !has(Role::Group, "Settings"), "{width}");
        let page = ui.all_by_role(Role::Main)[0].semantics().bounds;
        assert_eq!((page.x, page.w), (0.0, width), "all of the width is for the page");
        ui.by_role(Role::Button, "Components").click();
        ui.advance(Duration::from_millis(400));
        assert!(has(Role::Group, "Settings"));
        assert!(ui.by_role(Role::Button, "Button").is_focused(), "and not the field, which brings up a keyboard");
        shot(&ui, &format!("menu-{width}"));
        ui.press("Escape");
        ui.advance(Duration::from_millis(400));
        assert!(!has(Role::Navigation, "Components"));
        ui.by_role(Role::Button, "Components").click();
        ui.advance(Duration::from_millis(400));
        ui.by_role(Role::Button, "Slider").click();
        ui.advance(Duration::from_millis(400));
        assert!(has(Role::Main, "Slider") && !has(Role::Navigation, "Components"), "a choice closes it");
        shot(&ui, &format!("page-{width}"));
        ui.by_role(Role::Button, "Components").click();
        ui.advance(Duration::from_millis(400));
        ui.by_role(Role::Button, "Button").click();
        ui.advance(Duration::from_millis(400));
    }
}

#[test]
fn an_example_shows_its_code() {
    let (ui, _) = window();
    ui.by_role(Role::Button, "Switch").click();
    assert!(!ui.has_role(Role::Button, "Copy the code of Switch"));
    ui.by_role(Role::Button, "Code of Switch").click();
    assert!(ui.by_role(Role::Button, "Code of Switch").is_expanded());
    ui.by_role(Role::Button, "Copy the code of Switch").click();
    assert!(ui.has_role(Role::Button, "Copied"));
}

/// `SCREENSHOTS` shows whether they look it.
#[test]
fn a_button_is_shown_in_each_state_by_every_kit() {
    let (ui, settings) = window();
    for kit in 0..4 {
        settings.kit.set(kit);
        ui.set_theme(settings.theme());
        ui.by_role(Role::Button, "Button").click();
        ui.advance(Duration::from_millis(600));
        for state in ["Normal", "Hovered", "Pressed", "Focused", "Disabled"] {
            assert!(ui.has_text(state), "{kit}: {state}");
        }
    }
    settings.is_dark.set(true);
    ui.set_theme(settings.theme());
    ui.resize(1340.0, 1500.0);
    ui.advance(Duration::from_millis(600));
    shot(&ui, "dark-shadcn-Button");
}

container! { pub Outside { provides: [Settings] } }

/// As on macOS and on Windows. `SCREENSHOTS` shows whether anything lies under the buttons.
#[test]
fn the_page_leaves_room_for_the_buttons_of_the_window() {
    use earkeep_framework::{container::Store, shell::titlebar, view::component};
    each_kit!(|ui, settings, place, name| {
        ui.set_titlebar(52.0, 84.0, 0.0);
        let first = ui.by_role(Role::Button, "Controls").semantics().bounds;
        assert!(first.y >= 52.0, "{name}: {first:?}");
        assert!(ui.tree().drags_window(earkeep_framework::scene::Point::new(20.0, 20.0)));
        shot(&ui, &format!("{name}-window-mac"));
        let _ = &place;
    });
    let area = titlebar::drawn_area(Some(52.0));
    let settings = Settings::default();
    settings.kit.set(2);
    let page = component::<fluent::Page>(fluent::PageProps { settings: settings.clone(), place: Value::default() });
    let shown = Value::new(titlebar::Shown { height: area.height, ..Default::default() });
    let all = Template::Fragment(vec![page, titlebar::controls(shown, Rc::new(|_| ()))]);
    let ui = Ui::new(Store::root("test", |_| ()), all, None, (900.0, 860.0));
    ui.set_theme(settings.theme());
    ui.set_titlebar(area.height, area.left, area.right);
    let (dark, minimize) = (ui.by_role(Role::Switch, "Dark"), ui.by_role(Role::Button, "Minimize"));
    assert!(dark.semantics().bounds.right() <= minimize.semantics().bounds.x);
    shot(&ui, "windows-window");
}

#[derive(Props)]
pub struct PlaceProps {
    pub x: f32,
}
/// A tooltip at a place in the window.
macro_rules! tip_at {
    ($name:ident, $kit:ident) => {
        mod $name {
            use $kit::{Button, Tooltip};

            use super::*;

            #[derive(Default)]
            pub struct Place;
            #[component]
            impl View for Place {
                type Props = PlaceProps;
                fn render(&self, props: Props<PlaceProps>) -> Template {
                    let x = props.x();
                    view! {
                        <box style={css! { position: absolute; top: 20px; left: {x}px; }}>
                            <Tooltip text="Only the important ones"><Button>"A"</Button></Tooltip>
                        </box>
                    }
                }
            }

            #[test]
            fn is_in_the_window_and_comes_to_rest() {
                let mut size = None;
                // Closely at the right edge, where its width once depended on its place and back.
                for x in [0.0, 5.0, 100.0, 330.0, 350.0, 380.0, 387.0, 389.3, 391.0, 400.0] {
                    let ui = mount_plain::<Place>(PlaceProps { x });
                    ui.set_theme($kit::token::light());
                    ui.resize(450.0, 200.0);
                    ui.by_role(Role::Button, "A").hover();
                    ui.advance(Duration::from_millis(1200));
                    let tip = ui.all_by_role(Role::Tooltip)[0].semantics().bounds;
                    assert!(tip.x >= 0.0 && tip.right() <= 450.0, "{x}: {tip:?}");
                    assert_eq!(*size.get_or_insert((tip.w, tip.h)), (tip.w, tip.h), "{x}");
                    ui.close();
                }
            }
        }
    };
}
tip_at!(tip_of_apple, earkeep_framework_apple);
tip_at!(tip_of_material, earkeep_framework_material);
tip_at!(tip_of_windows, earkeep_framework_fluent);
tip_at!(tip_of_shadcn, earkeep_framework_shadcn);

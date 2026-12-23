//! Tokens an app adds, and those it bases on the tokens of a kit.

use earkeep_framework::prelude::*;

mod kit {
    earkeep_framework::prelude::tokens! {
        pub token {
            accent: color = light_dark("#0000ff", "#8080ff"),
            accent-soft: color = fade(accent, 50%),
            row: length = 40px,
        }
    }
}
mod app {
    earkeep_framework::prelude::tokens! {
        pub brand: crate::kit::token {
            accent: color = light_dark("#ff0000", "#ff8080"),
            row: length = 52px,
            gutter: length = 12px,
        }
    }
}

#[test]
fn what_is_derived_follows_the_replaced_token() {
    let (own, branded) = (kit::token::light(), app::brand::light());
    let soft = &kit::token::accent_soft;
    assert_eq!(own.color(soft), own.color(&kit::token::accent).fade(0.5));
    assert_eq!(branded.color(soft), branded.color(&app::brand::accent).fade(0.5));
    assert_ne!(own.color(soft), branded.color(soft));
}

#[test]
fn lengths_can_be_replaced_and_added() {
    assert_eq!(kit::token::light().length(&kit::token::row), 40.0);
    // The kit's own components name the kit's token, and get the app's value.
    assert_eq!(app::brand::light().length(&kit::token::row), 52.0);
    assert_eq!(app::brand::dark().length(&app::brand::gutter), 12.0);
}

#[test]
fn a_token_is_found_by_name_from_every_level() {
    for name in ["gutter", "accent-soft", "row", "paper", "sans"] {
        assert!(app::brand::find(name).is_some(), "{name}");
    }
    assert!(kit::token::find("gutter").is_none(), "the kit knows nothing of the app");
}

#[derive(Default)]
struct Row;
#[component]
impl View for Row {
    fn render(self: Rc<Self>) -> Template {
        use kit::token;
        const ROW: Style = css! { height: $row; background: $accent; };
        view! { <box role="group" label="Row" style={ROW}></box> }
    }
}

#[test]
fn a_view_is_laid_out_with_the_length_of_the_theme() {
    let ui = earkeep_framework::testing::mount_plain::<Row>(());
    let height = || ui.by_role(Role::Group, "Row").semantics().bounds.h;
    ui.set_theme(kit::token::light());
    ui.advance(Duration::from_millis(16));
    assert_eq!(height(), 40.0);
    ui.set_theme(app::brand::light());
    ui.advance(Duration::from_millis(16));
    assert_eq!(height(), 52.0);
}

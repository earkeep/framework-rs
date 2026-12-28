use earkeep_framework::{
    prelude::*,
    style::{AnyToken, Theme},
    testing::mount_plain,
};
use earkeep_framework_native::{Button, Checkbox, Kind, Kit, dialog_actions, kit, set_kit, token};

/// The names that views of an app write, apart from those that it declares itself. Sizes of controls are each
/// kit's own business: where one does not set them, `token` has a default.
const SHARED: [&str; 21] = [
    "paper",
    "card",
    "soft",
    "ink",
    "text-2",
    "text-3",
    "border",
    "accent",
    "accent-strong",
    "accent-soft",
    "on-accent",
    "danger",
    "success",
    "warning",
    "shadow",
    "shadow-strong",
    "text-size",
    "text-small",
    "title-size",
    "radius-panel",
    "radius",
];

fn sets(theme: &Theme, name: &str) -> bool {
    theme.colors.contains_key(name) || theme.derived.contains_key(name) || theme.lengths.contains_key(name)
}

#[test]
fn every_kit_has_the_shared_tokens() {
    for one in Kit::ALL {
        for dark in [false, true] {
            let theme = one.theme(dark);
            let missing: Vec<_> = SHARED.into_iter().filter(|name| !sets(&theme, name)).collect();
            assert_eq!(missing, Vec::<&str>::new(), "{}", one.name());
            assert!(theme.families.contains_key("sans"));
        }
        for name in SHARED {
            assert!(one.find(name).is_some() && token::find(name).is_some(), "{name}");
        }
    }
}

mod brand {
    earkeep_framework::prelude::tokens! {
        pub token: earkeep_framework_native::token {
            accent: color = light_dark("#0f766e", "#5eead4"),
            row: length = 44px,
        }
    }
}

#[test]
fn an_apps_tokens_lie_on_top_of_each_kit() {
    for one in Kit::ALL {
        let (theme, own) = (one.during(brand::token::light), one.theme(false));
        assert_eq!(theme.color(&brand::token::accent), brand::token::accent.light);
        assert_ne!(theme.color(&brand::token::accent), own.color(&token::accent));
        assert_eq!(theme.length(&brand::token::radius), own.length(&token::radius));
        assert_eq!(theme.length(&brand::token::row), 44.0);
    }
    assert!(matches!(brand::token::find("row"), Some(AnyToken::Length(_))));
    assert!(brand::token::find("radius").is_some());
}

#[derive(Default)]
struct Page {
    is_on: Value<bool>,
    told: Value<u32>,
}
#[view]
impl View for Page {
    fn render(self: Rc<Self>) -> Template {
        template! {
            <Button kind={Kind::Primary} on:click={|_| self.told.update(|n| *n += 1)}>"Save"</Button>
            <Checkbox label="Sync" bind={self.is_on.clone()} on:change={|_| self.told.update(|n| *n += 10)} />
            <text role="status">{self.told.get()}</text>
        }
    }
}

#[test]
fn another_kit_takes_over_while_the_app_runs() {
    let height = |kit: Kit| {
        set_kit(kit);
        let ui = mount_plain::<Page>(());
        ui.set_theme(token::light());
        ui.by_role(Role::Button, "Save").semantics().bounds.h
    };
    let [apple, material, windows] = Kit::ALL.map(height);
    assert!(apple != material && material != windows, "{apple} {material} {windows}");

    set_kit(Kit::Apple);
    let ui = mount_plain::<Page>(());
    ui.set_theme(token::light());
    set_kit(Kit::Material);
    ui.set_theme(token::light());
    assert_eq!(kit(), Kit::Material);
    assert_eq!(ui.by_role(Role::Button, "Save").semantics().bounds.h, material);
    ui.by_role(Role::Button, "Save").click();
    ui.by_role(Role::Checkbox, "Sync").click();
    assert!(ui.by_role(Role::Checkbox, "Sync").is_checked() && ui.has_text("11"), "once each");
}

#[derive(Default)]
struct Order;
#[view]
impl View for Order {
    fn render(self: Rc<Self>) -> Template {
        dialog_actions([template! { <button>"Cancel"</button> }, template! { <button>"Save"</button> }])
    }
}

#[test]
fn windows_has_the_most_wanted_button_first() {
    for one in Kit::ALL {
        set_kit(one);
        let ui = mount_plain::<Order>(());
        let names: Vec<_> = ui.all_by_role(Role::Button).iter().map(|b| b.name().to_owned()).collect();
        let cancel_first = names[0] == "Cancel";
        assert_eq!(cancel_first, one != Kit::Windows, "{names:?}");
    }
}

#[test]
fn the_gallery_gets_each_kit_with_the_apps_tokens() {
    use brand::token as own;
    static KITS: [earkeep_framework_gallery::Kit; 3] = earkeep_framework_native::kits!(own);
    for (made, one) in KITS.iter().zip(Kit::ALL) {
        assert_eq!(made.name, one.name());
        assert_eq!((made.light)(), one.during(own::light));
        assert_eq!((made.dark)(), one.during(own::dark));
    }
}

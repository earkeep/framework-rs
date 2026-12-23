//! Which kit is in force.

use std::cell::Cell;

use earkeep_framework::{prelude::*, style::AnyToken};

/// One of the three looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kit {
    Apple,
    Material,
    Windows,
}

thread_local! {
    static CHOSEN: Value<Kit> = Value::new(Kit::at_start(std::env::var("EARKEEP_KIT").ok().as_deref()));
    static DURING: Cell<Option<Kit>> = const { Cell::new(None) };
}

/// The kit in force. Reading it subscribes, so that what was drawn with it is drawn again.
pub fn kit() -> Kit {
    DURING.get().unwrap_or_else(|| CHOSEN.with(Value::get))
}

/// Puts another kit in force: components and the theme follow.
pub fn set_kit(kit: Kit) {
    CHOSEN.with(|chosen| chosen.set(kit));
}

impl Kit {
    pub const ALL: [Kit; 3] = [Kit::Apple, Kit::Material, Kit::Windows];

    /// Apple's on macOS and iOS, Windows on Windows, and Material on everything else.
    pub const fn of_platform() -> Kit {
        if cfg!(any(target_os = "macos", target_os = "ios")) {
            Kit::Apple
        } else if cfg!(target_os = "windows") {
            Kit::Windows
        } else {
            Kit::Material
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Kit::Apple => "Apple",
            Kit::Material => "Material",
            Kit::Windows => "Windows",
        }
    }

    /// By its name, in any case of letters.
    pub fn named(name: &str) -> Option<Kit> {
        Kit::ALL.into_iter().find(|kit| kit.name().eq_ignore_ascii_case(name))
    }

    /// What `EARKEEP_KIT` asks for, or the platform's.
    fn at_start(asked: Option<&str>) -> Kit {
        let Some(asked) = asked.filter(|asked| !asked.is_empty()) else { return Kit::of_platform() };
        Kit::named(asked).unwrap_or_else(|| {
            eprintln!("EARKEEP_KIT is `{asked}`, and can be `apple`, `material` or `windows`");
            Kit::of_platform()
        })
    }

    /// The kit's own theme, without what an app adds to it.
    pub fn theme(self, dark: bool) -> Theme {
        match (self, dark) {
            (Kit::Apple, false) => earkeep_framework_apple::token::light(),
            (Kit::Apple, true) => earkeep_framework_apple::token::dark(),
            (Kit::Material, false) => earkeep_framework_material::token::light(),
            (Kit::Material, true) => earkeep_framework_material::token::dark(),
            (Kit::Windows, false) => earkeep_framework_fluent::token::light(),
            (Kit::Windows, true) => earkeep_framework_fluent::token::dark(),
        }
    }

    /// The kit's token of this name.
    pub fn find(self, name: &str) -> Option<AnyToken> {
        match self {
            Kit::Apple => earkeep_framework_apple::token::find(name),
            Kit::Material => earkeep_framework_material::token::find(name),
            Kit::Windows => earkeep_framework_fluent::token::find(name),
        }
    }

    /// Runs `f` as if this kit were in force, without putting it in force: `Kit::Apple.during(token::light)`
    /// is the app's light theme in Apple's kit.
    pub fn during<R>(self, f: impl FnOnce() -> R) -> R {
        struct Back(Option<Kit>);
        impl Drop for Back {
            fn drop(&mut self) {
                DURING.set(self.0);
            }
        }
        let _back = Back(DURING.replace(Some(self)));
        f()
    }

    /// Whether the button that is most wanted comes first in a dialog: it does on Windows, and it comes last on
    /// the others.
    pub const fn is_primary_first(self) -> bool {
        matches!(self, Kit::Windows)
    }
}

/// For a sidebar, toolbar or bar of an app's own: on the Apple kit it is a pane of Liquid Glass, set in from
/// the edges and round, as the system's float. The other kits have no such thing and add nothing. Give it
/// last: `style={SIDEBAR.then(&floating())}`.
pub fn floating() -> Style {
    if kit() == Kit::Apple { earkeep_framework_apple::glass::THICK.then(&FLOATING) } else { Style::NONE }
}

const FLOATING: Style = css! { margin: 8px; border: none; border-radius: 14px; };

/// The buttons of a dialog in the order of the platform. Give them with the most wanted last, as macOS and
/// Material have them.
///
/// ```ignore
/// <Dialog title="Save?" open={open} actions={Children::new(move || dialog_actions([cancel(), save()]))}>
/// ```
pub fn dialog_actions(buttons: impl IntoIterator<Item = Template>) -> Template {
    let mut buttons: Vec<_> = buttons.into_iter().collect();
    if kit().is_primary_first() {
        buttons.reverse();
    }
    earkeep_framework::view::fragment(buttons)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_person_may_ask_for_another() {
        assert_eq!(Kit::at_start(Some("material")), Kit::Material);
        assert_eq!(Kit::at_start(Some("Windows")), Kit::Windows);
        assert_eq!(Kit::at_start(Some("cupertino")), Kit::of_platform());
        assert_eq!(Kit::at_start(None), Kit::of_platform());
    }

    #[test]
    fn during_leaves_no_trace() {
        let before = kit();
        for one in Kit::ALL {
            assert_eq!(one.during(kit), one);
            assert_eq!(kit(), before);
        }
    }
}

//! Components that look like the platform they run on: Apple's on macOS and iOS, those of Windows on
//! Windows, and Material on everything else.
//!
//! They are those of `earkeep-framework-apple`, `earkeep-framework-material` and `earkeep-framework-fluent`, under
//! the same names and with the same props. All three are built in and one is picked while the app runs, so that
//! any of them can be looked at and tested on any computer.
//!
//! ```no_run
//! use earkeep_framework::prelude::*;
//! use earkeep_framework_native::{Button, Kind, Switch, token};
//!
//! #[derive(Default)]
//! struct Page {
//!     is_on: Value<bool>,
//! }
//! #[component]
//! impl View for Page {
//!     fn render(self: Rc<Self>) -> Template {
//!         view! {
//!             <Switch label="Sync" bind={self.is_on.clone()} />
//!             <Button kind={Kind::Primary} on:click={|_| self.is_on.set(true)}>"Turn on"</Button>
//!         }
//!     }
//! }
//! fn main() {
//!     App::new(()).themes(token::light, token::dark).tokens(token::find).run::<Page>();
//! }
//! ```
//!
//! # Which kit
//!
//! [`kit`] is the one in force. It starts as the platform's, or as `EARKEEP_KIT=apple|material|windows` says, and
//! [`set_kit`] changes it while the app runs: the components are drawn anew and the theme follows.
//!
//! For a sidebar or toolbar of your own, [`floating`] adds the glass pane of macOS on the Apple kit.
//!
//! # An app's own tokens
//!
//! Declare them on top of [`token`], with the brand's accent among them, and hand them to the app as above. Its
//! `light` and `dark` are those of the kit in force with the app's on top, and follow it.
//!
//! ```
//! mod theme {
//!     earkeep_framework::prelude::tokens! {
//!         pub token: earkeep_framework_native::token {
//!             accent: color = light_dark("#0f766e", "#5eead4"),
//!             on-accent: color = light_dark("#ffffff", "#042f2e"),
//!             row: length = 44px,
//!         }
//!     }
//! }
//! # fn main() {}
//! ```
//!
//! For what should differ between kits, ask [`kit`] in a view or in a closure for the theme.
//!
//! # In the gallery
//!
//! [`kits!`] makes the list for the gallery's switch, with the app's tokens in each:
//!
//! ```ignore
//! static KITS: [earkeep_framework_gallery::Kit; 3] = earkeep_framework_native::kits!(token);
//! fn main() {
//!     earkeep_framework_gallery::run_kits_with(&KITS, earkeep_framework_native::kit().name(), |name| {
//!         earkeep_framework_native::set_kit_named(name)
//!     });
//! }
//! ```

mod choice;
mod theme;

pub use choice::{Kit, dialog_actions, floating, kit, set_kit};
pub use earkeep_framework_kit::{
    CalendarProps, ContextMenuProps, Entry, MenuBarProps, NumberProps, SuggestProps, Time, TimeProps, TokensProps,
    props::*,
};
pub use theme::token;

use earkeep_framework::{
    container::PropSet,
    prelude::*,
    view::{View, repeat},
};

/// [`set_kit`] by name. A name of no kit changes nothing.
pub fn set_kit_named(name: &str) {
    if let Some(kit) = Kit::named(name) {
        set_kit(kit);
    }
}

/// One kit's component, drawn with the props of ours.
fn of<P: PropSet, V: View<Vm = (), Props = P>>(props: Props<P>) -> Template {
    Rc::new(V::default()).render(Rc::new(()), props)
}

/// A component that every kit has. A new one needs its line here.
macro_rules! common {
    ($($(#[$doc:meta])* $name:ident($props:ident);)+) => { $(
        $(#[$doc])*
        #[derive(Default)]
        pub struct $name;
        #[component]
        impl View for $name {
            type Props = earkeep_framework_kit::$props;
            fn render(&self, props: Props<earkeep_framework_kit::$props>) -> Template {
                // Another kit starts anew: its elements are not those of the one before.
                repeat([kit()], |kit| *kit, move |kit| match kit {
                    Kit::Apple => of::<_, earkeep_framework_apple::$name>(props.clone()),
                    Kit::Material => of::<_, earkeep_framework_material::$name>(props.clone()),
                    Kit::Windows => of::<_, earkeep_framework_fluent::$name>(props.clone()),
                })
            }
        }
    )+ };
}

common! {
    /// A button: `<Button kind={Kind::Primary} on:click={vm.save}>"Save"</Button>`.
    Button(ButtonProps);
    /// A button with only an icon.
    IconButton(IconButtonProps);
    /// On or off, at once.
    Switch(ToggleProps);
    /// On or off, as part of a form. It shows its label.
    Checkbox(ToggleProps);
    /// One of a few, all of them on show.
    RadioGroup(ChoiceProps);
    /// One of a few, side by side.
    Segmented(ChoiceProps);
    /// Which part of a page to show.
    Tabs(ChoiceProps);
    /// The main places of the app.
    Navigation(NavigationProps);
    /// A number in a range.
    Slider(SliderProps);
    /// A line of text, with its label.
    TextField(TextFieldProps);
    /// One of many, in a list that opens.
    Select(ChoiceProps);
    /// A button that opens a menu.
    MenuButton(MenuButtonProps);
    /// How far something is, or that it is going on.
    Progress(ProgressProps);
    /// Something is going on.
    Spinner(SpinnerProps);
    /// A surface with something on it.
    Card(CardProps);
    /// Rows that belong together.
    Rows(RowsProps);
    /// A line of [`Rows`].
    Row(RowProps);
    /// A question in front of everything else. It opens while `open` is true.
    Dialog(DialogProps);
    /// A word about something.
    Badge(BadgeProps);
    /// A message in the page.
    Banner(BannerProps);
    /// Says more about what is in it.
    Tooltip(TooltipProps);
    /// A number with steps.
    NumberField(NumberProps);
    /// A time typed into its segments.
    TimeField(TimeProps);
    /// A time picked from columns.
    TimePicker(TimeProps);
    /// Type, or take one of the options.
    ComboBox(SuggestProps);
    /// Several words in one field.
    TokenField(TokensProps);
    /// The menus of a window.
    MenuBar(MenuBarProps);
    /// A menu at the pointer, for its children.
    ContextMenu(ContextMenuProps);
    /// A month of days.
    Calendar(CalendarProps);
}

/// The three kits for `earkeep_framework_gallery::run_kits_with`, each with the tokens of `token`, a module made
/// with `tokens!` on top of [`token`](mod@token).
#[macro_export]
macro_rules! kits {
    ($($token:ident)::+) => {
        [
            $crate::kits!(@one Apple, $($token)::+),
            $crate::kits!(@one Material, $($token)::+),
            $crate::kits!(@one Windows, $($token)::+),
        ]
    };
    (@one $kit:ident, $($token:ident)::+) => {
        ::earkeep_framework_gallery::Kit {
            name: $crate::Kit::$kit.name(),
            light: || $crate::Kit::$kit.during($($token)::+ ::light),
            dark: || $crate::Kit::$kit.during($($token)::+ ::dark),
            find: $($token)::+ ::find,
        }
    };
}

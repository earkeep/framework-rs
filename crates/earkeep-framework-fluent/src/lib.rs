//! Components in the style of Windows 11, which Microsoft calls Fluent.
//!
//! ```no_run
//! use earkeep_framework::prelude::*;
//! use earkeep_framework_fluent::{Button, Kind, Switch, token};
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
//! The components that every kit has have the names and props of `earkeep-framework-kit`. The rest
//! of the controls of Windows 11 are here too; `docs/kits/windows.md` lists them.
//!
//! # Making it yours
//!
//! Every colour, font and size that a brand would change is a token in [`token`]. Change some in a theme:
//!
//! ```
//! use earkeep_framework::style::{Color, Theme};
//! use earkeep_framework_fluent::token;
//!
//! fn light() -> Theme {
//!     token::light().with_color(token::accent, Color::hex(0x0f766eff)).with_length(token::radius, 10.0)
//! }
//! # light();
//! ```
//!
//! or start your own set from them, with new ones for your own views:
//!
//! ```
//! # use earkeep_framework::prelude::*;
//! tokens! {
//!     pub brand: earkeep_framework_fluent::token {
//!         accent: color = light_dark("#0f766e", "#5eead4"),
//!         on-accent: color = light_dark("#ffffff", "#042f2e"),
//!         highlight: color = mix(accent, paper 80%),
//!     }
//! }
//! # fn main() {}
//! ```
//!
//! Colours such as the one under the pointer are made from others, so they follow. For a change
//! to one element, every component takes a `style`.

mod basics;
mod collections;
mod controls;
mod extras;
pub mod looks;
mod menus;
mod navigation;
mod pickers;
mod status;
pub mod style;
mod theme;

pub use basics::*;
pub use collections::*;
pub use controls::*;
pub use menus::*;
pub use navigation::*;
pub use pickers::*;
pub use status::*;

pub use extras::{Expander, ExpanderProps};
pub use theme::{high_contrast, high_contrast_light, token};

use crate::looks as __looks;
// What `components!` of the shared crate makes, but for `Switch`, `Slider`, `Select` and `Tabs`, which do
// more here: they are in `basics`.
earkeep_framework_kit::component! {
    /// A button: `<Button kind={Kind::Primary} on:click={vm.save}>"Save"</Button>`.
    Button(ButtonProps) => button(BUTTON);
    /// A button with only an icon.
    IconButton(IconButtonProps) => icon_button(ICON_BUTTON);
    /// On or off, as part of a form. It shows its label.
    Checkbox(ToggleProps) => checkbox(CHECKBOX);
    /// One of a few, all of them on show.
    RadioGroup(ChoiceProps) => choice(RADIO, earkeep_framework_kit::parts::ChoiceRole::Radio);
    /// One of a few, side by side.
    Segmented(ChoiceProps) => choice(SEGMENTED, earkeep_framework_kit::parts::ChoiceRole::Radio);
    /// The main places of the app.
    Navigation(NavigationProps) => navigation(NAVIGATION);
    /// A line of text, with its label.
    TextField(TextFieldProps) => text_field(TEXT_FIELD);
    /// A button that opens a menu.
    MenuButton(MenuButtonProps) => menu_button(BUTTON, &__looks::POPUP);
    /// How far something is, or that it is going on.
    Progress(ProgressProps) => progress(PROGRESS);
    /// Something is going on.
    Spinner(SpinnerProps) => spinner(SPINNER);
    /// A surface with something on it.
    Card(CardProps) => card(CARD);
    /// Rows that belong together.
    Rows(RowsProps) => rows(ROWS);
    /// A line of [`Rows`].
    Row(RowProps) => row(ROW);
    /// A question in front of everything else. It opens while `open` is true.
    Dialog(DialogProps) => dialog(DIALOG);
    /// A word about something.
    Badge(BadgeProps) => badge(BADGE);
    /// A message in the page.
    Banner(BannerProps) => banner(BANNER);
    /// Says more about what is in it.
    Tooltip(TooltipProps) => tooltip(TOOLTIP);
}
#[doc(no_inline)]
pub use earkeep_framework_kit::{Kind, MenuItem, Place, Tone};

earkeep_framework_kit::component! {
    /// NumberBox: a number with steps.
    NumberField(NumberProps) => number_field(NUMBER_FIELD);
    /// A time typed into its segments.
    TimeField(TimeProps) => time_field(TIME_FIELD);
    /// TimePicker: columns to scroll through.
    TimePicker(TimeProps) => time_picker(TIME_PICKER);
    /// ComboBox with `IsEditable`: type, or take one of the options.
    ComboBox(SuggestProps) => suggest(COMBO_BOX);
    /// AutoSuggestBox: what you type is completed or searched for.
    AutoSuggestBox(SuggestProps) => suggest(AUTO_SUGGEST);
    /// Several words or addresses in one field, as the Community Toolkit's TokenizingTextBox.
    TokenField(TokensProps) => token_field(TOKEN_FIELD);
    /// MenuBar.
    MenuBar(MenuBarProps) => menu_bar(MENU_BAR);
    /// MenuFlyout at the pointer, for its children.
    ContextMenu(ContextMenuProps) => context_menu(MENU);
    /// Flyout: a light bubble next to what opened it.
    Flyout(PopoverProps) => popover(FLYOUT_LOOK);
    /// TreeView: rows that open.
    TreeView(OutlineProps) => outline(TREE);
    /// TableView, experimental in WinUI: rows in columns that sort.
    TableView(OutlineProps) => outline(TABLE);
    /// TwoPaneView, and list beside details: two panes with a divider to drag.
    TwoPaneView(SplitProps) => split(SPLIT);
}
pub use earkeep_framework_kit::{Column, Entry, OutlineRow, Sort, Time, calendar::Date};

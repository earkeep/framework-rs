//! Components in the style of [shadcn/ui](https://ui.shadcn.com), for an app that looks like itself on
//! every platform and not like the platform.
//!
//! ```no_run
//! use earkeep_framework::prelude::*;
//! use earkeep_framework_shadcn::{Button, Kind, Switch, token};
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
//! The components that every kit has have the names and props of `earkeep-framework-kit`. Of the four
//! [`Kind`]s of a button, `Primary` is shadcn's default, `Normal` its outline, `Plain` its ghost and
//! `Danger` its destructive one; [`SecondaryButton`] and [`LinkButton`] are the other two.
//! `docs/kits/shadcn.md` lists every component of shadcn/ui and what became of it here.
//!
//! # Making it yours
//!
//! A theme of shadcn/ui is a set of CSS variables, and so is [`token`]. Change some in a theme:
//!
//! ```
//! use earkeep_framework::style::{Color, Theme};
//! use earkeep_framework_shadcn::token;
//!
//! fn light() -> Theme {
//!     token::light().with_color(token::accent, Color::hex(0x155dfcff)).with_length(token::radius, 4.0)
//! }
//! # light();
//! ```
//!
//! or start your own set from them, with new ones for your own views:
//!
//! ```
//! # use earkeep_framework::prelude::*;
//! tokens! {
//!     pub brand: earkeep_framework_shadcn::token {
//!         accent: color = light_dark("#155dfc", "#51a2ff"),
//!         on-accent: color = light_dark("#ffffff", "#0a0a0a"),
//!     }
//! }
//! # fn main() {}
//! ```
//!
//! Colours such as the one under the pointer are made from others, so they follow. For a change
//! to one element, every component takes a `style`.

mod actions;
mod command;
mod display;
mod input;
pub mod looks;
mod macros;
mod navigation;
mod overlay;
mod theme;

pub use actions::*;
pub use command::*;
pub use display::*;
pub use input::*;
pub use navigation::*;
pub use overlay::*;
pub use theme::token;

use crate::looks as __looks;
use earkeep_framework_kit::parts::ChoiceRole;

// What `components!` of the shared crate makes, but for `Button`, `IconButton` and `TextField`, which do
// more here.
earkeep_framework_kit::component! {
    /// On or off, at once.
    Switch(ToggleProps) => switch(SWITCH);
    /// On or off, as part of a form. It shows its label.
    Checkbox(ToggleProps) => checkbox(CHECKBOX);
    /// One of a few, all of them on show.
    RadioGroup(ChoiceProps) => choice(RADIO, ChoiceRole::Radio);
    /// ToggleGroup of which one is on, joined.
    Segmented(ChoiceProps) => choice(SEGMENTED, ChoiceRole::Radio);
    /// Which part of a page to show.
    Tabs(ChoiceProps) => choice(TABS, ChoiceRole::Tab);
    /// Tabs with `variant="line"`: a line under the chosen one.
    LineTabs(ChoiceProps) => choice(LINE_TABS, ChoiceRole::Tab);
    /// Sidebar: the main places of the app.
    Navigation(NavigationProps) => navigation(NAVIGATION);
    /// A number in a range.
    Slider(SliderProps) => slider(SLIDER);
    /// One of many, in a list that opens.
    Select(ChoiceProps) => select(SELECT);
    /// DropdownMenu: a button that opens a menu.
    MenuButton(MenuButtonProps) => menu_button(BUTTON, &__looks::POPUP);
    /// How far something is, or that it is going on.
    Progress(ProgressProps) => progress(PROGRESS);
    /// Something is going on.
    Spinner(SpinnerProps) => spinner(SPINNER);
    /// A surface with something on it.
    Card(CardProps) => card(CARD);
    /// ItemGroup: rows that belong together.
    Rows(RowsProps) => rows(ROWS);
    /// Item: a line of [`Rows`].
    Row(RowProps) => row(ROW);
    /// A question or a task in front of everything else. It opens while `open` is true.
    Dialog(DialogProps) => dialog(DIALOG);
    /// A word about something.
    Badge(BadgeProps) => badge(BADGE);
    /// Alert: a message in the page.
    Banner(BannerProps) => banner(BANNER);
    /// Says more about what is in it.
    Tooltip(TooltipProps) => tooltip(TOOLTIP);
    /// A number with steps.
    NumberField(NumberProps) => number_field(NUMBER_FIELD);
    /// A time typed into its segments.
    TimeField(TimeProps) => time_field(TIME_FIELD);
    /// A time picked from columns.
    TimePicker(TimeProps) => time_picker(TIME_PICKER);
    /// Combobox: type, or take one of the options.
    ComboBox(SuggestProps) => suggest(COMBO_BOX);
    /// Several words in one field.
    TokenField(TokensProps) => token_field(TOKEN_FIELD);
    /// Menubar: the menus of a window.
    MenuBar(MenuBarProps) => menu_bar(MENU_BAR);
    /// A menu at the pointer, for its children.
    ContextMenu(ContextMenuProps) => context_menu(MENU);
    /// A month of days.
    Calendar(CalendarProps) => calendar(CALENDAR);
    /// Something rich next to what opened it.
    Popover(PopoverProps) => popover(POPOVER);
    /// Resizable: two panes with a divider to drag.
    Resizable(SplitProps) => split(SPLIT);
    /// Table and DataTable: rows in columns that sort.
    Table(OutlineProps) => outline(TABLE);
}
#[doc(no_inline)]
pub use earkeep_framework_kit::{
    Column, ControlSize, Corners, Entry, Kind, MenuItem, OutlineRow, Place, Sort, Time, Tone, calendar::Date,
    drawer::Side, toast::Toast, toast::Toasts,
};

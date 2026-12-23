//! Components in the style of Apple's desktop.
//!
//! ```no_run
//! use earkeep_framework::prelude::*;
//! use earkeep_framework_apple::{Button, Kind, Switch, token};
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
//! What every platform has goes by the same name and props as in the other kits made with
//! `earkeep-framework-kit`. The rest are Apple's: [`Toolbar`], [`Sidebar`], [`Sheet`], [`Popover`], [`Alert`],
//! [`Stepper`], [`SearchField`], [`Gauge`] and more, after the components of the Human Interface Guidelines.
//!
//! The controls and the bars that float over the content are of Liquid Glass, see [`glass`]. For people who
//! ask for less transparency or more contrast, pass the theme through [`reduce_transparency`] or
//! [`increase_contrast`]. Sizes of controls are in [`size`].
//!
//! # Making it yours
//!
//! Every colour, font and size that a brand would change is a token in [`token`]. Change some in a theme:
//!
//! ```
//! use earkeep_framework::style::{Color, Theme};
//! use earkeep_framework_apple::token;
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
//!     pub brand: earkeep_framework_apple::token {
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

mod bars;
mod buttons;
mod chart;
mod controls;
mod date;
mod extras;
pub mod glass;
mod layout;
pub mod looks;
mod presentation;
mod segmented;
mod select;
pub mod size;
mod slider;
mod status;
mod switch;
mod theme;

pub use bars::{
    PageControl, PageControlProps, Sidebar, SidebarProps, SidebarSection, TabBar, TabView, TabViewProps, Toolbar,
    ToolbarGroup, ToolbarGroupProps, ToolbarProps, ToolbarSpacer, ToolbarSpacerProps,
};
pub use buttons::{Button, IconButton};
pub use chart::{Chart, ChartProps, Mark};
pub use controls::{
    ColorWell, ColorWellProps, HelpButton, HelpButtonProps, SWATCHES, SquareButton, SquareButtonProps, ToggleButton,
};
pub use date::{DatePicker, DatePickerProps};
pub use earkeep_framework_kit::{
    CalendarProps, Column, ContextMenuProps, ControlSize, Corners, Entry, Kind, MenuBarProps, MenuItem, NumberProps,
    OutlineProps, OutlineRow, Place, PopoverProps, SheetProps, Sort, SplitProps, SuggestProps, Time, TimeProps,
    TokensProps, Tone, calendar::Date,
};
pub use extras::{SearchField, SearchFieldProps, Stepper, StepperProps};
pub use layout::{
    Collection, CollectionItem, CollectionProps, ColumnView, ColumnViewProps, Disclosure, DisclosureButton,
    DisclosureButtonProps, DisclosureProps, GroupBox, GroupBoxProps, ImageView, ImageViewProps, ImageWell,
    ImageWellProps, Label, LabelProps, PathControl, PathControlProps, Prominence, ScrollView, ScrollViewProps,
    TextView, TextViewProps,
};
pub use presentation::{
    ActionSheet, ActionSheetProps, ActivityView, ActivityViewProps, Alert, AlertProps, Panel, PanelProps,
};
pub use segmented::{ControlGroup, ControlGroupProps, Segmented, SegmentedMany, SegmentedManyProps};
pub use select::Select;
pub use slider::{CircularSlider, Slider, TickSlider, TickSliderProps, VerticalSlider};
pub use status::{
    CircularProgress, Gauge, GaugeProps, Level, LevelIndicator, LevelIndicatorProps, RatingIndicator, RatingProps,
};
pub use switch::{MiniSwitch, Switch};
pub use theme::{increase_contrast, reduce_transparency, token};

use crate::looks as __looks;
// What `components!` of the shared crate makes, but for what this kit has of its own: buttons with sizes, and
// `Switch`, `Slider` and `Segmented` with glass under the pointer, and `Select` whose list opens over it.
earkeep_framework_kit::component! {
    /// On or off, as part of a form. It shows its label.
    Checkbox(ToggleProps) => checkbox(CHECKBOX);
    /// One of a few, all of them on show.
    RadioGroup(ChoiceProps) => choice(RADIO, earkeep_framework_kit::parts::ChoiceRole::Radio);
    /// Which part of a page to show.
    Tabs(ChoiceProps) => choice(TABS, earkeep_framework_kit::parts::ChoiceRole::Tab);
    /// The main places of the app.
    Navigation(NavigationProps) => navigation(NAVIGATION);
    /// A line of text, with its label.
    TextField(TextFieldProps) => compact_text_field(TEXT_FIELD);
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
    /// A panel that comes in over the window and dims it: it asks for something before the work goes on.
    Sheet(SheetProps) => sheet(SHEET);
    /// A bubble with an arrow, next to what opened it.
    Popover(PopoverProps) => popover(POPOVER);
    /// A table: columns that sort and change width, rows that are selected.
    Table(OutlineProps) => outline(OUTLINE);
    /// A table of a tree: rows open and close by their triangles.
    Outline(OutlineProps) => outline(OUTLINE);
    /// Two panes with a divider to drag.
    SplitView(SplitProps) => split(SPLIT);
    /// A button with only a symbol, for a [`ToolbarGroup`].
    ToolbarButton(IconButtonProps) => icon_button(TOOLBAR_BUTTON);
    /// A number that is typed or stepped.
    NumberField(NumberProps) => number_field(NUMBER_FIELD);
    /// Hours and minutes, typed part by part.
    TimeField(TimeProps) => time_field(TIME_FIELD);
    /// Hours and minutes, chosen from columns.
    TimePicker(TimeProps) => time_picker(TIME_PICKER);
    /// A field with a list of what it can be.
    ComboBox(SuggestProps) => suggest(COMBO_BOX);
    /// A field where each entry becomes a token.
    TokenField(TokensProps) => token_field(TOKEN_FIELD);
    /// Menus in a row, for a window without the system's menu bar.
    MenuBar(MenuBarProps) => menu_bar(MENU_BAR);
    /// A menu of what can be done with what was right clicked.
    ContextMenu(ContextMenuProps) => context_menu(MENU);
    /// The graphical date picker: a month of days.
    Calendar(CalendarProps) => calendar(CALENDAR);
}

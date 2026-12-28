//! What there is to say about each component, and which stories show it.

use std::sync::LazyLock;

use earkeep_framework::stories::{Entry, Titled, all};

use crate::settings::KITS;

/// A component as its page explains it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Doc {
    pub name: &'static str,
    /// Empty in what a kit adds to a component that all of them have.
    pub group: &'static str,
    pub what: &'static str,
    pub when: &'static str,
    /// What the keyboard does, if it is more than Tab and Space.
    pub keys: &'static str,
    /// Names of stories. One with `-` in front is left out, as the kit's own show the same and more.
    pub stories: &'static [&'static str],
}
const fn doc(
    group: &'static str,
    name: &'static str,
    what: &'static str,
    when: &'static str,
    keys: &'static str,
    stories: &'static [&'static str],
) -> Doc {
    Doc { name, group, what, when, keys, stories }
}
const fn more(name: &'static str, stories: &'static [&'static str]) -> Doc {
    doc("", name, "", "", "", stories)
}

/// In the order of the sidebar.
pub const GROUPS: [&str; 10] = [
    "Actions",
    "Choices",
    "Input",
    "Date and time",
    "Feedback",
    "Overlays",
    "Lists and data",
    "Layout",
    "Navigation",
    EXAMPLES,
];
/// Its stories are those of the pages.
pub const EXAMPLES: &str = "Examples";

const ARROWS: &str = "Tab goes to the chosen one, the arrow keys choose another.";

/// What every kit has.
const SHARED: &[Doc] = &[
    doc(
        "Actions",
        "Button",
        "Does something when it is pressed. Its kind says how much it matters: primary, normal, plain or danger.",
        "One primary button on a screen, for what most people came to do. Danger only for what destroys something. For a state that stays, use a switch or a toggle button.",
        "Space and Enter press it. A `shortcut` presses it from anywhere in the window.",
        &["button_kinds", "button_with_an_icon", "button_disabled"],
    ),
    doc(
        "Actions",
        "Icon button",
        "A button with only an icon. Its label is what screen readers say.",
        "Where there is little room and the icon is known to everyone, as in toolbars and rows. Put a tooltip on it. With `chosen` it shows that it is on.",
        "Space and Enter press it.",
        &["icon_button"],
    ),
    doc(
        "Actions",
        "Menu button",
        "A button that opens a menu of actions.",
        "For actions that are used less, or too many to stand side by side. To choose a value, use a select.",
        "Space and Enter open it. The arrow keys, Home, End and first letters move in the menu, and Escape closes it.",
        &["menu_button"],
    ),
    doc(
        "Actions",
        "Context menu",
        "What can be done with the thing under the pointer, with submenus, check and radio items.",
        "A shortcut to actions that can be found elsewhere too, as nothing shows that it is there.",
        "Shift+F10 opens it. Right goes into a submenu and left comes back.",
        &[],
    ),
    doc(
        "Actions",
        "Menu bar",
        "The menus of a window, drawn in the window.",
        "In apps with many commands, on platforms without a menu bar of the system.",
        "Left and right go between the menus, also while one is open. Down opens one.",
        &[],
    ),
    doc(
        "Choices",
        "Switch",
        "Turns something on or off, at once.",
        "For settings that take effect as they are changed. In a form that is sent later, use a checkbox.",
        "Space changes it.",
        &["switch"],
    ),
    doc(
        "Choices",
        "Checkbox",
        "On or off, with its label beside it. With `indeterminate` it can also be mixed.",
        "In forms, and to choose any number from a list. Mixed is for a box that stands for several others.",
        "Space changes it.",
        &["checkbox"],
    ),
    doc(
        "Choices",
        "Radio group",
        "One of a few, with all of them on show.",
        "For two to about five options that are worth comparing. With more, use a select.",
        ARROWS,
        &["radio_group"],
    ),
    doc(
        "Choices",
        "Segmented",
        "One of a few with short names, side by side.",
        "To change how the same thing is shown, such as day, week and month. For parts of a page, use tabs.",
        ARROWS,
        &["segmented"],
    ),
    doc(
        "Choices",
        "Select",
        "One of many, in a list that opens.",
        "When there are too many options to show at once, or the default suits most people. When there are so many that one would rather type, use a combo box.",
        "Down opens it. In the list, the arrow keys and first letters move, Enter chooses and Escape leaves it as it was.",
        &["select"],
    ),
    doc(
        "Choices",
        "Slider",
        "A number in a range, set by dragging.",
        "When the exact number matters less than its effect, as with volume. For exact numbers, use a number field.",
        "The arrow keys step, Page Up and Page Down step more, Home and End go to the ends.",
        &["slider"],
    ),
    doc(
        "Input",
        "Text field",
        "A line of text with its label, and room for a hint or an error.",
        "For words that nobody could list. The label stays while one types, so do not put into the placeholder what has to be remembered. An error says how to mend it.",
        "",
        &["text_field", "text_field_empty", "text_field_with_an_error", "text_field_disabled"],
    ),
    doc(
        "Input",
        "Number field",
        "A number that is typed, or stepped with buttons.",
        "For exact numbers that change by a little. With `min` and `max` it stays in range.",
        "Up and down step it.",
        &[],
    ),
    doc(
        "Input",
        "Combo box",
        "A text field that offers what fits what is typed.",
        "For one of many options, when people know its name.",
        "Down goes into the list, Enter takes the option, Escape closes the list.",
        &[],
    ),
    doc(
        "Input",
        "Token field",
        "Several words in one field, each of which becomes a token.",
        "For addresses, labels and the like.",
        "Enter or a comma makes a token. Backspace and the arrow keys reach those that are there.",
        &[],
    ),
    doc(
        "Date and time",
        "Calendar",
        "A month of days, for one date or a range.",
        "When the day of the week matters, or what is around the date.",
        "The arrow keys go by days and weeks, Page Up and Page Down by months.",
        &[],
    ),
    doc(
        "Date and time",
        "Date picker",
        "A date in a field, with a calendar to choose from.",
        "For dates that are near. One far away, such as a date of birth, is typed sooner.",
        "",
        &[],
    ),
    doc(
        "Date and time",
        "Time field",
        "A time typed into its parts.",
        "For any exact time. It is the quickest one with a keyboard.",
        "Up and down change a part, left and right go between them.",
        &[],
    ),
    doc(
        "Date and time",
        "Time picker",
        "A time chosen and not typed.",
        "When the time is roughly known and will be adjusted.",
        "Up and down change a part, left and right go between them.",
        &[],
    ),
    doc(
        "Feedback",
        "Banner",
        "A message in the page. Its tone says how serious it is.",
        "For what stays true until something is done about it. Put it near what it is about.",
        "",
        &["banner"],
    ),
    doc(
        "Feedback",
        "Badge",
        "A word or a number about something.",
        "For a state such as “Draft”, or a count. It cannot be pressed.",
        "",
        &["badge"],
    ),
    doc(
        "Feedback",
        "Progress",
        "How far something is, or only that it is going on.",
        "For what takes longer than a second. Give it a value as soon as there is one.",
        "",
        &["progress"],
    ),
    doc(
        "Feedback",
        "Spinner",
        "Says that something is going on.",
        "For short waits in a small place, such as in a button. For longer ones, use progress.",
        "",
        &["spinner"],
    ),
    doc(
        "Overlays",
        "Dialog",
        "A question or a short task in front of everything else.",
        "When nothing else makes sense until there is an answer. Name the buttons after what they do, not “OK”.",
        "The focus goes in and stays in. Escape closes it, and the focus goes back.",
        &["dialog"],
    ),
    doc(
        "Overlays",
        "Tooltip",
        "Says more about what the pointer rests on.",
        "For the name of an icon button, or its shortcut. Not for what one has to know, as it cannot be found by touch.",
        "It also shows while what it is about has the focus.",
        &["tooltip"],
    ),
    doc(
        "Lists and data",
        "Rows",
        "Rows with a title, a detail, an icon and a control at the end.",
        "For settings, and for short lists of things to open.",
        "",
        &["rows"],
    ),
    doc(
        "Layout",
        "Card",
        "A surface with something on it.",
        "To hold together what belongs together. Not around everything: space does that as well.",
        "",
        &["card"],
    ),
    doc(
        "Navigation",
        "Navigation",
        "The main places of the app.",
        "At the side of a window, for up to about seven places. It stays the same wherever one goes.",
        ARROWS,
        &["navigation"],
    ),
    doc(
        "Navigation",
        "Tabs",
        "Which part of a page to show.",
        "For parts of one thing that are not needed at the same time.",
        ARROWS,
        &["tabs"],
    ),
    doc(
        EXAMPLES,
        "Controls together",
        "Buttons and choices as they meet on a page, with a few that only this kit has.",
        "The source is in `page.rs`, written once for all kits.",
        "",
        &["controls"],
    ),
    doc(
        EXAMPLES,
        "A form",
        "Fields with a hint, an error and a disabled one. It cannot be saved until the address is whole.",
        "Mend the address and see the button change.",
        "",
        &["forms"],
    ),
    doc(
        EXAMPLES,
        "Messages",
        "Banners in every tone, progress, and a dialog that asks before it deletes.",
        "Press “Delete the project” for the dialog.",
        "",
        &["messages"],
    ),
    doc(EXAMPLES, "Settings", "A list with a switch, a badge and rows that open.", "", "", &["lists"]),
];

const APPLE: &[Doc] = &[
    more(
        "Button",
        &[
            "-button_kinds",
            "-button_disabled",
            "buttons",
            "buttons_disabled",
            "control_sizes",
            "glass_buttons",
            "help_and_square_buttons",
        ],
    ),
    doc(
        "Actions",
        "Toggle button",
        "A button that stays on.",
        "Where a switch would be too much, such as in a toolbar or above a list.",
        "Space changes it.",
        &["toggle_button"],
    ),
    doc(
        "Actions",
        "Control group",
        "Buttons that belong together and keep no state.",
        "For actions of one kind, such as reply, reply all and forward.",
        "",
        &["control_group"],
    ),
    more("Menu button", &["-menu_button", "pull_down_button", "pull_down_button_open"]),
    more("Context menu", &["context_menu", "context_menu_open"]),
    more("Menu bar", &["menu_bar", "menu_bar_open"]),
    doc(
        "Actions",
        "Activity view",
        "A share sheet: where the current thing can go, and what can be done with it.",
        "Behind a share button. The app names the services itself, as those of the system cannot be listed.",
        "",
        &["activity_view"],
    ),
    more("Switch", &["mini_switch"]),
    more("Segmented", &["segmented_disabled", "segmented_many", "segmented_icons"]),
    more("Select", &["-select", "pop_up_button", "pop_up_button_open"]),
    more(
        "Slider",
        &[
            "slider_disabled",
            "tick_slider",
            "vertical_slider",
            "circular_slider",
            "slider_sizes",
            "slider_centered_and_icon",
        ],
    ),
    doc(
        "Choices",
        "Color well",
        "Shows a colour, and opens swatches to choose another.",
        "To let people pick a colour for something of theirs.",
        "",
        &["color_well"],
    ),
    doc(
        "Choices",
        "Rating indicator",
        "Stars, to give or to show a rating.",
        "For an opinion in one press. One that is read only shows what others think.",
        "The arrow keys change it.",
        &["rating", "rating_read_only"],
    ),
    more(
        "Text field",
        &[
            "-text_field_with_an_error",
            "text_field_error",
            "text_field_disabled",
            "password_field",
            "text_field_adorned",
        ],
    ),
    doc(
        "Input",
        "Text view",
        "Long text over several lines, which scrolls.",
        "For notes and messages, and to show text that can be selected.",
        "",
        &["text_view", "text_view_read_only"],
    ),
    doc(
        "Input",
        "Search field",
        "A field to search with. It can have scopes that say where.",
        "At the top of what it searches. Show results as one types.",
        "Escape empties it.",
        &["search_field", "search_field_filled", "search_field_with_scopes"],
    ),
    more("Number field", &["number_field"]),
    doc(
        "Input",
        "Stepper",
        "Two small arrows for one more and one less.",
        "Beside a number that changes by a little, such as copies to print.",
        "The arrow keys step it, by ten with Shift.",
        &["stepper", "stepper_at_the_end"],
    ),
    more("Combo box", &["combo_box", "combo_box_open"]),
    more("Token field", &["token_field"]),
    doc(
        "Input",
        "Image well",
        "A place for a picture that can be taken out again.",
        "For the picture of a person or a project.",
        "Delete takes the picture out.",
        &["image_well_empty", "image_well_filled"],
    ),
    more("Date picker", &["date_picker"]),
    more("Calendar", &["calendar"]),
    more("Time field", &["time_field"]),
    more("Time picker", &["time_picker"]),
    more("Progress", &["progress_unknown", "circular_progress"]),
    doc(
        "Feedback",
        "Gauge",
        "A value in its range, as an open ring.",
        "For what goes up and down, such as a temperature. For what gets finished, use progress.",
        "",
        &["gauge"],
    ),
    doc(
        "Feedback",
        "Level indicator",
        "How full something is, or how well it fits.",
        "For space on a disk, with a colour once it runs out, or beside results of a search.",
        "",
        &["capacity", "capacity_discrete", "relevance"],
    ),
    doc(
        "Overlays",
        "Alert",
        "A message that needs an answer.",
        "For what cannot be undone, and for what went wrong and needs a decision. Use few of them.",
        "Escape is a no.",
        &["alert", "alert_destructive"],
    ),
    doc(
        "Overlays",
        "Action sheet",
        "The choices that belong to an action just started, next to what started it.",
        "To ask how to go on, such as whether to delete a thing or put it away.",
        "Escape closes it.",
        &["action_sheet"],
    ),
    doc(
        "Overlays",
        "Sheet",
        "A panel over the window that asks for something before the work goes on.",
        "For a task that belongs to this window and is done in a minute.",
        "Escape closes it.",
        &["sheet"],
    ),
    doc(
        "Overlays",
        "Popover",
        "A bubble with an arrow, next to what opened it.",
        "For a few settings of the thing it points at.",
        "Escape closes it, and the focus goes back.",
        &["popover"],
    ),
    doc(
        "Overlays",
        "Panel",
        "A small window that floats over the content.",
        "For an inspector that stays while one works. The dark one is for media.",
        "The arrow keys move it by its title bar.",
        &["panel", "panel_hud"],
    ),
    more("Tooltip", &["tooltip_open"]),
    doc(
        "Lists and data",
        "Table",
        "Rows in columns that sort and change width.",
        "To compare things by what they have in common.",
        "Up and down select, with Shift a range. Left and right change the width of a column on its edge.",
        &["table", "table_sorted_and_selected", "list"],
    ),
    doc(
        "Lists and data",
        "Outline",
        "A table of a tree: rows open to show what is in them.",
        "For folders, and other things within things.",
        "Right opens a row, left closes it.",
        &["outline"],
    ),
    doc(
        "Lists and data",
        "Collection",
        "A grid of items with pictures.",
        "When things are told apart by how they look.",
        "The arrow keys move the selection, up and down by rows.",
        &["collection"],
    ),
    doc(
        "Lists and data",
        "Column view",
        "One column for each level of a tree.",
        "To go deep into folders and still see the way back.",
        "Up and down move in a column, right goes in, left comes back.",
        &["column_view"],
    ),
    doc(
        "Lists and data",
        "Chart",
        "Values as bars, a line, an area or points, with an axis.",
        "To show how something changes. Screen readers get each value by its name.",
        "",
        &["bar_chart", "line_chart", "area_chart", "point_chart"],
    ),
    doc(
        "Lists and data",
        "Image view",
        "A picture that is only looked at.",
        "Give it a label, unless it only decorates.",
        "",
        &["image_view"],
    ),
    doc(
        "Layout",
        "Group box",
        "A box around things that belong together.",
        "For a group of settings with a name.",
        "",
        &["group_box"],
    ),
    doc(
        "Layout",
        "Disclosure",
        "Shows more, or hides it.",
        "For what only some people need. The button is for more of the control beside it.",
        "Space opens and closes it.",
        &["disclosure_closed", "disclosure_open", "disclosure_button"],
    ),
    doc(
        "Layout",
        "Label",
        "Static text, with a symbol in front if it helps.",
        "To name something that has no label of its own.",
        "",
        &["label"],
    ),
    doc(
        "Layout",
        "Split view",
        "Two panes with a divider to drag.",
        "For a list beside its details, when people have a use for either being wider.",
        "The arrow keys move the divider.",
        &["split_view", "split_view_stacked"],
    ),
    doc(
        "Layout",
        "Scroll view",
        "Content that scrolls, and fades softly at its edges.",
        "Under bars of glass. Elsewhere `overflow-y: auto` is enough.",
        "",
        &["scroll_view"],
    ),
    doc(
        "Layout",
        "Liquid Glass",
        "The material that bars, menus and sheets of macOS 26 are made of. It bends and blurs what is under it.",
        "Only for what floats over content, never for the content itself, and not on top of other glass.",
        "",
        &[
            "window",
            "variants",
            "held_knobs",
            "toolbar_over_content",
            "tab_bar_over_content",
            "search_over_content",
            "menu_over_content",
            "popover_over_content",
            "sheet_over_content",
            "alert_over_content",
            "panel_over_content",
        ],
    ),
    doc(
        "Navigation",
        "Sidebar",
        "Places in sections that open and close.",
        "In an app with many places, or with places that people make themselves, such as folders.",
        "Up and down go through the places. Left closes a section and right opens it.",
        &["sidebar", "sidebar_section_closed"],
    ),
    doc(
        "Navigation",
        "Toolbar",
        "The bar at the top of a window, with its actions on panes of glass.",
        "For what is done often in this window. Actions of one kind share a pane.",
        "",
        &["toolbar"],
    ),
    doc(
        "Navigation",
        "Tab bar",
        "The places of the app in a capsule of glass.",
        "For three to five places of equal weight, where a sidebar takes too much room.",
        ARROWS,
        &["tab_bar"],
    ),
    doc(
        "Navigation",
        "Tab view",
        "Panes that share a place, with their tabs on the edge of the box.",
        "In settings, where the parts are on one level.",
        ARROWS,
        &["tab_view"],
    ),
    doc(
        "Navigation",
        "Path control",
        "Where a file is, each step of it a button.",
        "Under a list of files, or beside one that was chosen.",
        "",
        &["path_control"],
    ),
    doc(
        "Navigation",
        "Page control",
        "A dot for each page of a row.",
        "For a few pages that are looked at one after the other.",
        "Left and right go through them.",
        &["page_control"],
    ),
];

const MATERIAL: &[Doc] = &[
    more(
        "Button",
        &[
            "-button_kinds",
            "-button_with_an_icon",
            "-button_disabled",
            "buttons",
            "buttons_with_icons",
            "buttons_disabled",
            "button_sizes",
            "buttons_square",
        ],
    ),
    more("Icon button", &["-icon_button", "icon_buttons", "icon_buttons_chosen", "icon_button_sizes"]),
    doc(
        "Actions",
        "Toggle button",
        "A button that stays chosen. Both its colour and its shape say so.",
        "For one thing that is on or off and stands among buttons.",
        "Space changes it.",
        &["toggle_buttons"],
    ),
    doc(
        "Actions",
        "Button group",
        "Buttons in a row.",
        "For actions that belong together. To choose one of a few, use a connected button group.",
        "",
        &["button_group"],
    ),
    doc(
        "Actions",
        "Split button",
        "One half does the usual thing, the other opens what else there is.",
        "When one of several related actions is wanted most of the time.",
        "",
        &["split_buttons"],
    ),
    doc(
        "Actions",
        "Floating action button",
        "The main thing to do on a screen, over its content.",
        "One on a screen, for something constructive such as writing or adding.",
        "",
        &["fabs", "fab_colours", "extended_fabs"],
    ),
    doc(
        "Actions",
        "FAB menu",
        "A floating action button that opens two to six actions above itself.",
        "When the main thing to do comes in a few kinds.",
        "The arrow keys go through the actions, Escape closes it.",
        &["fab_menu_closed", "fab_menu_open"],
    ),
    more("Menu button", &["-menu_button", "menu", "menu_open", "menu_vibrant", "menu_vibrant_open"]),
    more("Context menu", &["context_menu", "context_menu_open"]),
    more("Menu bar", &["menu_bar", "menu_bar_open"]),
    more("Switch", &["-switch", "switches", "switch_icons"]),
    more("Checkbox", &["-checkbox", "checkboxes"]),
    more("Radio group", &["-radio_group", "radio_buttons"]),
    more("Segmented", &["segmented_buttons"]),
    doc(
        "Choices",
        "Connected button group",
        "One of a few with short names, each a button of its own. The chosen one gets round.",
        "For what `Segmented` is for: Material 3 Expressive has it in place of that. Use one of the two in an app.",
        ARROWS,
        &["connected_group"],
    ),
    more("Select", &["select_open"]),
    more("Slider", &["-slider", "sliders", "range_slider", "slider_sizes", "slider_centered", "slider_vertical"]),
    doc(
        "Choices",
        "Chips",
        "Small things to press: filters, offers, and what was entered.",
        "Filter chips narrow a list, assist and suggestion chips offer a next step, input chips stand for something that can be taken out.",
        "Space presses one. Delete takes an input chip out.",
        &["filter_chips", "assist_and_suggestion_chips", "input_chips"],
    ),
    more(
        "Text field",
        &[
            "text_field_filled",
            "text_field_outlined",
            "text_field_icons",
            "text_field_affixes",
            "password_fields",
            "other_fields",
        ],
    ),
    more("Combo box", &["combo_box_open"]),
    doc(
        "Input",
        "Search",
        "A bar to search with, and a view for what it finds.",
        "The bar when searching is a main thing to do. The view takes the whole of a small window.",
        "Down goes to what is offered, Escape closes it.",
        &["search_bar", "search_view"],
    ),
    more("Calendar", &["calendar", "date_range"]),
    more("Date picker", &["date_picker_docked", "date_picker_docked_open", "date_input", "date_picker_modal"]),
    more("Time picker", &["time_picker_dial", "time_picker_24_hours"]),
    more("Time field", &["time_input"]),
    more("Banner", &["-banner", "banners"]),
    more("Badge", &["badges"]),
    more("Progress", &["progress_unknown", "circular_progress"]),
    more("Spinner", &["loading_indicator"]),
    doc(
        "Feedback",
        "Snackbar",
        "A short message at the bottom, one at a time, that goes by itself.",
        "To say that something was done, with a way to undo it. Not for what must be seen.",
        "Its time stands still while it has the focus.",
        &["snackbar", "snackbar_action"],
    ),
    more("Dialog", &["full_screen_dialog"]),
    more("Tooltip", &["tooltip_open", "rich_tooltip", "rich_tooltip_open"]),
    doc(
        "Overlays",
        "Sheets",
        "Panels from below or from the side, over the page or beside it.",
        "The bottom sheet for a small window, the side sheet for a large one. The standard one leaves the page in use.",
        "Escape closes one that is over the page.",
        &["bottom_sheet", "bottom_sheet_half", "side_sheet", "side_sheet_standard"],
    ),
    more("Rows", &["lists"]),
    doc(
        "Lists and data",
        "Carousel",
        "Pictures in a row, of which one is large and the next one looks in.",
        "For pictures to browse. Not for what has to be found again.",
        "Left and right move along.",
        &["carousel", "carousel_hero", "carousel_uncontained", "carousel_full_screen"],
    ),
    more("Card", &["-card", "cards"]),
    doc(
        "Layout",
        "Divider",
        "A thin line between things.",
        "Where space alone does not tell groups apart. Not between every two rows.",
        "",
        &["dividers"],
    ),
    doc(
        "Navigation",
        "App bar",
        "What this screen is, with its main actions. A large one becomes small as the page scrolls.",
        "At the top of a screen, with a way back and at most three actions.",
        "",
        &["app_bar_small", "app_bar_centered", "app_bar_medium", "app_bar_large", "app_bar_collapsing"],
    ),
    doc(
        "Navigation",
        "Toolbar",
        "Actions for what is on the screen, on the edge or floating over it.",
        "For tools of the current page, such as formatting. The bottom app bar is its older form.",
        "",
        &["toolbar_docked", "toolbar_floating", "toolbar_vertical", "bottom_app_bar"],
    ),
    more(
        "Navigation",
        &[
            "-navigation",
            "navigation_rail",
            "navigation_bar",
            "navigation_bar_horizontal",
            "navigation_badges",
            "navigation_drawer",
            "navigation_drawer_standard",
        ],
    ),
    more(
        "Tabs",
        &["-tabs", "tabs_primary", "tabs_with_icons", "tabs_scrollable", "tabs_secondary", "tabs_secondary_with_icons"],
    ),
];

const WINDOWS: &[Doc] = &[
    doc(
        "Actions",
        "Drop-down button",
        "A button with a chevron that opens a menu.",
        "When every choice is an action, and none is the usual one.",
        "Space and Enter open it.",
        &["drop_down_button", "drop_down_button_open"],
    ),
    doc(
        "Actions",
        "Split button",
        "One half does the usual thing, the other opens what else there is.",
        "When one of several related actions is wanted most of the time.",
        "Down opens the menu.",
        &["split_button", "split_button_open"],
    ),
    doc(
        "Actions",
        "Toggle button",
        "A button that stays pressed, filled with the accent.",
        "For something on or off among buttons, such as bold.",
        "Space changes it.",
        &["toggle_button"],
    ),
    doc(
        "Actions",
        "Repeat button",
        "A button that goes on for as long as it is held.",
        "To step through many values, as at the ends of a scroll bar.",
        "",
        &["repeat_button"],
    ),
    doc(
        "Actions",
        "Hyperlink button",
        "Text in the accent that goes somewhere.",
        "For another page or a web site. For an action, use a button.",
        "Enter follows it.",
        &["hyperlink_button"],
    ),
    doc(
        "Actions",
        "Command bar",
        "The commands of a page. What there is no room for moves behind the three dots.",
        "For what is done often on this page, the most important first.",
        "The arrow keys go between the commands.",
        &["command_bar", "command_bar_labels", "command_bar_overflow", "command_bar_open"],
    ),
    doc(
        "Actions",
        "Command bar flyout",
        "A small bar at the pointer, with more commands listed under it.",
        "For what is done with a selection, such as cut and copy.",
        "The arrow keys go between the commands, Escape closes it.",
        &["command_bar_flyout", "command_bar_flyout_open"],
    ),
    more("Context menu", &["context_menu", "context_menu_open"]),
    more("Menu bar", &["menu_bar", "menu_bar_open"]),
    more("Switch", &["toggle_switch"]),
    more("Checkbox", &["check_box_three_states"]),
    more("Radio group", &["radio_columns"]),
    more("Slider", &["slider_ticks", "slider_vertical"]),
    more("Select", &["select_open"]),
    doc(
        "Choices",
        "Color picker",
        "A spectrum of colours, a slider of brightness and the number of the colour.",
        "To choose any colour. The button takes less room, and opens it in a flyout.",
        "The arrow keys move in the spectrum.",
        &["color_picker", "color_picker_button", "color_picker_open"],
    ),
    doc(
        "Choices",
        "Rating control",
        "Stars, to give or to show a rating.",
        "For an opinion in one press. Choosing the same star again takes it away.",
        "The arrow keys change it.",
        &["rating", "rating_read_only"],
    ),
    more("Number field", &["number_box", "number_box_states", "number_box_compact"]),
    more("Combo box", &["combo_box", "combo_box_open"]),
    doc(
        "Input",
        "Auto suggest box",
        "A field to search with, which offers what fits.",
        "For a search over the whole app, or for words the app knows.",
        "Down goes to what is offered, Enter searches.",
        &["auto_suggest_box", "auto_suggest_box_open"],
    ),
    more("Token field", &["token_field"]),
    doc(
        "Input",
        "Password box",
        "A field that shows dots, and the password once the eye is pressed.",
        "For anything that nobody else should read.",
        "",
        &["password_box"],
    ),
    more("Calendar", &["calendar_view"]),
    doc(
        "Date and time",
        "Calendar date picker",
        "A field that opens a calendar.",
        "For a date near today, when the day of the week matters.",
        "Space and Enter open it.",
        &["calendar_date_picker", "calendar_date_picker_open"],
    ),
    more("Date picker", &["date_picker", "date_picker_open"]),
    more("Time picker", &["time_picker", "time_picker_open"]),
    more("Time field", &["time_field"]),
    doc(
        "Feedback",
        "Info badge",
        "A dot, a number or an icon that draws the eye.",
        "On a place in the navigation where something is new.",
        "",
        &["info_badge"],
    ),
    doc(
        "Feedback",
        "Progress ring",
        "Progress as a ring, of a known or an unknown amount.",
        "In the middle of what is loading. In a page, a bar is calmer.",
        "",
        &["progress_ring"],
    ),
    doc(
        "Overlays",
        "Flyout",
        "A light bubble next to what opened it.",
        "For a question or a setting that belongs to one button. A press beside it closes it.",
        "Escape closes it, and the focus goes back.",
        &["flyout"],
    ),
    doc(
        "Overlays",
        "Teaching tip",
        "A flyout with a tail that teaches about what it points at.",
        "Once, for something new that would be overlooked.",
        "Escape closes it.",
        &["teaching_tip", "teaching_tip_open"],
    ),
    more("Tooltip", &["tooltip_open"]),
    doc(
        "Lists and data",
        "List view",
        "Items below each other, of which one or several can be selected.",
        "For things with a line or two of text each. Groups and reordering are built in.",
        "Up and down select, with Shift a range. Alt+Shift and the arrow keys move an item.",
        &["list_view", "list_view_multiple", "list_view_groups"],
    ),
    doc(
        "Lists and data",
        "Grid view",
        "Items side by side that wrap.",
        "For things that are told apart by a picture.",
        "The arrow keys select, up and down by rows.",
        &["grid_view"],
    ),
    doc(
        "Lists and data",
        "Tree view",
        "Rows that open to show what is in them.",
        "For folders, and other things within things.",
        "Right opens a row, left closes it.",
        &["tree_view"],
    ),
    doc(
        "Lists and data",
        "Table view",
        "Rows in columns that sort and change width.",
        "To compare things by what they have in common.",
        "Up and down select. Left and right change the width of a column on its edge.",
        &["table_view"],
    ),
    doc(
        "Lists and data",
        "Flip view",
        "One page at a time, with buttons at the sides.",
        "For a few pictures, each of which deserves the whole place.",
        "The arrow keys turn the pages.",
        &["flip_view"],
    ),
    doc(
        "Lists and data",
        "Swipe control",
        "A row that is dragged aside to reach what can be done with it.",
        "As a quick way to an action that can be reached in another way too.",
        "Left and right reveal the actions.",
        &["swipe_control", "swipe_execute"],
    ),
    doc(
        "Lists and data",
        "Semantic zoom",
        "Two views of one collection: its items, and its groups.",
        "For a long list in groups, to jump from one to another.",
        "Ctrl with plus and minus goes between the two.",
        &["semantic_zoom", "semantic_zoom_out"],
    ),
    doc(
        "Lists and data",
        "Person picture",
        "A round picture of a person, or their initials.",
        "Beside a name, or in its place where there is little room.",
        "",
        &["person_picture"],
    ),
    doc(
        "Layout",
        "Split view",
        "A pane and its content. The pane opens over it or beside it.",
        "For navigation, or details that are not always needed.",
        "Escape closes a pane that is over the content.",
        &["split_view", "split_view_compact"],
    ),
    doc(
        "Layout",
        "Two pane view",
        "Two panes with a divider to drag.",
        "For a list beside its details.",
        "The arrow keys move the divider.",
        &["two_pane_view"],
    ),
    doc(
        "Layout",
        "Acrylic",
        "The material of flyouts and menus: it blurs what is behind it in the window.",
        "For surfaces that are there for a moment. Pages use Mica, or a plain colour.",
        "",
        &["acrylic"],
    ),
    doc(
        "Navigation",
        "Navigation view",
        "The places of an app, with their content beside or below.",
        "As the frame of most apps. It goes from wide to compact to hidden as there is less room.",
        "Up and down go through the places, right opens those with more in them.",
        &["left", "left_nested", "left_compact", "left_minimal", "top"],
    ),
    doc(
        "Navigation",
        "Breadcrumb bar",
        "The way from the top to where one is.",
        "When there are more than two levels, and people jump back over several.",
        "",
        &["breadcrumb_bar"],
    ),
    doc(
        "Navigation",
        "Selector bar",
        "A few views of one thing, each with a name and an icon.",
        "For two to about five views, on top of what they change.",
        ARROWS,
        &["selector_bar"],
    ),
    doc(
        "Navigation",
        "Pivot",
        "The headers of a few views, chosen by name.",
        "The older form of the selector bar.",
        ARROWS,
        &["pivot"],
    ),
    doc(
        "Navigation",
        "Tab view",
        "Documents in tabs that close and are added.",
        "For what people open themselves. For parts of a page, use tabs.",
        "Ctrl+Tab goes to the next, Ctrl+W closes it, Ctrl+T adds one.",
        &["tab_view"],
    ),
    doc(
        "Navigation",
        "Pips pager",
        "A dot for each page of a row.",
        "Under a flip view, or beside a list that is looked at by pages.",
        "The arrow keys go between the pages.",
        &["pips_pager"],
    ),
    doc(
        "Navigation",
        "Title bar",
        "The bar at the top of a window that draws its own.",
        "With `without_titlebar()`. It leaves room for the buttons of the window, and moves it when dragged.",
        "",
        &["title_bar", "title_bar_with_content"],
    ),
];

const SHADCN: &[Doc] = &[
    more("Button", &["button_variants", "button_sizes", "button_round"]),
    more("Icon button", &["icon_button_sizes"]),
    doc(
        "Actions",
        "Button group",
        "Outlined buttons that share their edges.",
        "For actions of one kind that keep no state.",
        "",
        &["button_group"],
    ),
    doc(
        "Actions",
        "Toggle",
        "A button that stays pressed.",
        "For something on or off among buttons, such as bold.",
        "Space changes it.",
        &["toggle", "toggle_outlined"],
    ),
    doc(
        "Actions",
        "Command",
        "A field that finds what an app can do.",
        "Behind a shortcut such as Ctrl+K, for people who know the app. Everything in it can be reached in another way too.",
        "Type to find, up and down choose, Enter runs it.",
        &["command", "command_nothing_found", "command_dialog"],
    ),
    more("Context menu", &["context_menu", "context_menu_open"]),
    more("Menu bar", &["menubar", "menubar_open"]),
    more("Checkbox", &["checkbox_some"]),
    more("Select", &["select_open"]),
    doc(
        "Choices",
        "Toggle group",
        "Joined toggles, any number of which can be on.",
        "For styles of text and the like. For one of several, use segmented.",
        "The arrow keys go between them, Space changes one.",
        &["toggle_group"],
    ),
    more("Text field", &["text_field_adorned", "password_field", "textarea"]),
    doc(
        "Input",
        "Input OTP",
        "A code from a message, one box for each character.",
        "When signing in. It is one field, so the code can be pasted, and `on_complete` can send it at once.",
        "",
        &["input_otp", "input_otp_filled"],
    ),
    more("Combo box", &["combobox", "combobox_open"]),
    more("Number field", &["number_field"]),
    more("Token field", &["token_field"]),
    more("Calendar", &["calendar", "calendar_range"]),
    more("Date picker", &["date_picker", "date_picker_open"]),
    more("Time field", &["time_field"]),
    more("Time picker", &["time_picker", "time_picker_open"]),
    more("Badge", &["badge_outline"]),
    more("Spinner", &["spinner_in_a_button"]),
    doc(
        "Feedback",
        "Skeleton",
        "The place of something that is still loading.",
        "When it is known what will come and how large it is, so that nothing jumps.",
        "",
        &["skeleton"],
    ),
    doc(
        "Feedback",
        "Sonner",
        "Short messages in the corner that go by themselves.",
        "To say that something was done, with a way to undo it. Not for what must be seen. Their time stands still under the pointer.",
        "",
        &["toasts", "toast_on_a_press"],
    ),
    doc(
        "Feedback",
        "Empty",
        "Says that there is nothing here yet, and what to do.",
        "In place of an empty list. Offer the first step.",
        "",
        &["empty"],
    ),
    doc(
        "Overlays",
        "Alert dialog",
        "Asks before something that cannot be taken back.",
        "For what destroys something. For a task, use a dialog.",
        "Escape is a no.",
        &["alert_dialog", "alert_dialog_danger"],
    ),
    doc(
        "Overlays",
        "Sheet",
        "A panel from an edge of the window.",
        "For a task beside the page, such as editing one thing of a list.",
        "Escape closes it.",
        &["sheet", "sheet_start"],
    ),
    doc(
        "Overlays",
        "Drawer",
        "A panel from below, with a handle.",
        "For a short task in a small window. It cannot be dragged.",
        "Escape closes it.",
        &["drawer"],
    ),
    doc(
        "Overlays",
        "Popover",
        "Something rich next to what opened it.",
        "For a few settings of one thing.",
        "Escape closes it, and the focus goes back.",
        &["popover", "popover_open"],
    ),
    doc(
        "Overlays",
        "Hover card",
        "A preview of what is behind a link, while the pointer rests on it.",
        "Only for what can be found on the page behind the link, as the keyboard does not open it.",
        "",
        &["hover_card", "hover_card_open"],
    ),
    more("Tooltip", &["tooltip_open"]),
    doc(
        "Lists and data",
        "Table",
        "Rows in columns that sort and change width.",
        "To compare things by what they have in common.",
        "Up and down select, with Shift a range. Left and right change the width of a column on its edge.",
        &["table", "table_sorted_and_selected"],
    ),
    doc(
        "Lists and data",
        "Avatar",
        "A round picture of a person, or their initials.",
        "Beside a name, or in a group for who takes part.",
        "",
        &["avatars", "avatar_group"],
    ),
    doc("Lists and data", "Kbd", "Keys to press.", "In help, and beside an action that has a shortcut.", "", &["kbd"]),
    more("Card", &["card_with_header"]),
    doc(
        "Layout",
        "Accordion",
        "Headings that open to show what is under them.",
        "For answers of which people want one or two. With one item it is a collapsible.",
        "Space opens and closes one.",
        &["accordion", "accordion_multiple"],
    ),
    doc(
        "Layout",
        "Separator",
        "A line between things, with a word in it if need be.",
        "Where space alone does not tell groups apart.",
        "",
        &["separators"],
    ),
    doc(
        "Layout",
        "Resizable",
        "Two panes with a divider to drag.",
        "For a list beside its details, when people have a use for either being wider.",
        "The arrow keys move the divider.",
        &["resizable", "resizable_stacked"],
    ),
    more("Tabs", &["line_tabs"]),
    doc(
        "Navigation",
        "Breadcrumb",
        "The way from the top to this page.",
        "When there are more than two levels, and people jump back over several.",
        "",
        &["breadcrumb"],
    ),
    doc(
        "Navigation",
        "Pagination",
        "Goes through the pages of a long list.",
        "When people want to come back to a place in it. Pages far away are left out.",
        "",
        &["pagination", "pagination_first_page"],
    ),
];

/// In the order of [`KITS`].
const OWN: [&[Doc]; 4] = [APPLE, MATERIAL, WINDOWS, SHADCN];

/// The canvases with the page, and with the components that every kit has.
const PAGES: &str = "Pages";
const CATALOG: [&str; 5] = ["Buttons", "Choices", "Fields", "Messages", "Lists"];

/// A component in one kit, with the stories found.
#[derive(Clone)]
pub struct Page {
    pub doc: Doc,
    pub stories: Vec<&'static Entry>,
}

/// Every story of a kit with the name of its canvas.
fn stories(kit: &str) -> Vec<(String, &'static Entry)> {
    let of_kit = |titled: Titled| {
        let (group, canvas) = titled.title.split_once('/')?;
        (group == kit).then(|| titled.stories.iter().map(|s| (canvas.to_owned(), *s)).collect::<Vec<_>>())
    };
    all().into_iter().filter_map(of_kit).flatten().collect()
}

/// The components of a kit, group by group.
pub fn pages(kit: usize) -> &'static [Page] {
    static ALL: LazyLock<[Vec<Page>; 4]> = LazyLock::new(|| [0, 1, 2, 3].map(made));
    &ALL[kit]
}

/// The stories of a kit come after those of the catalog, unless they replace the first of those. One of the same name
/// takes the place of the other.
fn made(kit: usize) -> Vec<Page> {
    let (own, all) = (OWN[kit], stories(KITS[kit]));
    let find = |name: &str, is_wanted: &dyn Fn(&str) -> bool| {
        all.iter().find(|(canvas, story)| story.name == name && is_wanted(canvas)).map(|(_, story)| *story)
    };
    let is_own = |canvas: &str| canvas != PAGES && !CATALOG.contains(&canvas);
    let made = SHARED.iter().chain(own.iter().filter(|doc| !doc.group.is_empty())).map(|doc| {
        let adds: Vec<_> = own.iter().filter(|a| a.name == doc.name).flat_map(|a| a.stories).copied().collect();
        let mut stories: Vec<_> = if doc.group == EXAMPLES {
            doc.stories.iter().filter_map(|name| find(name, &|canvas| canvas == PAGES)).collect()
        } else {
            let shared = SHARED.iter().filter(|s| s.name == doc.name).flat_map(|s| s.stories);
            let shared = shared.filter(|name| !adds.iter().any(|a| a.strip_prefix('-') == Some(name)));
            shared
                .filter_map(|name| find(name, &is_own).or_else(|| find(name, &|canvas| CATALOG.contains(&canvas))))
                .collect()
        };
        let own: Vec<_> =
            adds.iter().filter(|name| !name.starts_with('-')).filter_map(|name| find(name, &is_own)).collect();
        // The plainest one is first, whichever canvas it is from.
        let is_first_replaced =
            doc.stories.first().is_some_and(|s| adds.iter().any(|a| a.strip_prefix('-') == Some(s)));
        if is_first_replaced {
            stories.retain(|s| !own.iter().any(|o| std::ptr::eq(*o, *s)));
            stories.splice(0..0, own);
        } else {
            let new: Vec<_> = own.into_iter().filter(|o| !stories.iter().any(|s| std::ptr::eq(*o, *s))).collect();
            stories.extend(new);
        }
        Page { doc: *doc, stories }
    });
    let mut pages: Vec<_> = made.filter(|page| !page.stories.is_empty()).collect();
    pages.sort_by_key(|page| GROUPS.iter().position(|g| *g == page.doc.group));
    pages
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_story_is_on_a_page() {
        for (kit, name) in KITS.iter().enumerate() {
            let pages = pages(kit);
            let shown = |story: &Entry| pages.iter().flat_map(|p| &p.stories).any(|s| std::ptr::eq(*s, story));
            let left_out: Vec<_> =
                OWN[kit].iter().flat_map(|d| d.stories).filter_map(|n| n.strip_prefix('-')).collect();
            let all = stories(name);
            for (canvas, story) in &all {
                let is_replaced = CATALOG.contains(&canvas.as_str())
                    && (left_out.contains(&story.name) || all.iter().filter(|(_, s)| s.name == story.name).count() > 1);
                // The page as a whole is what these pages were taken out of.
                let is_whole = canvas == PAGES && ["page", "only_here"].contains(&story.name);
                assert!(shown(story) || is_replaced || is_whole, "{name}/{canvas}: {} is on no page", story.name);
            }
        }
    }

    #[test]
    fn every_story_that_is_named_exists() {
        for (kit, name) in KITS.iter().enumerate() {
            let all = stories(name);
            for doc in SHARED.iter().chain(OWN[kit]) {
                for story in doc.stories {
                    let story = story.trim_start_matches('-');
                    assert!(all.iter().any(|(_, s)| s.name == story), "{name}: {} names {story}", doc.name);
                }
                assert!(doc.group.is_empty() || GROUPS.contains(&doc.group), "{}", doc.group);
                if doc.group.is_empty() {
                    assert!(SHARED.iter().any(|s| s.name == doc.name), "{name}: nothing explains {}", doc.name);
                }
            }
            let mut names: Vec<_> = pages(kit).iter().map(|p| p.doc.name).collect();
            names.sort_unstable();
            assert!(names.windows(2).all(|w| w[0] != w[1]), "{name}: {names:?}");
        }
    }
}

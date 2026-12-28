//! Where the makers of each kit's originals describe them.

/// A page of the web and what it is called.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Link {
    pub title: &'static str,
    pub url: &'static str,
}

/// In the order of [`KITS`](crate::settings::KITS): whose documentation it is, and the page with all components.
pub const SITES: [Link; 4] = [
    Link {
        title: "Human Interface Guidelines",
        url: "https://developer.apple.com/design/human-interface-guidelines/components",
    },
    Link { title: "Material Design", url: "https://m3.material.io/components" },
    Link { title: "Windows apps", url: "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/" },
    Link { title: "shadcn/ui", url: "https://ui.shadcn.com/docs/components" },
];

/// The pages about a component. There are none if it is of this framework's own making, as each kit has some that its
/// original does not.
pub fn links(kit: usize, component: &str) -> &'static [Link] {
    let all = [APPLE, MATERIAL, WINDOWS, SHADCN][kit];
    all.iter().find(|(name, _)| *name == component).map_or(&[], |(_, links)| links)
}

type Links = &'static [(&'static str, &'static [Link])];

const fn link(title: &'static str, url: &'static str) -> Link {
    Link { title, url }
}

const APPLE: Links = &[
    ("Button", &[link("Buttons", "https://developer.apple.com/design/human-interface-guidelines/buttons")]),
    ("Icon button", &[link("Buttons", "https://developer.apple.com/design/human-interface-guidelines/buttons")]),
    ("Toggle button", &[link("Toggles", "https://developer.apple.com/design/human-interface-guidelines/toggles")]),
    (
        "Control group",
        &[link(
            "Segmented controls",
            "https://developer.apple.com/design/human-interface-guidelines/segmented-controls",
        )],
    ),
    (
        "Menu button",
        &[link("Pull-down buttons", "https://developer.apple.com/design/human-interface-guidelines/pull-down-buttons")],
    ),
    (
        "Context menu",
        &[link("Context menus", "https://developer.apple.com/design/human-interface-guidelines/context-menus")],
    ),
    ("Menu bar", &[link("The menu bar", "https://developer.apple.com/design/human-interface-guidelines/the-menu-bar")]),
    (
        "Activity view",
        &[link("Activity views", "https://developer.apple.com/design/human-interface-guidelines/activity-views")],
    ),
    ("Switch", &[link("Toggles", "https://developer.apple.com/design/human-interface-guidelines/toggles")]),
    ("Checkbox", &[link("Toggles", "https://developer.apple.com/design/human-interface-guidelines/toggles")]),
    ("Radio group", &[link("Toggles", "https://developer.apple.com/design/human-interface-guidelines/toggles")]),
    (
        "Segmented",
        &[link(
            "Segmented controls",
            "https://developer.apple.com/design/human-interface-guidelines/segmented-controls",
        )],
    ),
    (
        "Select",
        &[link("Pop-up buttons", "https://developer.apple.com/design/human-interface-guidelines/pop-up-buttons")],
    ),
    ("Slider", &[link("Sliders", "https://developer.apple.com/design/human-interface-guidelines/sliders")]),
    ("Color well", &[link("Color wells", "https://developer.apple.com/design/human-interface-guidelines/color-wells")]),
    (
        "Rating indicator",
        &[link("Rating indicators", "https://developer.apple.com/design/human-interface-guidelines/rating-indicators")],
    ),
    ("Text field", &[link("Text fields", "https://developer.apple.com/design/human-interface-guidelines/text-fields")]),
    ("Text view", &[link("Text views", "https://developer.apple.com/design/human-interface-guidelines/text-views")]),
    (
        "Search field",
        &[link("Search fields", "https://developer.apple.com/design/human-interface-guidelines/search-fields")],
    ),
    (
        "Number field",
        &[
            link("Steppers", "https://developer.apple.com/design/human-interface-guidelines/steppers"),
            link("Text fields", "https://developer.apple.com/design/human-interface-guidelines/text-fields"),
        ],
    ),
    ("Stepper", &[link("Steppers", "https://developer.apple.com/design/human-interface-guidelines/steppers")]),
    ("Combo box", &[link("Combo boxes", "https://developer.apple.com/design/human-interface-guidelines/combo-boxes")]),
    (
        "Token field",
        &[link("Token fields", "https://developer.apple.com/design/human-interface-guidelines/token-fields")],
    ),
    ("Image well", &[link("Image wells", "https://developer.apple.com/design/human-interface-guidelines/image-wells")]),
    ("Calendar", &[link("Pickers", "https://developer.apple.com/design/human-interface-guidelines/pickers")]),
    ("Date picker", &[link("Pickers", "https://developer.apple.com/design/human-interface-guidelines/pickers")]),
    ("Time field", &[link("Pickers", "https://developer.apple.com/design/human-interface-guidelines/pickers")]),
    ("Time picker", &[link("Pickers", "https://developer.apple.com/design/human-interface-guidelines/pickers")]),
    (
        "Progress",
        &[link(
            "Progress indicators",
            "https://developer.apple.com/design/human-interface-guidelines/progress-indicators",
        )],
    ),
    (
        "Spinner",
        &[link(
            "Progress indicators",
            "https://developer.apple.com/design/human-interface-guidelines/progress-indicators",
        )],
    ),
    ("Gauge", &[link("Gauges", "https://developer.apple.com/design/human-interface-guidelines/gauges")]),
    ("Level indicator", &[link("Gauges", "https://developer.apple.com/design/human-interface-guidelines/gauges")]),
    ("Dialog", &[link("Alerts", "https://developer.apple.com/design/human-interface-guidelines/alerts")]),
    ("Alert", &[link("Alerts", "https://developer.apple.com/design/human-interface-guidelines/alerts")]),
    (
        "Action sheet",
        &[link("Action sheets", "https://developer.apple.com/design/human-interface-guidelines/action-sheets")],
    ),
    ("Sheet", &[link("Sheets", "https://developer.apple.com/design/human-interface-guidelines/sheets")]),
    ("Popover", &[link("Popovers", "https://developer.apple.com/design/human-interface-guidelines/popovers")]),
    ("Panel", &[link("Panels", "https://developer.apple.com/design/human-interface-guidelines/panels")]),
    (
        "Tooltip",
        &[link("Offering help", "https://developer.apple.com/design/human-interface-guidelines/offering-help")],
    ),
    (
        "Rows",
        &[link("Lists and tables", "https://developer.apple.com/design/human-interface-guidelines/lists-and-tables")],
    ),
    (
        "Table",
        &[link("Lists and tables", "https://developer.apple.com/design/human-interface-guidelines/lists-and-tables")],
    ),
    (
        "Outline",
        &[link("Outline views", "https://developer.apple.com/design/human-interface-guidelines/outline-views")],
    ),
    ("Collection", &[link("Collections", "https://developer.apple.com/design/human-interface-guidelines/collections")]),
    (
        "Column view",
        &[link("Column views", "https://developer.apple.com/design/human-interface-guidelines/column-views")],
    ),
    ("Chart", &[link("Charts", "https://developer.apple.com/design/human-interface-guidelines/charts")]),
    ("Image view", &[link("Image views", "https://developer.apple.com/design/human-interface-guidelines/image-views")]),
    ("Card", &[link("Boxes", "https://developer.apple.com/design/human-interface-guidelines/boxes")]),
    ("Group box", &[link("Boxes", "https://developer.apple.com/design/human-interface-guidelines/boxes")]),
    (
        "Disclosure",
        &[link(
            "Disclosure controls",
            "https://developer.apple.com/design/human-interface-guidelines/disclosure-controls",
        )],
    ),
    ("Label", &[link("Labels", "https://developer.apple.com/design/human-interface-guidelines/labels")]),
    ("Split view", &[link("Split views", "https://developer.apple.com/design/human-interface-guidelines/split-views")]),
    (
        "Scroll view",
        &[link("Scroll views", "https://developer.apple.com/design/human-interface-guidelines/scroll-views")],
    ),
    ("Liquid Glass", &[link("Materials", "https://developer.apple.com/design/human-interface-guidelines/materials")]),
    ("Navigation", &[link("Sidebars", "https://developer.apple.com/design/human-interface-guidelines/sidebars")]),
    ("Tabs", &[link("Tab views", "https://developer.apple.com/design/human-interface-guidelines/tab-views")]),
    ("Sidebar", &[link("Sidebars", "https://developer.apple.com/design/human-interface-guidelines/sidebars")]),
    ("Toolbar", &[link("Toolbars", "https://developer.apple.com/design/human-interface-guidelines/toolbars")]),
    ("Tab bar", &[link("Tab bars", "https://developer.apple.com/design/human-interface-guidelines/tab-bars")]),
    ("Tab view", &[link("Tab views", "https://developer.apple.com/design/human-interface-guidelines/tab-views")]),
    (
        "Path control",
        &[link("Path controls", "https://developer.apple.com/design/human-interface-guidelines/path-controls")],
    ),
    (
        "Page control",
        &[link("Page controls", "https://developer.apple.com/design/human-interface-guidelines/page-controls")],
    ),
];

const MATERIAL: Links = &[
    ("Button", &[link("Buttons", "https://m3.material.io/components/buttons")]),
    ("Icon button", &[link("Icon buttons", "https://m3.material.io/components/icon-buttons")]),
    ("Toggle button", &[link("Buttons", "https://m3.material.io/components/buttons")]),
    ("Button group", &[link("Button groups", "https://m3.material.io/components/button-groups")]),
    ("Split button", &[link("Split buttons", "https://m3.material.io/components/split-button")]),
    (
        "Floating action button",
        &[
            link("FABs", "https://m3.material.io/components/floating-action-button"),
            link("Extended FABs", "https://m3.material.io/components/extended-fab"),
        ],
    ),
    ("FAB menu", &[link("FAB menu", "https://m3.material.io/components/fab-menu")]),
    ("Menu button", &[link("Menus", "https://m3.material.io/components/menus")]),
    ("Context menu", &[link("Menus", "https://m3.material.io/components/menus")]),
    ("Menu bar", &[link("Menus", "https://m3.material.io/components/menus")]),
    ("Switch", &[link("Switch", "https://m3.material.io/components/switch")]),
    ("Checkbox", &[link("Checkbox", "https://m3.material.io/components/checkbox")]),
    ("Radio group", &[link("Radio button", "https://m3.material.io/components/radio-button")]),
    ("Segmented", &[link("Segmented buttons", "https://m3.material.io/components/segmented-buttons")]),
    ("Connected button group", &[link("Button groups", "https://m3.material.io/components/button-groups")]),
    (
        "Select",
        &[
            link("Menus", "https://m3.material.io/components/menus"),
            link("Text fields", "https://m3.material.io/components/text-fields"),
        ],
    ),
    ("Slider", &[link("Sliders", "https://m3.material.io/components/sliders")]),
    ("Chips", &[link("Chips", "https://m3.material.io/components/chips")]),
    ("Text field", &[link("Text fields", "https://m3.material.io/components/text-fields")]),
    ("Number field", &[link("Text fields", "https://m3.material.io/components/text-fields")]),
    (
        "Combo box",
        &[
            link("Menus", "https://m3.material.io/components/menus"),
            link("Text fields", "https://m3.material.io/components/text-fields"),
        ],
    ),
    (
        "Token field",
        &[
            link("Chips", "https://m3.material.io/components/chips"),
            link("Text fields", "https://m3.material.io/components/text-fields"),
        ],
    ),
    ("Search", &[link("Search", "https://m3.material.io/components/search")]),
    ("Calendar", &[link("Date pickers", "https://m3.material.io/components/date-pickers")]),
    ("Date picker", &[link("Date pickers", "https://m3.material.io/components/date-pickers")]),
    ("Time field", &[link("Time pickers", "https://m3.material.io/components/time-pickers")]),
    ("Time picker", &[link("Time pickers", "https://m3.material.io/components/time-pickers")]),
    ("Badge", &[link("Badges", "https://m3.material.io/components/badges")]),
    ("Progress", &[link("Progress indicators", "https://m3.material.io/components/progress-indicators")]),
    (
        "Spinner",
        &[
            link("Loading indicator", "https://m3.material.io/components/loading-indicator"),
            link("Progress indicators", "https://m3.material.io/components/progress-indicators"),
        ],
    ),
    ("Snackbar", &[link("Snackbar", "https://m3.material.io/components/snackbar")]),
    ("Dialog", &[link("Dialogs", "https://m3.material.io/components/dialogs")]),
    ("Tooltip", &[link("Tooltips", "https://m3.material.io/components/tooltips")]),
    (
        "Sheets",
        &[
            link("Bottom sheets", "https://m3.material.io/components/bottom-sheets"),
            link("Side sheets", "https://m3.material.io/components/side-sheets"),
        ],
    ),
    ("Rows", &[link("Lists", "https://m3.material.io/components/lists")]),
    ("Carousel", &[link("Carousel", "https://m3.material.io/components/carousel")]),
    ("Card", &[link("Cards", "https://m3.material.io/components/cards")]),
    ("Divider", &[link("Divider", "https://m3.material.io/components/divider")]),
    ("App bar", &[link("App bars", "https://m3.material.io/components/app-bars")]),
    ("Toolbar", &[link("Toolbars", "https://m3.material.io/components/toolbars")]),
    (
        "Navigation",
        &[
            link("Navigation bar", "https://m3.material.io/components/navigation-bar"),
            link("Navigation rail", "https://m3.material.io/components/navigation-rail"),
            link("Navigation drawer", "https://m3.material.io/components/navigation-drawer"),
        ],
    ),
    ("Tabs", &[link("Tabs", "https://m3.material.io/components/tabs")]),
];

const WINDOWS: Links = &[
    ("Button", &[link("Buttons", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/buttons")]),
    ("Icon button", &[link("Buttons", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/buttons")]),
    (
        "Menu button",
        &[
            link("Buttons", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/buttons"),
            link(
                "Menu flyout and context menu",
                "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/menus-and-context-menus",
            ),
        ],
    ),
    (
        "Drop-down button",
        &[link("Buttons", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/buttons")],
    ),
    ("Split button", &[link("Buttons", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/buttons")]),
    ("Toggle button", &[link("Buttons", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/buttons")]),
    ("Repeat button", &[link("Buttons", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/buttons")]),
    (
        "Hyperlink button",
        &[link("Hyperlinks", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/hyperlinks")],
    ),
    (
        "Command bar",
        &[link("Command bar", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/command-bar")],
    ),
    (
        "Command bar flyout",
        &[link(
            "Command bar flyout",
            "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/command-bar-flyout",
        )],
    ),
    (
        "Context menu",
        &[link(
            "Menu flyout and context menu",
            "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/menus-and-context-menus",
        )],
    ),
    ("Menu bar", &[link("Menus", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/menus")]),
    ("Switch", &[link("Toggle switch", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/toggles")]),
    ("Checkbox", &[link("Check box", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/checkbox")]),
    (
        "Radio group",
        &[link("Radio buttons", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/radio-button")],
    ),
    (
        "Segmented",
        &[link(
            "Segmented (Community Toolkit)",
            "https://learn.microsoft.com/en-us/dotnet/communitytoolkit/windows/segmented",
        )],
    ),
    ("Select", &[link("Combo box", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/combo-box")]),
    ("Slider", &[link("Slider", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/slider")]),
    (
        "Color picker",
        &[link("Color picker", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/color-picker")],
    ),
    (
        "Rating control",
        &[link("Rating control", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/rating")],
    ),
    ("Text field", &[link("Text box", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/text-box")]),
    (
        "Number field",
        &[link("Number box", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/number-box")],
    ),
    ("Combo box", &[link("Combo box", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/combo-box")]),
    (
        "Auto suggest box",
        &[link(
            "Auto-suggest box",
            "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/auto-suggest-box",
        )],
    ),
    (
        "Token field",
        &[link(
            "TokenizingTextBox (Community Toolkit)",
            "https://learn.microsoft.com/en-us/dotnet/communitytoolkit/windows/tokenizingtextbox",
        )],
    ),
    (
        "Password box",
        &[link("Password box", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/password-box")],
    ),
    (
        "Calendar",
        &[link("Calendar view", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/calendar-view")],
    ),
    (
        "Calendar date picker",
        &[link(
            "Calendar date picker",
            "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/calendar-date-picker",
        )],
    ),
    (
        "Date picker",
        &[link("Date picker", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/date-picker")],
    ),
    (
        "Time field",
        &[link("Time picker", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/time-picker")],
    ),
    (
        "Time picker",
        &[link("Time picker", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/time-picker")],
    ),
    ("Banner", &[link("Info bar", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/infobar")]),
    ("Badge", &[link("Info badge", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/info-badge")]),
    (
        "Info badge",
        &[link("Info badge", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/info-badge")],
    ),
    (
        "Progress",
        &[link(
            "Progress controls",
            "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/progress-controls",
        )],
    ),
    (
        "Spinner",
        &[link(
            "Progress controls",
            "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/progress-controls",
        )],
    ),
    (
        "Progress ring",
        &[link(
            "Progress controls",
            "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/progress-controls",
        )],
    ),
    (
        "Dialog",
        &[link(
            "Dialog controls",
            "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/dialogs-and-flyouts/dialogs",
        )],
    ),
    (
        "Flyout",
        &[link(
            "Flyouts",
            "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/dialogs-and-flyouts/flyouts",
        )],
    ),
    (
        "Teaching tip",
        &[link(
            "Teaching tip",
            "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/dialogs-and-flyouts/teaching-tip",
        )],
    ),
    ("Tooltip", &[link("Tooltips", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/tooltips")]),
    (
        "Rows",
        &[
            link(
                "List view and grid view",
                "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/listview-and-gridview",
            ),
            link(
                "SettingsCard (Community Toolkit)",
                "https://learn.microsoft.com/en-us/dotnet/communitytoolkit/windows/settingscontrols/settingscard",
            ),
        ],
    ),
    (
        "List view",
        &[link(
            "List view and grid view",
            "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/listview-and-gridview",
        )],
    ),
    (
        "Grid view",
        &[link(
            "List view and grid view",
            "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/listview-and-gridview",
        )],
    ),
    ("Tree view", &[link("Tree view", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/tree-view")]),
    (
        "Table view",
        &[link("Table view", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/table-view")],
    ),
    ("Flip view", &[link("Flip view", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/flipview")]),
    ("Swipe control", &[link("Swipe", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/swipe")]),
    (
        "Semantic zoom",
        &[link("Semantic zoom", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/semantic-zoom")],
    ),
    (
        "Person picture",
        &[link("Person picture", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/person-picture")],
    ),
    (
        "Split view",
        &[link("Split view", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/split-view")],
    ),
    (
        "Two pane view",
        &[link("Two-pane view", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/two-pane-view")],
    ),
    ("Acrylic", &[link("Acrylic material", "https://learn.microsoft.com/en-us/windows/apps/design/style/acrylic")]),
    (
        "Navigation",
        &[link("Navigation view", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/navigationview")],
    ),
    (
        "Navigation view",
        &[link("Navigation view", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/navigationview")],
    ),
    (
        "Breadcrumb bar",
        &[link("Breadcrumb bar", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/breadcrumbbar")],
    ),
    (
        "Selector bar",
        &[link("Selector bar", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/selector-bar")],
    ),
    ("Pivot", &[link("Pivot", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/pivot")]),
    (
        "Tabs",
        &[
            link("Pivot", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/pivot"),
            link("Selector bar", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/selector-bar"),
        ],
    ),
    ("Tab view", &[link("Tab view", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/tab-view")]),
    (
        "Pips pager",
        &[link("Pips pager", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/pipspager")],
    ),
    ("Title bar", &[link("Title bar", "https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/title-bar")]),
];

const SHADCN: Links = &[
    ("Button", &[link("Button", "https://ui.shadcn.com/docs/components/button")]),
    ("Icon button", &[link("Button", "https://ui.shadcn.com/docs/components/button")]),
    ("Button group", &[link("Button Group", "https://ui.shadcn.com/docs/components/button-group")]),
    ("Toggle", &[link("Toggle", "https://ui.shadcn.com/docs/components/toggle")]),
    ("Toggle group", &[link("Toggle Group", "https://ui.shadcn.com/docs/components/toggle-group")]),
    ("Menu button", &[link("Dropdown Menu", "https://ui.shadcn.com/docs/components/dropdown-menu")]),
    ("Context menu", &[link("Context Menu", "https://ui.shadcn.com/docs/components/context-menu")]),
    ("Menu bar", &[link("Menubar", "https://ui.shadcn.com/docs/components/menubar")]),
    ("Command", &[link("Command", "https://ui.shadcn.com/docs/components/command")]),
    ("Switch", &[link("Switch", "https://ui.shadcn.com/docs/components/switch")]),
    ("Checkbox", &[link("Checkbox", "https://ui.shadcn.com/docs/components/checkbox")]),
    ("Radio group", &[link("Radio Group", "https://ui.shadcn.com/docs/components/radio-group")]),
    ("Segmented", &[link("Toggle Group", "https://ui.shadcn.com/docs/components/toggle-group")]),
    ("Select", &[link("Select", "https://ui.shadcn.com/docs/components/select")]),
    ("Slider", &[link("Slider", "https://ui.shadcn.com/docs/components/slider")]),
    (
        "Text field",
        &[
            link("Input", "https://ui.shadcn.com/docs/components/input"),
            link("Textarea", "https://ui.shadcn.com/docs/components/textarea"),
            link("Field", "https://ui.shadcn.com/docs/components/field"),
        ],
    ),
    ("Input OTP", &[link("Input OTP", "https://ui.shadcn.com/docs/components/input-otp")]),
    ("Number field", &[link("Input", "https://ui.shadcn.com/docs/components/input")]),
    ("Combo box", &[link("Combobox", "https://ui.shadcn.com/docs/components/combobox")]),
    ("Token field", &[link("Combobox", "https://ui.shadcn.com/docs/components/combobox")]),
    ("Calendar", &[link("Calendar", "https://ui.shadcn.com/docs/components/calendar")]),
    ("Date picker", &[link("Date Picker", "https://ui.shadcn.com/docs/components/date-picker")]),
    ("Time field", &[link("Date Picker", "https://ui.shadcn.com/docs/components/date-picker")]),
    ("Time picker", &[link("Date Picker", "https://ui.shadcn.com/docs/components/date-picker")]),
    ("Banner", &[link("Alert", "https://ui.shadcn.com/docs/components/alert")]),
    ("Badge", &[link("Badge", "https://ui.shadcn.com/docs/components/badge")]),
    ("Progress", &[link("Progress", "https://ui.shadcn.com/docs/components/progress")]),
    ("Spinner", &[link("Spinner", "https://ui.shadcn.com/docs/components/spinner")]),
    ("Skeleton", &[link("Skeleton", "https://ui.shadcn.com/docs/components/skeleton")]),
    ("Sonner", &[link("Sonner", "https://ui.shadcn.com/docs/components/sonner")]),
    ("Empty", &[link("Empty", "https://ui.shadcn.com/docs/components/empty")]),
    ("Dialog", &[link("Dialog", "https://ui.shadcn.com/docs/components/dialog")]),
    ("Alert dialog", &[link("Alert Dialog", "https://ui.shadcn.com/docs/components/alert-dialog")]),
    ("Sheet", &[link("Sheet", "https://ui.shadcn.com/docs/components/sheet")]),
    ("Drawer", &[link("Drawer", "https://ui.shadcn.com/docs/components/drawer")]),
    ("Popover", &[link("Popover", "https://ui.shadcn.com/docs/components/popover")]),
    ("Hover card", &[link("Hover Card", "https://ui.shadcn.com/docs/components/hover-card")]),
    ("Tooltip", &[link("Tooltip", "https://ui.shadcn.com/docs/components/tooltip")]),
    ("Rows", &[link("Item", "https://ui.shadcn.com/docs/components/item")]),
    ("Table", &[link("Table", "https://ui.shadcn.com/docs/components/table")]),
    ("Avatar", &[link("Avatar", "https://ui.shadcn.com/docs/components/avatar")]),
    ("Kbd", &[link("Kbd", "https://ui.shadcn.com/docs/components/kbd")]),
    ("Card", &[link("Card", "https://ui.shadcn.com/docs/components/card")]),
    ("Accordion", &[link("Accordion", "https://ui.shadcn.com/docs/components/accordion")]),
    ("Separator", &[link("Separator", "https://ui.shadcn.com/docs/components/separator")]),
    ("Resizable", &[link("Resizable", "https://ui.shadcn.com/docs/components/resizable")]),
    ("Navigation", &[link("Sidebar", "https://ui.shadcn.com/docs/components/sidebar")]),
    ("Tabs", &[link("Tabs", "https://ui.shadcn.com/docs/components/tabs")]),
    ("Breadcrumb", &[link("Breadcrumb", "https://ui.shadcn.com/docs/components/breadcrumb")]),
    ("Pagination", &[link("Pagination", "https://ui.shadcn.com/docs/components/pagination")]),
];

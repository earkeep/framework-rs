# Material kit: components of Material Design 3

`earkeep-framework-material` against the [component list](https://m3.material.io/components), with the Expressive update. Stories are in `examples/kits/src/material/`, one canvas for each group below. Behaviour tests are in `crates/earkeep-framework-material/tests/`.

What was read: the component pages of [Material Components for Android](https://github.com/material-components/material-components-android/tree/master/docs/components) (Apache-2.0), their text where a question came up and their pictures beside screenshots of the stories. The token files of [Compose Material 3](https://github.com/androidx/androidx/tree/androidx-main/compose/material3) (`material3/tokens`, Apache-2.0) give the numbers. m3.material.io answers with a JavaScript shell and was not read; its links are given for reference. The component docs of material-web were not read.

The pictures of the Android docs are of its Views library. Where it differs from the Expressive guidance, or shows nothing, the kit follows the tokens.

## Actions

| Component | Status | Notes |
| --- | --- | --- |
| [Common buttons](https://m3.material.io/components/buttons), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/CommonButton.md) | Built: `Button`, `ElevatedButton`, `OutlinedButton` | `Kind::Primary` is filled, `Normal` tonal, `Plain` text, `Danger` a filled one in the error colour. Five sizes (`size`) and two shapes (`corners`); corners tighten on press on a bezier curve. A text button does not become round as others do on press. |
| [Toggle buttons](https://m3.material.io/components/buttons), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/ToggleButtonGroup.md) | Built: `ToggleButton` | Shape swaps when chosen. |
| [Icon buttons](https://m3.material.io/components/icon-buttons), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/IconButton.md) | Built: `IconButton`, `FilledIconButton`, `TonalIconButton`, `OutlinedIconButton` | Five sizes. No narrow or wide widths. |
| [Button groups](https://m3.material.io/components/button-groups), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/ButtonGroup.md) | Built: `ButtonGroup`, `ConnectedButtonGroup` | The connected group has a single choice only. In the standard group the neighbours do not give way to a pressed button: sizes do not animate. |
| [Segmented buttons](https://m3.material.io/components/segmented-buttons) | Built: `Segmented` | Single choice only. Material 3 Expressive has the connected button group in their place, but both are here. |
| [Split button](https://m3.material.io/components/split-button), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/SplitButton.md) | Built: `SplitButton` | While the menu is open the other half turns round and its chevron points up. The inner corners do not change on hover. |
| [Floating action button](https://m3.material.io/components/floating-action-button), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/FloatingActionButton.md) | Built: `Fab` | FAB, medium, large and the old small one; six colours. |
| [Extended FAB](https://m3.material.io/components/extended-fab), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/ExtendedFloatingActionButton.md) | Built: `Fab` with `extended` | Does not animate between extended and not: sizes do not animate. |
| [FAB menu](https://m3.material.io/components/fab-menu), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/FloatingActionButtonMenu.md) | Built: `FabMenu` | Opens above its button, or below when that has more room. Items come in together, not one after another. |

## Communication

| Component | Status | Notes |
| --- | --- | --- |
| [Badges](https://m3.material.io/components/badges), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/BadgeDrawable.md) | Built: `Dot`, `Badge`, `Badged` | Small and large. `Badged` puts one on the corner of an icon, and navigation items have `count`. `Badge` also has the tones that other kits have. |
| [Progress indicators](https://m3.material.io/components/progress-indicators), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/ProgressIndicator.md) | Built: `Progress`, `WavyProgress`, `CircularProgress`, `CircularWavyProgress` | Track gap and stop dot. The waves and arcs are drawn as dots; the timing of the unknown kind is close to Compose's, not the same. |
| [Loading indicator](https://m3.material.io/components/loading-indicator), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/LoadingIndicator.md) | Built: `Spinner`, `ContainedSpinner` | The seven shapes of Compose, from their vertices and roundings. The morph between two goes by distances from the middle, not by the curve matching of graphics-shapes. |
| [Snackbar](https://m3.material.io/components/snackbar), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/Snackbar.md) | Built: `Toaster` with `Toasts` | One at a time, with a queue. 4 seconds; one with an action stays. It is at the bottom middle; padding in `style` lifts it above a bar or a FAB. |
| [Tooltips](https://m3.material.io/components/tooltips) | Built: `Tooltip`, `RichTooltip` | The plain one shows on hover and on keyboard focus, not on long press: there is no such event. The rich one has a button of its own. |

## Containment

| Component | Status | Notes |
| --- | --- | --- |
| [Bottom sheets](https://m3.material.io/components/bottom-sheets), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/BottomSheet.md) | Built: `BottomSheet` | Modal and standard. The handle drags and is pressed; `half` adds the half-open height. The sheet does not follow a drag that starts in its content. |
| [Side sheets](https://m3.material.io/components/side-sheets), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/SideSheet.md) | Built: `SideSheet` | Modal and standard. |
| [Cards](https://m3.material.io/components/cards), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/Card.md) | Built: `Card`, `FilledCard`, `ElevatedCard` | Outlined, filled, elevated. A card is no button of its own. |
| [Carousel](https://m3.material.io/components/carousel), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/Carousel.md) | Built: `Carousel` | `layout`: multi-browse, hero, uncontained and full-screen. Drag, wheel, arrow keys and presses move it, one item at a time. No parallax, and widths do not morph between items: sizes do not animate. Full-screen goes sideways, not up and down. |
| [Dialogs](https://m3.material.io/components/dialogs), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/Dialog.md) | Built: `Dialog`, `FullScreenDialog` | Basic and full-screen. |
| [Divider](https://m3.material.io/components/divider), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/Divider.md) | Built: `Divider` |  |
| [Lists](https://m3.material.io/components/lists), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/List.md) | Built: `Rows`, `Row` | The segmented style of Expressive. No swipe or reorder, no selection in the list itself. Rows that can be clicked have the ripple. |

## Navigation

| Component | Status | Notes |
| --- | --- | --- |
| [App bars](https://m3.material.io/components/app-bars), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/TopAppBar.md), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/BottomAppBar.md) | Built: `AppBar`, `CollapsingAppBar`, `BottomAppBar` | Small, centred, medium and large flexible. `CollapsingAppBar` is small once its page has scrolled by wheel or touchpad; it changes at once, not with the distance, and does not see a scroll by keys or by the scrollbar, which report nothing. |
| [Toolbars](https://m3.material.io/components/toolbars), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/FloatingToolbar.md), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/DockedToolbar.md) | Built: `Toolbar` | Docked, floating, vertical, vibrant. `VibrantIconButton` is for the vibrant one. |
| [Navigation bar](https://m3.material.io/components/navigation-bar) | Built: `NavigationBar`, `HorizontalNavigationBar` | Vertical items, and horizontal ones for wide windows. Badges on items. |
| [Navigation rail](https://m3.material.io/components/navigation-rail), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/NavigationRail.md) | Built: `Navigation` | Collapsed. The expanded rail is `NavigationDrawer` with `standard`; it changes at once: sizes do not animate. |
| [Navigation drawer](https://m3.material.io/components/navigation-drawer), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/NavigationDrawer.md) | Built: `NavigationDrawer` with `NavigationList` | Modal and standard. No section headlines of its own. |
| [Tabs](https://m3.material.io/components/tabs), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/Tabs.md) | Built: `Tabs`, `SecondaryTabs` | Text, or icons over text (primary) and beside it (secondary), and `scrollable`. The indicator slides. A scrollable row moves by wheel, touchpad and keys and shows no scrollbar. |

## Selection

| Component | Status | Notes |
| --- | --- | --- |
| [Checkbox](https://m3.material.io/components/checkbox), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/Checkbox.md) | Built: `Checkbox` | Unchecked, checked and indeterminate. No error state: the shared props have none. |
| [Chips](https://m3.material.io/components/chips), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/Chip.md) | Built: `Chip`, `AssistChip`, `InputChip`, `SuggestionChip` | No drag, no chip with a menu. |
| [Date pickers](https://m3.material.io/components/date-pickers), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/DatePicker.md) | Built: `DatePicker`, `DateInput`, `DatePickerDialog`, `Calendar` | Docked, input, modal, range. The year is chosen from a list; the docked one has no list of months. The modal goes between the calendar and typing. Months turn with buttons, not by scrolling. Names and `mm/dd/yyyy` are English. |
| [Time pickers](https://m3.material.io/components/time-pickers), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/TimePicker.md) | Built: `TimePickerDialog`, `TimeField`, `TimePicker` | The dial and the typed input, 12 and 24 hours, and the modal goes between the two. `TimeField` is a field of its own; `TimePicker` is the columns of the shared part, which Material does not have. |
| [Menus](https://m3.material.io/components/menus), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/Menu.md) | Built: `MenuButton`, `VibrantMenuButton`, `Select`, `ContextMenu`, `MenuBar` | Expressive standard menu, and the vibrant one for `MenuButton`. `MenuItem::group` sets a group apart by a line, not by a gap. No submenus. Lines have the ripple. |
| [Radio button](https://m3.material.io/components/radio-button), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/RadioButton.md) | Built: `RadioGroup` |  |
| [Sliders](https://m3.material.io/components/sliders), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/Slider.md) | Built: `Slider`, `RangeSlider` | `Slider` has five sizes (`size`), `vertical`, `centered` and an inset `icon` from the medium size. `RangeSlider` is the extra small one only. Gaps, stops and the value label. |
| [Switch](https://m3.material.io/components/switch), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/Switch.md) | Built: `Switch` | `icons` puts a tick or a cross in the handle. |

## Text inputs

| Component | Status | Notes |
| --- | --- | --- |
| [Text fields](https://m3.material.io/components/text-fields), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/TextField.md) | Built: `TextField`, `OutlinedTextField` | Filled and outlined, with a password form, leading and trailing icons, prefix, suffix and character counter. The notch of the outlined label is painted with `surface`. |
| [Search](https://m3.material.io/components/search), [Android](https://github.com/material-components/material-components-android/blob/master/docs/components/Search.md) | Built: `SearchBar`, `SearchView` | Bar with a docked view, and the full-screen view. |

Also there, of the shared set of all kits and with no page in the list: `Banner`, `NumberField`, `ComboBox` and `TokenField`. The chevron of `ComboBox` and the buttons of `NumberField` are inside their outline.

## Styles

| Style | Status | Notes |
| --- | --- | --- |
| Colour roles | Built: `token`, `scheme` | `token::light` and `token::dark` are the baseline, and every role but the error ones takes its hue from `accent` at an HCT tone, so one brand colour carries through; each can be set by itself. The roles tested are within 5 of 255 of the baseline. `danger`, `danger-container` and the colours on them are the baseline's exact values, so they are set by themselves and do not follow one another. `scheme::light` and `scheme::dark` set all roles of a brand at once. |
| Typography | Built: `typography` | 15 styles and 15 emphasized. Roboto is named but not shipped; the system font is used without it. |
| Shape | Built: `radius-*` tokens | Corner morphing on press and choice. No shape library. |
| Elevation | Built: `elevation` | Five levels as shadows. No tonal elevation. |
| State layers | Built | Hover 8%, focus and press 10%, disabled 38%. |
| Ripple | Built | On buttons, icon buttons, groups, FABs, chips, checkboxes, radio buttons, tabs, navigation items, menu lines, list rows and calendar days. |
| Motion | Built: `motion` | Springs and their bezier curves. Transitions use the curves; sizes do not animate. |
| Icons | Not built | Material Symbols are not shipped; components take any picture. |
| Window size classes and adaptive layouts | Not built | Layout, not a component. |

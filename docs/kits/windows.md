# Windows kit: controls of Windows 11

`earkeep-framework-fluent` against the [control list](https://learn.microsoft.com/en-us/windows/apps/design/controls/). Stories are in `examples/kits/src/windows/` and, for the components that every kit has, in `examples/kits/src/catalog.rs`. Behaviour tests are in `examples/kits/tests/windows.rs` and `crates/earkeep-framework-fluent/tests/parts.rs`.

Numbers are from the `*_themeresources.xaml` files under `controls/dev` of [WinUI](https://github.com/microsoft/microsoft-ui-xaml) (MIT). The file is named after the control, such as `NavigationView/NavigationView_themeresources.xaml`. Files outside a folder of their own are in `CommonStyles`. Where WinUI has no resource for a size (the width of a swipe action, the colour spectrum, the box around a rating star, pips made wide enough to hit), it was chosen by eye. Not every size was checked against its file. Behaviour is from the design docs and from knowledge of WinUI.

Pictures of the stories were compared by eye with the pictures in the design docs (light theme), for most controls. Those show little of hover, press, focus and dark, which were only looked at on their own. The colours of both themes in `theme.rs` were checked against the `Light` and `Default` dictionaries of `Common_themeresources_any.xaml`. Nothing was compared with the WinUI Gallery running on Windows.

## Basic input

| Component | Status | Notes |
| --- | --- | --- |
| [Button](https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons) | Built: `Button`, `IconButton` | `Kind::Primary` is the accent style, `Plain` the subtle one. |
| Drop-down button | Built: `DropDownButton`, `MenuButton` | |
| Split button, toggle split button | Built: `SplitButton` (`checked` makes the toggle one) | |
| Toggle button | Built: `ToggleButton` | Told to a screen reader as a switch. |
| Repeat button | Built: `RepeatButton` | 500 ms, then about 30 a second. |
| [Hyperlinks](https://learn.microsoft.com/en-us/windows/apps/design/controls/hyperlinks) | Built: `HyperlinkButton` | No link inside a run of text. |
| [Check box](https://learn.microsoft.com/en-us/windows/apps/design/controls/checkbox) | Built: `Checkbox` | Three states with `indeterminate`. |
| [Combo box](https://learn.microsoft.com/en-us/windows/apps/design/controls/combo-box) | Built: `Select`, `ComboBox` (editable) | The list of `Select` opens over the box with the chosen item in place. The list of the editable one opens below. |
| [Radio buttons](https://learn.microsoft.com/en-us/windows/apps/design/controls/radio-button) | Built: `RadioGroup`, `RadioButtons` (with `columns`) | Columns fill one after the other. |
| [Rating control](https://learn.microsoft.com/en-us/windows/apps/design/controls/rating) | Built: `RatingControl` | Whole stars to choose. `average` shows what others gave, in halves or any part. It does not show beside a rating of your own. |
| [Slider](https://learn.microsoft.com/en-us/windows/apps/design/controls/slider) | Built: `Slider`, `TickSlider` | Horizontal, and `Slider` upright with `vertical`. The value shows over the thumb while it is dragged or keys move it. `size`, `centered` and `icon` of the shared props are not drawn: WinUI has one size and neither of the two. |
| [Toggle switch](https://learn.microsoft.com/en-us/windows/apps/design/controls/toggles) | Built: `Switch`, `ToggleSwitch` (with header and On/Off) | The knob can be dragged. |

## Collections

| Component | Status | Notes |
| --- | --- | --- |
| [List view](https://learn.microsoft.com/en-us/windows/apps/design/controls/listview-and-gridview) | Built: `ListView`, `Rows` with `Row` | None, single and multiple selection, ranges with Shift, groups, reorder by drag or Alt+Shift and arrows (`can_reorder`). A group heading does not stick at the top. |
| Grid view | Built: `GridView` | As list view. |
| [Items view](https://learn.microsoft.com/en-us/windows/apps/design/controls/itemsview) | Covered by `ListView` and `GridView` | Its layouts are those two; others are made with `repeat`. |
| [Items repeater](https://learn.microsoft.com/en-us/windows/apps/design/controls/items-repeater) | The framework's `repeat` | Not a control of its own. |
| [Flip view](https://learn.microsoft.com/en-us/windows/apps/design/controls/flipview) | Built: `FlipView` | Pages slide in. They cannot be dragged. |
| [Pips pager](https://learn.microsoft.com/en-us/windows/apps/design/controls/pipspager) | Built: `PipsPager` | |
| [Tree view](https://learn.microsoft.com/en-us/windows/apps/design/controls/tree-view) | Built: `TreeView` | The shared outline. No check boxes and no drag. |
| [Table view](https://learn.microsoft.com/en-us/windows/apps/design/controls/table-view) | Built: `TableView` | The shared outline: sorting and columns that change width. No editing. Experimental in WinUI. |
| [Swipe](https://learn.microsoft.com/en-us/windows/apps/design/controls/swipe) | Built: `SwipeControl` | Reveal and execute modes. Left and Right reveal from the keyboard. |
| [Pull-to-refresh](https://learn.microsoft.com/en-us/windows/apps/design/controls/pull-to-refresh) | Not built | It is a touch gesture, and there is no touch yet. |

## Dialogs and flyouts

| Component | Status | Notes |
| --- | --- | --- |
| [Content dialog](https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/dialogs) | Built: `Dialog` | |
| [Flyout](https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/flyouts) | Built: `Flyout` | Acrylic. |
| [Popup](https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/popup) | The framework's `<layer>` | Not a control of its own. |
| [Teaching tip](https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/teaching-tip) | Built: `TeachingTip` | No hero picture. Solid, not Acrylic. |

## Menus and toolbars

| Component | Status | Notes |
| --- | --- | --- |
| [Menu flyout, context menu](https://learn.microsoft.com/en-us/windows/apps/design/controls/menus-and-context-menus) | Built: `ContextMenu`, `MenuButton` | Submenus, check and radio items. No access keys in a menu. |
| [Menu bar](https://learn.microsoft.com/en-us/windows/apps/design/controls/menus) | Built: `MenuBar` | Drawn in the window. With `access_keys`, Alt and the first letter opens a menu. Alt alone does nothing and no letters are underlined: a view hears only the keys of what has the focus. Alt with a letter was not tried in a real window. |
| [Command bar](https://learn.microsoft.com/en-us/windows/apps/design/controls/command-bar) | Built: `CommandBar` | Commands that there is no room for move into the menu behind the three dots. The bar needs a width from outside. |
| [Command bar flyout](https://learn.microsoft.com/en-us/windows/apps/design/controls/command-bar-flyout) | Built: `CommandBarFlyout` | |

## Navigation

| Component | Status | Notes |
| --- | --- | --- |
| [Breadcrumb bar](https://learn.microsoft.com/en-us/windows/apps/design/controls/breadcrumbbar) | Built: `BreadcrumbBar` | The number of places on show is `max`, not measured from the room. |
| [Navigation view](https://learn.microsoft.com/en-us/windows/apps/design/controls/navigationview) | Built: `NavigationView`, `Navigation` | Left, compact, minimal, top and auto at 641 and 1008, one level of nested places (`nested`, `expanded`). The pane glides when its button opens or closes it. No headers or search box in the pane, and the top mode has no overflow. |
| [List/details](https://learn.microsoft.com/en-us/windows/apps/design/controls/list-details) | `TwoPaneView` with a `ListView` | A pattern, not a control. It does not stack on a narrow window by itself. |
| [Pivot](https://learn.microsoft.com/en-us/windows/apps/design/controls/pivot) | `Tabs` | Icons where `icons` has them, and `scrollable`. Windows 11 prefers `SelectorBar`. |
| [Selector bar](https://learn.microsoft.com/en-us/windows/apps/design/controls/selector-bar) | Built: `SelectorBar` | |
| [Tab view](https://learn.microsoft.com/en-us/windows/apps/design/controls/tab-view) | Built: `TabView` | Tabs are reordered by drag or Alt+Shift and arrows. They do not scroll, do not tear off and are not part of the title bar by themselves. |

## People and pickers

| Component | Status | Notes |
| --- | --- | --- |
| [Person picture](https://learn.microsoft.com/en-us/windows/apps/design/controls/person-picture) | Built: `PersonPicture` | No group picture. |
| [Color picker](https://learn.microsoft.com/en-us/windows/apps/design/controls/color-picker) | Built: `ColorPicker`, `ColorPickerButton` (in a flyout) | Square spectrum, brightness slider and hex. No alpha, ring shape or RGB boxes. |
| [Calendar date picker](https://learn.microsoft.com/en-us/windows/apps/design/controls/calendar-date-picker) | Built: `CalendarDatePicker` | The date is written as month/day/year, whatever the system says. |
| [Calendar view](https://learn.microsoft.com/en-us/windows/apps/design/controls/calendar-view) | Built: `Calendar` | The shared calendar. |
| [Date picker](https://learn.microsoft.com/en-us/windows/apps/design/controls/date-picker) | Built: `DatePicker` | English month names, month first. |
| [Time picker](https://learn.microsoft.com/en-us/windows/apps/design/controls/time-picker) | Built: `TimePicker`, `TimeField` | `TimeField` is typed, and is not a WinUI control. |

## Scrolling and layout

| Component | Status | Notes |
| --- | --- | --- |
| [Expander](https://learn.microsoft.com/en-us/windows/apps/design/controls/expander) | Built: `Expander` | Opens downwards only. |
| [Scrolling and panning](https://learn.microsoft.com/en-us/windows/apps/design/controls/scroll-controls) | The framework's `overflow` | The scroll bar is the framework's, the same in every kit. It does not grow under the pointer as WinUI's does. No zoom. |
| [Annotated scroll bar](https://learn.microsoft.com/en-us/windows/apps/design/controls/annotated-scrollbar) | Not built | An app cannot read or set how far something is scrolled. |
| [Semantic zoom](https://learn.microsoft.com/en-us/windows/apps/design/controls/semantic-zoom) | Built: `SemanticZoom` | No pinch and no zoom animation. |
| [Split view](https://learn.microsoft.com/en-us/windows/apps/design/controls/split-view) | Built: `SplitView` | Four display modes. |
| [Two-pane view](https://learn.microsoft.com/en-us/windows/apps/design/controls/two-pane-view) | Built: `TwoPaneView` | A divider to drag. It does not switch between wide and tall by itself. |

## Status and information

| Component | Status | Notes |
| --- | --- | --- |
| [Progress bar and ring](https://learn.microsoft.com/en-us/windows/apps/design/controls/progress-controls) | Built: `Progress`, `ProgressRing`, `Spinner` | No paused or error state. |
| [Tooltip](https://learn.microsoft.com/en-us/windows/apps/design/controls/tooltips) | Built: `Tooltip` | Pointer only, not keyboard focus. |
| [Info bar](https://learn.microsoft.com/en-us/windows/apps/design/controls/infobar) | Built: `Banner` | |
| [Info badge](https://learn.microsoft.com/en-us/windows/apps/design/controls/info-badge) | Built: `InfoBadge`, `Badge` | `Badge` is the pill with text that every kit has. |

## Text

| Component | Status | Notes |
| --- | --- | --- |
| [Auto-suggest box](https://learn.microsoft.com/en-us/windows/apps/design/controls/auto-suggest-box) | Built: `AutoSuggestBox` | `TokenField` is beside it, from the Community Toolkit's idea of a token box. |
| [Text block](https://learn.microsoft.com/en-us/windows/apps/design/controls/text-block) | `<text>` with `style::type_ramp` | |
| [Rich text block](https://learn.microsoft.com/en-us/windows/apps/design/controls/rich-text-block) | Not built | The framework has no formatted runs for a kit to use. |
| [Text box](https://learn.microsoft.com/en-us/windows/apps/design/controls/text-box) | Built: `TextField` | No clear button. |
| [Rich edit box](https://learn.microsoft.com/en-us/windows/apps/design/controls/rich-edit-box) | Not built | The framework edits plain text only. |
| [Password box](https://learn.microsoft.com/en-us/windows/apps/design/controls/password-box) | Built: `TextField` with `password` | The eye toggles; WinUI shows the text only while it is held. |
| [Number box](https://learn.microsoft.com/en-us/windows/apps/design/controls/number-box) | Built: `NumberField` | Sums are worked out. Spin buttons inside the box, or with `compact` in a flyout while it has the focus. |
| [Labels](https://learn.microsoft.com/en-us/windows/apps/design/controls/labels), [forms](https://learn.microsoft.com/en-us/windows/apps/design/controls/forms) | Patterns | Every field has its label. |

## Title bar, media and shapes

| Component | Status | Notes |
| --- | --- | --- |
| [Title bar](https://learn.microsoft.com/en-us/windows/apps/design/controls/title-bar) | Built: `TitleBar` | For a window `without_titlebar()`. The buttons of the window are the system's. |
| [Icons](https://learn.microsoft.com/en-us/windows/apps/design/controls/icons) | `<icon>` | The kit ships no icon set. Segoe Fluent Icons may not be copied. |
| [Animated icons](https://learn.microsoft.com/en-us/windows/apps/design/controls/animated-icon), [media playback](https://learn.microsoft.com/en-us/windows/apps/design/controls/media-playback), [inking](https://learn.microsoft.com/en-us/windows/apps/design/controls/ink-controls), chart | Not built | They need things the framework does not have, and chart and inking are experimental. |
| [Images](https://learn.microsoft.com/en-us/windows/apps/design/controls/images-imagebrushes), [shapes](https://learn.microsoft.com/en-us/windows/apps/design/controls/shapes) | The framework's | Not controls of a kit. |

## Materials and styles

| Style | Status | Notes |
| --- | --- | --- |
| Mica, Mica Alt | Tint only: `style::MICA`, `MICA_ALT` | Mica takes its colour from the wallpaper, which an app cannot see. This is the fallback colour of Windows. |
| Acrylic | `style::ACRYLIC`; flyouts, menus, tool tips and overlay panes | Tint and luminosity from `Materials/Acrylic/AcrylicBrush_themeresources.xaml` as one translucent colour, over a blur of 30 and saturation of 125%, without the noise. Opaque with reduced transparency. The story "Acrylic" shows it over colour. |
| Elevation, corner radius | `style::elevation`, tokens `radius` and `radius-panel` | 4 and 8. |
| Type ramp | `style::type_ramp` | Segoe UI Variable where the system has it. |
| Motion | `style::motion` | 83, 167 and 250 ms. Flyouts fade; they do not slide. |
| Focus visual | Tokens `focus-outer` and `focus-inner` | The two-colour rectangle. |
| High contrast | `high_contrast()`, `high_contrast_light()` | The first has the colours of Aquatic from the swatches of the contrast themes page, put where the `HighContrast` dictionary of `Common_themeresources_any.xaml` puts them. The second is modelled on Desert: the docs give no values for it. Neither follows the system by itself. |

## Shared props that this kit does not draw

The rustdoc of each says which kits do. `Button` and `IconButton` ignore `size` and `corners`, `Switch` ignores `icons`, and `Slider` ignores `size`, `centered` and `icon`: WinUI has no such variants.

## Gaps in the framework

`css!` has no transition of `width`, so `NavigationView` steps the width of its pane by itself. Keys reach only what has the focus and `shortcut` needs a key with its modifier, so Alt alone cannot show access keys.

## Screen readers

Some roles are those closest to the control. A toggle button is told as a switch, and a number box as a text box, not a spin button.

# Apple kit: components of the Human Interface Guidelines

`earkeep-framework-apple` against the [component list](https://developer.apple.com/design/human-interface-guidelines/components), for macOS 26 with Liquid Glass. Stories are in `examples/kits/src/apple/`, one canvas for each group below.

`Badge`, `Banner`, `Tooltip` and `Card` are of the shared set of all kits and have no page of their own in the list.

## Content

| Component | Status | Notes |
| --- | --- | --- |
| [Charts](https://developer.apple.com/design/human-interface-guidelines/charts) | Built: `Chart` with `Mark::Bar`, `Line`, `Area`, `Point` | One series. No legend, no hover or keyboard inspection of values; screen readers get a list of values. |
| [Image views](https://developer.apple.com/design/human-interface-guidelines/image-views) | Built: `ImageView` | No animated image sequences. |
| [Text views](https://developer.apple.com/design/human-interface-guidelines/text-views) | Built: `TextView` | Plain text only, no rich text. |
| [Web views](https://developer.apple.com/design/human-interface-guidelines/web-views) | Not built | The framework cannot embed web content. |

## Layout and organization

| Component | Status | Notes |
| --- | --- | --- |
| [Boxes](https://developer.apple.com/design/human-interface-guidelines/boxes) | Built: `GroupBox`, `Card` | Title above the box. |
| [Collections](https://developer.apple.com/design/human-interface-guidelines/collections) | Built: `Collection` | Grid only. Single selection, no drag to reorder, no custom layouts. |
| [Column views](https://developer.apple.com/design/human-interface-guidelines/column-views) | Built: `ColumnView` | No preview column, columns do not resize. |
| [Disclosure controls](https://developer.apple.com/design/human-interface-guidelines/disclosure-controls) | Built: `Disclosure`, `DisclosureButton` | Triangle and push disclosure button. |
| [Labels](https://developer.apple.com/design/human-interface-guidelines/labels) | Built: `Label` | Four prominence levels. Quaternary is deliberately faint. |
| [Lists and tables](https://developer.apple.com/design/human-interface-guidelines/lists-and-tables) | Built: `Table`, `Rows`, `Row` | Sortable, resizable columns, alternating rows, multiple selection. No inline editing, no column reorder, no drag of rows. |
| [Lockups](https://developer.apple.com/design/human-interface-guidelines/lockups) | Not built | tvOS. |
| [Outline views](https://developer.apple.com/design/human-interface-guidelines/outline-views) | Built: `Outline` | Same part as `Table`. No Option click to open a whole branch, no inline editing. |
| [Split views](https://developer.apple.com/design/human-interface-guidelines/split-views) | Built: `SplitView` | Two panes; nest for three. Thin divider. |
| [Tab views](https://developer.apple.com/design/human-interface-guidelines/tab-views) | Built: `TabView`, `Tabs` | Tabs on the top edge only. |

## Menus and actions

| Component | Status | Notes |
| --- | --- | --- |
| [Activity views](https://developer.apple.com/design/human-interface-guidelines/activity-views) | Built: `ActivityView` | The app lists the actions itself; the system share services are not reachable. |
| [Buttons](https://developer.apple.com/design/human-interface-guidelines/buttons) | Built: `Button`, `IconButton`, `HelpButton`, `SquareButton`, `ToggleButton`, `ControlGroup`, `size`, `glass` | Sizes are styles (`size::MINI` to `size::EXTRA_LARGE`), measured on macOS 26.7. No image button bevel style of its own. |
| [Context menus](https://developer.apple.com/design/human-interface-guidelines/context-menus) | Built: `ContextMenu` | Drawn in the window, not the system menu. |
| [Dock menus](https://developer.apple.com/design/human-interface-guidelines/dock-menus) | Not built | The system Dock, not inside an app window. |
| [Edit menus](https://developer.apple.com/design/human-interface-guidelines/edit-menus) | Covered by `ContextMenu` | On macOS the edit menu is the context menu and the Edit menu. |
| [Home screen quick actions](https://developer.apple.com/design/human-interface-guidelines/home-screen-quick-actions) | Not built | iOS home screen. |
| [Menus](https://developer.apple.com/design/human-interface-guidelines/menus) | Built: `MenuButton`, `ContextMenu`, `MenuBar`, `Entry` | Submenus, checks, radios, separators, shortcuts. |
| [Ornaments](https://developer.apple.com/design/human-interface-guidelines/ornaments) | Not built | visionOS. |
| [Pop-up buttons](https://developer.apple.com/design/human-interface-guidelines/pop-up-buttons) | Built: `Select` | The list opens with the chosen item over the button, as far as the window lets it. No press, drag and release in one move. |
| [Pull-down buttons](https://developer.apple.com/design/human-interface-guidelines/pull-down-buttons) | Built: `MenuButton` |  |
| [The menu bar](https://developer.apple.com/design/human-interface-guidelines/the-menu-bar) | Built: `MenuBar` | On a Mac the app should use the system menu bar (the app's `menu`); this one is for windows without it. |
| [Toolbars](https://developer.apple.com/design/human-interface-guidelines/toolbars) | Built: `Toolbar`, `ToolbarGroup`, `ToolbarSpacer`, `ToolbarButton` | No overflow menu and no customization by the user. |

## Navigation and search

| Component | Status | Notes |
| --- | --- | --- |
| [Path controls](https://developer.apple.com/design/human-interface-guidelines/path-controls) | Built: `PathControl` | Standard style only, no pop up style. |
| [Search fields](https://developer.apple.com/design/human-interface-guidelines/search-fields) | Built: `SearchField` with scopes | No recent searches or suggestions (use `ComboBox` or `TokenField`). |
| [Sidebars](https://developer.apple.com/design/human-interface-guidelines/sidebars) | Built: `Sidebar`, `Navigation` | Floating glass pane, sections that close, counts. One level of sections. |
| [Tab bars](https://developer.apple.com/design/human-interface-guidelines/tab-bars) | Built: `TabBar` | Glass capsule with badges. No minimizing on scroll, no search tab. |
| [Token fields](https://developer.apple.com/design/human-interface-guidelines/token-fields) | Built: `TokenField` | No token menus. |

## Presentation

| Component | Status | Notes |
| --- | --- | --- |
| [Action sheets](https://developer.apple.com/design/human-interface-guidelines/action-sheets) | Built: `ActionSheet` | As a popover from what started it, as `confirmationDialog` does. |
| [Alerts](https://developer.apple.com/design/human-interface-guidelines/alerts) | Built: `Alert`, `Dialog` | Icon, suppression checkbox, accessory content. Put a `HelpButton` in the content if needed. |
| [Page controls](https://developer.apple.com/design/human-interface-guidelines/page-controls) | Built: `PageControl` | Dots only, no custom symbols. |
| [Panels](https://developer.apple.com/design/human-interface-guidelines/panels) | Built: `Panel`, also HUD | Floats inside the window, not a separate window. |
| [Popovers](https://developer.apple.com/design/human-interface-guidelines/popovers) | Built: `Popover` | Cannot be detached into a panel. Stays inside the window. |
| [Scroll views](https://developer.apple.com/design/human-interface-guidelines/scroll-views) | Built: `ScrollView` | The edge effect is a fade at the top and bottom, not the system's progressive blur. |
| [Sheets](https://developer.apple.com/design/human-interface-guidelines/sheets) | Built: `Sheet` | Centred card that dims the window. No detents (iOS). |
| [Windows](https://developer.apple.com/design/human-interface-guidelines/windows) | Not built | The system window. The kit has `Toolbar` for its top. |

## Selection and input

| Component | Status | Notes |
| --- | --- | --- |
| [Color wells](https://developer.apple.com/design/human-interface-guidelines/color-wells) | Built: `ColorWell` | Popover of swatches. The system colour panel is not reachable. |
| [Combo boxes](https://developer.apple.com/design/human-interface-guidelines/combo-boxes) | Built: `ComboBox` |  |
| [Digit entry views](https://developer.apple.com/design/human-interface-guidelines/digit-entry-views) | Not built | tvOS only. |
| [Image wells](https://developer.apple.com/design/human-interface-guidelines/image-wells) | Built in part: `ImageWell` | Shows and clears a picture. Dragging and pasting images is not supported by the framework. |
| [Pickers](https://developer.apple.com/design/human-interface-guidelines/pickers) | Built: `DatePicker`, `Calendar`, `TimeField`, `TimePicker`, `Select` | No textual date field with typed segments, no date range in `DatePicker`. `Calendar` is 224 pt wide, the system's graphical picker measures 139 by 148: the smaller days are too small to hit. |
| [Segmented controls](https://developer.apple.com/design/human-interface-guidelines/segmented-controls) | Built: `Segmented`, `SegmentedMany`, `ControlGroup` | Single, multiple and momentary. A pill of the accent slides to the chosen segment and turns to glass while held. Segments are equally wide. |
| [Sliders](https://developer.apple.com/design/human-interface-guidelines/sliders) | Built: `Slider`, `TickSlider`, `VerticalSlider`, `CircularSlider` | The knob grows into glass while held and springs back. No icons at the ends. |
| [Steppers](https://developer.apple.com/design/human-interface-guidelines/steppers) | Built: `Stepper`, `NumberField` | Two arrows one above the other, one focus stop with arrow keys. Shift steps by ten. |
| [Text fields](https://developer.apple.com/design/human-interface-guidelines/text-fields) | Built: `TextField` | `password` for a secure field, with a button that shows the text. |
| [Toggles](https://developer.apple.com/design/human-interface-guidelines/toggles) | Built: `Switch`, `MiniSwitch`, `Checkbox`, `RadioGroup`, `ToggleButton` | `Checkbox` has a mixed state. |
| [Virtual keyboards](https://developer.apple.com/design/human-interface-guidelines/virtual-keyboards) | Not built | Part of the system. |

## Status

| Component | Status | Notes |
| --- | --- | --- |
| [Activity rings](https://developer.apple.com/design/human-interface-guidelines/activity-rings) | Not built | iPhone and Watch, reserved for the Move, Exercise and Stand rings. |
| [Gauges](https://developer.apple.com/design/human-interface-guidelines/gauges) | Built: `Gauge`, `LevelIndicator` | Ring gauge; continuous, discrete and relevance levels. |
| [Progress indicators](https://developer.apple.com/design/human-interface-guidelines/progress-indicators) | Built: `Progress`, `CircularProgress`, `Spinner` |  |
| [Rating indicators](https://developer.apple.com/design/human-interface-guidelines/rating-indicators) | Built: `RatingIndicator` | Whole stars. |

## System experiences

| Component | Status | Notes |
| --- | --- | --- |
| [App Shortcuts](https://developer.apple.com/design/human-interface-guidelines/app-shortcuts) | Not built | Drawn by the system outside the app window. |
| [Complications](https://developer.apple.com/design/human-interface-guidelines/complications) | Not built | Drawn by the system outside the app window. |
| [Controls](https://developer.apple.com/design/human-interface-guidelines/controls) | Not built | Drawn by the system outside the app window. |
| [Live Activities](https://developer.apple.com/design/human-interface-guidelines/live-activities) | Not built | Drawn by the system outside the app window. |
| [Notifications](https://developer.apple.com/design/human-interface-guidelines/notifications) | Not built | Drawn by the system outside the app window. |
| [Snippets](https://developer.apple.com/design/human-interface-guidelines/snippets) | Not built | Drawn by the system outside the app window. |
| [Status bars](https://developer.apple.com/design/human-interface-guidelines/status-bars) | Not built | Drawn by the system outside the app window. |
| [Top Shelf](https://developer.apple.com/design/human-interface-guidelines/top-shelf) | Not built | Drawn by the system outside the app window. |
| [Watch faces](https://developer.apple.com/design/human-interface-guidelines/watch-faces) | Not built | Drawn by the system outside the app window. |
| [Widgets](https://developer.apple.com/design/human-interface-guidelines/widgets) | Not built | Drawn by the system outside the app window. |

## Liquid Glass

Glass is on controls and navigation only, never on content: toolbar groups, the sidebar, the tab bar, search fields, menus, popovers, sheets, alerts, panels, tooltips, and the knobs of switches and sliders and the chosen segment while held. `glass` has the styles for views of your own (`REGULAR`, `THICK`, `CLEAR`, `BUTTON`, `TINTED`, `PROMINENT`, `CONTAINER`). The canvas `Apple/Liquid Glass` shows them over pictures and lists.

Where it differs from the system:

| What | Why |
| --- | --- |
| Shows only what the window drew before it, not the desktop | The renderer has no access to what is behind the window. |
| Shapes do not merge or morph into one another | `glass:` draws each element's own rounded box. There is no container that joins several. |
| No tint that adapts to what is behind | A style cannot read the backdrop, so `check_all_stories` cannot judge the contrast of text on glass either. |
| Menus, popovers, sheets and alerts come with motion and go at once | An element is removed as soon as its `open` is false. Leaving motion would keep a modal layer alive for its time, in shared parts that every kit uses. |

Reduce transparency: the framework makes glass solid when the system asks for it, and `reduce_transparency` does it for a theme. Increase contrast is not read from the system; pass the theme through `increase_contrast`. Both are tested over all stories.

## Sizes and colours

Apple publishes few numbers for macOS. The rest was measured with AppKit on macOS 26.7.3 (controls made without a window, their `intrinsicContentSize`, drawn into bitmaps, `NSColor` in light and dark).

| What | Value | Source |
| --- | --- | --- |
| Control heights, mini to extra large | 16, 20, 24, 28, 36 | measured on macOS 26.7 |
| Control text | 9, 11, 13, 13, 13 pt | measured on macOS 26.7 |
| Corners of controls | 4, 5, 6, then capsules | measured on macOS 26.7, from drawn pixels, to about a point |
| Switch | 54 by 24 with a 32 by 20 knob, mini 36 by 16 | measured on macOS 26.7 |
| Slider | 6 pt track, 20 by 16 knob | measured on macOS 26.7 |
| Stepper | 20 by 26 | measured on macOS 26.7 |
| Control fill | 8% of black or white | measured on macOS 26.7 |
| Selected row, without focus | `#0064e1` and `#0059d1`, `#dcdcdc` and `#464646` | measured on macOS 26.7 |
| Table row and header, outline indent | 24, 28, 13 | measured on macOS 26.7 |
| Spinner | 32 | measured on macOS 26.7 |
| Alert | 260 wide, 64 pt icon, left aligned, 13 pt, large buttons | measured on macOS 26.7 |
| Box title | 11 pt | measured on macOS 26.7 |
| Body text 13 pt, large title 26 pt, split divider 1 pt | | documented, and the same when measured |
| System colours | | documented, and the same when measured |
| Glass blur, refraction, tint and rim, shadows, spacing | | estimated |
| Corners of panes (menus, popovers, sheets, sidebar), toolbar item, tab bar, tab view | | estimated, could not be measured without a window |

Secondary text is darker than the system's 50% label so that it passes the contrast check. All that an app may want to change is a token.

Icons are Lucide's (ISC). No SF Symbols and no SF Pro.

## Shared props Apple's kit does not draw

- `ToggleProps.icons`: the switch of macOS has a plain knob.
- `ChoiceProps.icons` on `Tabs`: the tabs of macOS are text. `Segmented` draws them.
- `ChoiceProps.scrollable`: the tabs of macOS do not scroll.

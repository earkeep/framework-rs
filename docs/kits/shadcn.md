# shadcn kit: components of shadcn/ui

`earkeep-framework-shadcn` against the [component list](https://ui.shadcn.com/docs/components). Stories are in `examples/kits/src/shadcn/` and, for the components that every kit has, in `examples/kits/src/catalog.rs`. `cargo run -p kits` shows them with explanations and code.

Values are those of the `new-york-v4` style of [shadcn/ui](https://github.com/shadcn-ui/ui) (MIT), with the neutral base colour. Its classes of Tailwind were written out as `css!`, and its CSS variables became the tokens in `theme.rs`. It is an implementation for this framework, with no code of React or Radix.

## Actions

| Component | Status | Notes |
| --- | --- | --- |
| Button | Built: `Button`, `IconButton`, `SecondaryButton`, `LinkButton` | `Kind::Primary` is the default variant, `Normal` outline, `Plain` ghost and `Danger` destructive. `size` has xs, sm, default and lg. |
| Button Group | Built: `ButtonGroup` | Outlined buttons from a list. No fields or menus in it. |
| Toggle | Built: `Toggle` | Told to a screen reader as a switch. |
| Toggle Group | Built: `ToggleGroup` (any number on), `Segmented` (one on) | |
| Dropdown Menu | Built: `MenuButton` | For submenus, check and radio items use `MenuBar` or `ContextMenu`. |
| Context Menu | Built: `ContextMenu` | |
| Menubar | Built: `MenuBar` | |
| Command | Built: `Command`, `CommandDialog` | Filters by the words that are typed. It does not rank by how well something fits. |

## Input

| Component | Status | Notes |
| --- | --- | --- |
| Input, Label, Field, Input Group | Built: `TextField` | The label, hint, error and what stands inside the field are its props. |
| Textarea | Built: `TextField` with `multiline` | |
| Input OTP | Built: `InputOtp` | Digits and letters both. |
| Select, Native Select | Built: `Select` | No groups in the list. |
| Combobox | Built: `ComboBox`, `TokenField` for several | |
| Checkbox | Built: `Checkbox` | |
| Radio Group | Built: `RadioGroup` | |
| Switch | Built: `Switch` | |
| Slider | Built: `Slider` | One thumb. |
| Calendar | Built: `Calendar` | |
| Date Picker | Built: `DatePicker` | English month names. |
| Form | A pattern | Every field has its own `error`. There is no library for validation. |
| (not in shadcn/ui) | `NumberField`, `TimeField`, `TimePicker` | Every kit has them. Here they are drawn like an input. |

## Overlays

| Component | Status | Notes |
| --- | --- | --- |
| Dialog | Built: `Dialog` | |
| Alert Dialog | Built: `AlertDialog` | Escape and a press beside it are a no, where Radix ignores the press. |
| Sheet | Built: `Sheet` | From any side. |
| Drawer | Built: `Drawer` | From below. It cannot be dragged. |
| Popover | Built: `Popover` | |
| Hover Card | Built: `HoverCard` | |
| Tooltip | Built: `Tooltip` | |
| Sonner, Toast | Built: `Toaster` with `Toasts` | |

## Navigation and layout

| Component | Status | Notes |
| --- | --- | --- |
| Tabs | Built: `Tabs`, `LineTabs` | |
| Sidebar | Built: `Navigation` | Places with an icon and a count. It does not fold up to icons and has no groups. |
| Breadcrumb | Built: `Breadcrumb` | |
| Pagination | Built: `Pagination` | |
| Navigation Menu | Not built | It is for the header of a website. `MenuBar` and `Popover` are closest. |
| Accordion, Collapsible | Built: `Accordion` | With one item it is a Collapsible. |
| Resizable | Built: `Resizable` | Two panes. Put one in another for more. |
| Scroll Area | The framework's `overflow` | The scroll bar is the framework's, the same in every kit. |
| Separator | Built: `Separator` | |
| Aspect Ratio | The framework's styles | Not a component of its own. |
| Carousel | Not built | |
| Direction | Not built | |

## Display and feedback

| Component | Status | Notes |
| --- | --- | --- |
| Card | Built: `Card`, `CardHeader` | |
| Item | Built: `Rows` with `Row` | |
| Table, Data Table | Built: `Table` | Sorting, selection and columns that change width. No filter and no pages: use `TextField` and `Pagination` with it. |
| Avatar | Built: `Avatar`, `AvatarGroup` | Initials where there is no picture. |
| Badge | Built: `Badge`, `OutlineBadge` | |
| Alert | Built: `Banner` | |
| Progress | Built: `Progress` | |
| Spinner | Built: `Spinner` | |
| Skeleton | Built: `Skeleton` | |
| Kbd | Built: `Kbd` | |
| Empty | Built: `Empty` | |
| Chart | Not built | |
| Typography | `<text>` with your own styles | |

## Where it differs

- shadcn/ui has no colours for success and warning. Those of `Tone::Success` and `Tone::Warning` are the green and amber of Tailwind.
- shadcn/ui is copied into an app and changed there. Here the components stay in the crate: change its tokens, or give one component a `style`.

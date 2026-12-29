# earkeep-framework

A GUI framework for Rust: views, ViewModels and services that the compiler checks, values that update only what read them, CSS without the cascade, drawn on the GPU.

![Three UI kits, light and dark: Apple, Material and Windows](docs/kits.png)

```rust
use earkeep_framework::prelude::*;

#[derive(Default)]
struct Counter {
    count: Value<u32>,
}

#[view]
impl View for Counter {
    fn render(self: Rc<Self>) -> Template {
        template! {
            <box style={ROW}>
                <text>{self.count.get()} " clicks"</text>
                <button on:click={|_| self.count.update(|n| *n += 1)}>"Click"</button>
            </box>
        }
    }
}
const ROW: Style = css! { display: flex; gap: 8px; padding: 16px; };

fn main() {
    App::new(()).window(Window::titled("Counter")).run::<Counter>();
}
```

- **CSS you know, on the element it is for.** Flexbox, grid, gradients, shadows, transitions, keyframes, media queries, checked when the crate compiles. No selectors, so no style from elsewhere.
- **Small updates.** `render` runs once; afterwards only the holes that read a changed value do.
- **Missing pieces do not compile.** A service nobody provides, a required prop, a button without a name for screen readers: each is an error with the place to fix.
- **Styles follow while the app runs**, without a new build.
- **Stories are tests.** Each is a frame in the gallery and is checked for contrast, size and names. Tests of behaviour need no window and do not wait for time.

It is young: version 0.1, tried on macOS, in the emulator of Android and in the simulator of iOS only. See [what is missing](#not-there-yet).

## Use it

It is not on crates.io yet:

```toml
[dependencies]
earkeep-framework = { git = "https://github.com/earkeep/framework-rs" }
```

The website is [framework.earkeep.com/rust](https://framework.earkeep.com/rust/). There is a [TypeScript framework](https://github.com/earkeep/framework) with the same ideas for the web.

## Try it

```sh
cargo run -p kits                  # every component of the UI kits: states, variants and code
cargo run -p kits --bin kits-gallery  # the stories of that app; switch kits with k
cargo run -p todos                 # a small app: start reading at examples/todos/src/app.rs
cargo run -p todos --bin todos-gallery   # its stories
cargo run -p markdown              # a markdown editor with suggestions
scripts/android.sh run -p todos    # the same todos on a phone, see docs/android.md
scripts/ios.sh run -p todos        # and on an iPhone in the simulator, see docs/ios.md
cargo run -p tray                  # a timer in the tray, with a hotkey and the menus of macOS
cargo run -p browser               # pages of the web in an app
cargo run --release -p disks       # what fills this computer's disk
```

The todos are saved to `~/.earkeep-todos.json`; set `TODOS_FILE` for another file. The other apps have a README of their own: [markdown](examples/markdown), [disks](examples/disks).

## Learn it

The guide is part of the crate's documentation (`cargo doc --open -p earkeep-framework`, module `guide`), and its examples are compiled as tests:
[getting started](crates/earkeep-framework/guide/start.md), [views](crates/earkeep-framework/guide/views.md), [ViewModels and services](crates/earkeep-framework/guide/services.md), [styling and tokens](crates/earkeep-framework/guide/styling.md), [the tray, shortcuts and menus of the system](crates/earkeep-framework/guide/desktop.md), [stories and tests](crates/earkeep-framework/guide/testing.md). There is a page on [the gallery](docs/gallery.md), and the reasons behind the design are in `design/index.html`.

## For agents

[`earkeep-framework-mcp`](crates/earkeep-framework-mcp) lets a coding agent read the page of a running debug build, click, type, take screenshots and record videos, over MCP, and sends it the comments you leave in the gallery. Nothing has to be added to the app, and it can be started in any way.

## UI kits

| Crate | Follows | Of its own |
| --- | --- | --- |
| `earkeep-framework-apple` | macOS 26, with Liquid Glass | Sidebar, Toolbar, TabBar, Alert, ActionSheet, Panel, Stepper, ColumnView, Gauge, Chart |
| `earkeep-framework-material` | Material Design 3, with its expressive shapes | FABs and their menu, chips, app bars, navigation rail and drawer, sheets, carousel, snackbar, loading indicator |
| `earkeep-framework-fluent` | Windows 11, with Acrylic | NavigationView, TabView, CommandBar, ListView, ColorPicker, TeachingTip, InfoBadge, PersonPicture, Expander |
| `earkeep-framework-shadcn` | shadcn/ui, for an app that looks the same everywhere | Command, Sheet, Drawer, AlertDialog, HoverCard, Accordion, InputOtp, ToggleGroup, Breadcrumb, Pagination, Avatar, Empty |

All four have Button, IconButton, Switch, Checkbox, RadioGroup, Segmented, Tabs, Navigation, Slider, TextField, Select, MenuButton, Progress, Spinner, Card, Rows, Row, Dialog, Badge, Banner, Tooltip, NumberField, TimeField, TimePicker, ComboBox, TokenField, MenuBar, ContextMenu and Calendar, with the same names, props and keyboard. Changing kits is changing one `use`. What each kit has, what it leaves out and why, next to the documentation of what it follows: [Apple](docs/kits/apple.md), [Material](docs/kits/material.md), [Windows](docs/kits/windows.md), [shadcn/ui](docs/kits/shadcn.md).

They are styled by tokens alone. To make one yours, change tokens and leave the components be:

```rust
tokens! {
    pub brand: earkeep_framework_material::token {
        accent: color = light_dark("#0f766e", "#5eead4"),
        on-accent: color = light_dark("#ffffff", "#042f2e"),
        radius: length = 6px,
    }
}
App::new(()).themes(brand::light, brand::dark).tokens(brand::find).run::<Page>();
```

What is derived from the accent, such as the colour under the pointer, follows. A theme can also change while the app runs: `cargo run -p kits` does.

`earkeep-framework-native` has the same components and takes the look of the platform it runs on: Apple on macOS and iOS, Windows on Windows, Material elsewhere. The example apps use it; `EARKEEP_KIT=material cargo run -p todos` shows another look. The shadcn kit is not the look of a platform, so it is not among them: use its crate itself. See [the guide](crates/earkeep-framework/guide/styling.md#the-look-of-the-platform).

The kits imitate looks. They contain no fonts, icons or code of the companies, and no code of shadcn/ui, whose values one of them uses, and use the system's font. Glass and Acrylic blur what is under them in the window, not the desktop behind it, and Mica is its plain colour. They are not made or endorsed by Apple, Google, Microsoft or shadcn.

## Pictures, icons and drawings

SVG and PNG go into the same elements. SVG is drawn anew for each size, so it is sharp at any zoom, and `currentColor` in it is the `color` of the element. Nothing cascades, so an icon in a button needs a colour of its own.

```rust
let logo = svg!(include_str!("logo.svg"));       // Read once.
let photo = Picture::from_bytes(&bytes).ok();    // SVG or PNG, whichever it is.
template! {
    <icon src={logo} style={css! { width: 20px; height: 20px; color: $accent; }} />
    <image src={photo} label="A photo" style={css! { object-fit: cover; }} />
    <icon path="M5 12h14" stroke={2.0} />        // One path, without a file.
}
```

`<canvas draw={Draw::new(|p| ..)} />` draws shapes of its own; the dots of the gallery are one. An element that is scaled over and over gets `will-change: transform`: its text is then drawn from fewer sizes until it rests. SVG is drawn with at most 1024 pixels a side and stretched beyond that, and neither scripts, animations nor files that it links to are used.

## Speed

![Time per frame of six Rust GUI frameworks](benchmarks/chart.svg)

The same two pages, drawn by six frameworks on an Apple M4. This one is just ahead of gpui and egui when one label changes, second when everything does or the window is resized, and fourth of six at scrolling a long list, because all rows exist. egui shows its first picture in about a quarter of the time. [`benchmarks`](benchmarks) has the numbers, the method, and what they do not tell.

## Crates

Apps depend on `earkeep-framework`, and on a kit or `earkeep-framework-gallery` if they want one. The rest is what these are made of, lowest first.

| Crate | Holds |
| --- | --- |
| `earkeep-framework-reactive` | `Value`, `List`, `Dict`, `computed`, `effect` |
| `earkeep-framework-lifecycle` | `Life`, tasks, timers, a clock that tests can move, `Op` |
| `earkeep-framework-container` | Services, containers, props, `Factory`, `Lazy` |
| `earkeep-framework-style` | The CSS parser, typed styles, tokens, themes |
| `earkeep-framework-scene` | What is to be drawn: shapes, glyphs, images |
| `earkeep-framework-text` | Fonts, line breaking, the text editor, glyph bitmaps |
| `earkeep-framework-tree` | Elements: style, layout, events, focus, scrolling, semantics |
| `earkeep-framework-view` | Templates, `View`, `repeat`, props in live use |
| `earkeep-framework-macros` | `template!`, `css!`, `tokens!`, `container!`, `#[view]`, `#[service]`, `#[view_model]` |
| `earkeep-framework-render` | A scene to a window or a PNG, with wgpu |
| `earkeep-framework-stories` | Stories and stubs |
| `earkeep-framework-testing` | Mounts views with no window, finds, clicks, types, snapshots, checks stories |
| `earkeep-framework-shell` | The window, tray, hotkeys, menus of macOS, keyboard, touch, clipboard, screen readers, live styles, and the start on Android and iOS |
| `earkeep-framework` | All of it under one name, with a prelude |
| `earkeep-framework-gallery` | Shows every story of an app |
| `earkeep-framework-kit` | What UI kits share: props, keyboard, structure |
| `earkeep-framework-apple`, `earkeep-framework-material`, `earkeep-framework-fluent`, `earkeep-framework-shadcn` | The kits |
| `earkeep-framework-native` | The kit of the platform, chosen while the app runs |

## Good to know

- Rust's own lexer refuses a few CSS values, such as `1.5em` and `#0ea5e9`. Quote them: `font-size: "1.5em"`.
- `UPDATE_SNAPSHOTS=1 cargo test` writes snapshots anew.

## Not there yet

- [iOS](docs/ios.md) runs in the simulator; nobody has tried an iPhone. On [Android](docs/android.md) screen readers do not see the page yet. Linux was tried in a virtual machine only. Windows is supported by the libraries underneath, but nobody has tried it.
- `<webview>` on Windows compiles, but nobody has seen it run. Downloads, file pickers and `alert()` of a page do nothing, except on Windows, where WebView2 has its own. On Linux a page has no context menu, and input methods, as for Chinese, do not reach it.
- On Windows, the layouts that appear over the maximise button, in windows without a title bar.
- Native context menus, selecting text outside inputs, lists that make only the rows in sight, rows that glide to their new place when a list is sorted.
- `calc()`, `rem`, dashed borders, filters other than `blur()`, `saturate()` and `brightness()` behind an element. Opacity is applied to each element and not to the group.
- Live editing of markup and code in an app; there only `css!` blocks without `{…}` holes are live. The gallery builds itself again and reopens, except on Windows.
- The `cargo earkeep` command and the CSS conformance suite from the design.

## Licence

[MIT](LICENSE-MIT). [`THIRD-PARTY.md`](THIRD-PARTY.md) names what is from others; [`CONTRIBUTING.md`](CONTRIBUTING.md) says how to help.

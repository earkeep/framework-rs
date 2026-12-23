# earkeep-framework

A GUI framework for Rust: views, ViewModels and services that the compiler checks, values that update only what read them, CSS without the cascade, drawn on the GPU.

![Three UI kits, light and dark: Apple, Material and Windows](docs/kits.png)

```rust
use earkeep_framework::prelude::*;

#[derive(Default)]
struct Counter {
    count: Value<u32>,
}

#[component]
impl View for Counter {
    fn render(self: Rc<Self>) -> Template {
        view! {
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

- **CSS you know, on the element it is for.** Flexbox, grid, gradients, shadows, transitions, media queries, checked when the crate compiles. No selectors, so no style from elsewhere.
- **Small updates.** `render` runs once; afterwards only the holes that read a changed value do.
- **Missing pieces do not compile.** A service nobody provides, a required prop, a button without a name for screen readers: each is an error with the place to fix.
- **Styles follow while the app runs**, without a new build.
- **Stories are tests.** Each is a frame in the gallery and is checked for contrast, size and names. Tests of behaviour need no window and do not wait for time.

It is young: version 0.1, tried on macOS only. See [what is missing](#not-there-yet).

## Use it

It is not on crates.io yet:

```toml
[dependencies]
earkeep-framework = { git = "https://github.com/earkeep/framework-rs" }
```

The website is [framework.earkeep.com/rust](https://framework.earkeep.com/rust/). There is a [TypeScript framework](https://github.com/earkeep/framework) with the same ideas for the web.

## Try it

```sh
cargo run -p kits                  # the three UI kits, with brand colours to try
cargo run -p kits --bin kits-gallery  # every component; switch kits with k
cargo run -p todos                 # a small app: start reading at examples/todos/src/app.rs
cargo run -p todos --bin gallery   # its stories
cargo run -p markdown              # a markdown editor with suggestions
cargo run --release -p disks       # what fills this computer's disk
```

The todos are saved to `~/.earkeep-todos.json`; set `TODOS_FILE` for another file. The other apps have a README of their own: [markdown](examples/markdown), [disks](examples/disks).

## Learn it

The guide is part of the crate's documentation (`cargo doc --open -p earkeep-framework`, module `guide`), and its examples are compiled as tests:
[getting started](crates/earkeep-framework/guide/start.md), [views](crates/earkeep-framework/guide/views.md), [ViewModels and services](crates/earkeep-framework/guide/services.md), [styling and tokens](crates/earkeep-framework/guide/styling.md), [stories and tests](crates/earkeep-framework/guide/testing.md). There is a page on [the gallery](docs/gallery.md), and the reasons behind the design are in `design/index.html`.

## For agents

[`earkeep-mcp`](crates/earkeep-mcp) lets a coding agent start a debug build, read the page, click, type and take screenshots, over MCP. Nothing has to be added to the app.

## UI kits

| Crate | Follows | Of its own |
| --- | --- | --- |
| `earkeep-apple` | The desktop of macOS | Stepper, SearchField |
| `earkeep-material` | Material Design 3 | Fab, Chip |
| `earkeep-fluent` | Windows 11 | Expander |

All three have Button, IconButton, Switch, Checkbox, RadioGroup, Segmented, Tabs, Navigation, Slider, TextField, Select, MenuButton, Progress, Spinner, Card, Rows, Row, Dialog, Badge, Banner and Tooltip, with the same names, props and keyboard. Changing kits is changing one `use`.

They are styled by tokens alone. To make one yours, change tokens and leave the components be:

```rust
tokens! {
    pub brand: earkeep_material::token {
        accent: color = light_dark("#0f766e", "#5eead4"),
        on-accent: color = light_dark("#ffffff", "#042f2e"),
        radius: length = 6px,
    }
}
App::new(()).themes(brand::light, brand::dark).tokens(brand::find).run::<Page>();
```

What is derived from the accent, such as the colour under the pointer, follows. A theme can also change while the app runs: `cargo run -p kits` does.

The kits imitate looks. They contain no fonts, icons or code of the companies, use the system's font, and leave out what needs more than drawing: the blur of macOS and the Mica of Windows. They are not made or endorsed by Apple, Google or Microsoft.

## Pictures, icons and drawings

SVG and PNG go into the same elements. SVG is drawn anew for each size, so it is sharp at any zoom, and `currentColor` in it is the `color` of the element. Nothing cascades, so an icon in a button needs a colour of its own.

```rust
let logo = svg!(include_str!("logo.svg"));       // Read once.
let photo = Picture::from_bytes(&bytes).ok();    // SVG or PNG, whichever it is.
view! {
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

Apps depend on `earkeep-framework`, and on a kit or `earkeep-gallery` if they want one. The rest is what these are made of, lowest first.

| Crate | Holds |
| --- | --- |
| `earkeep-reactive` | `Value`, `List`, `Dict`, `computed`, `effect` |
| `earkeep-lifecycle` | `Life`, tasks, timers, a clock that tests can move, `Op` |
| `earkeep-container` | Services, containers, props, `Factory`, `Lazy` |
| `earkeep-style` | The CSS parser, typed styles, tokens, themes |
| `earkeep-scene` | What is to be drawn: shapes, glyphs, images |
| `earkeep-text` | Fonts, line breaking, the text editor, glyph bitmaps |
| `earkeep-tree` | Elements: style, layout, events, focus, scrolling, semantics |
| `earkeep-view` | Templates, `View`, `repeat`, props in live use |
| `earkeep-macros` | `view!`, `css!`, `tokens!`, `container!`, `#[component]`, `#[service]`, `#[view_model]` |
| `earkeep-render` | A scene to a window or a PNG, with wgpu |
| `earkeep-stories` | Stories and stubs |
| `earkeep-testing` | Mounts views with no window, finds, clicks, types, snapshots, checks stories |
| `earkeep-shell` | The window, keyboard, clipboard, screen readers, live styles |
| `earkeep-framework` | All of it under one name, with a prelude |
| `earkeep-gallery` | Shows every story of an app |
| `earkeep-kit` | What UI kits share: props, keyboard, structure |
| `earkeep-apple`, `earkeep-material`, `earkeep-fluent` | The kits |

## Good to know

- Rust's own lexer refuses a few CSS values, such as `1.5em` and `#0ea5e9`. Quote them: `font-size: "1.5em"`.
- The attribute on a view is `#[component]`, because `view!` already has the other name.
- `UPDATE_SNAPSHOTS=1 cargo test` writes snapshots anew.

## Not there yet

- iOS and Android. Windows and Linux are supported by the libraries underneath, but nobody has tried them.
- On Windows, the layouts that appear over the maximise button, in windows without a title bar.
- More than one window, native menus, selecting text outside inputs, lists that make only the rows in sight, `@leaving` animations.
- `calc()`, `rem`, dashed borders, inset shadows, blur behind an element. Opacity is applied to each element and not to the group.
- Live editing of markup and code; only `css!` blocks without `{…}` holes are live.
- The `cargo earkeep` command and the CSS conformance suite from the design.

## Licence

MIT or Apache-2.0, as you like. [`THIRD-PARTY.md`](THIRD-PARTY.md) names what is from others; [`CONTRIBUTING.md`](CONTRIBUTING.md) says how to help.

# Getting started

You need Rust 1.96 or newer. On Linux you also need the headers that `winit` and `wgpu` build with; on Debian and Ubuntu these are `libxkbcommon-dev`, `libwayland-dev`, `libx11-dev` and `libfontconfig1-dev`.

It is not on crates.io yet, so take it from its repository:

```toml
[dependencies]
earkeep-framework = { git = "https://github.com/earkeep/framework-rs" }
```

A window with a button that counts:

```no_run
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
                <button style={BUTTON} on:click={|_| self.count.update(|n| *n += 1)}>"Click"</button>
            </box>
        }
    }
}
const ROW: Style = css! { display: flex; align-items: center; gap: 12px; padding: 16px; };
const BUTTON: Style = css! {
    padding: 6px 14px; border-radius: $radius; background: $accent; color: $on-accent;
    &:hover { opacity: 0.9; }
};

fn main() {
    App::new(()).window(Window::titled("Counter").size(320.0, 120.0)).run::<Counter>();
}
```

- `render` runs once. Each hole, `{…}`, runs again by itself when a `Value` that it read changes. Nothing else does.
- A style belongs to the element it is on. Nothing is inherited, so a text in a button needs its own colour and size.
- `$accent` is a token of the theme. See the chapter on styling.

While the app runs from a debug build, edit a `css!` block and save: the window follows without a new build. Blocks with `{…}` holes and changes to markup or code need one.

The next chapters: views, ViewModels and services, styling and tokens, stories and tests.

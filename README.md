# earkeep-framework

A GUI framework for Rust in the style of Earkeep's TypeScript framework: views, ViewModels and a container that the compiler checks, values that update only what read them, CSS without the cascade, and drawing on the GPU.

The design and its alternatives are in `design/index.html`.

## Try it

```sh
cargo run -p todos                 # the sample app
cargo run -p todos --bin gallery   # its stories
cargo run -p markdown -- notes.md  # a markdown editor
cargo run -p markdown --bin markdown-gallery
cargo test --workspace
```

The sample saves to `~/.earkeep-todos.json`; set `TODOS_FILE` to use another file. While it runs from a debug build, edit a `css!` block in `examples/todos/src` and save: the window follows.

## What an app looks like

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
```

A larger one, with ViewModels, a container, storage, stories and tests, is `examples/todos`. Start with `app.rs`.

## Comments in the gallery

Press `C` or the Comment button, then click any element of a story and write what should change. For a piece of text you can also propose another one. Cmd+Enter saves, Escape cancels.

Each comment is a file in `.gallery/annotations` that names the story, the view, and the file and line of the element, for whoever makes the change: a person or a coding agent ("resolve the comments in `.gallery/annotations`"). Deleting the file resolves the comment, and its pin goes. The folder is not in git; `GALLERY_COMMENTS` moves it.

## The markdown editor

`examples/markdown` is Earkeep's document editor on this framework. Without a file it opens a copy of its sample.

- Viewing, Suggesting and Editing (Cmd+Option+3, 2 and 1). While suggesting, what you type and delete is written as CriticMarkup: `{++added++}`, `{--deleted--}`, `{~~old~>new~~}`. Notes are `{==words==}{>>note<<}`. Who wrote each and when is in a YAML block at the end of the file.
- Only what you change is written; every other byte of the file stays. If someone else changes the file meanwhile, both changes are kept, or you are told that it was not possible.
- `src/md` reads, edits and prints markdown and knows nothing of windows. `src/editor` adds the selection, modes, history and notes. The rest is views.
- `tests` are Earkeep's TypeScript tests in Rust. `SCREENSHOTS=folder cargo test -p markdown --test app` draws the app into a folder, and `FUZZ_MS=60000 cargo test -p markdown --test fuzz` tries random edits for longer.

Suggestions cannot be accepted or rejected with a button. Only local PNG pictures are shown.

## Crates

Apps depend on `earkeep-framework` and, for a gallery, on `earkeep-gallery`. The rest is what they are made of, lowest first.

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

## Good to know

- Rust's own lexer refuses a few CSS values, such as `1.5em` and `#0ea5e9`. Quote them: `font-size: "1.5em"`.
- The attribute on a view is `#[component]`, because `view!` already has the other name.
- `UPDATE_SNAPSHOTS=1 cargo test` writes snapshots anew.

## Not there yet

- iOS and Android. Windows and Linux are supported by the libraries underneath, but have not been tried.
- More than one window, selecting text outside inputs, virtual lists, `@leaving` animations.
- `calc()`, `rem`, dashed borders, inset shadows. Opacity is applied to each element and not to the group.
- Live editing of markup and code; only `css!` blocks without `{…}` holes are live.
- The `cargo earkeep` command and the CSS conformance suite from the design.

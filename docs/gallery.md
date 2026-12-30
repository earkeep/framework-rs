# The gallery

Each app has one of its own: a second binary that calls `earkeep_framework_gallery::run`.

It opens on an index of canvases, one for each `stories!` title; `Components/Todo list` is the canvas `Todo list` in the group `Components`. A canvas has no end: drag or scroll to pan, pinch or Cmd+scroll to zoom from 5% to 400%. It opens where you left it, also after a rebuild.

| Key | |
| --- | --- |
| `v`, `c` | Move, comment |
| `+`, `-`, `0`, `1` | Zoom in, out, to 100%, to the whole canvas |
| `2` | Zoom to the selected story |
| `[`, `]` | Previous, next canvas |
| `/` | Search every story |
| `d` | Light or dark |
| `?` | All of them |

A click selects a story. A double click enters it, so that you can use it; Escape leaves it. To lay stories out in rows with names:

```rust
stories! {
    title: "Components/Todo list",
    rows: {
        "With todos": [with_items, many],
        "Nothing to show": [nothing, loading, cannot_be_read],
    },
}
```

Stories in no row come last.

## Whole windows

The switch between Desktop and Phone says what the stories are shown for. On a phone a part of a window is at most 320 pixels wide, or as wide as the screen in the gallery of an app that is only for phones, and a whole window is as large as the screen. Another switch says whose controls lie over whole windows. It is about stories that are a whole window without a title bar, which say so as the app's `Window` does:

```rust
Story::real::<TestOutside>().size(760.0, 480.0).without_titlebar() // or .titlebar_height(46.0)
```

| | Over the page | In styles |
| --- | --- | --- |
| Desktop, macOS | The round buttons | `env(titlebar-…)` |
| Desktop, Windows | The three buttons | `env(titlebar-…)` |
| Phone, iOS | The status bar with the island, and the home indicator | `env(safe-area-inset-…)`, `env(titlebar-height)` |
| Phone, Android | The status bar with the camera, and the gesture bar | `env(safe-area-inset-…)`, `env(titlebar-height)` |
| Either, None | Nothing, only the app | All of them are 0 |

A story `.with_keyboard()` is a whole window on a phone with the keyboard open: that of iOS or Android, light or dark. The page ends above it, as in the app. If the app's `Window` is `under_keyboard()`, the story says so too: the keyboard then lies over the page, and `env(keyboard-inset-height)` is its height. In tests `mount_story` does the same with the size of an iPhone. `keyboard_height()` is one for the whole program, and stays 0 in the gallery.

What lies over the page does nothing. Stories of a part of the window say nothing and have none.

On a phone there is also a switch for the size of text that the person has set: as usual, 1.3 times and 2 times. A story with a `.text_scale(2.0)` of its own keeps it.

An app that is only made for one of them says so, and the gallery does not offer the other:

```rust
run_themes(Rc::new(Themes {
    find: token::find,
    targets: &[Target::Desktop], // or &[Target::Phone]. Of several, it starts with the first.
    ..Themes::of(token::light, token::dark)
}));
```

With UI kits, give `kits` instead of `find` and the two looks, as `examples/disks` does.

## Stories in use

`.after(|page| page.tap(Role::Button, "New note")).after(|page| page.type_text("Milk"))` does something in the story once it is shown, so that a sheet is open or a caret is in a field. It starts when the story is first seen. A step that finds nothing is tried again for 5 seconds, and then the reason is shown in place of the story.

## Changes to the source

A gallery that runs from `cargo run` in a debug build follows its source.

- A change inside a `css!` block without `{…}` holes shows at once.
- After any other change to a file it was built from, `cargo build` runs in the background, and the new gallery opens in the same place: the same window, canvas and zoom. It does not take the focus from your editor. What you did inside a story starts anew.
- If the source does not compile, the message is shown in the corner, and the last build goes on.
- An open comment is not lost: the new build waits until you close it.

`GALLERY_RELOAD=off` turns the builds off. They are also off on Windows, where a running program cannot be replaced, and when an agent has started the gallery with `launch` of the MCP server.

## Comments

Press `c` or the Comment button, then click any element of a story and write what should change. For a piece of text you can also propose another one. Cmd+Enter saves, Escape cancels.

Each comment is a file in `.gallery/annotations` that names the story, the view, and the file and line of the element, for whoever makes the change: a person or a coding agent ("resolve the comments in `.gallery/annotations`"). Deleting the file resolves the comment, and its pin goes. The folder is not in git; `GALLERY_COMMENTS` moves it.

An agent with [`earkeep-framework-mcp`](../crates/earkeep-framework-mcp) gets each comment as an event as soon as you save it, if its client can subscribe to events. The gallery needs nothing for it. It can also record a video of a story while it uses it.

## UI kits

`earkeep_framework_gallery::run_kits(&KITS)` adds a switch between kits, also on the key `k`. A `Kit` is a name and its themes. Its canvases are those in the group of that name: `Apple/Buttons` and `Material/Buttons` are one canvas in two kits. Changing the kit keeps the camera and the selected story, so that the two can be compared.

An app on `earkeep-framework-native` has the same stories in every kit. `run_kits_with(&KITS, first, chosen)` says which kit to start in and calls `chosen` with the name of the one switched to, and `earkeep_framework_native::kits!(token)` makes the `KITS` from the app's tokens. The galleries of the examples do this.

`run_themes(themes)` takes all of `Themes`, also `targets`, and `shows`, which leaves canvases out by title. `cargo run -p kits --bin kits-gallery` does: the app `kits` has a page for every component, made of their stories, so its gallery is only about the app itself, its navigation and its pages. Its stories hold on to `themes`, so that the switches in them are those of the gallery.

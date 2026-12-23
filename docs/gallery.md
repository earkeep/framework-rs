# The gallery

Each app has one of its own: a second binary that calls `earkeep_gallery::run`.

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

## Comments

Press `c` or the Comment button, then click any element of a story and write what should change. For a piece of text you can also propose another one. Cmd+Enter saves, Escape cancels.

Each comment is a file in `.gallery/annotations` that names the story, the view, and the file and line of the element, for whoever makes the change: a person or a coding agent ("resolve the comments in `.gallery/annotations`"). Deleting the file resolves the comment, and its pin goes. The folder is not in git; `GALLERY_COMMENTS` moves it.

## UI kits

`earkeep_gallery::run_kits(&KITS)` adds a switch between kits, also on the key `k`. A `Kit` is a name and its themes. Its canvases are those in the group of that name: `Apple/Buttons` and `Material/Buttons` are one canvas in two kits. Changing the kit keeps the camera and the selected story, so that the two can be compared. `cargo run -p kits --bin kits-gallery` shows it, with every component of the three kits.

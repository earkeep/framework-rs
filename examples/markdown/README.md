# The markdown editor

This is Earkeep's document editor on this framework. `cargo run -p markdown -- notes` opens a folder, and `-- notes/plan.md` the folder of a file with that file. Several open several windows. Without any there is a welcome window with the folders opened last.

- Each folder has a window of its own, with its folders and markdown files in a tree on the left. Cmd+O opens another folder, Cmd+N the welcome window, and Cmd+Option+S hides the tree. After the last folder is closed the welcome window comes; closing that one ends the app.
- Viewing, Suggesting and Editing (Cmd+Option+3, 2 and 1). While suggesting, what you type and delete is written as CriticMarkup: `{++added++}`, `{--deleted--}`, `{~~old~>new~~}`. Notes are `{==words==}{>>note<<}`. Who wrote each and when is in a YAML block at the end of the file.
- Only what you change is written; every other byte of the file stays. If someone else changes the file meanwhile, both changes are kept, or you are told that it was not possible.
- `src/workbench.rs` says which windows there are, and `main.rs` hands them to `App::run_windows`. The folders opened last are in `~/.earkeep-markdown-recent`, or the file that `MARKDOWN_RECENT` names.
- `src/md` reads, edits and prints markdown and knows nothing of windows. `src/editor` adds the selection, modes, history and notes. The rest is views.
- `tests` are Earkeep's TypeScript tests in Rust. `SCREENSHOTS=folder cargo test -p markdown --test app` draws the app into a folder, and `FUZZ_MS=60000 cargo test -p markdown --test fuzz` tries random edits for longer.

The window to choose a folder is that of the system: on Linux it needs `zenity`. Suggestions cannot be accepted or rejected with a button. Only local PNG and SVG pictures are shown.

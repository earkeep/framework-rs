# The markdown editor

This is Earkeep's document editor on this framework. `cargo run -p markdown -- notes.md` opens a file. Without one it opens a copy of its sample.

- Viewing, Suggesting and Editing (Cmd+Option+3, 2 and 1). While suggesting, what you type and delete is written as CriticMarkup: `{++added++}`, `{--deleted--}`, `{~~old~>new~~}`. Notes are `{==words==}{>>note<<}`. Who wrote each and when is in a YAML block at the end of the file.
- Only what you change is written; every other byte of the file stays. If someone else changes the file meanwhile, both changes are kept, or you are told that it was not possible.
- `src/md` reads, edits and prints markdown and knows nothing of windows. `src/editor` adds the selection, modes, history and notes. The rest is views.
- `tests` are Earkeep's TypeScript tests in Rust. `SCREENSHOTS=folder cargo test -p markdown --test app` draws the app into a folder, and `FUZZ_MS=60000 cargo test -p markdown --test fuzz` tries random edits for longer.

Suggestions cannot be accepted or rejected with a button. Only local PNG and SVG pictures are shown.

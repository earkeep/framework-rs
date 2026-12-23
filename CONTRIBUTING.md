# Contributing

Bug reports with a small view that shows the problem help most. For a larger change, open an issue first, so that nobody works in vain.

```sh
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

All three have to pass; CI runs them on macOS, Windows and Linux.

- A bug gets a test that fails without the fix. Tests of views need no window: see the guide's chapter on testing.
- A new component gets stories. `SCREENSHOTS=folder cargo test -p kits` draws every kit, light and dark; look at them.
- No component of a kit names a colour. It takes a token, and a test fails if it does not.
- A claim that something is fast comes with numbers from `benchmarks`.
- Comments say why, in plain words. Headings are in sentence case.

What you contribute is licensed under both MIT and Apache-2.0, as the rest is, without further terms.

`RELEASING.md` says how a version is published.

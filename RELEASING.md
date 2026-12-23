# Releasing

Publishing cannot be undone: a version on crates.io can be yanked, not replaced.

## Before the first release

- [ ] Look whether the `earkeep-*` names are free on crates.io.
- [ ] Confirm the copyright line in `LICENSE-MIT`.
- [ ] After publishing, change the git dependency in `README.md`, `guide/start.md` and on the website to `earkeep-framework = "0.1"`.
- [ ] See CI pass on Windows and Linux, and start an example on each: nobody has yet.

## Every release

1. Set the version in `Cargo.toml`: `workspace.package` and each `earkeep-*` in `workspace.dependencies`.
2. Give the version a date in `CHANGELOG.md`.
3. `./scripts/check-release.sh`
4. Commit, tag `v0.1.0`, push both.
5. `cargo publish --workspace`. Cargo publishes the crates in the order they need, and leaves out the examples.

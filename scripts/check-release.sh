#!/bin/sh
# Everything that has to be right before a release. Publishes nothing and asks no server.
set -e
cd "$(dirname "$0")/.."
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
grep -q '^repository = ' Cargo.toml || { echo "Cargo.toml has no repository yet: see RELEASING.md" >&2; exit 1; }
echo "ready"

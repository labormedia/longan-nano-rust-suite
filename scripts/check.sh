#!/bin/sh
set -eu

host_target=$(rustc -vV | sed -n 's/^host: //p')

if grep -q '^source = "git+' Cargo.lock; then
    echo "Cargo.lock contains a git-sourced dependency; review and vendor or use a checksummed release" >&2
    exit 1
fi

cargo fmt --all -- --check
cargo test --workspace --locked --target "$host_target"
cargo clippy --workspace --locked --all-targets --target "$host_target" -- -D warnings
cargo build --locked --release --examples --features all-hardware
cargo clippy --locked --release --examples --features all-hardware -- -D warnings

#!/bin/sh
set -eu

host_target=$(rustc -vV | sed -n 's/^host: //p')

cargo fmt --all -- --check
cargo test --target "$host_target"
cargo build --release --examples --features all-hardware

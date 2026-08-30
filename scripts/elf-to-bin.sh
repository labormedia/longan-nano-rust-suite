#!/bin/sh
set -eu

if [ "$#" -ne 2 ]; then
    echo "usage: $0 INPUT_ELF OUTPUT_BIN" >&2
    exit 2
fi

host_target=$(rustc -vV | sed -n 's/^host: //p')
rust_sysroot=$(rustc --print sysroot)
objcopy="$rust_sysroot/lib/rustlib/$host_target/bin/llvm-objcopy"

if [ ! -x "$objcopy" ]; then
    echo "llvm-objcopy is missing; run: rustup component add llvm-tools-preview" >&2
    exit 1
fi

"$objcopy" -O binary "$1" "$2"

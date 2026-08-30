#!/bin/sh
set -eu

if [ "$#" -lt 1 ] || [ "$#" -gt 2 ]; then
    echo "usage: $0 EXAMPLE [firmware|display|sdcard|all-hardware]" >&2
    exit 2
fi

example=$1
features=${2:-firmware}
elf="target/riscv32imac-unknown-none-elf/release/examples/$example"
image="target/riscv32imac-unknown-none-elf/release/examples/$example.bin"

cargo build --release --example "$example" --features "$features"
rust-objcopy -O binary "$elf" "$image"

echo "Flashing $example to application flash at 0x08000000"
dfu-util -a 0 -s 0x08000000:leave -D "$image"


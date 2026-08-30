# Flashing and debugging

## DFU over USB-C

1. Hold BOOT0.
2. Press and release RESET.
3. Release BOOT0.
4. Confirm the GD32 DFU device is visible with `dfu-util -l`.
5. Convert the selected ELF to a raw binary and write it at `0x08000000`.

```sh
cargo build --locked --release --example 03_uart_console --features firmware
./scripts/elf-to-bin.sh \
  target/riscv32imac-unknown-none-elf/release/examples/03_uart_console \
  03_uart_console.bin
dfu-util -a 0 -s 0x08000000:leave -D 03_uart_console.bin
```

The conversion helper uses `llvm-objcopy` supplied by rustup's
`llvm-tools-preview` component. No separately installed Cargo wrapper is
required.

If `dfu-util` reports a bad page layout, update it. Current versions recognize
the GD32VF103 ROM's historically incorrect descriptor and substitute 128 pages
of 1024 bytes.

## Serial output

USB-C does not carry the example console. Connect:

| Longan Nano | USB-UART adapter |
|---|---|
| PA9 / USART0 TX | RX |
| PA10 / USART0 RX | TX |
| GND | GND |

Use 115200 baud, 8 data bits, no parity, 1 stop bit, and no flow control. The
adapter must use 3.3 V logic.

## JTAG/OpenOCD

The repository does not hard-code a host-specific OpenOCD path. Use the
GD32VF103-compatible OpenOCD build and adapter configuration supplied for your
Sipeed RV debugger. Typical GDB actions are reset/halt, load the ELF, set a
breakpoint at `main`, and continue.

`25_jtag_pin_release` and `28_i2s_clock` intentionally disable JTAG after
startup. Debug those examples only before the AFIO remap, or use serial/logic-
analyzer evidence after it.

## Recovery

BOOT0 selects the immutable ROM bootloader before user firmware executes, so a
watchdog loop or bad clock image can normally be recovered by entering DFU mode
during reset and flashing a known-good image such as `00_rgb_led`.

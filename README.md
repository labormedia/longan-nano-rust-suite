# Longan Nano Rust hardware test suite

A compile-checked, bare-metal Rust example repository for the **Sipeed Longan
Nano with GD32VF103CBT6**. It covers every peripheral family in the MCU and all
board-mounted peripherals, while distinguishing complete HAL/BSP drivers from
direct PAC tests and compile-only probes.

This is not a Kendryte K210 project. The Longan Nano is a 32-bit
GD32VF103/RV32IMAC microcontroller board with 128 KiB flash and 32 KiB SRAM.

## What “complete” means here

The suite covers every hardware family available on the board/MCU. Repeated
instances such as USART0..2 or TIMER0..6 share one implementation in the HAL or
PAC, so representative runnable tests are used rather than near-identical
copies. The exact instance and pins are stated in every example.

Support labels used below:

- **BSP**: board-aware driver from `longan-nano`.
- **HAL**: typed driver from `gd32vf103xx-hal`.
- **PAC**: direct peripheral-register example because the HAL has no driver.
- **Probe**: safe compile/register test; the board cannot support a meaningful
  stand-alone hardware test with the published Rust stack or package pins.

## Quick start

Install the pinned official Rust toolchain, target, and LLVM binary tools:

```sh
rustup toolchain install 1.96.0 \
  --profile minimal \
  --component clippy,rustfmt,llvm-tools-preview \
  --target riscv32imac-unknown-none-elf
```

Build every example:

```sh
cargo build --locked --release --examples --features all-hardware
```

Build one example:

```sh
cargo build --locked --release --example 00_rgb_led --features firmware
cargo build --locked --release --example 13_lcd_graphics --features display
cargo build --locked --release --example 14_sdcard_read_write --features sdcard
```

Run the host-side coverage and conversion tests:

```sh
./scripts/check.sh
```

## Examples

| Example | Coverage | Level | Extra hardware / expected result |
|---|---|---:|---|
| `00_rgb_led` | On-board active-low RGB LED | BSP | Red, green, and blue cycle |
| `01_gpio_loopback` | GPIO input/output and pull-up | HAL | Jumper PA0 to PB5; red LED stays off on pass |
| `02_delay_cycle_counter` | RISC-V `mcycle`, busy delay | HAL | USART0 prints approximately 108M cycles/s |
| `03_uart_console` | USART0 formatted console | BSP | 3.3 V USB-UART on PA9/PA10, 115200 8-N-1 |
| `04_uart_echo` | USART1 RX/TX | HAL | PA2/PA3 echo; PA2 also drives blue LED |
| `05_exti_interrupt` | GPIO EXTI + ECLIC vector | HAL | Button PB5-to-GND; edge count increments |
| `06_timer_poll` | TIMER5 periodic polling | HAL | USART0 prints twice per second |
| `07_timer_interrupt` | TIMER5 + ECLIC interrupt | HAL | Red LED toggles at 2 Hz |
| `08_pwm_fade` | TIMER1 CH0 PWM | HAL | LED + resistor on PA0 fades |
| `09_adc_single` | ADC0 external input | HAL | 0..3.3 V on PA0; raw and mV readings print |
| `10_adc_internal` | Temperature sensor and Vref | HAL | Internal readings print; temperature is approximate |
| `11_i2c_scan` | I2C0 master | HAL | PB6/PB7 plus external pull-ups; addresses print |
| `12_spi_loopback` | SPI0 master | HAL | Jumper PA7 to PA6; console prints PASS |
| `13_lcd_graphics` | On-board 160×80 ST7735S | BSP | Shapes and “LCD PASS” appear |
| `14_sdcard_read_write` | On-board microSD/FAT | BSP | Replaces only `/RUSTTEST.TXT`, reads it back |
| `15_rtc_counter` | RTC, backup domain, LXTAL | HAL | Counter advances once per second |
| `16_watchdog_reset` | Free watchdog (FWDGT) | HAL | Feeds five times, then intentionally resets |
| `17_device_signature` | Flash/SRAM size and unique ID | HAL | Expected 128 KiB / 32 KiB and a device ID |
| `18_crc_hardware` | Fixed-polynomial CRC unit | PAC | Hardware equals software CRC-32/MPEG-2 |
| `19_dac_wave` | DAC0 | PAC | Sawtooth on PA4; inspect with a scope |
| `20_dma_adc` | DMA0 channel 0 + ADC0 | HAL | 32 captured samples and min/max print |
| `21_can_loopback` | CAN0 controller | PAC | Internal loopback prints ID/data and PASS |
| `22_usb_register_probe` | USB FS core register access | Probe | Reads core ID; does **not** enumerate or drive D+/D− |
| `23_low_power_wfi` | WFI sleep + timer wake | PAC/HAL | TIMER6 wakes core; red LED toggles |
| `24_flash_option_bytes` | FMC and option bytes | Probe | Read-only PID/protection report |
| `25_jtag_pin_release` | AFIO/JTAG remap | HAL | Jumper PB3 to PB4; debugger disconnects until reset |
| `26_exmc_compile_probe` | EXMC API | Probe | Compile/runtime report; bus is not exposed on LQFP48 |
| `27_window_watchdog_reset` | Window watchdog (WWDGT) | PAC | Five legal refreshes, then intentional reset |
| `28_i2s_clock` | SPI2/I2S2 master transmit | PAC | PA15 WS, PB3 CK, PB5 zero data; logic-analyzer test |
| `29_core_timer` | Nuclei core-local `mtime` | PAC | Coherent 64-bit counter advances during 100 ms |
| `30_epaper_mh_et_live` | External MH-ET LIVE 1.54-inch monochrome e-paper | HAL | SPI1 test card on the 200×200 SSD1608-compatible module |

See [the support matrix](docs/SUPPORT_MATRIX.md) for peripheral-instance
coverage and [the hardware test plan](docs/HARDWARE_TEST_PLAN.md) for wiring
and pass/fail criteria. The e-paper wiring and compatibility checklist are in
[`docs/EPAPER_MH_ET_LIVE.md`](docs/EPAPER_MH_ET_LIVE.md).

## Flashing over the USB-C DFU bootloader

The USB-C connector is connected to the MCU's native USB pins. It is **not an
on-board USB-to-UART adapter**. Console examples require a separate 3.3 V
USB-UART adapter on PA9/PA10.

Enter DFU mode by holding **BOOT0**, pressing and releasing **RESET**, then
releasing **BOOT0**. Convert and flash an example:

```sh
./scripts/elf-to-bin.sh \
  target/riscv32imac-unknown-none-elf/release/examples/00_rgb_led \
  00_rgb_led.bin
dfu-util -a 0 -s 0x08000000:leave -D 00_rgb_led.bin
```

Or use the helper after reviewing the target name:

```sh
./scripts/flash-dfu.sh 00_rgb_led firmware
```

Some early GD32VF103 ROM bootloaders reported an incorrect flash page size.
Use a current `dfu-util` with its GD32VF103 layout workaround. JTAG/OpenOCD is
also documented in [flashing and debugging](docs/FLASHING.md).

## Electrical and destructive-test warnings

- GPIO is **3.3 V only**. Never apply 5 V to a pin.
- ADC input must stay between VSSA and VDDA, including when the board is off.
- Share ground with every external adapter, sensor, transceiver, and scope.
- I2C requires pull-ups; 2.2 kΩ to 4.7 kΩ to 3.3 V is a typical starting range.
- `14_sdcard_read_write` truncates `/RUSTTEST.TXT` on volume 0.
- `16_watchdog_reset` and `27_window_watchdog_reset` intentionally reset.
- `25_jtag_pin_release` and `28_i2s_clock` disable JTAG until reset.
- CAN pins require an external 3.3 V CAN transceiver for bus tests. The provided
  example stays in internal loopback and does not drive the bus.
- USB is only a register smoke test. A correct USB device needs a tested stack,
  descriptors, endpoint/FIFO management, interrupts, and 48 MHz clock setup.

## Repository layout

| Path | Purpose |
|---|---|
| `examples/` | Thirty-one independent, flashable firmware tests |
| `src/board.rs` | Board constants and fixed pin ownership |
| `src/manifest.rs` | Machine-tested capability coverage list |
| `src/util.rs` | Host-tested ADC/DAC/CRC helpers |
| `compat/riscv-target/` | Tested dependency-free parser for legacy RISC-V build scripts |
| `docs/` | Pin conflicts, support matrix, testing, flashing |
| `scripts/check.sh` | Formatting, host tests, and all-example build |
| `scripts/elf-to-bin.sh` | Uses rustup's LLVM tools without `cargo-binutils` |
| `scripts/flash-dfu.sh` | Explicit one-example DFU build/flash helper |
| `memory.x`, `link.x` | CBT6 memory map and current-lld-compatible runtime layout |

## Rust stack and limitations

This repository pins the published board stack: `longan-nano 0.3.0`,
`gd32vf103xx-hal 0.5.0`, its `gd32vf103-pac 0.4.0`, and legacy
`embedded-hal 0.2`. The HAL is useful but does not provide high-level USB, CAN,
DAC, CRC, I2S, FMC, WWDGT, or full low-power drivers; those examples therefore
use the PAC directly and keep the unsafe register boundary small.

`riscv-rt 0.8.1` ships an old linker-script syntax rejected by current
`rust-lld`. The reviewed local `link.x` preserves its symbols/layout and fixes
only those input-section patterns. It also discards unwind metadata, which is
unused with `panic-halt`.

The legacy runtime normally brings in a Unicode regular-expression stack just
to parse `riscv32imac-unknown-none-elf` in its build scripts. The local
`riscv-target` compatibility crate implements that small API without external
dependencies and has dedicated host tests. This removes `regex`,
`regex-automata`, `regex-syntax`, `aho-corasick`, `memchr`, and `lazy_static`
from the resolved graph.

## Supply-chain posture

- `Cargo.lock` is committed and all documented/CI builds use `--locked`.
- Direct Rust dependencies are exact-version pinned. The retained hardware
  crates and their purpose are listed in
  [`docs/DEPENDENCY_POLICY.md`](docs/DEPENDENCY_POLICY.md).
- CI has read-only repository permission, persists no checkout credential, uses
  the explicit `ubuntu-24.04` release label, and pins the only action to an
  immutable reviewed SHA.
- CI installs Rust directly with the runner's official `rustup`; no third-party
  toolchain action or cache action executes.
- Binary conversion uses `llvm-objcopy` from `llvm-tools-preview`; the project
  does not require `cargo-binutils`.
- Dependabot monitors both Cargo and GitHub Actions references.

See [`SECURITY.md`](SECURITY.md) for reporting and the review policy.

The suite is build-verified and designed for bench testing, but physical
results still depend on board revision, wiring, instruments, card, external
device, and power quality. Record physical results using
[`docs/RESULTS_TEMPLATE.md`](docs/RESULTS_TEMPLATE.md).

## Primary references

- [GigaDevice GD32VF103 product page](https://www.gd32mcu.com/en/product/risc)
- [GD32VF103 datasheet](https://www.gd32mcu.com/data/documents/datasheet/GD32VF103_Datasheet_Rev1.6.pdf)
- [GD32VF103 user manual](https://www.gd32mcu.com/data/documents/userManual/GD32VF103_User_Manual_Rev1.5.pdf)
- [Sipeed Longan documentation](https://github.com/sipeed/Longan-DOC)
- [Longan Nano Rust BSP](https://github.com/riscv-rust/longan-nano)
- [GD32VF103xx HAL](https://github.com/riscv-rust/gd32vf103xx-hal)
- [GD32VF103 PAC](https://github.com/riscv-rust/gd32vf103-pac)
- [MH-ET LIVE e-paper reference repository](https://github.com/MHEtLive/MH-ET-LIVE-E-Papers)

Licensed under MIT.

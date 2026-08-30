# Dependency and external-tool policy

Reviewed on 2026-08-30. This file records why each external software boundary
exists and prevents convenience-only tools from quietly becoming requirements.

## Policy

1. Hardware access dependencies must correspond to a capability exercised by
   the suite.
2. Direct dependencies are exact-version pinned and `Cargo.lock` is committed.
3. CI and documented builds use `--locked`.
4. Git-sourced Cargo dependencies are rejected; retained registry packages
   must have crates.io checksums, while reviewed local code uses path sources.
5. GitHub Actions are avoided when a fixed command from the official runner
   toolchain is sufficient. Any retained action is pinned to a full commit SHA.
6. Host utilities are either supplied by the pinned Rust toolchain or are
   explicitly identified as flashing/debugging tools.
7. Build-only dependencies receive the same review as firmware dependencies,
   because their code executes on the build host.

## Retained direct Rust dependencies

| Package | Why it is essential |
|---|---|
| `longan-nano 0.3.0` | Board wiring, LEDs, LCD, microSD, and serial-console support |
| `gd32vf103xx-hal 0.5.0` (through BSP) | Typed clocks, GPIO, ADC, DMA, buses, timers, RTC, and watchdog APIs |
| `gd32vf103-pac 0.4.0` (through HAL) | Register definitions for peripherals without HAL drivers |
| `embedded-hal 0.2.7` | Traits implemented by the published GD32VF103 HAL |
| `embedded-graphics 0.7.1` | Drawing API required by the LCD test and ST7735 driver generation |
| `embedded-sdmmc 0.3.0` | FAT and block-device operations for the on-board microSD test |
| `nb 1.1.0` | Nonblocking operation helper used by the legacy HAL |
| `riscv 0.6.0` | Core registers, interrupt control, and WFI instruction used by examples |
| `riscv-rt 0.8.1` | Reset/startup ABI compatible with the GD32VF103 HAL's ECLIC assembly |
| `panic-halt 0.2.0` | Allocation-free panic behavior for bare-metal examples |

The old HAL/runtime versions are retained for ABI compatibility with the
published Longan Nano stack. Upgrading only one layer would risk breaking the
ECLIC vector table and startup archive; such a migration requires hardware
validation, not merely a version bump.

## Reviewed compatibility duplicates

`cargo tree -d` reports the following duplicates. They are retained because
they sit on opposite sides of legacy API/ABI boundaries, not because the suite
uses both deliberately:

| Duplicate/build stack | Reason retained |
|---|---|
| `riscv 0.6` and `0.7` | HAL/PAC require 0.6; `riscv-rt 0.8.1` requires 0.7 |
| `bare-metal 0.2` and `1.0` | Follow the two RISC-V crate generations above |
| `nb 0.1` and `1.1` | `embedded-hal 0.2` uses the compatibility 0.1 crate, which bridges to 1.x |
| `rustc_version`/`semver` generations | Build-time compiler checks in the old PAC/HAL ecosystem |
| `syn 0.15`, `quote 0.6`, `proc-macro2 0.4`, and `rand 0.5` | Build-host-only implementation of `riscv-rt 0.8.1`'s required `#[entry]` macro |

These packages do not justify a unilateral runtime upgrade: the current
runtime is coupled to the HAL-provided ECLIC startup object. None of the macro
or target-parser implementation is linked into a firmware image.

## Advisory review

`cargo-audit 0.22.2` checked the final lockfile against 1,226 RustSec
advisories on 2026-08-30:

- no vulnerability advisories were found;
- `bare-metal 0.2.5` and `bare-metal 1.0.0` produced the informational
  unmaintained/deprecated warning `RUSTSEC-2026-0110`.

Both `bare-metal` versions are transitive ABI dependencies of the two retained
RISC-V crate generations. They are not independently selected by this suite.
Removing them requires a coordinated PAC, HAL, BSP, runtime, and ECLIC startup
migration followed by physical hardware testing. The warning is therefore
recorded rather than suppressed or hidden.

Cargo metadata was also checked for every package resolved by `all-hardware`.
No package has missing license metadata; the graph reports only MIT, Apache-2.0,
ISC, or Unlicense combinations.

## Local compatibility component

`compat/riscv-target` replaces the crates.io `riscv-target 0.1.2` implementation
through Cargo's `[patch.crates-io]` mechanism. Legacy `riscv` and `riscv-rt`
build scripts use only its target parsing/manipulation API to select a prebuilt
archive. The local implementation:

- has no dependencies;
- is host-tested as a workspace member;
- preserves the API and version expected by those build scripts; and
- removes a general Unicode regex stack from the build-host trust surface.

## Removed convenience dependencies

| Removed reference | Replacement |
|---|---|
| `dtolnay/rust-toolchain@master` | Fixed `rustup toolchain install 1.96.0` command |
| `cargo-binutils` / `rust-objcopy` wrapper | rustup-provided `llvm-objcopy`, located by `scripts/elf-to-bin.sh` |
| crates.io `riscv-target` regex implementation | Local dependency-free compatibility parser |
| `regex`, `regex-automata`, `regex-syntax`, `aho-corasick`, `memchr`, `lazy_static` | No longer resolved |

## Retained host software

| Software | Scope and justification |
|---|---|
| Rustup/Rust/LLVM tools | Required compiler, standard library target, formatter, linter, and ELF conversion tools |
| `dfu-util` | Required only to program the board through its ROM USB DFU bootloader |
| OpenOCD and GDB | Optional JTAG debugging path; not installed or invoked by this repository |
| GitHub-hosted Ubuntu runner | Ephemeral CI execution environment; fixed to `ubuntu-24.04` |
| `actions/checkout` | GitHub-owned repository checkout action; retained because private repositories require authenticated checkout, pinned to an immutable SHA, read-only, with credentials discarded |

The retained checkout revision
`de0fac2e4500dabe0009e67214ff5f5447ce83dd` was resolved from the upstream
`v6.0.2` tag during this review. The tag appears only as a human-readable
comment; GitHub executes the full SHA.

The MH-ET LIVE e-paper example is implemented directly on the already-retained
`embedded-hal 0.2` SPI/GPIO traits. It adds no crate or host-tool dependency.


## Update procedure

For a dependency or action update:

1. Review upstream source, changelog, ownership, and license.
2. Update the exact version or full action SHA and regenerate `Cargo.lock`.
3. Confirm no unexpected packages with `cargo tree --locked --features all-hardware`.
4. Run `scripts/check.sh`.
5. Verify the ECLIC handler symbols in the interrupt examples and physically
   test startup before accepting a runtime/HAL/PAC migration.

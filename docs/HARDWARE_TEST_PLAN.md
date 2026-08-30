# Hardware test plan

Use this sequence for a new board. Stop after the first failure; later examples
depend on clocks, flash, and basic GPIO already working.

## Recommended equipment

- Data-capable USB-C cable and current `dfu-util`
- 3.3 V USB-UART adapter
- Breadboard jumpers, push button, LED, and 330 Ω to 1 kΩ resistor
- Multimeter; logic analyzer or oscilloscope for PWM/DAC/I2S
- Known-good FAT-formatted microSD card
- Known-good 3.3 V I2C device and pull-up resistors

## Bring-up order

| Stage | Examples | Pass criterion |
|---|---|---|
| Boot and clock | 00, 02, 17, 29 | RGB sequence; counters advance; 128/32 KiB signature |
| Console and digital I/O | 01, 03, 04 | GPIO loopback, readable heartbeat, byte echo |
| Interrupts/timers | 05-08, 23 | Counts/toggles at expected rates; WFI wakes repeatedly |
| Analog | 09, 10, 19, 20 | ADC tracks source, internal readings plausible, DAC ramp visible, DMA captures |
| Serial buses | 11, 12, 21, 28, 30 | I2C address found, SPI/CAN PASS, I2S visible, e-paper test card appears |
| Board peripherals | 13, 14, 15 | LCD image, SD readback PASS, RTC counts seconds |
| Safety/reset | 16, 24, 25, 27 | Both watchdogs reboot, FMC only reads, JTAG-released loopback passes |
| Capability probes | 22, 26 | USB ID plausible; EXMC reports unavailable without touching bus |

## Measurements to record

For every test record:

1. Board marking/revision and MCU top marking.
2. Rust version, `Cargo.lock` revision, and example name.
3. Supply voltage and external fixture wiring.
4. Exact observed text, frequency, voltage, or screen result.
5. Pass/fail plus any deviation from the expected result.

Use `RESULTS_TEMPLATE.md` for a reproducible report.

## Tests with side effects

- `14_sdcard_read_write` creates or truncates `RUSTTEST.TXT` in the root of the
  first FAT volume. Use a card whose contents are backed up.
- Watchdog examples repeatedly reset until another image is flashed or DFU mode
  is entered.
- JTAG-releasing examples disconnect the debugger until reset.
- DFU flashing overwrites application flash from `0x08000000`.

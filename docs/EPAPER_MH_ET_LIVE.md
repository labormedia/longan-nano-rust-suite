# MH-ET LIVE 1.54-inch e-paper over SPI

Example: `30_epaper_mh_et_live`

This example drives the **first-generation black/white MH-ET LIVE 1.54-inch
module**, with 200×200 pixels and the SSD1608/IL3820-compatible command set. It
uses 4-wire, write-only SPI and performs one full refresh followed by deep
sleep.

## Confirm the module before connecting it

Use this example only when all of the following are true:

- the panel is monochrome black/white;
- its resolution is 200×200;
- the board exposes `DIN`, `CLK`, `CS`, `DC`, `RST`, and `BUSY`;
- its SPI selector is set to **4-wire** (`BS1=L` on the documented board); and
- any logic-voltage selector/jumper is set for **3.3 V**.

Do not use this initialization/LUT with the 152×152 yellow/black/white panel,
red/black/white panel, or a later module using a different controller. A wrong
waveform table can produce severe ghosting and unreliable updates.

## Wiring

Disconnect power before wiring. Use short leads and a common ground.

| MH-ET LIVE pin | Longan Nano | Purpose |
|---|---|---|
| `VCC` / `3.3V` | `3V3` | Module power; use 3.3 V for this setup |
| `GND` | `GND` | Common ground |
| `DIN` / `SDI` | `PB15` | SPI1 MOSI |
| `CLK` / `SCLK` | `PB13` | SPI1 clock, mode 0, 2 MHz |
| `CS` | `PA4` | Active-low e-paper chip select |
| `DC` / `D/C` | `PA3` | Low for command, high for data |
| `RST` / `RES` | `PB10` | Active-low hardware reset |
| `BUSY` | `PB11` | High while the controller is busy |

`PB14` is configured as SPI1 MISO because the legacy HAL requires the complete
pin tuple, but it is not connected: this e-paper SPI interface is write-only.

SPI1 is also wired to the Longan Nano microSD socket. The example configures
`PB12` as an output and holds it high to deselect the card. For first bring-up,
remove the microSD card.

The USART0 status console remains available on PA9/PA10 through a separate
3.3 V USB-UART adapter.

## Build and flash

```sh
cargo build --locked --release \
  --example 30_epaper_mh_et_live \
  --features firmware

./scripts/flash-dfu.sh 30_epaper_mh_et_live firmware
```

Enter DFU mode by holding BOOT0, pressing/releasing RESET, then releasing
BOOT0 before running the flash helper.

## Expected result

At 115200 8-N-1 the serial console should report initialization, frame-RAM
write, refresh, and `PASS`. The display normally flashes during the full update
and then shows:

- a black border;
- both diagonals forming an X;
- a square around the center;
- a checker pattern in the upper-left corner; and
- vertical bars in the upper-right corner.

After the update, the controller enters deep sleep. The image remains visible
without continuous refresh power; that is normal e-paper behavior.

## Using your own 1-bit image

The controller expects 5,000 bytes: 200 rows × 25 bytes per row. Data is sent
row-major, most-significant pixel first. In each byte:

- bit `1` is white;
- bit `0` is black.

Replace the call to `mhet_live_epaper_test_line` with code that fills each
25-byte row, or adapt that helper in `src/util.rs`. Keeping the row-at-a-time
design avoids a 5 KiB framebuffer in the Longan Nano's 32 KiB SRAM.

Use the supplied full-update waveform for full-screen changes. Partial refresh
needs a different LUT and update sequence and is deliberately not enabled by
this test.

## Troubleshooting

| Symptom | Checks |
|---|---|
| BUSY timeout after reset | Confirm PB11 wiring, common ground, 3.3 V setting, and that BUSY is high-active on the module |
| No visible change | Confirm 4-wire mode (`BS1=L`), CS/DC are not swapped, DIN is PB15, and CLK is PB13 |
| Random or incomplete pattern | Shorten wires, remove the microSD card, confirm stable 3.3 V power, and inspect SPI with a logic analyzer |
| Continuous BUSY or extreme ghosting | Stop and verify the panel is the 200×200 monochrome SSD1608-compatible revision |
| Display flashes during update | Normal for a full e-paper refresh |

Operate and refresh the panel within its specified temperature range; waveform
behavior is temperature-dependent. Do not bend the glass or touch a damaged
panel's electrophoretic material.

## Reference basis

The controller sequence and 30-byte full-update LUT are adapted from the
MIT-licensed first 1.54-inch black/white driver at vendor commit
[`4f6dddaca6a11a091129be4ecf770815917e8f80`](https://github.com/MHEtLive/MH-ET-LIVE-E-Papers/tree/4f6dddaca6a11a091129be4ecf770815917e8f80).
The interface uses the documented 4-wire SPI convention: CS active low, DC low
for commands, DC high for data, MSB first on the rising clock edge.

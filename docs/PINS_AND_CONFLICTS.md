# Pins, fixed wiring, and conflicts

All signals use 3.3 V CMOS levels. The MCU is not 5 V tolerant.

## Fixed board wiring

| Function | MCU pins | Notes |
|---|---|---|
| Red LED | PC13 | Active low |
| Green LED | PA1 | Active low; conflicts with external use/ADC1/TIMER outputs |
| Blue LED | PA2 | Active low; conflicts with USART1 TX/ADC2/TIMER outputs |
| LCD SPI0 | PA5 SCK, PA6 MISO, PA7 MOSI | SPI0 cannot simultaneously run loopback and LCD |
| LCD control | PB2 CS, PB0 DC, PB1 RESET | These pins are unavailable while LCD driver owns them |
| microSD SPI1 | PB13 SCK, PB14 MISO, PB15 MOSI, PB12 CS | Conflicts with alternate timer/CAN/USART functions |
| Console | PA9 TX, PA10 RX | Requires an external 3.3 V USB-UART adapter |
| JTAG | PA13, PA14, PA15, PB3, PB4 | Held by debugger until AFIO disables JTAG |
| Native USB | PA11 D−, PA12 D+ | USB-C is native USB/DFU, not a UART bridge |

## Example-specific jumpers

| Example | Connection |
|---|---|
| `01_gpio_loopback` | PA0 directly to PB5 |
| `05_exti_interrupt` | Normally-open button from PB5 to GND |
| `08_pwm_fade` | PA0 -> 330 Ω to 1 kΩ resistor -> LED -> GND |
| `09_adc_single` | 0..3.3 V source to PA0, common GND |
| `11_i2c_scan` | PB6 SCL and PB7 SDA; each pulled up to 3.3 V |
| `12_spi_loopback` | PA7 MOSI directly to PA6 MISO; do not use LCD concurrently |
| `19_dac_wave` | High-impedance scope/meter on PA4, common GND |
| `25_jtag_pin_release` | PB3 directly to PB4; do not expect live JTAG |
| `28_i2s_clock` | Logic analyzer: PA15 WS, PB3 CK, PB5 SD, common GND |
| `30_epaper_mh_et_live` | PB15 DIN, PB13 CLK, PA4 CS, PA3 DC, PB10 RST, PB11 BUSY, 3.3 V and GND |

## Sharing rules

Rust's typed GPIO ownership prevents most accidental reuse within one binary,
but it cannot know about a board trace, external jumper, or another image.

- Run one example at a time.
- Never run `12_spi_loopback` while relying on the on-board LCD.
- Never attach a JTAG probe to pins used by `25_jtag_pin_release` or
  `28_i2s_clock`; those examples deliberately reclaim the pins.
- PA2 serial activity visibly affects the blue LED in `04_uart_echo`.
- A real CAN bus needs a transceiver. Do not wire MCU CAN TX/RX directly to
  CANH/CANL.
- ADC/DAC pins must not be driven by a second push-pull source.
- `30_epaper_mh_et_live` shares SPI1 with the microSD socket. Its firmware
  holds PB12/SD-CS high, but removing the card during initial testing further
  reduces wiring ambiguity.

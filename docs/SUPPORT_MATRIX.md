# Peripheral support and instance coverage

The GD32VF103CBT6 peripheral inventory comes from the vendor datasheet and PAC.
“Family test” means duplicated instances use the same HAL/PAC implementation;
the suite runs one representative instance or an on-board use of another.

| Hardware family | GD32VF103 resources | What the suite exercises | Rust boundary |
|---|---|---|---|
| CPU/core | RV32IMAC, `mcycle`, `mtime`, WFI | Cycle counter, coherent core timer, sleep/wake | HAL/PAC |
| Interrupts | ECLIC, core software/timer IRQs | Vectored EXTI and timer interrupts | HAL |
| Clock/reset | RCU, 8 MHz HXTAL, 32.768 kHz LXTAL | 108 MHz setup, peripheral gates/resets, RTC source | HAL/PAC |
| GPIO/AFIO | Ports A-E in die/PAC; package-dependent pins | Input, output, pulls, analog, alternate function, JTAG release | HAL |
| EXTI | GPIO lines 0-15, LVD, RTC, USB wake | PB5 falling-edge interrupt | HAL |
| DMA | DMA0 (7 ch), DMA1 (5 ch) | DMA0 CH0 ADC transfer; shared DMA API compiles for both blocks | HAL |
| ADC | ADC0 and ADC1, 12 bit | ADC0 external channel, temperature/Vref, DMA | HAL family test |
| DAC | DAC0/PA4 and DAC1/PA5 | DAC0 sawtooth; same dual-DAC PAC block | PAC family test |
| Timers | TIMER0 advanced; TIMER1-4 general; TIMER5-6 basic | Periodic poll, interrupt, PWM; common HAL covers all seven | HAL family test |
| Watchdogs | FWDGT and WWDGT | Both watchdog types, including intentional reset | HAL + PAC |
| RTC/BKP | RTC, backup registers, tamper domain | LXTAL seconds counter and backup-domain enable | HAL |
| Serial | USART0-2, UART3-4 | USART0 console, USART1 echo; shared USART HAL covers 0-2 | HAL family test; UART3/4 remain PAC-only |
| I2C | I2C0 and I2C1 | I2C0 master scan; same HAL implementation covers I2C1 | HAL family test |
| SPI | SPI0, SPI1, SPI2 | SPI0 loopback, SPI0 LCD, SPI1 microSD, SPI2 I2S registers | HAL/BSP/PAC |
| I2S | I2S1 and I2S2 multiplexed with SPI1/2 | I2S2 16-bit stereo zero stream and clock pins | PAC family test |
| CAN | CAN0 and CAN1 | CAN0 internal loopback; shared register design and filter bank | PAC family test |
| USB FS OTG | Device/host/OTG core | AHB clock and core-ID register only | PAC probe |
| CRC | Fixed CRC-32 polynomial | Hardware/software comparison | PAC |
| Flash | FMC, option bytes, signature | Read-only PID/options/protection, flash/SRAM size, UID | HAL/PAC probe |
| Power | PMU, sleep/deep-sleep/standby | Safe WFI sleep and interrupt wake | Partial PAC test |
| Debug | 4-wire JTAG, DBG freeze controls | JTAG pin release; FWDGT freeze under debugger | HAL |
| EXMC | External memory controller | API compile probe only | Not routed by Longan Nano LQFP48 |

## Tested external module

| Module | Interface | Coverage | Example |
|---|---|---|---|
| MH-ET LIVE first-generation 1.54-inch monochrome e-paper, 200×200, SSD1608/IL3820-compatible | SPI1 plus CS/DC/RST/BUSY | Reset, controller setup, full RAM write, LUT load, full refresh, busy timeout, sleep | `30_epaper_mh_et_live` |

Tri-color MH-ET LIVE panels and the 152×152 yellow variant use different RAM
planes and/or controller sequences. They are intentionally rejected by the
compatibility checklist rather than treated as interchangeable.

## Board-mounted peripherals

| Board hardware | Pins | Example |
|---|---|---|
| RGB LED, active low | PC13 red, PA1 green, PA2 blue | `00_rgb_led` |
| ST7735S 160×80 LCD | SPI0 PA5/PA6/PA7; PB2 CS, PB0 DC, PB1 reset | `13_lcd_graphics` |
| microSD/TF slot | SPI1 PB13/PB14/PB15; PB12 CS | `14_sdcard_read_write` |
| USB-C | Native USB D+/D− and ROM DFU bootloader | `22_usb_register_probe` (register only) |
| BOOT0 and RESET buttons | Boot strap and reset, not ordinary user buttons | DFU/recovery only |
| 8 MHz crystal | HXTAL | Most clocked examples |
| 32.768 kHz crystal | LXTAL | `15_rtc_counter` |

## Deliberate limits

- There is no maintained, published Rust USB class driver in this stack. The
  USB example does not pretend that reading the PAC is equivalent to correct
  enumeration.
- EXMC needs a larger package's PD/PE bus pins and cannot be electrically
  exercised on the Longan Nano's CBT6/LQFP48 routing.
- Deep sleep and standby alter reset/wakeup behavior. The suite uses reversible
  WFI sleep; production PMU policies belong in an application-specific test.
- UART3/4 and advanced serial modes (LIN, IrDA, smart-card) are PAC-only in the
  released HAL. USART asynchronous operation is covered at family level.
- Timer input capture, quadrature encoder, complementary PWM/dead time, ADC
  injected conversions, CAN error states, USB host mode, and other modes are
  configurations of covered peripheral families, not separate board
  peripherals. Add product-specific fixtures before treating them as qualified.

//! Board-level facts that are easy to confuse with generic GD32VF103 pins.

/// CPU/system clock used by examples that select the board's 8 MHz crystal.
pub const SYSTEM_CLOCK_HZ: u32 = 108_000_000;
pub const EXTERNAL_CRYSTAL_HZ: u32 = 8_000_000;
pub const FLASH_BYTES: usize = 128 * 1024;
pub const SRAM_BYTES: usize = 32 * 1024;
pub const LCD_WIDTH: u32 = 160;
pub const LCD_HEIGHT: u32 = 80;

/// Active-low RGB LED pins.
pub const LED_RED: &str = "PC13";
pub const LED_GREEN: &str = "PA1";
pub const LED_BLUE: &str = "PA2";

/// On-board ST7735S display wiring (SPI0).
pub const LCD_PINS: &[&str] = &[
    "PA5/SCK", "PA6/MISO", "PA7/MOSI", "PB2/CS", "PB0/DC", "PB1/RST",
];

/// On-board microSD socket wiring (SPI1).
pub const SDCARD_PINS: &[&str] = &["PB13/SCK", "PB14/MISO", "PB15/MOSI", "PB12/CS"];

/// USART0 pins used by the board-support crate's console.
pub const CONSOLE_PINS: &[&str] = &["PA9/TX", "PA10/RX"];

/// Pins held by JTAG until explicitly released through AFIO.
pub const JTAG_PINS: &[&str] = &[
    "PA13/JTMS",
    "PA14/JTCK",
    "PA15/JTDI",
    "PB3/JTDO",
    "PB4/NJTRST",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SupportLevel {
    BoardSupport,
    Hal,
    Pac,
    CompileProbe,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Capability {
    pub peripheral: &'static str,
    pub support: SupportLevel,
    pub example: &'static str,
}

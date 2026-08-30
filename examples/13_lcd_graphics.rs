#![no_std]
#![no_main]

use embedded_graphics::{
    mono_font::{ascii::FONT_6X10, MonoTextStyle},
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{Circle, PrimitiveStyle, Rectangle},
    text::Text,
};
use longan_nano::hal::{pac, prelude::*};
use longan_nano::{lcd, lcd_pins};
use panic_halt as _;
use riscv_rt::entry;

#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();
    let mut rcu = dp
        .RCU
        .configure()
        .ext_hf_clock(8.mhz())
        .sysclk(108.mhz())
        .freeze();
    let mut afio = dp.AFIO.constrain(&mut rcu);
    let gpioa = dp.GPIOA.split(&mut rcu);
    let gpiob = dp.GPIOB.split(&mut rcu);
    let pins = lcd_pins!(gpioa, gpiob);
    let mut display = lcd::configure(dp.SPI0, pins, &mut afio, &mut rcu);

    display.clear(Rgb565::BLACK).unwrap();
    Rectangle::new(Point::new(0, 0), Size::new(160, 80))
        .into_styled(PrimitiveStyle::with_stroke(Rgb565::WHITE, 1))
        .draw(&mut display)
        .unwrap();
    Circle::new(Point::new(8, 16), 40)
        .into_styled(PrimitiveStyle::with_fill(Rgb565::BLUE))
        .draw(&mut display)
        .unwrap();
    Text::new(
        "Rust + GD32V",
        Point::new(56, 40),
        MonoTextStyle::new(&FONT_6X10, Rgb565::GREEN),
    )
    .draw(&mut display)
    .unwrap();
    Text::new(
        "LCD PASS",
        Point::new(56, 58),
        MonoTextStyle::new(&FONT_6X10, Rgb565::YELLOW),
    )
    .draw(&mut display)
    .unwrap();
    loop {
        unsafe { riscv::asm::wfi() };
    }
}

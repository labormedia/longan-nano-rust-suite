#![no_std]
#![no_main]

//! Jumper PA7 (MOSI) to PA6 (MISO). PA5 is SCK. This uses the LCD's SPI0
//! signals, so remove/disable the display while performing the loopback test.

use embedded_hal::blocking::spi::Transfer;
use longan_nano::hal::{
    pac,
    prelude::*,
    spi::{Spi, MODE_0},
};
use longan_nano::{sprintln, stdout};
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
    stdout::configure(
        dp.USART0,
        gpioa.pa9,
        gpioa.pa10,
        115_200.bps(),
        &mut afio,
        &mut rcu,
    );
    let pins = (
        gpioa.pa5.into_alternate_push_pull(),
        gpioa.pa6.into_floating_input(),
        gpioa.pa7.into_alternate_push_pull(),
    );
    let mut spi = Spi::spi0(dp.SPI0, pins, &mut afio, MODE_0, 1.mhz(), &mut rcu);
    let expected = [0x00, 0x55, 0xaa, 0xff];
    let mut data = expected;

    match spi.transfer(&mut data) {
        Ok(received) if received == expected => sprintln!("SPI0 loopback PASS"),
        Ok(received) => sprintln!("SPI0 loopback FAIL: {:02x?}", received),
        Err(_) => sprintln!("SPI0 peripheral error"),
    }
    loop {
        unsafe { riscv::asm::wfi() };
    }
}

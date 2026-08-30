#![no_std]
#![no_main]

//! USART1 echo test on PA2 (TX) and PA3 (RX), 115200 8-N-1. PA2 is also the
//! on-board blue LED signal, so the blue LED flickers during transmission.

use embedded_hal::serial::{Read, Write};
use longan_nano::hal::{
    pac,
    prelude::*,
    serial::{Config, Serial},
};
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
    let serial = Serial::new(
        dp.USART1,
        (gpioa.pa2, gpioa.pa3),
        Config::default().baudrate(115_200.bps()),
        &mut afio,
        &mut rcu,
    );
    let (mut tx, mut rx) = serial.split();

    loop {
        let byte = nb::block!(rx.read()).unwrap();
        nb::block!(tx.write(byte)).unwrap();
        nb::block!(tx.flush()).unwrap();
    }
}

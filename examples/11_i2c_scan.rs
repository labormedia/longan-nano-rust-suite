#![no_std]
#![no_main]

//! I2C0 on PB6=SCL and PB7=SDA. Add 2.2k..4.7k pull-ups to 3.3 V. The HAL
//! has no zero-byte address probe, so this scanner attempts a one-byte read.

use embedded_hal::blocking::i2c::Read;
use longan_nano::hal::{
    i2c::{BlockingI2c, Mode},
    pac,
    prelude::*,
};
use longan_nano::{sprint, sprintln, stdout};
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
    stdout::configure(
        dp.USART0,
        gpioa.pa9,
        gpioa.pa10,
        115_200.bps(),
        &mut afio,
        &mut rcu,
    );
    let scl = gpiob.pb6.into_alternate_open_drain();
    let sda = gpiob.pb7.into_alternate_open_drain();
    let mut i2c = BlockingI2c::i2c0(
        dp.I2C0,
        (scl, sda),
        &mut afio,
        Mode::standard(100.khz()),
        &mut rcu,
        1000,
        3,
        1000,
        1000,
    );

    sprintln!("I2C addresses responding on PB6/PB7:");
    for address in 0x08_u8..=0x77 {
        let mut byte = [0_u8];
        if i2c.read(address, &mut byte).is_ok() {
            sprint!(" 0x{:02x}", address);
        }
    }
    sprintln!();
    loop {
        unsafe { riscv::asm::wfi() };
    }
}

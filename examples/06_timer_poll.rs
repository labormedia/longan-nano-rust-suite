#![no_std]
#![no_main]

use embedded_hal::timer::CountDown;
use longan_nano::hal::{pac, prelude::*, timer::Timer};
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
    let mut timer = Timer::timer5(dp.TIMER5, 2.hz(), &mut rcu);
    let mut ticks = 0_u32;

    loop {
        nb::block!(timer.wait()).unwrap();
        ticks = ticks.wrapping_add(1);
        sprintln!("TIMER5 tick {}", ticks);
    }
}

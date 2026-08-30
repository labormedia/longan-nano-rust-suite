#![no_std]
#![no_main]

use longan_nano::hal::{delay::McycleDelay, pac, prelude::*};
use longan_nano::led::{rgb, Led};
use panic_halt as _;
use riscv_rt::entry;

#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();
    let mut rcu = dp.RCU.configure().freeze();
    let gpioa = dp.GPIOA.split(&mut rcu);
    let gpioc = dp.GPIOC.split(&mut rcu);
    let (mut red, mut green, mut blue) = rgb(gpioc.pc13, gpioa.pa1, gpioa.pa2);
    let mut delay = McycleDelay::new(&rcu.clocks);

    red.off();
    green.off();
    blue.off();
    loop {
        red.on();
        delay.delay_ms(300_u32);
        red.off();
        green.on();
        delay.delay_ms(300_u32);
        green.off();
        blue.on();
        delay.delay_ms(300_u32);
        blue.off();
    }
}

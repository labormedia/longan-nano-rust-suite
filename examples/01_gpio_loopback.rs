#![no_std]
#![no_main]

//! Wire PA0 to PB5. The red LED follows the level driven on PA0; removing the
//! jumper makes PB5 read high through its pull-up and the LED reports failure.

use embedded_hal::digital::v2::{InputPin, OutputPin};
use longan_nano::hal::{delay::McycleDelay, pac, prelude::*};
use longan_nano::led::{Led, RED};
use panic_halt as _;
use riscv_rt::entry;

#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();
    let mut rcu = dp.RCU.configure().freeze();
    let gpioa = dp.GPIOA.split(&mut rcu);
    let gpiob = dp.GPIOB.split(&mut rcu);
    let gpioc = dp.GPIOC.split(&mut rcu);
    let mut output = gpioa.pa0.into_push_pull_output();
    let input = gpiob.pb5.into_pull_up_input();
    let mut red = RED::new(gpioc.pc13);
    let mut delay = McycleDelay::new(&rcu.clocks);

    loop {
        output.set_low().unwrap();
        delay.delay_ms(1_u32);
        if input.is_low().unwrap() {
            red.on()
        } else {
            red.off()
        }
        delay.delay_ms(400_u32);

        output.set_high().unwrap();
        delay.delay_ms(1_u32);
        if input.is_high().unwrap() {
            red.off()
        } else {
            red.on()
        }
        delay.delay_ms(400_u32);
    }
}

#![no_std]
#![no_main]

//! Disables JTAG and reclaims PA13..PA15/PB3/PB4. This immediately disconnects
//! an attached JTAG debugger until reset. Jumper PB3 to PB4 for the loopback.

use embedded_hal::digital::v2::{InputPin, OutputPin};
use longan_nano::hal::{delay::McycleDelay, pac, prelude::*};
use longan_nano::led::{Led, RED};
use panic_halt as _;
use riscv_rt::entry;

#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();
    let mut rcu = dp.RCU.configure().freeze();
    let mut afio = dp.AFIO.constrain(&mut rcu);
    let gpioa = dp.GPIOA.split(&mut rcu);
    let gpiob = dp.GPIOB.split(&mut rcu);
    let gpioc = dp.GPIOC.split(&mut rcu);
    let (_pa13, _pa14, _pa15, pb3, pb4) =
        afio.disable_jtag(gpioa.pa13, gpioa.pa14, gpioa.pa15, gpiob.pb3, gpiob.pb4);
    let mut output = pb3.into_push_pull_output();
    let input = pb4.into_pull_up_input();
    let mut red = RED::new(gpioc.pc13);
    let mut delay = McycleDelay::new(&rcu.clocks);

    loop {
        output.set_low().unwrap();
        delay.delay_ms(1_u32);
        if input.is_low().unwrap() {
            red.off()
        } else {
            red.on()
        }
        delay.delay_ms(250_u32);
        output.set_high().unwrap();
        delay.delay_ms(1_u32);
        if input.is_high().unwrap() {
            red.off()
        } else {
            red.on()
        }
        delay.delay_ms(250_u32);
    }
}

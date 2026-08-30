#![no_std]
#![no_main]

//! Connect an LED and series resistor from PA0 to GND. TIMER1 channel 0 varies
//! duty cycle from 0 to 100 percent and back.

use embedded_hal::Pwm;
use longan_nano::hal::{
    delay::McycleDelay,
    pac,
    prelude::*,
    pwm::{Channel, NoRemap, PwmTimer},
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
    let pa0 = gpioa.pa0.into_alternate_push_pull();
    let mut pwm = PwmTimer::<pac::TIMER1, NoRemap>::new::<NoRemap>(
        dp.TIMER1,
        (Some(&pa0), None, None, None),
        &mut rcu,
        &mut afio,
    );
    pwm.set_period(1.khz());
    pwm.enable(Channel::CH0);
    let max = pwm.get_max_duty();
    let mut delay = McycleDelay::new(&rcu.clocks);

    loop {
        for step in 0..=100_u32 {
            pwm.set_duty(Channel::CH0, (u32::from(max) * step / 100) as u16);
            delay.delay_ms(8_u32);
        }
        for step in (0..=100_u32).rev() {
            pwm.set_duty(Channel::CH0, (u32::from(max) * step / 100) as u16);
            delay.delay_ms(8_u32);
        }
    }
}

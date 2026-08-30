#![no_std]
#![no_main]

//! Feed PA0 with 0..3.3 V. Never exceed VDDA or drive the pin while unpowered.

use embedded_hal::adc::OneShot;
use longan_nano::hal::{adc::Adc, delay::McycleDelay, pac, prelude::*};
use longan_nano::{sprintln, stdout};
use longan_nano_rust_suite::util::adc_to_millivolts;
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
    let mut input = gpioa.pa0.into_analog();
    let mut adc = Adc::adc0(dp.ADC0, &mut rcu);
    let mut delay = McycleDelay::new(&rcu.clocks);

    loop {
        let sample: u16 = nb::block!(adc.read(&mut input)).unwrap();
        sprintln!("ADC0={} ~{}mV", sample, adc_to_millivolts(sample, 3300));
        delay.delay_ms(500_u32);
    }
}

#![no_std]
#![no_main]

use longan_nano::hal::{adc::Adc, delay::McycleDelay, pac, prelude::*};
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
    let mut adc = Adc::adc0(dp.ADC0, &mut rcu);
    let mut delay = McycleDelay::new(&rcu.clocks);

    loop {
        let vref = adc.read_vref();
        let temperature = adc.read_temp();
        sprintln!("Vref ADC={} estimated die temp={}C", vref, temperature);
        delay.delay_ms(1000_u32);
    }
}

#![no_std]
#![no_main]

//! DAC0 sawtooth on PA4. Observe with an oscilloscope or high-impedance meter.
//! The output is unbuffered only if DBOFF0 is set; this example keeps the
//! output buffer enabled and never drives PA4 as a digital pin.

use longan_nano::hal::{delay::McycleDelay, pac, prelude::*};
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
    let gpioa = dp.GPIOA.split(&mut rcu);
    let _dac_pin = gpioa.pa4.into_analog();
    unsafe {
        let registers = &*pac::RCU::ptr();
        registers.apb1en.modify(|_, w| w.dacen().set_bit());
        registers.apb1rst.modify(|_, w| w.dacrst().set_bit());
        registers.apb1rst.modify(|_, w| w.dacrst().clear_bit());
    }
    dp.DAC
        .ctl
        .write(|w| w.den0().set_bit().dboff0().clear_bit().dten0().clear_bit());
    let mut delay = McycleDelay::new(&rcu.clocks);

    loop {
        for value in (0_u16..=4095).step_by(32) {
            dp.DAC
                .dac0_r12dh
                .write(|w| unsafe { w.dac0_dh().bits(value) });
            delay.delay_us(50_u32);
        }
    }
}

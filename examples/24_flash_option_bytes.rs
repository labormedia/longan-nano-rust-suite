#![no_std]
#![no_main]

//! Read-only flash/option-byte inspection. This example never sends unlock
//! keys and never erases or programs flash.

use longan_nano::hal::{pac, prelude::*};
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
    let option = dp.FMC.obstat.read();
    sprintln!("FMC PID={:08x}", dp.FMC.pid.read().bits());
    sprintln!(
        "option error={} security={} user={:02x} data={:04x}",
        option.oberr().bit(),
        option.spc().bit(),
        option.user().bits(),
        option.data().bits()
    );
    sprintln!(
        "write-protect bitmap={:08x} (read-only test)",
        dp.FMC.wp.read().wp().bits()
    );
    loop {
        unsafe { riscv::asm::wfi() };
    }
}

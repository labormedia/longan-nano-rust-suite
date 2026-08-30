#![no_std]
#![no_main]

//! Starts WWDGT, legally refreshes it five times inside the configured window,
//! then stops refreshing. A repeating USART0 banner proves the reset occurred.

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
    sprintln!("WWDGT boot: five legal refreshes, then reset");

    unsafe {
        (*pac::RCU::ptr())
            .apb1en
            .modify(|_, w| w.wwdgten().set_bit())
    }
    dp.WWDGT.cfg.write(|w| {
        unsafe { w.psc().bits(0b11).win().bits(0x70) }
            .ewie()
            .clear_bit()
    });
    dp.WWDGT
        .ctl
        .write(|w| unsafe { w.cnt().bits(0x7f) }.wdgten().set_bit());

    for _ in 0..5 {
        while dp.WWDGT.ctl.read().cnt().bits() >= 0x70 {}
        dp.WWDGT
            .ctl
            .write(|w| unsafe { w.cnt().bits(0x7f) }.wdgten().set_bit());
    }
    loop {
        unsafe { riscv::asm::wfi() };
    }
}

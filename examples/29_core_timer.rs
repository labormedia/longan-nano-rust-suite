#![no_std]
#![no_main]

//! Reads the Nuclei core-local `mtime` counter coherently across its two
//! 32-bit halves and confirms that it advances during a 100 ms delay.

use longan_nano::hal::{delay::McycleDelay, pac, prelude::*};
use longan_nano::{sprintln, stdout};
use panic_halt as _;
use riscv_rt::entry;

fn read_mtime(timer: &pac::CTIMER) -> u64 {
    loop {
        let high_before = timer.mtime_hi.read().bits();
        let low = timer.mtime_lo.read().bits();
        let high_after = timer.mtime_hi.read().bits();
        if high_before == high_after {
            return (u64::from(high_before) << 32) | u64::from(low);
        }
    }
}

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
    let mut delay = McycleDelay::new(&rcu.clocks);
    let before = read_mtime(&dp.CTIMER);
    delay.delay_ms(100_u32);
    let after = read_mtime(&dp.CTIMER);
    sprintln!(
        "mtime before={} after={} delta={} {}",
        before,
        after,
        after.wrapping_sub(before),
        if after != before { "PASS" } else { "FAIL" }
    );
    loop {
        unsafe { riscv::asm::wfi() };
    }
}

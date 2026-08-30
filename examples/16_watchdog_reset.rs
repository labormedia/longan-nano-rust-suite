#![no_std]
#![no_main]

//! Feeds the watchdog for five seconds, then deliberately stops. A repeating
//! boot banner proves that FWDGT reset works.

use embedded_hal::watchdog::{Watchdog, WatchdogEnable};
use longan_nano::hal::{delay::McycleDelay, pac, prelude::*, watchdog::FreeWatchdog};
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
    let mut delay = McycleDelay::new(&rcu.clocks);
    let mut watchdog = FreeWatchdog::new(dp.FWDGT);
    watchdog.stop_on_debug(&dp.DBG, true);
    watchdog.start(1500.ms());
    sprintln!("watchdog boot; feeding five times");

    for count in 1..=5 {
        delay.delay_ms(1000_u32);
        watchdog.feed();
        sprintln!("feed {}", count);
    }
    sprintln!("feed stopped; reset expected");
    loop {
        unsafe { riscv::asm::wfi() };
    }
}

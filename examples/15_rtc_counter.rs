#![no_std]
#![no_main]

//! Uses the board's 32.768 kHz low-speed crystal. The RTC and backup-domain
//! counter can persist while VBAT remains powered.

use longan_nano::hal::{pac, prelude::*, rtc::Rtc};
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
    let mut pmu = dp.PMU;
    let mut backup = dp.BKP.configure(&mut rcu, &mut pmu);
    let mut rtc = Rtc::rtc(dp.RTC, &mut backup);
    rtc.set_time(0);

    loop {
        nb::block!(rtc.wait_second()).unwrap();
        sprintln!("RTC seconds: {}", rtc.current_time());
    }
}

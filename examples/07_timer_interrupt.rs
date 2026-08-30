#![no_std]
#![no_main]

use core::sync::atomic::{AtomicU32, Ordering};
use longan_nano::hal::{
    eclic::{EclicExt, Level, Priority, TriggerType},
    pac,
    prelude::*,
    timer::{Event, Timer},
};
use longan_nano::led::{Led, RED};
use panic_halt as _;
use riscv_rt::entry;

static TICKS: AtomicU32 = AtomicU32::new(0);

#[export_name = "TIMER5"]
pub extern "C" fn timer5_interrupt() {
    unsafe {
        (*pac::TIMER5::ptr())
            .intf
            .modify(|_, w| w.upif().clear_bit());
    }
    TICKS.fetch_add(1, Ordering::Relaxed);
}

#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();
    let mut rcu = dp.RCU.configure().freeze();
    let gpioc = dp.GPIOC.split(&mut rcu);
    let mut red = RED::new(gpioc.pc13);
    let mut timer = Timer::timer5(dp.TIMER5, 4.hz(), &mut rcu);
    timer.listen(Event::Update);

    pac::ECLIC::setup(
        pac::Interrupt::TIMER5,
        TriggerType::Level,
        Level::L1,
        Priority::P1,
    );
    unsafe {
        pac::ECLIC::unmask(pac::Interrupt::TIMER5);
        riscv::interrupt::enable();
    }
    let mut last = 0;
    loop {
        let ticks = TICKS.load(Ordering::Relaxed);
        if ticks != last {
            if ticks & 1 == 0 {
                red.off()
            } else {
                red.on()
            }
            last = ticks;
        }
    }
}

#![no_std]
#![no_main]

//! Demonstrates CPU sleep with WFI. TIMER6 wakes the core twice per second;
//! the red LED changes state in thread mode after each wakeup.

use core::sync::atomic::{AtomicBool, Ordering};
use longan_nano::hal::{
    eclic::{EclicExt, Level, Priority, TriggerType},
    pac,
    prelude::*,
    timer::{Event, Timer},
};
use longan_nano::led::{Led, RED};
use panic_halt as _;
use riscv_rt::entry;

static WOKE: AtomicBool = AtomicBool::new(false);

#[export_name = "TIMER6"]
pub extern "C" fn timer6_interrupt() {
    unsafe {
        (*pac::TIMER6::ptr())
            .intf
            .modify(|_, w| w.upif().clear_bit())
    }
    WOKE.store(true, Ordering::Release);
}

#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();
    let mut rcu = dp.RCU.configure().freeze();
    let gpioc = dp.GPIOC.split(&mut rcu);
    let mut red = RED::new(gpioc.pc13);
    let mut timer = Timer::timer6(dp.TIMER6, 2.hz(), &mut rcu);
    timer.listen(Event::Update);
    pac::ECLIC::setup(
        pac::Interrupt::TIMER6,
        TriggerType::Level,
        Level::L1,
        Priority::P1,
    );
    unsafe {
        pac::ECLIC::unmask(pac::Interrupt::TIMER6);
        riscv::interrupt::enable();
    }

    loop {
        unsafe { riscv::asm::wfi() };
        if WOKE.swap(false, Ordering::AcqRel) {
            if red.is_on() {
                red.off()
            } else {
                red.on()
            }
        }
    }
}

#![no_std]
#![no_main]

//! Non-enumerating USB FS smoke test. It enables the USB AHB register clock and
//! reads the Synopsys-compatible core ID, but intentionally does not connect
//! the pull-up or claim to be a USB class driver.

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
        .sysclk(96.mhz())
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
    unsafe {
        (*pac::RCU::ptr())
            .ahben
            .modify(|_, w| w.usbfsen().set_bit());
    }
    let core_id = dp.USBFS_GLOBAL.cid.read().cid().bits();
    sprintln!(
        "USBFS core ID={:08x} register probe {}",
        core_id,
        if core_id != 0 && core_id != u32::MAX {
            "PASS"
        } else {
            "FAIL"
        }
    );
    sprintln!("No enumeration attempted: use a tested USB device stack before enabling D+/D-");
    loop {
        unsafe { riscv::asm::wfi() };
    }
}

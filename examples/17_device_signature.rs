#![no_std]
#![no_main]

use longan_nano::hal::{pac, prelude::*, signature};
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
    let id = signature::device_id();
    sprintln!(
        "flash={} KiB SRAM={} KiB",
        signature::flash_size_kb(),
        signature::sram_size_kb()
    );
    sprintln!("device id={:08x}-{:08x}-{:08x}", id[0], id[1], id[2]);
    loop {
        unsafe { riscv::asm::wfi() };
    }
}

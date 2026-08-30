#![no_std]
#![no_main]

//! Compares the GD32VF103 fixed-polynomial CRC unit with a software reference.

use longan_nano::hal::{pac, prelude::*};
use longan_nano::{sprintln, stdout};
use longan_nano_rust_suite::util::crc32_mpeg2;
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
    unsafe { (*pac::RCU::ptr()).ahben.modify(|_, w| w.crcen().set_bit()) }

    let words = [0x1234_5678, 0x90ab_cdef, 0x0bad_f00d];
    dp.CRC.ctl.write(|w| w.rst().set_bit());
    for word in words {
        dp.CRC.data.write(|w| unsafe { w.data().bits(word) });
    }
    let hardware = dp.CRC.data.read().data().bits();
    let software = crc32_mpeg2(&words);
    sprintln!(
        "CRC hw={:08x} sw={:08x} {}",
        hardware,
        software,
        if hardware == software { "PASS" } else { "FAIL" }
    );
    loop {
        unsafe { riscv::asm::wfi() };
    }
}

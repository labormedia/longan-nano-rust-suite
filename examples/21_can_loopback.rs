#![no_std]
#![no_main]

//! CAN0 internal loopback. No transceiver is needed and no signal is driven on
//! the CAN pins. It sends standard ID 0x123 with eight known data bytes.

use longan_nano::hal::{pac, prelude::*};
use longan_nano::{sprintln, stdout};
use panic_halt as _;
use riscv::register::mcycle;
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
    unsafe {
        let registers = &*pac::RCU::ptr();
        registers.apb1en.modify(|_, w| w.can0en().set_bit());
        registers.apb1rst.modify(|_, w| w.can0rst().set_bit());
        registers.apb1rst.modify(|_, w| w.can0rst().clear_bit());
    }
    let can = dp.CAN0;

    can.ctl.modify(|_, w| w.iwmod().set_bit());
    while can.stat.read().iws().bit_is_clear() {}
    can.bt.write(|w| unsafe {
        w.baudpsc()
            .bits(11)
            .bs1()
            .bits(5)
            .bs2()
            .bits(1)
            .sjw()
            .bits(0)
            .lcmod()
            .set_bit()
            .scmod()
            .set_bit()
    });

    // One 32-bit mask filter accepting all frames into FIFO0.
    can.fctl.modify(|_, w| w.fld().set_bit());
    can.fmcfg.write(|w| unsafe { w.bits(0) });
    can.fscfg.write(|w| unsafe { w.bits(1) });
    can.fafifo.write(|w| unsafe { w.bits(0) });
    can.f0data0.write(|w| unsafe { w.bits(0) });
    can.f0data1.write(|w| unsafe { w.bits(0) });
    can.fw.write(|w| unsafe { w.bits(1) });
    can.fctl.modify(|_, w| w.fld().clear_bit());

    can.ctl.modify(|_, w| w.iwmod().clear_bit());
    while can.stat.read().iws().bit_is_set() {}
    can.tmp0.write(|w| unsafe { w.dlenc().bits(8) });
    can.tmdata00.write(|w| unsafe { w.bits(0x4433_2211) });
    can.tmdata10.write(|w| unsafe { w.bits(0x8877_6655) });
    can.tmi0
        .write(|w| unsafe { w.sfid_efid().bits(0x123) }.ten().set_bit());

    let started = mcycle::read64();
    while can.rfifo0.read().rfl0().bits() == 0
        && mcycle::read64().wrapping_sub(started) < 108_000_000
    {}
    if can.rfifo0.read().rfl0().bits() == 0 {
        sprintln!("CAN0 loopback TIMEOUT");
    } else {
        let id = can.rfifomi0.read().sfid_efid().bits();
        let data0 = can.rfifomdata00.read().bits();
        let data1 = can.rfifomdata10.read().bits();
        sprintln!(
            "CAN0 id={:03x} data={:08x}{:08x} {}",
            id,
            data1,
            data0,
            if id == 0x123 && data0 == 0x4433_2211 && data1 == 0x8877_6655 {
                "PASS"
            } else {
                "FAIL"
            }
        );
        can.rfifo0.modify(|_, w| w.rfd0().set_bit());
    }
    loop {
        unsafe { riscv::asm::wfi() };
    }
}

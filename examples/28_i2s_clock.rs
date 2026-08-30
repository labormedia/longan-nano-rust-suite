#![no_std]
#![no_main]

//! I2S2 master-transmit clock/data smoke test on PA15=WS, PB3=CK, PB5=SD.
//! It emits 16-bit stereo zero samples near 48 kHz. Disabling JTAG is required
//! to reclaim PA15/PB3; an attached debugger disconnects until reset.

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
    let gpiob = dp.GPIOB.split(&mut rcu);
    stdout::configure(
        dp.USART0,
        gpioa.pa9,
        gpioa.pa10,
        115_200.bps(),
        &mut afio,
        &mut rcu,
    );
    sprintln!("I2S2 zero stream: WS=PA15 CK=PB3 SD=PB5; JTAG now disabled");

    let (_pa13, _pa14, pa15, pb3, _pb4) =
        afio.disable_jtag(gpioa.pa13, gpioa.pa14, gpioa.pa15, gpiob.pb3, gpiob.pb4);
    let _ws = pa15.into_alternate_push_pull();
    let _ck = pb3.into_alternate_push_pull();
    let _sd = gpiob.pb5.into_alternate_push_pull();
    unsafe {
        let registers = &*pac::RCU::ptr();
        registers.apb1en.modify(|_, w| w.spi2en().set_bit());
        registers.apb1rst.modify(|_, w| w.spi2rst().set_bit());
        registers.apb1rst.modify(|_, w| w.spi2rst().clear_bit());
    }
    dp.SPI2.i2spsc.write(|w| {
        unsafe { w.div().bits(17) }
            .of()
            .set_bit()
            .mckoen()
            .clear_bit()
    });
    dp.SPI2.i2sctl.write(|w| unsafe {
        w.i2ssel()
            .set_bit()
            .i2sopmod()
            .bits(0b10)
            .i2sstd()
            .bits(0b00)
            .dtlen()
            .bits(0b00)
            .chlen()
            .clear_bit()
            .ckpl()
            .clear_bit()
            .i2sen()
            .set_bit()
    });

    loop {
        if dp.SPI2.stat.read().tbe().bit_is_set() {
            dp.SPI2.data.write(|w| unsafe { w.spi_data().bits(0) });
        }
    }
}

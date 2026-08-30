#![no_std]
#![no_main]

//! The GD32VF103 peripheral includes EXMC, and the HAL exposes it, but the
//! Longan Nano's 48-pin package/headers do not expose the required PD/PE bus.
//! This compile/runtime metadata probe does not enable EXMC or touch memory.

use longan_nano::hal::{
    exmc::{DataBusWidth, ExmcConfiguration, ExmcTimingConfiguration, MemoryType, NwaitPolarity},
    pac,
    prelude::*,
};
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
    let _configuration = ExmcConfiguration {
        async_wait_enabled: false,
        nwait_signal_enabled: false,
        memory_write_enabled: true,
        nwait_polarity: NwaitPolarity::ActiveLow,
        databus_width: DataBusWidth::Width8Bits,
        memory_type: MemoryType::SRAM,
        address_data_mux_enabled: false,
    };
    let _timing = ExmcTimingConfiguration::default();
    sprintln!("EXMC API compile PASS; hardware test N/A on Longan Nano LQFP48");
    loop {
        unsafe { riscv::asm::wfi() };
    }
}

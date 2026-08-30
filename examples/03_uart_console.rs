#![no_std]
#![no_main]

//! Connect a 3.3 V USB-UART adapter: PA9 -> adapter RX, PA10 <- adapter TX,
//! and GND -> GND. Open 115200 8-N-1.

use longan_nano::hal::{delay::McycleDelay, pac, prelude::*};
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
    let mut heartbeat = 0_u32;

    sprintln!("Longan Nano USART0 console ready");
    loop {
        sprintln!("heartbeat {}", heartbeat);
        heartbeat = heartbeat.wrapping_add(1);
        delay.delay_ms(1000_u32);
    }
}

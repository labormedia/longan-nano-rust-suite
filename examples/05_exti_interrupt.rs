#![no_std]
#![no_main]

//! Connect a normally-open button between PB5 and GND. Each falling edge is
//! counted by the EXTI5_9 interrupt and printed on USART0.

use core::sync::atomic::{AtomicU32, Ordering};
use longan_nano::hal::{
    eclic::{EclicExt, Level, Priority, TriggerType},
    exti::{Exti, ExtiLine, TriggerEdge},
    pac,
    prelude::*,
};
use longan_nano::{sprintln, stdout};
use panic_halt as _;
use riscv_rt::entry;

static EDGES: AtomicU32 = AtomicU32::new(0);

#[export_name = "EXTI_LINE9_5"]
pub extern "C" fn exti5_9() {
    let line = ExtiLine::from_gpio_line(5).unwrap();
    Exti::clear(line);
    EDGES.fetch_add(1, Ordering::Relaxed);
}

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

    let button = gpiob.pb5.into_pull_up_input();
    afio.extiss(button.port(), button.pin_number());
    let line = ExtiLine::from_gpio_line(button.pin_number()).unwrap();
    let mut exti = Exti::new(dp.EXTI);
    exti.listen(line, TriggerEdge::Falling);

    pac::ECLIC::setup(
        pac::Interrupt::EXTI_LINE9_5,
        TriggerType::Level,
        Level::L1,
        Priority::P1,
    );
    unsafe {
        pac::ECLIC::unmask(pac::Interrupt::EXTI_LINE9_5);
        riscv::interrupt::enable();
    }
    let mut last = u32::MAX;
    loop {
        let now = EDGES.load(Ordering::Relaxed);
        if now != last {
            sprintln!("EXTI edges: {}", now);
            last = now;
        }
    }
}

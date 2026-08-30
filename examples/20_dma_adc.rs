#![no_std]
#![no_main]

//! Captures 32 PA0 ADC samples through DMA0 channel 0, then prints the first,
//! last, minimum, and maximum readings.

use longan_nano::hal::{
    adc::Adc,
    dma::{DmaExt, ReadDma},
    pac,
    prelude::*,
};
use longan_nano::{sprintln, stdout};
use panic_halt as _;
use riscv_rt::entry;

static mut SAMPLES: [u16; 32] = [0; 32];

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
    let input = gpioa.pa0.into_analog();
    let channels = dp.DMA0.split(&mut rcu);
    let adc = Adc::adc0(dp.ADC0, &mut rcu);
    let adc_dma = adc.with_dma(input, channels.1);
    let buffer = unsafe { &mut *core::ptr::addr_of_mut!(SAMPLES) };
    let transfer = adc_dma.read(buffer);
    let (samples, _adc_dma) = transfer.wait();
    let mut min = u16::MAX;
    let mut max = 0_u16;
    for sample in samples.iter() {
        min = min.min(*sample);
        max = max.max(*sample);
    }
    sprintln!(
        "ADC DMA PASS first={} last={} min={} max={}",
        samples[0],
        samples[31],
        min,
        max
    );
    loop {
        unsafe { riscv::asm::wfi() };
    }
}

#![no_std]
#![no_main]

//! Destructive only to `/RUSTTEST.TXT` on the first FAT volume. Existing
//! content in that file is replaced; other files are left untouched.

use embedded_sdmmc::{Mode, VolumeIdx};
use longan_nano::hal::{pac, prelude::*};
use longan_nano::{sdcard, sdcard_pins, sprintln, stdout};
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
    let gpiob = dp.GPIOB.split(&mut rcu);
    let pins = sdcard_pins!(gpiob);
    let mut card = sdcard::configure(dp.SPI1, pins, sdcard::SdCardFreq::Safe, &mut rcu);

    if card.device().init().is_err() {
        sprintln!("microSD init FAIL");
        loop {
            unsafe { riscv::asm::wfi() };
        }
    }
    let size = card.device().card_size_bytes().unwrap_or(0);
    sprintln!("microSD capacity {} MB", size / 1_000_000);
    let mut volume = card.get_volume(VolumeIdx(0)).unwrap();
    let root = card.open_root_dir(&volume).unwrap();
    let payload = b"Longan Nano Rust microSD PASS\r\n";
    let mut file = card
        .open_file_in_dir(
            &mut volume,
            &root,
            "RUSTTEST.TXT",
            Mode::ReadWriteCreateOrTruncate,
        )
        .unwrap();
    let written = card.write(&mut volume, &mut file, payload).unwrap();
    card.close_file(&volume, file).unwrap();

    let mut file = card
        .open_file_in_dir(&mut volume, &root, "RUSTTEST.TXT", Mode::ReadOnly)
        .unwrap();
    let mut buffer = [0_u8; 64];
    let read = card.read(&volume, &mut file, &mut buffer).unwrap();
    card.close_file(&volume, file).unwrap();
    sprintln!(
        "microSD {} ({} bytes)",
        if written == read && &buffer[..read] == payload {
            "PASS"
        } else {
            "FAIL"
        },
        read
    );
    loop {
        unsafe { riscv::asm::wfi() };
    }
}

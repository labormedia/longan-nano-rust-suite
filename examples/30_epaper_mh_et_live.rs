#![no_std]
#![no_main]

//! MH-ET LIVE first-generation 1.54-inch monochrome e-paper test.
//!
//! This is for the 200x200 SSD1608/IL3820-compatible black/white module in
//! 4-wire SPI mode. It does not support the 152x152 yellow/black/white or other
//! tri-color revisions. See `docs/EPAPER_MH_ET_LIVE.md` before wiring it.

use embedded_hal::{
    blocking::{delay::DelayMs, spi::Write as SpiWrite},
    digital::v2::{InputPin, OutputPin},
};
use longan_nano::hal::{
    delay::McycleDelay,
    pac,
    prelude::*,
    spi::{Spi, MODE_0},
};
use longan_nano::{sprintln, stdout};
use longan_nano_rust_suite::util::{
    mhet_live_epaper_test_line, MH_ET_LIVE_EPAPER_BYTES_PER_ROW, MH_ET_LIVE_EPAPER_HEIGHT,
};
use panic_halt as _;
use riscv_rt::entry;

// Full-update waveform from the MIT-licensed MH-ET LIVE/Waveshare reference
// driver for the first-generation 200x200 monochrome module, reviewed at
// vendor repository commit 4f6dddaca6a11a091129be4ecf770815917e8f80.
const LUT_FULL_UPDATE: [u8; 30] = [
    0x02, 0x02, 0x01, 0x11, 0x12, 0x12, 0x22, 0x22, 0x66, 0x69, 0x69, 0x59, 0x58, 0x99, 0x99, 0x88,
    0x00, 0x00, 0x00, 0x00, 0xf8, 0xb4, 0x13, 0x51, 0x35, 0x51, 0x51, 0x19, 0x01, 0x00,
];

struct Epaper<SPI, CS, DC, RST, BUSY> {
    spi: SPI,
    cs: CS,
    dc: DC,
    reset: RST,
    busy: BUSY,
}

impl<SPI, CS, DC, RST, BUSY> Epaper<SPI, CS, DC, RST, BUSY>
where
    SPI: SpiWrite<u8>,
    CS: OutputPin,
    DC: OutputPin,
    RST: OutputPin,
    BUSY: InputPin,
{
    fn new(spi: SPI, mut cs: CS, dc: DC, mut reset: RST, busy: BUSY) -> Self {
        let _ = cs.set_high();
        let _ = reset.set_high();
        Self {
            spi,
            cs,
            dc,
            reset,
            busy,
        }
    }

    fn command(&mut self, command: u8) -> Result<(), SPI::Error> {
        let _ = self.dc.set_low();
        let _ = self.cs.set_low();
        let result = self.spi.write(&[command]);
        let _ = self.cs.set_high();
        result
    }

    fn data(&mut self, data: &[u8]) -> Result<(), SPI::Error> {
        let _ = self.dc.set_high();
        let _ = self.cs.set_low();
        let result = self.spi.write(data);
        let _ = self.cs.set_high();
        result
    }

    fn command_data(&mut self, command: u8, data: &[u8]) -> Result<(), SPI::Error> {
        self.command(command)?;
        self.data(data)
    }

    fn wait_until_idle<D: DelayMs<u32>>(&self, delay: &mut D) -> bool {
        // Vendor reference: BUSY is high while the controller is working.
        for _ in 0..1_000 {
            if self.busy.is_high().ok() == Some(false) {
                return true;
            }
            delay.delay_ms(10);
        }
        false
    }

    fn hardware_reset<D: DelayMs<u32>>(&mut self, delay: &mut D) {
        let _ = self.reset.set_low();
        delay.delay_ms(200);
        let _ = self.reset.set_high();
        delay.delay_ms(200);
    }

    fn init<D: DelayMs<u32>>(&mut self, delay: &mut D) -> Result<bool, SPI::Error> {
        self.hardware_reset(delay);

        // 200 gates, GD=SM=TB=0.
        self.command_data(0x01, &[0xc7, 0x00, 0x00])?;
        self.command_data(0x0c, &[0xd7, 0xd6, 0x9d])?;
        self.command_data(0x2c, &[0xa8])?;
        self.command_data(0x3a, &[0x1a])?;
        self.command_data(0x3b, &[0x08])?;
        // X increments first, then Y increments.
        self.command_data(0x11, &[0x03])?;
        self.command_data(0x32, &LUT_FULL_UPDATE)?;
        self.set_full_window()?;

        Ok(self.wait_until_idle(delay))
    }

    fn set_full_window(&mut self) -> Result<(), SPI::Error> {
        self.command_data(0x44, &[0x00, (MH_ET_LIVE_EPAPER_BYTES_PER_ROW - 1) as u8])?;
        self.command_data(0x45, &[0x00, 0x00, 0xc7, 0x00])?;
        self.command_data(0x4e, &[0x00])?;
        self.command_data(0x4f, &[0x00, 0x00])
    }

    fn write_test_pattern<D: DelayMs<u32>>(&mut self, delay: &mut D) -> Result<bool, SPI::Error> {
        self.set_full_window()?;
        if !self.wait_until_idle(delay) {
            return Ok(false);
        }

        self.command(0x24)?;
        let _ = self.dc.set_high();
        let _ = self.cs.set_low();

        let mut line = [0xff_u8; MH_ET_LIVE_EPAPER_BYTES_PER_ROW];
        let mut result = Ok(());
        for y in 0..MH_ET_LIVE_EPAPER_HEIGHT {
            mhet_live_epaper_test_line(y, &mut line);
            if let Err(error) = self.spi.write(&line) {
                result = Err(error);
                break;
            }
        }
        let _ = self.cs.set_high();
        result.map(|_| true)
    }

    fn refresh<D: DelayMs<u32>>(&mut self, delay: &mut D) -> Result<bool, SPI::Error> {
        self.command_data(0x22, &[0xc4])?;
        self.command(0x20)?;
        self.command(0xff)?;
        Ok(self.wait_until_idle(delay))
    }

    fn sleep<D: DelayMs<u32>>(&mut self, delay: &mut D) -> Result<(), SPI::Error> {
        self.command(0x10)?;
        let _ = self.wait_until_idle(delay);
        Ok(())
    }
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

    // The e-paper shares SPI1 with the on-board microSD socket. Keep its CS
    // high for the entire test so the card cannot drive MISO.
    let mut sd_cs = gpiob.pb12.into_push_pull_output();
    sd_cs.set_high().unwrap();
    let spi_pins = (
        gpiob.pb13.into_alternate_push_pull(),
        gpiob.pb14.into_floating_input(),
        gpiob.pb15.into_alternate_push_pull(),
    );
    let spi = Spi::spi1(dp.SPI1, spi_pins, MODE_0, 2.mhz(), &mut rcu);
    let cs = gpioa.pa4.into_push_pull_output();
    let dc = gpioa.pa3.into_push_pull_output();
    let reset = gpiob.pb10.into_push_pull_output();
    let busy = gpiob.pb11.into_floating_input();
    let mut delay = McycleDelay::new(&rcu.clocks);
    let mut epaper = Epaper::new(spi, cs, dc, reset, busy);

    sprintln!("MH-ET LIVE 1.54 monochrome e-paper test");
    sprintln!("initializing SSD1608-compatible controller...");
    match epaper.init(&mut delay) {
        Ok(true) => {}
        Ok(false) => {
            sprintln!("FAIL: BUSY did not become idle after initialization");
            idle();
        }
        Err(_) => {
            sprintln!("FAIL: SPI error during initialization");
            idle();
        }
    }

    match epaper.write_test_pattern(&mut delay) {
        Ok(true) => sprintln!("frame RAM written; starting full refresh"),
        Ok(false) => {
            sprintln!("FAIL: BUSY timeout before frame write");
            idle();
        }
        Err(_) => {
            sprintln!("FAIL: SPI error while writing frame RAM");
            idle();
        }
    }

    match epaper.refresh(&mut delay) {
        Ok(true) => sprintln!("PASS: refresh complete; border/X/checker pattern should be visible"),
        Ok(false) => sprintln!("FAIL: BUSY remained high for 10 seconds"),
        Err(_) => sprintln!("FAIL: SPI error while starting refresh"),
    }
    let _ = epaper.sleep(&mut delay);
    sprintln!("controller sleeping; image remains without continuous refresh power");
    idle()
}

fn idle() -> ! {
    loop {
        unsafe { riscv::asm::wfi() };
    }
}

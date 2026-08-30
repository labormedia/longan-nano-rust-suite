//! Machine-checkable coverage manifest used by host tests and documentation.

use crate::board::{Capability, SupportLevel::*};

pub const CAPABILITIES: &[Capability] = &[
    Capability {
        peripheral: "on-board RGB LED",
        support: BoardSupport,
        example: "00_rgb_led",
    },
    Capability {
        peripheral: "GPIO input/output",
        support: Hal,
        example: "01_gpio_loopback",
    },
    Capability {
        peripheral: "RISC-V mcycle delay",
        support: Hal,
        example: "02_delay_cycle_counter",
    },
    Capability {
        peripheral: "USART console",
        support: BoardSupport,
        example: "03_uart_console",
    },
    Capability {
        peripheral: "USART full duplex",
        support: Hal,
        example: "04_uart_echo",
    },
    Capability {
        peripheral: "EXTI and ECLIC",
        support: Hal,
        example: "05_exti_interrupt",
    },
    Capability {
        peripheral: "timer polling",
        support: Hal,
        example: "06_timer_poll",
    },
    Capability {
        peripheral: "timer interrupt",
        support: Hal,
        example: "07_timer_interrupt",
    },
    Capability {
        peripheral: "PWM",
        support: Hal,
        example: "08_pwm_fade",
    },
    Capability {
        peripheral: "external ADC channel",
        support: Hal,
        example: "09_adc_single",
    },
    Capability {
        peripheral: "temperature and Vref ADC",
        support: Hal,
        example: "10_adc_internal",
    },
    Capability {
        peripheral: "I2C master",
        support: Hal,
        example: "11_i2c_scan",
    },
    Capability {
        peripheral: "SPI master",
        support: Hal,
        example: "12_spi_loopback",
    },
    Capability {
        peripheral: "on-board ST7735S LCD",
        support: BoardSupport,
        example: "13_lcd_graphics",
    },
    Capability {
        peripheral: "on-board microSD",
        support: BoardSupport,
        example: "14_sdcard_read_write",
    },
    Capability {
        peripheral: "RTC and backup domain",
        support: Hal,
        example: "15_rtc_counter",
    },
    Capability {
        peripheral: "free watchdog",
        support: Hal,
        example: "16_watchdog_reset",
    },
    Capability {
        peripheral: "device signature",
        support: Hal,
        example: "17_device_signature",
    },
    Capability {
        peripheral: "hardware CRC",
        support: Pac,
        example: "18_crc_hardware",
    },
    Capability {
        peripheral: "DAC",
        support: Pac,
        example: "19_dac_wave",
    },
    Capability {
        peripheral: "DMA",
        support: Hal,
        example: "20_dma_adc",
    },
    Capability {
        peripheral: "CAN 2.0B",
        support: Pac,
        example: "21_can_loopback",
    },
    Capability {
        peripheral: "USB FS device registers",
        support: CompileProbe,
        example: "22_usb_register_probe",
    },
    Capability {
        peripheral: "sleep/WFI",
        support: Pac,
        example: "23_low_power_wfi",
    },
    Capability {
        peripheral: "flash controller and option bytes",
        support: CompileProbe,
        example: "24_flash_option_bytes",
    },
    Capability {
        peripheral: "JTAG pin release",
        support: Hal,
        example: "25_jtag_pin_release",
    },
    Capability {
        peripheral: "EXMC external bus",
        support: CompileProbe,
        example: "26_exmc_compile_probe",
    },
    Capability {
        peripheral: "window watchdog",
        support: Pac,
        example: "27_window_watchdog_reset",
    },
    Capability {
        peripheral: "I2S audio bus",
        support: Pac,
        example: "28_i2s_clock",
    },
    Capability {
        peripheral: "core mtime timer",
        support: Pac,
        example: "29_core_timer",
    },
    Capability {
        peripheral: "MH-ET LIVE 1.54-inch monochrome e-paper",
        support: Hal,
        example: "30_epaper_mh_et_live",
    },
];

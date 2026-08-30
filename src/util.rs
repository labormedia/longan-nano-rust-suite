//! Small, allocation-free conversion helpers shared by tests and examples.

/// Convert a right-aligned 12-bit ADC reading into millivolts.
pub const fn adc_to_millivolts(sample: u16, vref_mv: u32) -> u32 {
    (sample as u32 * vref_mv + 2047) / 4095
}

/// Scale an unsigned 12-bit value to the GD32VF103 DAC's right-aligned range.
pub const fn clamp_dac12(value: u16) -> u16 {
    if value > 4095 {
        4095
    } else {
        value
    }
}

/// Reference STM32-compatible CRC-32/MPEG-2 step for checking the CRC unit.
pub fn crc32_mpeg2(words: &[u32]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for word in words {
        crc ^= *word;
        for _ in 0..32 {
            crc = if crc & 0x8000_0000 != 0 {
                (crc << 1) ^ 0x04c1_1db7
            } else {
                crc << 1
            };
        }
    }
    crc
}

pub const MH_ET_LIVE_EPAPER_WIDTH: usize = 200;
pub const MH_ET_LIVE_EPAPER_HEIGHT: usize = 200;
pub const MH_ET_LIVE_EPAPER_BYTES_PER_ROW: usize = MH_ET_LIVE_EPAPER_WIDTH / 8;

/// Generate one row of the monochrome e-paper bring-up pattern.
///
/// Pixels are packed MSB-first, with one for white and zero for black.
pub fn mhet_live_epaper_test_line(y: usize, line: &mut [u8; MH_ET_LIVE_EPAPER_BYTES_PER_ROW]) {
    line.fill(0xff);
    for x in 0..MH_ET_LIVE_EPAPER_WIDTH {
        let border = !(4..MH_ET_LIVE_EPAPER_WIDTH - 4).contains(&x)
            || !(4..MH_ET_LIVE_EPAPER_HEIGHT - 4).contains(&y);
        let diagonals = x.abs_diff(y) < 2 || x.abs_diff((MH_ET_LIVE_EPAPER_WIDTH - 1) - y) < 2;
        let center_box = (x == 70 || x == 129) && (70..=129).contains(&y)
            || (y == 70 || y == 129) && (70..=129).contains(&x);
        let checker = x < 60 && y < 60 && ((x / 10 + y / 10) & 1 == 0);
        let bars = x >= 150 && y < 60 && ((x - 150) / 10) & 1 == 0;
        if border || diagonals || center_box || checker || bars {
            line[x / 8] &= !(0x80 >> (x & 7));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adc_endpoints_and_rounding() {
        assert_eq!(adc_to_millivolts(0, 3300), 0);
        assert_eq!(adc_to_millivolts(4095, 3300), 3300);
        assert_eq!(adc_to_millivolts(2048, 3300), 1650);
    }

    #[test]
    fn dac_clamps() {
        assert_eq!(clamp_dac12(2048), 2048);
        assert_eq!(clamp_dac12(5000), 4095);
    }

    #[test]
    fn crc_reference_vector_is_stable() {
        assert_eq!(crc32_mpeg2(&[0x1234_5678]), 0xdf8a_8a2b);
    }

    #[test]
    fn epaper_test_pattern_has_black_border_and_center_marks() {
        let mut line = [0xff; MH_ET_LIVE_EPAPER_BYTES_PER_ROW];
        mhet_live_epaper_test_line(0, &mut line);
        assert!(line.iter().all(|byte| *byte == 0));

        mhet_live_epaper_test_line(100, &mut line);
        assert_ne!(line, [0xff; MH_ET_LIVE_EPAPER_BYTES_PER_ROW]);
        assert_ne!(line[12], 0xff); // diagonal intersection around x=100
        assert_eq!(line[5], 0xff); // otherwise-clear area around x=40
    }
}

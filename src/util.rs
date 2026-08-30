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
}

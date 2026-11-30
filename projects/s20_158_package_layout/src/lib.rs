//! Library crate của package `s20_158_package_layout`.
//! Gốc (root) của library crate là file này: src/lib.rs.
//! Mọi binary trong cùng package (main.rs, src/bin/*.rs) dùng lại được các item `pub` ở đây.

/// Điện áp tham chiếu của ADC (mV)
pub const VREF_MV: u32 = 3300;
/// ADC 12-bit: 0..=4095
pub const ADC_MAX: u32 = 4095;

/// Đổi giá trị ADC thô sang millivolt
pub fn sensor_to_mv(raw: u16) -> u32 {
    u32::from(raw).min(ADC_MAX) * VREF_MV / ADC_MAX
}

/// Áp dụng hiệu chuẩn tuyến tính: mv * gain/1000 + offset
pub fn calibrate(mv: u32, gain_permille: u32, offset_mv: i32) -> i32 {
    (mv * gain_permille / 1000) as i32 + offset_mv
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_scale_is_vref() {
        assert_eq!(VREF_MV, sensor_to_mv(4095));
    }

    #[test]
    fn calibration_applies_gain_and_offset() {
        assert_eq!(1010 - 20, calibrate(1000, 1010, -20));
    }
}

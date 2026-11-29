//! Section 5 - Bài 23: Unit testing — giới thiệu & TDD
//!
//! Ví dụ TDD: đổi giá trị ADC 12-bit (0..=4095) sang millivolt (Vref = 3300 mV)
//!
//! Chạy chương trình: cargo run  -q -p s05_23_unit_testing
//! Chạy test:         cargo test -q -p s05_23_unit_testing
//!                    cargo test -p s05_23_unit_testing      (xem tên từng test)

/// Điện áp tham chiếu của ADC (mV)
const VREF_MV: u32 = 3300;
/// Giá trị lớn nhất của ADC 12-bit = 2^12 - 1
const ADC_MAX: u32 = (1 << 12) - 1; // 4095

/// Đổi giá trị ADC thô sang millivolt: mV = raw * VREF / ADC_MAX
fn adc_to_millivolts(raw: u16) -> u32 {
    let raw = u32::from(raw).min(ADC_MAX); // > 4095 (nhiễu/sai) → kẹp lại
    raw * VREF_MV / ADC_MAX // nhân TRƯỚC rồi mới chia để không mất độ chính xác
}

fn main() {
    for raw in [0, 1024, 2048, 4095] {
        println!("ADC {raw:4} → {:4} mV", adc_to_millivolts(raw));
    }
}

// ── Test: chỉ được compile khi chạy `cargo test` ────────────────────
#[cfg(test)]
mod tests {
    use super::*; // lấy các hàm của module cha (file này) vào để test

    // Vòng TDD 1
    #[test]
    fn adc_max_is_3300_mv() {
        assert_eq!(adc_to_millivolts(4095), 3300);
    }

    // Vòng TDD 2
    #[test]
    fn adc_zero_is_0_mv() {
        assert_eq!(adc_to_millivolts(0), 0);
    }

    // Vòng TDD 3
    #[test]
    fn adc_half_is_about_1650_mv() {
        assert_eq!(adc_to_millivolts(2048), 1650);
    }

    // Vòng TDD 4: input lỗi lớn hơn 4095 không được vượt Vref
    #[test]
    fn adc_over_range_is_clamped() {
        assert_eq!(adc_to_millivolts(5000), 3300);
        assert_eq!(adc_to_millivolts(u16::MAX), 3300);
    }
}

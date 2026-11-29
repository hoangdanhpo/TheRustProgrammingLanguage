//! Section 5 - Bài 23 - Bài tập: TDD hàm tính % pin Li-ion
//!
//! Đề: viết `battery_percent(mv: u32) -> u8`
//!   - 3000 mV (cạn)  → 0 %
//!   - 4200 mV (đầy)  → 100 %
//!   - ở giữa: tuyến tính (vd 3600 mV → 50 %)
//!   - < 3000 → 0 %, > 4200 → 100 % (kẹp lại, không âm, không vượt 100)
//!
//! Chạy test: cargo test -p s05_23_tdd_battery

const EMPTY_MV: u32 = 3000;
const FULL_MV: u32 = 4200;

fn battery_percent(mv: u32) -> u8 {
    let mv = mv.clamp(EMPTY_MV, FULL_MV); // kẹp vào [3000, 4200] → hết lo tràn số khi trừ
    ((mv - EMPTY_MV) * 100 / (FULL_MV - EMPTY_MV)) as u8 // kết quả luôn 0..=100 → `as u8` an toàn
}

fn main() {
    for mv in [2800, 3000, 3600, 3900, 4200, 4500] {
        println!("{mv} mV → {:3} %", battery_percent(mv));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_is_0_percent() {
        assert_eq!(battery_percent(3000), 0);
    }

    #[test]
    fn full_is_100_percent() {
        assert_eq!(battery_percent(4200), 100);
    }

    #[test]
    fn middle_is_50_percent() {
        assert_eq!(battery_percent(3600), 50);
    }

    #[test]
    fn below_empty_is_clamped_to_0() {
        assert_eq!(battery_percent(2500), 0);
        assert_eq!(battery_percent(0), 0); // trước khi kẹp: 0 - 3000 → tràn u32 → panic!
    }

    #[test]
    fn above_full_is_clamped_to_100() {
        assert_eq!(battery_percent(5000), 100);
    }
}

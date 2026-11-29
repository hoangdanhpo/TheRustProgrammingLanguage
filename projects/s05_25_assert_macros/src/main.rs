//! Section 5 - Bài 25: Standard library assert macros
//!
//! Chạy (debug):   cargo run -q -p s05_25_assert_macros             → debug_assert! panic
//! Chạy (release): cargo run -q -p s05_25_assert_macros --release   → debug_assert! bị bỏ
//! Chạy test:      cargo test -p s05_25_assert_macros
//! Test bị ignore: cargo test -p s05_25_assert_macros -- --ignored  (2 test cố ý FAIL để xem thông báo)

fn main() {
    // ── 1. assert!(điều_kiện, "thông báo tùy chọn") ─────────────────
    let sensor_ok = true;
    assert!(sensor_ok, "sensor init failed!"); // true → không làm gì, chạy tiếp
    println!("[1] assert!(true) → chạy tiếp");

    // ── 2. assert_eq! / assert_ne! ──────────────────────────────────
    let x = 2;
    assert_eq!(x, 1 + 1); // left == right → OK
    assert_ne!(x, 3); // left != right → OK
    println!("[2] assert_eq!(2, 1 + 1) và assert_ne!(2, 3) → OK");

    // Hàm được test bên dưới (nếu main không gọi → warning: function is never used)
    println!(
        "[2] 45296 giây = {}",
        convert_seconds_to_24hr_format(45_296)
    );

    // ── 3. debug_assert!: CHỈ có trong bản debug ────────────────────
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    println!("[3] Đang chạy bản: {profile}");
    let config_valid = false;
    debug_assert!(config_valid, "config không hợp lệ (debug_assert!)");
    println!("[3] Qua được debug_assert!(false) → vì đây là bản RELEASE");
}

/// Hàm cần test (lấy từ Exercise-diy-5)
fn convert_seconds_to_24hr_format(total_seconds: u32) -> String {
    if total_seconds > 86_399 {
        panic!("Your input should be between 0 to 86,399");
    }
    let hours = total_seconds / 3600;
    let minutes = total_seconds % 3600 / 60;
    let seconds = total_seconds % 60;
    format!("{hours:02}:{minutes:02}:{seconds:02}")
}

#[cfg(test)]
mod tests {
    mod time_format {
        // Đường dẫn tương đối: super = module cha
        //   time_format ──super──► tests ──super──► (gốc crate: có hàm convert...)
        // super::convert_seconds_to_24hr_format(0)
        //   ⛔ error[E0425]: cannot find function `convert_seconds_to_24hr_format` in module `super`

        #[test]
        fn test_when_total_seconds_is_zero_expected_00_00_00() {
            assert_eq!("00:00:00", super::super::convert_seconds_to_24hr_format(0));
        }

        // should_panic KHÔNG kiểm tra thông báo: chỉ cần panic là pass
        #[test]
        #[should_panic]
        fn test_when_total_seconds_is_86400_function_must_panic() {
            super::super::convert_seconds_to_24hr_format(86_400);
        }

        // should_panic + expected: thông báo panic phải CHỨA chuỗi con này
        #[test]
        #[should_panic(expected = "should be between 0 to 86,399")]
        fn test_when_total_seconds_is_86400_panic_message_matches() {
            super::super::convert_seconds_to_24hr_format(86_400);
        }

        #[test]
        fn test_when_total_seconds_is_86399_expected_23_59_59() {
            // Đường dẫn tuyệt đối (bổ sung): crate = gốc crate, không cần đếm số super
            assert_eq!("23:59:59", crate::convert_seconds_to_24hr_format(86_399));
        }

        // Số âm: không cần test — không compile được
        // super::super::convert_seconds_to_24hr_format(-30000);
        //   ⛔ error[E0600]: cannot apply unary operator `-` to type `u32`

        // ── Các test cố ý FAIL (bị #[ignore] để không làm hỏng `cargo test`) ──
        #[test]
        #[ignore = "cố ý fail: expected không phải chuỗi con của thông báo panic"]
        #[should_panic(expected = "Invalid seconds")]
        fn demo_should_panic_wrong_message() {
            super::super::convert_seconds_to_24hr_format(86_400);
        }

        #[test]
        #[ignore = "cố ý fail: assert_eq! với 2 giá trị khác nhau"]
        fn demo_assert_eq_fails() {
            let x = 2;
            assert_eq!(x, x + 1, "x phải bằng x + 1 (không thể!)");
        }
    }
}

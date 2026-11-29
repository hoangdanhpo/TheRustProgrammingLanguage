//! Section 5 - Bài 26: Writing test cases contd.
//!
//! Tách get_user_input() thành 2 hàm (separation of concerns) rồi unit test phần parse.
//!
//! Chạy:              echo 45296 | cargo run -q -p s05_26_writing_test_cases_contd
//! Chạy test:         cargo test -p s05_26_writing_test_cases_contd
//! Chỉ test ignored:  cargo test -p s05_26_writing_test_cases_contd -- --ignored
//! Chạy TẤT CẢ:       cargo test -p s05_26_writing_test_cases_contd -- --include-ignored

use std::io; // đưa module io của thư viện chuẩn vào scope → viết io::stdin() thay vì std::io::stdin()

fn main() {
    let total_seconds = get_user_input();
    println!(
        "Time in 24hr format is: {}",
        convert_seconds_to_24hr_format(total_seconds)
    );
}

fn convert_seconds_to_24hr_format(total_seconds: u32) -> String {
    if total_seconds > 86_399 {
        panic!("Your input should be between 0 to 86,399");
    }
    let hours = total_seconds / 3600;
    let remaining_seconds = total_seconds % 3600;
    let minutes = remaining_seconds / 60;
    let seconds = remaining_seconds % 60;
    format!("{hours:02}:{minutes:02}:{seconds:02}")
}

/// Việc 1: I/O — đọc 1 dòng từ bàn phím (khó test tự động)
#[allow(clippy::needless_return)] // giữ `return` như bài giảng
fn read_from_stdin() -> String {
    let mut input = String::new(); // String rỗng, `mut` vì read_line sẽ ghi vào
    println!("Enter the time of the day in seconds(0 to 86,399):");
    io::stdin() // handle tới standard input
        .read_line(&mut input) // đọc tới Enter, NỐI vào input (kèm "\r\n" / "\n")
        .expect("Failed to read line"); // lỗi I/O → panic với thông báo này
    return input;
}

/// Việc 2: xử lý — chuỗi → u32 (logic thuần, dễ test)
#[allow(clippy::needless_pass_by_value)] // giữ `String` như bài giảng (Rust "chuẩn" sẽ nhận &str)
fn parse_string_as_u32(input: String) -> u32 {
    input
        .trim() // bỏ khoảng trắng, \t, \n, \r ở 2 đầu
        .parse() // chuỗi → u32 (kiểu đích lấy từ kiểu trả về của hàm)
        .expect("Input number only without any sign!") // parse lỗi → panic
}

/// Ghép 2 việc lại
#[allow(clippy::needless_return)]
fn get_user_input() -> u32 {
    return parse_string_as_u32(read_from_stdin());
}

#[cfg(test)]
mod tests {
    mod time_format {
        #[test]
        fn test_when_total_seconds_is_zero_expected_00_00_00() {
            assert_eq!("00:00:00", super::super::convert_seconds_to_24hr_format(0));
        }

        #[test]
        #[should_panic(expected = "should be between 0 to 86,399")]
        fn test_when_total_seconds_is_86400_function_must_panic() {
            super::super::convert_seconds_to_24hr_format(86_400);
        }

        #[test]
        fn test_when_total_seconds_is_86399_expected_23_59_59() {
            assert_eq!(
                "23:59:59",
                super::super::convert_seconds_to_24hr_format(86_399)
            );
        }
    }

    mod parse_user_input {
        use super::super::parse_string_as_u32; // import 1 lần, khỏi viết super::super:: mỗi chỗ

        // 1) nhập 0 → trả 0
        #[test]
        fn test_user_enters_zero_function_must_return_zero() {
            // parse_string_as_u32("0\n\r");
            //   ⛔ error[E0308]: mismatched types — expected `String`, found `&str`
            assert_eq!(0, parse_string_as_u32("0\n\r".to_string())); // &str → String
        }

        // 2) nhập số nguyên dương → trả đúng số đó
        #[test]
        fn test_user_enters_whole_number_function_must_return_whole_number() {
            assert_eq!(45_296, parse_string_as_u32("45296\r\n".to_string()));
        }

        // 3) nhập số âm → panic
        #[test]
        #[should_panic(expected = "Input number only")]
        fn test_user_enters_negative_number_function_must_panic() {
            parse_string_as_u32("-30000\r\n".to_string());
        }

        // 4) nhập số thập phân → panic
        #[test]
        #[should_panic]
        fn test_user_enters_decimal_number_function_must_panic() {
            parse_string_as_u32("3.5\r\n".to_string());
        }

        // 5) nhập ký tự không phải chữ số → panic
        #[test]
        #[should_panic]
        fn test_user_enters_non_digit_characters_function_must_panic() {
            parse_string_as_u32("abc\r\n".to_string());
        }

        // 6) không nhập gì, chỉ nhấn Enter → panic
        #[test]
        #[should_panic]
        fn test_user_enters_nothing_function_must_panic() {
            parse_string_as_u32("\r\n".to_string());
        }

        // 7) nhập số > u32::MAX (4_294_967_295) → panic
        #[test]
        #[should_panic]
        #[ignore] // bị bỏ qua khi chạy `cargo test` bình thường
        fn test_user_enters_number_greater_than_u32_max_function_must_panic() {
            let some_big_number_as_string = "4294967296\n\r".to_string(); // u32::MAX + 1
            parse_string_as_u32(some_big_number_as_string);
        }
    }
}

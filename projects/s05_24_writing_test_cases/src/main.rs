//! Section 5 - Bài 24: Writing test cases
//!
//! Exercise-diy-5 (đổi giây → HH:MM:SS) được tách thành các hàm nhỏ để unit test (TLD).
//!
//! Chạy:      echo 45296 | cargo run -q -p s05_24_writing_test_cases
//! Chạy test: cargo test -p s05_24_writing_test_cases

use std::io;

fn main() {
    let total_seconds = get_user_input();
    println!(
        "Time in 24hr format is: {}",
        convert_seconds_to_24hr_format(total_seconds)
    );
}

/// Chức năng 2: đổi tổng số giây → chuỗi "HH:MM:SS"
fn convert_seconds_to_24hr_format(total_seconds: u32) -> String {
    if total_seconds > 86_399 {
        panic!("Your input should be between 0 to 86,399");
    }

    let hours = total_seconds / 3600;
    let remaining_seconds = total_seconds % 3600;
    let minutes = remaining_seconds / 60;
    let seconds = remaining_seconds % 60;

    // let 24hr_format = ...
    //     ⛔ error: expected identifier, found `24hr_format`  (tên không được bắt đầu bằng số)
    let format_24hr = format!("{hours:02}:{minutes:02}:{seconds:02}");

    #[allow(clippy::needless_return)] // giữ `return` như bài giảng để nhấn mạnh giá trị trả về
    return format_24hr;
}

/// Chức năng 1: đọc input + đổi sang u32
/// (vẫn làm 2 việc một lúc: I/O + xử lý → khó test; Bài 26 sẽ tách ra)
fn get_user_input() -> u32 {
    let mut input = String::new();

    println!("Enter the time of the day in seconds(0 to 86,399):");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let total_seconds: u32 = input
        .trim()
        .parse()
        .expect("Input number only without any sign!");

    #[allow(clippy::needless_return)] // giữ `return` như bài giảng
    return total_seconds;
}

// ════════════════════════════════════════════════════════════════════
// Chỉ compile khi chạy `cargo test` — KHÔNG có trong binary của `cargo build`
#[cfg(test)]
mod tests {
    // Module con: gom test của hàm convert_seconds_to_24hr_format
    mod time_format {
        // Hàm cần test nằm ở gốc crate (ngoài module `tests`) → phải chỉ đường
        // (`super::super::` hay `crate::` — giải thích ở Bài 25)
        use crate::convert_seconds_to_24hr_format;

        // Kế hoạch test:
        // 1. total_seconds = 0      → "00:00:00"
        // 2. total_seconds = 86400  → phải panic        (Bài 25: #[should_panic])
        // 3. total_seconds = 86399  → "23:59:59"
        // 4. total_seconds âm       → phải panic        (Bài 25: hóa ra không cần!)

        #[test]
        fn test_when_total_seconds_is_zero_expected_00_00_00() {
            assert_eq!("00:00:00", convert_seconds_to_24hr_format(0));
        }

        #[test]
        fn test_when_total_seconds_is_86399_expected_23_59_59() {
            assert_eq!("23:59:59", convert_seconds_to_24hr_format(86_399));
        }

        #[test]
        fn test_some_middle_values() {
            check(3661, "01:01:01");
            check(45_296, "12:34:56");
            check(43_200, "12:00:00");
        }

        // Không có #[test] → KHÔNG phải test case, chỉ là hàm hỗ trợ (helper)
        fn check(total_seconds: u32, expected: &str) {
            assert_eq!(expected, convert_seconds_to_24hr_format(total_seconds));
        }
    }

    // Module con: gom test của phần đọc input (Bài 26)
    mod user_input {
        // Kế hoạch test cho get_user_input / parse_string_as_u32:
        // 1. nhập 0               → trả 0
        // 2. nhập số nguyên dương → trả đúng số đó
        // 3. nhập số âm           → panic
        // 4. nhập chữ             → panic
        // 5. nhập số > u32::MAX   → panic
    }
}

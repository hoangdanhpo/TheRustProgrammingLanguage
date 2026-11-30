//! Section 15 - Bài 97 (đề) + Bài 98 (lời giải): Numeric Errors — ParseIntError
//!
//! Chạy:      cargo run -q -p s15_97_parse_int_error
//! Chạy test: cargo test -p s15_97_parse_int_error
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::num::{IntErrorKind, NonZeroI32}; // IntErrorKind KHÔNG có trong prelude
use std::str::FromStr; // thiếu dòng này → i32::from_str ⛔ error[E0599] (trait chưa vào scope)

/// Lời giải bài giảng: from_str + match trên e.kind()
fn parse_integer_from_string(s: &str) -> Result<i32, String> {
    match i32::from_str(s) {
        Ok(num) => Ok(num),
        Err(e) => match e.kind() {
            // e.kind() trả &IntErrorKind
            IntErrorKind::Empty => Err("String was empty".to_string()),
            IntErrorKind::InvalidDigit => Err("Invalid digit found".to_string()),
            IntErrorKind::PosOverflow => Err("Positive overflow".to_string()),
            IntErrorKind::NegOverflow => Err("Negative overflow".to_string()),
            // IntErrorKind::Zero: chỉ xảy ra với kiểu NonZero* — i32 không bao giờ cho ra
            _ => Err("Unknown error".to_string()), // BẮT BUỘC: IntErrorKind là #[non_exhaustive]
                                                   // (bỏ arm `_`) ⛔ error[E0004]: non-exhaustive patterns: `&_` not covered
                                                   //    note: `IntErrorKind` is marked as non-exhaustive, so a wildcard `_` is necessary
        },
    }
}

/// Bản gọn (bổ sung): parse + map_err, giữ thông báo Display chuẩn của std
fn parse_integer_short(s: &str) -> Result<i32, String> {
    s.parse::<i32>().map_err(|e| format!("{e}"))
}

/// Xem trước: tự cài FromStr cho kiểu riêng — parse lệnh nhận qua UART
#[derive(Debug, PartialEq)]
enum LedCommand {
    On,
    Off,
    Blink(u16), // chu kỳ ms
}

impl FromStr for LedCommand {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split_whitespace().collect();
        match parts.as_slice() {
            ["LED", "ON"] => Ok(LedCommand::On),
            ["LED", "OFF"] => Ok(LedCommand::Off),
            ["LED", "BLINK", ms] => ms
                .parse::<u16>()
                .map(LedCommand::Blink)
                .map_err(|e| format!("bad period '{ms}': {e}")),
            _ => Err(format!("unknown command: {s:?}")),
        }
    }
}

fn main() {
    for s in [
        "999",
        "0",
        "-17",
        "+5",
        "",
        "12a",
        " 42",
        "2147483648",
        "-2147483649",
    ] {
        println!(
            "[1] {:<14} → {:?}",
            format!("{s:?}"),
            parse_integer_from_string(s)
        );
    }

    println!("[2] bản gọn (Display của std):");
    for s in ["", "12a", "2147483648"] {
        println!(
            "[2] {:<14} → {:?}",
            format!("{s:?}"),
            parse_integer_short(s)
        );
    }

    // Zero chỉ xuất hiện với NonZero*:
    match "0".parse::<NonZeroI32>() {
        Ok(v) => println!("[3] {v}"),
        Err(e) => println!(
            "[3] \"0\".parse::<NonZeroI32>() → kind = {:?}, \"{e}\"",
            e.kind()
        ),
    }

    for cmd in ["LED ON", "LED BLINK 250", "LED BLINK fast", "MOTOR ON"] {
        println!(
            "[4] {cmd:?}.parse::<LedCommand>() = {:?}",
            cmd.parse::<LedCommand>()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_numbers() {
        assert_eq!(Ok(42), parse_integer_from_string("42"));
        assert_eq!(Ok(-17), parse_integer_from_string("-17"));
        assert_eq!(Ok(5), parse_integer_from_string("+5"));
    }

    #[test]
    fn empty() {
        assert_eq!(
            Err("String was empty".to_string()),
            parse_integer_from_string("")
        );
    }

    #[test]
    fn invalid_digit_including_whitespace() {
        assert_eq!(
            Err("Invalid digit found".to_string()),
            parse_integer_from_string("12a")
        );
        // parse KHÔNG tự trim
        assert_eq!(
            Err("Invalid digit found".to_string()),
            parse_integer_from_string(" 42")
        );
    }

    #[test]
    fn overflows() {
        assert_eq!(
            Err("Positive overflow".to_string()),
            parse_integer_from_string("2147483648")
        );
        assert_eq!(
            Err("Negative overflow".to_string()),
            parse_integer_from_string("-2147483649")
        );
    }

    #[test]
    fn led_command_from_str() {
        assert_eq!(Ok(LedCommand::Blink(250)), "LED BLINK 250".parse());
        assert!("LED".parse::<LedCommand>().is_err());
    }
}

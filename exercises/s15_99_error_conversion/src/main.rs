//! Section 15 - Bài 99 (đề) + Bài 100 (lời giải): Exercise on error conversion
//!
//! Đề: đọc một số từ bàn phím dạng chuỗi, parse → Ok(số);
//!     parse lỗi → Err(std::io::Error) với ErrorKind::InvalidData.
//!
//! Chạy:      echo 42  | cargo run -q -p s15_99_error_conversion
//!            echo abc | cargo run -q -p s15_99_error_conversion
//! Chạy test: cargo test -p s15_99_error_conversion
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::io;

/// Logic thuần (test được): chuỗi → i32, lỗi parse được CHUYỂN thành io::Error
fn parse_number(user_input: &str) -> io::Result<i32> {
    user_input
        .trim()
        .parse::<i32>()
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    // Viết `Ok(user_input.trim().parse::<i32>()?)` thay vì map_err:
    //     ⛔ error[E0277]: `?` couldn't convert the error to `std::io::Error`
    //        (không có impl From<ParseIntError> for io::Error)
}

/// I/O: đọc 1 dòng từ stdin
fn read_number() -> io::Result<i32> {
    let mut user_input = String::new();
    io::stdin().read_line(&mut user_input)?; // lỗi I/O của read_line: đã là io::Error → ? được
    parse_number(&user_input)
}

fn main() {
    println!("Enter a number:");
    match read_number() {
        Ok(n) => println!("Ok({n})"),
        Err(e) => {
            println!("Err: kind = {:?}", e.kind());
            println!("     Display = \"{e}\""); // thông báo của ParseIntError bên trong được giữ
            if let Some(inner) = e.get_ref() {
                println!("     get_ref() → lỗi gốc: {inner:?}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_number() {
        assert_eq!(42, parse_number("42\n").unwrap());
        assert_eq!(-7, parse_number("  -7 \r\n").unwrap()); // có trim
    }

    #[test]
    fn invalid_inputs_are_invalid_data() {
        for s in ["abc", "", "\n", "4294967296", "3.5"] {
            let e = parse_number(s).unwrap_err();
            assert_eq!(io::ErrorKind::InvalidData, e.kind(), "input = {s:?}");
        }
    }

    #[test]
    fn inner_message_is_preserved() {
        let e = parse_number("abc").unwrap_err();
        assert_eq!("invalid digit found in string", e.to_string());
    }
}

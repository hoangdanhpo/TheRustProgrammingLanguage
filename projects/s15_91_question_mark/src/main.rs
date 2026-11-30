//! Section 15 - Bài 91: Error propagation operator ( ? )
//!
//! Chạy (thành công):        cargo run -q -p s15_91_question_mark
//! Chạy (lỗi ở bước cuối):   cargo run -q -p s15_91_question_mark -- fail
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// Dữ liệu trong biến thể lỗi (vd Nack(u8)) chỉ được đọc qua {:?} → rustc báo
// "field `0` is never read" (bỏ qua derive(Debug)). Tắt cho file demo này.
#![allow(dead_code)]

use std::num::ParseIntError;

#[derive(Debug)] // main trả Result<(), AddStringError> → E phải có Debug
enum AddStringError {
    EmptyString,
    LengthMismatch,
}

fn add_strings(s1: &str, s2: &str) -> Result<String, AddStringError> {
    if s1.is_empty() || s2.is_empty() {
        return Err(AddStringError::EmptyString);
    }
    if s1.len() != s2.len() {
        return Err(AddStringError::LengthMismatch);
    }
    Ok(format!("{s1}{s2}"))
}

// ── 1. ? = viết tắt của match ... return Err ─────────────────────────
#[allow(clippy::question_mark)] // cố ý viết dài bằng match để so với `?`
fn double_concat_with_match(s1: &str, s2: &str) -> Result<String, AddStringError> {
    let s = match add_strings(s1, s2) {
        Ok(v) => v,
        Err(e) => return Err(e), // ? còn gọi From::from(e) — xem mục 4
    };
    Ok(s.repeat(2))
}

fn double_concat(s1: &str, s2: &str) -> Result<String, AddStringError> {
    let s = add_strings(s1, s2)?; // y hệt hàm trên
    Ok(s.repeat(2))
}

// ── 2. ? trên Option trong hàm trả Option ────────────────────────────
fn first_char_upper(s: &str) -> Option<char> {
    let c = s.chars().next()?; // None → return None ngay
    Some(c.to_ascii_uppercase())
}
// fn g(s: &str) -> Result<char, AddStringError> { let c = s.chars().next()?; Ok(c) }
//     ⛔ error[E0277]: the `?` operator can only be used on `Result`s, not `Option`s,
//                     in a function that returns `Result`
//     → dùng .ok_or(...)?   (Bài 92)

// ── 3. Embedded: chuỗi khởi tạo driver ───────────────────────────────
#[derive(Debug)]
enum SensorError {
    Nack(u8), // địa chỉ thanh ghi bị NACK
    WrongId(u8),
}

struct Sensor {
    present: bool,
}

impl Sensor {
    fn write_reg(&mut self, reg: u8, val: u8) -> Result<(), SensorError> {
        if !self.present {
            return Err(SensorError::Nack(reg));
        }
        println!("      write_reg(0x{reg:02X}, 0x{val:02X}) OK");
        Ok(())
    }
    fn read_reg(&self, reg: u8) -> Result<u8, SensorError> {
        if !self.present {
            return Err(SensorError::Nack(reg));
        }
        Ok(0x71) // WHO_AM_I giả lập
    }
    /// Mỗi bước có thể lỗi → ? dừng NGAY ở bước đầu tiên lỗi
    fn init(&mut self) -> Result<(), SensorError> {
        self.write_reg(0x6B, 0x01)?; // CTRL: thoát sleep
        self.write_reg(0x1A, 0x80)?; // CFG
        let id = self.read_reg(0x75)?; // WHO_AM_I
        if id != 0x71 {
            return Err(SensorError::WrongId(id));
        }
        Ok(())
    }
}

// ── 4. (xem trước) ? tự chuyển kiểu lỗi qua From ─────────────────────
#[derive(Debug)]
enum ConfigError {
    BadNumber(ParseIntError),
    OutOfRange(u32),
}

impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        ConfigError::BadNumber(e)
    }
}

fn parse_baud(s: &str) -> Result<u32, ConfigError> {
    let baud: u32 = s.trim().parse()?; // ParseIntError → ConfigError nhờ From
    if !(1200..=921_600).contains(&baud) {
        return Err(ConfigError::OutOfRange(baud));
    }
    Ok(baud)
}

// ── 5. main trả Result → dùng ? được trong main ──────────────────────
// fn main() { let s = add_strings("hello", "world")?; }
//     ⛔ error[E0277]: the `?` operator can only be used in a function that returns
//                     `Result` or `Option` (or another type that implements `FromResidual`)
// (thiếu #[derive(Debug)]) fn main() -> Result<(), AddStringError>
//     ⛔ error[E0277]: `AddStringError` doesn't implement `Debug`
fn main() -> Result<(), AddStringError> {
    println!("[1] match: {:?}", double_concat_with_match("ab", "cd"));
    println!("[1] ?    : {:?}", double_concat("ab", "cd"));
    println!("[1] ?    : {:?}", double_concat("ab", "c"));

    println!(
        "[2] first_char_upper(\"rust\") = {:?}",
        first_char_upper("rust")
    );
    println!(
        "[2] first_char_upper(\"\")     = {:?}",
        first_char_upper("")
    );

    println!("[3] init() khi có cảm biến:");
    println!("[3] → {:?}", Sensor { present: true }.init());
    println!("[3] init() khi không có cảm biến:");
    println!("[3] → {:?}", Sensor { present: false }.init());

    for s in ["115200", "abc", "50"] {
        println!("[4] parse_baud({s:?}) = {:?}", parse_baud(s));
    }

    let fail = std::env::args().nth(1).as_deref() == Some("fail");
    let s1 = if fail { "" } else { "hello" };
    let s = add_strings(s1, "world")?; // Err → main trả Err → in "Error: ..." + exit code 1
    println!("[5] {s}");
    Ok(())
}

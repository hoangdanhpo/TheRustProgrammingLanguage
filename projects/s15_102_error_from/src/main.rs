//! Section 15 - Bài 102: Auto conversion of errors (? + From)
//!
//! Chạy (thành công, rồi lỗi ở cuối như bài giảng): cargo run -q -p s15_102_error_from
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::ffi::{CString, NulError};
use std::fmt;
use std::io;
use std::num::ParseIntError;

// ── 1. Ví dụ bài giảng: NulError tự thành io::Error nhờ impl From ────
fn some_function() -> Result<(), NulError> {
    let _c = CString::new("a\0b")?; // chuỗi C không được chứa byte 0 ở giữa → NulError
    Ok(())
}
// Ngược lại: some_function trả io::Error, main trả NulError
//     ⛔ error[E0277]: `?` couldn't convert the error to `NulError`
//        note: the question mark operation (`?`) implicitly performs a conversion
//              on the error value using the `From` trait

// ── 2. Lỗi riêng + From cho nhiều nguồn lỗi ──────────────────────────
#[derive(Debug)]
enum ConfigError {
    Io(io::Error),
    Parse(ParseIntError),
    OutOfRange(u32),
}

impl From<io::Error> for ConfigError {
    fn from(e: io::Error) -> Self {
        ConfigError::Io(e)
    }
}

impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        ConfigError::Parse(e)
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Io(e) => write!(f, "I/O error: {e}"),
            ConfigError::Parse(e) => write!(f, "bad number: {e}"),
            ConfigError::OutOfRange(v) => write!(f, "baud {v} out of range"),
        }
    }
}

impl std::error::Error for ConfigError {}

/// Đọc file, parse số: ? chuyển CẢ io::Error LẪN ParseIntError → ConfigError
fn load_baud(path: &std::path::Path) -> Result<u32, ConfigError> {
    let text = std::fs::read_to_string(path)?; // io::Error → ConfigError::Io
    let baud: u32 = text.trim().parse()?; // ParseIntError → ConfigError::Parse
    if !(1200..=921_600).contains(&baud) {
        return Err(ConfigError::OutOfRange(baud));
    }
    Ok(baud)
}

// ── 3. Box<dyn Error>: kiểu lỗi "gom tất cả" ─────────────────────────
fn any_error(s: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let _c = CString::new(s)?; // NulError → Box<dyn Error>
    let n: i32 = s.parse()?; // ParseIntError → Box<dyn Error>
    Ok(n)
}

// ── 4. Embedded: From<I2cError> cho lỗi driver ───────────────────────
#[derive(Debug)]
enum I2cError {
    Nack,
}

#[derive(Debug)]
enum SensorError {
    Bus(I2cError),
}

impl From<I2cError> for SensorError {
    fn from(e: I2cError) -> Self {
        SensorError::Bus(e)
    }
}

fn i2c_write(ok: bool) -> Result<(), I2cError> {
    if ok { Ok(()) } else { Err(I2cError::Nack) }
}

fn sensor_init(ok: bool) -> Result<(), SensorError> {
    i2c_write(ok)?; // không cần map_err nữa
    Ok(())
}

fn main() -> Result<(), io::Error> {
    let dir = std::env::temp_dir().join(format!("rust_s15_102_{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let good = dir.join("good.cfg");
    let bad = dir.join("bad.cfg");
    let high = dir.join("high.cfg");
    std::fs::write(&good, "115200\n")?;
    std::fs::write(&bad, "fast\n")?;
    std::fs::write(&high, "5000000\n")?;
    for p in [&good, &bad, &high, &dir.join("missing.cfg")] {
        let name = p.file_name().unwrap().to_string_lossy();
        match load_baud(p) {
            Ok(b) => println!("[2] {name}: Ok({b})"),
            Err(e) => println!("[2] {name}: Err → {e}"),
        }
    }
    std::fs::remove_dir_all(&dir)?;

    for s in ["7", "x", "1\0"] {
        match any_error(s) {
            Ok(n) => println!("[3] any_error({s:?}) = Ok({n})"),
            Err(e) => println!("[3] any_error({s:?}) = Err(\"{e}\")"),
        }
    }

    println!("[4] sensor_init(true)  = {:?}", sensor_init(true));
    println!("[4] sensor_init(false) = {:?}", sensor_init(false));

    // ── 1. Cuối cùng: như bài giảng — NulError được ? đổi thành io::Error ─
    if let Err(e) = some_function() {
        let as_io: io::Error = e.into(); // From::from(e) — y như ? làm
        println!(
            "[1] NulError → io::Error: kind = {:?}, \"{as_io}\"",
            as_io.kind()
        );
    }
    some_function()?; // main trả io::Error → in "Error: ..." và exit code 1
    Ok(())
}

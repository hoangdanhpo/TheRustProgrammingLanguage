//! Section 15 - Bài 89: Error handling — Result<T, E> và panic!
//! Chạy: cargo run -q -p s15_89_result_error_handling
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

/// Slide 93: Result<String, String> — lỗi là một chuỗi mô tả
fn add_strings(s1: &str, s2: &str) -> Result<String, String> {
    if s1.is_empty() || s2.is_empty() {
        return Err(String::from("Empty string detected!"));
    }
    let result = format!("{} {}", s1, s2);
    Ok(result)
}

// ── Embedded: lỗi của driver I2C là một enum ─────────────────────────
#[derive(Debug, PartialEq)]
enum I2cError {
    Nack,
    Timeout,
}

/// Giả lập đọc 1 thanh ghi: địa chỉ 0x68 có thiết bị, 0x50 không trả ACK, 0x00 treo bus
fn i2c_read_reg(addr: u8, reg: u8) -> Result<u8, I2cError> {
    match addr {
        0x68 => Ok(reg.wrapping_mul(3)), // dữ liệu giả
        0x00 => Err(I2cError::Timeout),
        _ => Err(I2cError::Nack),
    }
}

fn main() {
    // ── 1. match trên Result: xử lý CẢ HAI trường hợp ────────────────
    for (s1, s2) in [("hello", "world"), ("", "")] {
        match add_strings(s1, s2) {
            Ok(concatenated) => println!("[1] Ok  → {concatenated}"),
            Err(error) => println!("[1] Err → {error}"), // slide dùng eprintln! (stderr)
        }
    }

    // println!("{}", add_strings("a", "b"));
    //     ⛔ error[E0277]: `Result<String, String>` doesn't implement `std::fmt::Display`
    println!("[1] {{:?}} của Result: {:?}", add_strings("a", "b"));

    // add_strings("a", "b");   // bỏ qua kết quả
    //     ⚠️ warning: unused `Result` that must be used   (Result là #[must_use])

    // ── 2. Embedded: lỗi có kiểu cụ thể ──────────────────────────────
    for addr in [0x68_u8, 0x50, 0x00] {
        match i2c_read_reg(addr, 0x75) {
            Ok(v) => println!("[2] I2C 0x{addr:02X}: đọc được 0x{v:02X}"),
            Err(I2cError::Nack) => {
                println!("[2] I2C 0x{addr:02X}: NACK — không có thiết bị, thử địa chỉ khác")
            }
            Err(I2cError::Timeout) => {
                println!("[2] I2C 0x{addr:02X}: TIMEOUT — reset bus rồi thử lại")
            }
        }
    }

    // ── 3. panic!: lỗi KHÔNG phục hồi được ───────────────────────────
    let calibration_ok = true;
    if !calibration_ok {
        panic!("Calibration data corrupted — cannot continue"); // dừng chương trình
    }
    println!("[3] Hiệu chuẩn OK, không panic");
}

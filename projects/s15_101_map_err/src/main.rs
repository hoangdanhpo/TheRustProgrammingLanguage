//! Section 15 - Bài 101: map_err() usage
//! Chạy: cargo run -q -p s15_101_map_err

use std::io;
use std::num::ParseIntError;

// ── Cách 0: match dài dòng (như Bài 100 trước khi rút gọn) ───────────
fn parse_with_match(user_input: &str) -> io::Result<i32> {
    match user_input.trim().parse::<i32>() {
        Ok(n) => Ok(n),
        Err(e) => Err(io::Error::new(io::ErrorKind::InvalidData, e)),
    }
}

// ── Cách 1: map_err với HÀM có tên (giống truyền con trỏ hàm trong C) ─
fn convert_err(e: ParseIntError) -> io::Error {
    println!("      (convert_err được gọi)");
    io::Error::new(io::ErrorKind::InvalidData, e)
}

fn parse_with_fn(user_input: &str) -> io::Result<i32> {
    user_input.trim().parse::<i32>().map_err(convert_err)
}

// ── Cách 2: map_err với CLOSURE (hàm ẩn danh) ────────────────────────
fn parse_with_closure(user_input: &str) -> io::Result<i32> {
    user_input
        .trim()
        .parse::<i32>()
        // closure "bắt" (capture) biến user_input từ ngữ cảnh để đưa vào thông báo
        .map_err(|e| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("'{}': {e}", user_input.trim()),
            )
        })
}

// ── map / map_err / and_then ─────────────────────────────────────────
fn parse_then_double(s: &str) -> Result<i32, String> {
    s.parse::<i32>()
        .map_err(|e| e.to_string()) // đổi lỗi: ParseIntError → String
        .and_then(|n| n.checked_mul(2).ok_or("overflow".to_string())) // bước có thể lỗi
        .map(|n| n + 1) // đổi giá trị Ok
}

// ── Embedded: biến thể enum dùng như HÀM ─────────────────────────────
#[derive(Debug)]
enum BusError {
    Nack,
}

#[derive(Debug)]
enum SensorError {
    Bus(BusError), // SensorError::Bus là một hàm: fn(BusError) -> SensorError
}

fn i2c_write(addr: u8) -> Result<(), BusError> {
    if addr == 0x68 {
        Ok(())
    } else {
        Err(BusError::Nack)
    }
}

fn sensor_init(addr: u8) -> Result<u8, SensorError> {
    i2c_write(addr).map_err(SensorError::Bus)?; // map_err + ? trên 1 dòng
    Ok(0x71) // WHO_AM_I giả lập
}

fn main() {
    for s in ["42", "abc"] {
        println!(
            "[0] match    {s:?} → {:?}",
            parse_with_match(s).map_err(|e| e.to_string())
        );
        println!("[1] fn       {s:?}:");
        println!("[1]   → {:?}", parse_with_fn(s).map_err(|e| e.to_string()));
        println!(
            "[2] closure  {s:?} → {:?}",
            parse_with_closure(s).map_err(|e| e.to_string())
        );
    }

    for s in ["20", "x", "2000000000"] {
        println!("[3] parse_then_double({s:?}) = {:?}", parse_then_double(s));
    }

    // Option cũng có map
    println!(
        "[3] Some(3).map(|x| x * 10) = {:?}",
        Some(3).map(|x| x * 10)
    );

    println!("[4] sensor_init(0x68) = {:?}", sensor_init(0x68));
    println!("[4] sensor_init(0x50) = {:?}", sensor_init(0x50));
}

//! Section 15 - Bài 95: Std. Library error types
//! Chạy: cargo run -q -p s15_95_std_error_types

use std::fs::File;
use std::net::Ipv4Addr;

fn main() {
    // ── 1. Lỗi chuyển đổi chuỗi → số: ParseIntError / ParseFloatError ─
    for s in ["abc", "300", "", "-1"] {
        match s.parse::<u8>() {
            Ok(v) => println!("[1] {s:?}.parse::<u8>() = Ok({v})"),
            Err(e) => println!(
                "[1] {s:?}.parse::<u8>() → kind = {:?}, Display = \"{e}\"",
                e.kind()
            ),
        }
    }
    if let Err(e) = "3.x".parse::<f64>() {
        println!("[1] \"3.x\".parse::<f64>() → Debug = {e:?}, Display = \"{e}\"");
    }

    // ── 2. Lỗi chuyển kiểu số: TryFromIntError ────────────────────────
    match u8::try_from(300_i32) {
        Ok(v) => println!("[2] {v}"),
        Err(e) => println!("[2] u8::try_from(300) → {e:?} / \"{e}\""),
    }
    println!("[2] u8::try_from(200) = {:?}", u8::try_from(200_i32));
    println!(
        "[2] so với `as`: 300 as u8 = {} (cắt bit, KHÔNG báo lỗi), 1e10 as i32 = {} (kẹp)",
        300_i32 as u8, 1e10_f64 as i32
    );

    // ── 3. Lỗi mạng: AddrParseError ───────────────────────────────────
    for ip in ["192.168.1.30", "192.168.1.300"] {
        match ip.parse::<Ipv4Addr>() {
            Ok(a) => println!("[3] {ip} → Ok({a}), is_private = {}", a.is_private()),
            Err(e) => println!("[3] {ip} → {e:?} / \"{e}\""),
        }
    }

    // ── 4. Lỗi I/O: io::Error + io::ErrorKind ─────────────────────────
    match File::open("no_such_file.txt") {
        Ok(_) => println!("[4] mở được file?!"),
        Err(e) => {
            println!("[4] File::open → kind = {:?}", e.kind());
            println!("[4]   Display = \"{e}\"");
            println!("[4]   Debug   = {e:?}");
        }
    }

    // ── 5. Không phải lúc nào cũng là "Error": có hàm trả Option ─────
    println!(
        "[5] char::from_u32(0xD800) = {:?} (Option, không có lý do lỗi)",
        char::from_u32(0xD800)
    );

    // ── 6. Mọi kiểu lỗi chuẩn đều implement std::error::Error ─────────
    let errors: Vec<Box<dyn std::error::Error>> = vec![
        Box::new("x".parse::<i32>().unwrap_err()),
        Box::new(u8::try_from(-1_i8).unwrap_err()),
        Box::new("1.2.3".parse::<Ipv4Addr>().unwrap_err()),
    ];
    for e in &errors {
        println!("[6] dyn Error: {e}");
    }
}

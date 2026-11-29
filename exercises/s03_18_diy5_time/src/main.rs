//! Section 3 - Bài 18: Exercise-diy-5 — Đổi số giây trong ngày sang HH:MM:SS
//!
//! Đề: Người dùng nhập số giây trong ngày (0 .. 86_399).
//!     In ra giờ dạng 24h: HH:MM:SS (luôn 2 chữ số).
//!     Ví dụ: 3661 → 01:01:01, 86399 → 23:59:59
//!
//! Chạy: cargo run -q -p s03_18_diy5_time
//! Chạy không cần gõ tay:
//!     "45296" | cargo run -q -p s03_18_diy5_time        (PowerShell)
//!     echo 45296 | cargo run -q -p s03_18_diy5_time     (bash)

use std::io;

fn main() {
    let mut input = String::new();

    println!("Enter the time of the day in seconds(0 to 86,399):");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    // u32: không âm, đủ chứa 86_399 (u16 thì không: max 65_535)
    let total_seconds: u32 = input
        .trim()
        .parse()
        .expect("Input number only without any sign!");

    if total_seconds > 86_399 {
        panic!("Your input should be between 0 to 86,399");
    }

    let hours = total_seconds / 3600; // chia nguyên: bỏ phần dư
    let remaining_seconds = total_seconds % 3600; // phần giây còn lại sau khi lấy giờ
    let minutes = remaining_seconds / 60;
    let seconds = remaining_seconds % 60;

    // {:02} = rộng 2 ký tự, thiếu thì đệm 0 bên trái (Bài 9)
    println!("Time in 24hr format is: {hours:02}:{minutes:02}:{seconds:02}");
}

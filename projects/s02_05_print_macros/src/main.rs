//! Section 2 - Bài 5: Print related macros in Rust
//!
//! Chạy (thứ tự bị đảo như trong bài) : cargo run -q -p s02_05_print_macros
//! Chạy bản đã sửa bằng flush()        : cargo run -q -p s02_05_print_macros -- flush
//! Tách stdout ra file                 : cargo run -q -p s02_05_print_macros > out.txt
//! Tách stderr ra file                 : cargo run -q -p s02_05_print_macros 2> err.txt

use std::io::Write; // cần để gọi .flush()

fn main() {
    let use_flush = std::env::args().any(|a| a == "flush");

    print!("Hello, "); // → stdout (CÓ buffer), chưa có '\n' nên vẫn nằm trong buffer

    if use_flush {
        // Đẩy ngay nội dung trong buffer stdout ra màn hình
        std::io::stdout().flush().unwrap();
    }

    eprintln!("An error occurred: invalid input"); // → stderr (KHÔNG buffer), in ra ngay

    let name = "John";
    let age = 30;
    // format! KHÔNG in gì cả, chỉ tạo ra một String mới
    let message = format!("My name is {} and I am {} years old", name, age);

    // println!(message);       // ⛔ error: format argument must be a string literal
    println!("{}", message); // ✅ phải có chuỗi định dạng + placeholder {}
    println!("Hello, World!");
}

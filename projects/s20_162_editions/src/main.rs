//! Section 20 - Bài 162: Rust editions
//! Crate này: edition 2024 · dependency `legacy_2015`: edition 2015 → vẫn dùng chung được.
//!
//! Chạy: cargo run -q -p s20_162_editions
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // Ở edition 2018+ `async` là từ khóa → gọi hàm tên `async` phải dùng RAW IDENTIFIER r#async
    println!("[1] legacy_2015::r#async() → {}", legacy_2015::r#async());
    // legacy_2015::async();
    //     ⛔ error: expected identifier, found keyword `async`

    println!(
        "[2] legacy_2015::checksum(b\"AT\\r\\n\") = 0x{:02X}",
        legacy_2015::checksum(b"AT\r\n")
    );

    // Raw identifier dùng được cho cả biến
    let r#async = 5;
    println!("[3] let r#async = {}", r#async);
}

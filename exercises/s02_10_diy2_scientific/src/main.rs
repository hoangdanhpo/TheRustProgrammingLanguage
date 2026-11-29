//! Section 2 - Bài 10: Exercise-diy-2 — In số thực dạng ký hiệu khoa học
//!
//! Đề: In 12345.6789 ở dạng scientific notation, 2 chữ số thập phân.
//! Output mong muốn: Scientific notation (2 decimal places): 1.23e4
//! Gợi ý: kết hợp độ chính xác (.2) và ký hiệu khoa học (e) trong format specifier.
//!
//! Chạy: cargo run -q -p s02_10_diy2_scientific

fn main() {
    let float_value = 12345.6789;

    // Lời giải: .2 (độ chính xác) đứng TRƯỚC e (kiểu hiển thị) → {:.2e}
    println!(
        "Scientific notation (2 decimal places): {:.2e}",
        float_value
    );
}

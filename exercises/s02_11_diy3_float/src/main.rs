//! Section 2 - Bài 11: Exercise-diy-3 — In số dạng khoa học thành số thực bình thường
//!
//! Đề: Cho 3.148e2 (= 3.148 x 10^2), in ra dạng thập phân với 1 chữ số sau dấu phẩy.
//! Output mong muốn: 314.8
//!
//! Chạy: cargo run -q -p s02_11_diy3_float

fn main() {
    // Số thực viết bằng ký hiệu khoa học ngay trong source code
    let float_value = 3.148e2; // = 3.148 x 10^2 = 314.8 (kiểu f64)

    // Lời giải: {:.1} → 1 chữ số thập phân
    println!("{:.1}", float_value);

    // Thử thêm để so sánh
    println!("{{}}     → {}", float_value);
    println!("{{:.3}}  → {:.3}", float_value);
    println!("{{:e}}   → {:e}", float_value);
    println!("{{:.0}}  → {:.0}", float_value);
}

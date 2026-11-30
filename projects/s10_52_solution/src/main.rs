//! Section 10 - Bài 52: Solution — thay mọi số < 10 trong mảng bằng 0
//! Chạy: cargo run -q -p s10_52_solution
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── Cách 1 (bài giảng): duyệt bằng &mut ──────────────────────────
    let mut numbers = [23, 34, 5, 6, 7, 88];
    for n in &mut numbers {
        // n: &mut i32
        if *n < 10 {
            // phải *n: so sánh i32 với i32
            *n = 0; //          phải *n: ghi vào phần tử mà n trỏ tới
        }
        // if n < 10 { n = 0; }
        //     ⛔ error[E0308]: mismatched types — help: consider dereferencing the borrow
    }
    println!("[1] &mut      : {numbers:?}");

    // ── Cách 2: duyệt bằng chỉ số (kiểu C) ───────────────────────────
    let mut numbers = [23, 34, 5, 6, 7, 88];
    #[allow(clippy::needless_range_loop)] // giữ để so sánh; clippy khuyên dùng cách 1
    for i in 0..numbers.len() {
        if numbers[i] < 10 {
            numbers[i] = 0; // mỗi lần [i] là một lần kiểm tra biên
        }
    }
    println!("[2] chỉ số    : {numbers:?}");

    // ── Cách 3 (bổ sung, xem trước closure): iter_mut().for_each ─────
    let mut numbers = [23, 34, 5, 6, 7, 88];
    numbers.iter_mut().for_each(|n| {
        if *n < 10 {
            *n = 0;
        }
    });
    println!("[3] for_each  : {numbers:?}");
}

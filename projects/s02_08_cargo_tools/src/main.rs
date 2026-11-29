//! Section 2 - Bài 8: Useful cargo tools (rustfmt, clippy, cargo fix)
//!
//! Chạy        : cargo run -q -p s02_08_cargo_tools
//! Lint        : cargo clippy -p s02_08_cargo_tools
//! Thử nghiệm  : bỏ comment các dòng ⚠️/⛔ rồi chạy `cargo build` và `cargo clippy` để so sánh
//!
//! `cargo build` coi đoạn code ⚠️/⛔ là HỢP LỆ (không báo gì).
//! Chỉ `cargo clippy` mới phát hiện ra.

fn main() {
    // ── 1. Phép toán vô nghĩa ────────────────────────────────────────
    // let mut x = 100;
    // x = x * 1;
    //     ⚠️ clippy::identity_op       — this operation has no effect
    //     ⚠️ clippy::assign_op_pattern — manual implementation of an assign operation (nên viết x *= 1)
    let x = 100;
    println!("[1] x = {x}");

    // ── 2. Vòng lặp theo index (kiểu C) ──────────────────────────────
    let arr = [1, 2, 3];
    // for i in 0..3 {               // phải tự nghĩ: 0..3 hay 0..2? Ghi sai 0..4 → panic
    //     println!("{}", arr[i]);
    // }
    //     ⚠️ clippy::needless_range_loop — the loop variable `i` is only used to index `arr`
    for item in arr {
        // ✅ Idiomatic: duyệt thẳng từng phần tử, không thể vượt ra ngoài mảng
        println!("[2] item = {item}");
    }

    // ── 3. Hằng số tự gõ tay ─────────────────────────────────────────
    // let pi = 3.14;
    //     ⛔ clippy::approx_constant (mức DENY → là LỖI, không chỉ cảnh báo)
    //        approximate value of `f{32, 64}::consts::PI` found
    let pi = std::f64::consts::PI; // ✅ dùng hằng số có sẵn trong standard library
    let area = pi * 4.0 * 4.0;
    println!("[3] area = {area}");

    // ── 4. Cố ý tắt một lint bằng #[allow(...)] ──────────────────────
    #[allow(clippy::approx_constant)] // "Tôi biết, tôi cố ý dùng 3.14"
    let pi_approx = 3.14;
    println!("[4] pi_approx = {pi_approx}");

    // ── 5. Biến cố ý không dùng: thêm dấu _ ở đầu tên ────────────────
    // let unused = 5;   ⚠️ rustc: unused variable: `unused`  → `cargo fix` sẽ tự đổi thành `_unused`
    let _unused = 5; // ✅ dấu _ báo cho compiler: "tôi biết biến này không dùng"
}

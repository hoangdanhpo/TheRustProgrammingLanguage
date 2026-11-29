//! Section 3 - Bài 13: Variables, mutability and data types explanation
//! Chạy: cargo run -q -p s03_13_variables_datatypes
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

/// Trả về TÊN KIỂU của một biến (chỉ dùng để học / debug).
/// `<T>` là generic, `&T` là reference — sẽ học sau, giờ chỉ cần dùng.
fn type_of<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}

fn main() {
    // ── 1. Khai báo biến + type inference ───────────────────────────
    let value = 10; // không ghi kiểu → compiler tự suy ra: i32
    let sum = 10 + value; // i32 + i32 → i32
    println!(
        "[1] sum = {sum}  (value: {}, sum: {})",
        type_of(&value),
        type_of(&sum)
    );

    // ── 2. Ghi kiểu tường minh: `tên: kiểu` ─────────────────────────
    let value: u16 = 10;
    let sum = 10 + value; // 10 được hiểu là u16 cho khớp → sum: u16
    println!("[2] sum = {sum}  (sum: {})", type_of(&sum));

    // ── 3. Biến phải được khởi tạo trước khi dùng ───────────────────
    // let value: u16;
    // let sum = 10 + value;
    //     ⛔ error[E0381]: used binding `value` isn't initialized

    // ── 4. Kiểu được suy ra từ NGỮ CẢNH sử dụng ─────────────────────
    let num1 = 5; // chưa biết kiểu...
    let num2 = 10; // chưa biết kiểu...
    let sum: u8 = num1 + num2; // ...tới đây compiler hiểu: num1, num2 phải là u8
    println!(
        "[4] sum = {sum}  (num1: {}, num2: {}, sum: {})",
        type_of(&num1),
        type_of(&num2),
        type_of(&sum)
    );

    // ── 5. Không tự động đổi kiểu, kể cả khi giá trị "vừa" ──────────
    let num1: i32 = 5;
    let num2: i32 = 10;
    // let sum: u8 = num1 + num2;
    //     ⛔ error[E0308]: mismatched types — expected `u8`, found `i32`
    let sum: u8 = (num1 + num2) as u8; // ✅ ép kiểu TƯỜNG MINH bằng `as`
    println!("[5] sum = {sum}  (sum: {})", type_of(&sum));

    // ── 6. Mặc định là IMMUTABLE (không đổi được) ───────────────────
    let num = 10;
    // num = 20;
    //     ⛔ error[E0384]: cannot assign twice to immutable variable `num`
    println!("[6] num = {num}");

    let mut counter = 10; // `mut` → được phép thay đổi
    println!("[6] counter = {counter}");
    counter = 20;
    println!("[6] counter = {counter} (sau khi đổi)");

    // ── 7. Kiểm tra kiểu nghiêm ngặt: không trộn int với float ──────
    let num1 = 20;
    let num2 = 4.5;
    // let mul = num1 * num2;
    //     ⛔ error[E0277]: cannot multiply `{integer}` by `{float}`
    let mul = num1 * (num2 as i32); // 4.5 as i32 = 4 (cắt phần thập phân) → 80
    println!("[7] {num1} * ({num2} as i32) = {mul}");
    let mul_f = num1 as f64 * num2; // hoặc đổi num1 sang f64 → 90
    println!("[7] ({num1} as f64) * {num2} = {mul_f}");

    // i32 * &i32 vẫn được: vì i32 CÓ cài đặt trait Mul<&i32>
    let num3 = &num1; // num3: &i32 (reference — học sau)
    println!(
        "[7] num1 * num3 = {}  (num3: {})",
        num1 * num3,
        type_of(&num3)
    );

    // ── 8. String không có trait Mul → không nhân được ──────────────
    let msg = "Hello".to_string();
    // let m = msg * 4;
    //     ⛔ error[E0369]: cannot multiply `String` by `{integer}`
    println!("[8] msg = {msg}, msg.repeat(3) = {}", msg.repeat(3)); // muốn lặp chuỗi thì dùng .repeat()

    // ── 9. Giá trị vượt phạm vi của kiểu ────────────────────────────
    println!("[9] i32 nằm trong khoảng {} .. {}", i32::MIN, i32::MAX);
    // let big: i32 = 2147483648;
    //     ⛔ error: literal out of range for `i32`  (lint overflowing_literals mặc định là deny)
    #[allow(overflowing_literals)] // cố ý tắt lint chỉ để quan sát
    let big: i32 = 2147483648; // = i32::MAX + 1 → bị "quay vòng" thành số âm
    println!("[9] 2147483648 lưu vào i32 thành: {big}");
}

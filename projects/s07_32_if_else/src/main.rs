//! Section 7 - Bài 32: Using if..else as statements and expressions
//! Chạy: cargo run -q -p s07_32_if_else
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. if..else cơ bản: điều kiện PHẢI là bool ──────────────────
    let age = 10;
    if age < 18 {
        println!("[1] You cannot vote");
    } else {
        println!("[1] You can vote");
    }
    // if age { ... }
    //     ⛔ error[E0308]: mismatched types — expected `bool`, found integer
    // if (age < 18) { ... }
    //     ⚠️ warning: unnecessary parentheses around `if` condition
    // if age < 18 println!("minor");
    //     ⛔ error: expected `{`, found `println`   (bắt buộc có { } dù chỉ 1 lệnh)

    // else là tùy chọn
    if age < 18 {
        println!("[1] (chỉ có if, không có else)");
    }

    // ── 2. if..else là EXPRESSION: trả về giá trị ───────────────────
    let message = if age < 18 {
        "You cannot vote" // không có ; → đây là giá trị của nhánh
    } else {
        "You can vote"
    }; // ; ở đây vì kết thúc câu lệnh `let`
    println!("[2] message = {message}");

    // Trong nhánh có thể có nhiều câu lệnh — giá trị là EXPRESSION CUỐI
    let fee = if age < 18 {
        println!("[2] this is if block");
        10
    } else {
        println!("[2] this is else block");
        100
    };
    println!("[2] fee = {fee}");
    // let fee = if age < 18 { 10 } else { 4.5 };
    //     ⛔ error[E0308]: `if` and `else` have incompatible types
    //        expected integer, found floating-point number

    // ── 3. Lỡ thêm ; → nhánh thành STATEMENT → giá trị là () ────────
    #[allow(clippy::let_unit_value, clippy::unused_unit)] // cố ý để xem giá trị ()
    let oops = if age < 18 {
        #[allow(path_statements, clippy::no_effect)]
        "You cannot vote"; // ; → statement → nhánh trả về ()
    } else {
        #[allow(path_statements, clippy::no_effect)]
        "You can vote";
    };
    // println!("{}", oops);
    //     ⛔ error[E0277]: `()` doesn't implement `std::fmt::Display`
    println!("[3] oops = {oops:?}  ← unit type: \"không có giá trị\"");

    // let x = if age < 18 { 5 };   (thiếu else khi dùng làm expression)
    //     ⛔ error[E0317]: `if` may be missing an `else` clause
    //        note: `if` expressions without `else` evaluate to `()`

    // ── 4. Thay cho toán tử 3 ngôi của C (bổ sung) ──────────────────
    let temp_c = 85;
    // let fan_on = if temp_c > 70 { true } else { false };
    //     🔧 clippy::needless_bool: "you can reduce it to: `temp_c > 70`"
    let fan_on = temp_c > 70; // phép so sánh ĐÃ là bool, không cần if
    let duty = if fan_on { 100 } else { 0 };
    println!("[4] temp = {temp_c}°C → fan_on = {fan_on}, duty = {duty}%");
}

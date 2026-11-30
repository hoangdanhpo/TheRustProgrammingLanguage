//! Section 19 - Bài 129: Passing closure as arguments to a function (part 1: fn pointer)
//! Chạy: cargo run -q -p s19_129_closure_args_fnptr
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::mem::size_of;

/// Nhận một CON TRỎ HÀM: kiểu nguyên thủy `fn(i32) -> i32`  (≈ C: int (*f)(int))
fn apply(f: fn(i32) -> i32, arg: i32) -> i32 {
    f(arg)
}

fn square(x: i32) -> i32 {
    x * x
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}
fn sub(a: i32, b: i32) -> i32 {
    a - b
}
fn mul(a: i32, b: i32) -> i32 {
    a * b
}
fn div(a: i32, b: i32) -> i32 {
    if b == 0 { 0 } else { a / b }
}

// Embedded: lệnh CLI qua UART
/// Đặt tên cho kiểu con trỏ hàm (≈ typedef trong C) — clippy::type_complexity gợi ý
type CmdHandler = fn(u8) -> String;

fn cmd_led(arg: u8) -> String {
    format!("LED {}", if arg == 0 { "OFF" } else { "ON" })
}
fn cmd_pwm(arg: u8) -> String {
    format!("PWM duty {arg}%")
}
fn cmd_reset(_arg: u8) -> String {
    "RESET".to_string()
}

fn main() {
    // ── 1. Closure KHÔNG capture → ép được thành fn pointer ─────────
    let multiply: fn(i32) -> i32 = |x| x * x; // ghi rõ kiểu cho dễ hiểu
    println!("[1] apply(multiply, 4) = {}", apply(multiply, 4));
    println!("[1] apply(|x| x + 100, 4) = {}", apply(|x| x + 100, 4)); // closure viết tại chỗ
    println!("[1] apply(square, 4) = {}", apply(square, 4)); // hàm thường cũng được

    // ── 2. Closure CÓ capture → KHÔNG ép được ───────────────────────
    let y = 2;
    let multiply_y = |x| x * y;
    // apply(multiply_y, 4)
    //   ⛔ error[E0308]: mismatched types — expected fn pointer, found closure
    //      note: closures can only be coerced to `fn` types if they do not capture any variables
    println!(
        "[2] multiply_y(4) = {} (gọi trực tiếp được, nhưng không truyền vào apply được)",
        multiply_y(4)
    );

    // ── 3. Kích thước: fn pointer = 1 con trỏ; Option<fn> không tốn thêm ─
    println!(
        "[3] size_of::<fn(i32) -> i32>() = {}, size_of::<Option<fn(i32) -> i32>>() = {}",
        size_of::<fn(i32) -> i32>(),
        size_of::<Option<fn(i32) -> i32>>()
    );
    let maybe_cb: Option<fn(i32) -> i32> = None; // callback "có thể chưa đăng ký"
    match maybe_cb {
        Some(cb) => println!("[3] cb(1) = {}", cb(1)),
        None => println!("[3] chưa đăng ký callback → bỏ qua (không có null pointer!)"),
    }

    // ── 4. Bảng nhảy (jump table) theo opcode ───────────────────────
    let ops: [fn(i32, i32) -> i32; 4] = [add, sub, mul, div];
    for (opcode, op) in ops.iter().enumerate() {
        println!("[4] opcode {opcode}: op(20, 4) = {}", op(20, 4));
    }

    // ── 5. Embedded: bảng lệnh CLI (id lệnh → hàm xử lý) ───────────
    let commands: [(u8, CmdHandler); 3] = [(b'L', cmd_led), (b'P', cmd_pwm), (b'R', cmd_reset)];
    for (cmd, arg) in [(b'L', 1), (b'P', 75), (b'X', 0), (b'R', 0)] {
        let handler = commands.iter().find(|(id, _)| *id == cmd).map(|(_, f)| *f);
        match handler {
            Some(f) => println!("[5] '{}' → {}", cmd as char, f(arg)),
            None => println!("[5] '{}' → unknown command", cmd as char),
        }
    }
}

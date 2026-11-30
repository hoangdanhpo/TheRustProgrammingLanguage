//! Section 19 - Bài 125: Closures (giới thiệu)
//! Chạy: cargo run -q -p s19_125_closures_intro
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::any::type_name_of_val;
use std::mem::size_of_val;

/// Hàm thường tương đương — PHẢI ghi kiểu tham số và kiểu trả về
fn add(x: i32, y: i32) -> i32 {
    x + y
}

/// Xem trước: hàm nhận closure làm tham số (generic + trait Fn — học ở bài sau)
fn apply<F: Fn(i32) -> i32>(f: F, v: i32) -> i32 {
    f(v)
}

/// Hàm thường dùng làm "callback" (con trỏ hàm)
fn double(x: i32) -> i32 {
    x * 2
}

fn main() {
    // ── 1. Đầy đủ → rút gọn từng bước ──────────────────────────────
    #[allow(clippy::needless_return)] // giữ `return` như bài giảng
    let add_one_v1 = |x: i32| -> i32 {
        return x + 1;
    };
    let add_one_v2 = |x: i32| -> i32 { x + 1 }; // bỏ `return`
    let add_one_v3 = |x: i32| x + 1; // bỏ kiểu trả về (tự suy ra)
    let add_one = |x| x + 1; // bỏ kiểu tham số (suy ra từ lần gọi đầu)
    println!(
        "[1] v1(5) = {}, v2(5) = {}, v3(5) = {}, add_one(5) = {}",
        add_one_v1(5),
        add_one_v2(5),
        add_one_v3(5),
        add_one(5)
    );

    // ── 2. Thân nhiều dòng → bắt buộc { } ──────────────────────────
    let clamp_and_scale = |raw: u16| {
        let clamped = raw.min(4095); // ADC 12-bit
        u32::from(clamped) * 3300 / 4095 // giá trị cuối → trả về
    };
    println!(
        "[2] clamp_and_scale(2048) = {} mV, clamp_and_scale(5000) = {} mV",
        clamp_and_scale(2048),
        clamp_and_scale(5000)
    );

    // ── 3. Nhiều tham số + so với hàm thường ───────────────────────
    let add_closure = |x, y| x + y;
    println!(
        "[3] add_closure(2, 3) = {}, add(5, 10) = {}",
        add_closure(2, 3),
        add(5, 10)
    );

    // ── 4. Kiểu được CHỐT ở lần gọi đầu tiên ───────────────────────
    let identity = |x| x;
    let a = identity(5);
    // let b = identity(5.0);
    //     ⛔ error[E0308]: mismatched types — expected integer, found floating-point number
    println!("[4] identity(5) = {a}");

    let add2 = |a, b| a + b;
    let r1 = add2(2, 3); // {integer} — CHƯA chốt i32
    let r2 = add2(5, 7u32); // lần này chốt: u32 → r1 cũng là u32
    println!(
        "[4] r1 = {r1} ({}), r2 = {r2} ({})",
        type_name_of_val(&r1),
        type_name_of_val(&r2)
    );

    // ── 5. Mỗi closure có KIỂU RIÊNG, không tên ────────────────────
    println!("[5] type of add_one = {}", type_name_of_val(&add_one));
    println!("[5] type of add_one_v3 = {}", type_name_of_val(&add_one_v3));
    println!(
        "[5] size_of_val(&add_one) = {} byte (không capture gì)",
        size_of_val(&add_one)
    );

    // ── 6. Closure không capture → ép được thành con trỏ hàm `fn` ──
    let f: fn(i32) -> i32 = |x| x + 1;
    let g: fn(i32) -> i32 = double; // hàm thường cũng là fn pointer
    println!(
        "[6] f(5) = {}, g(5) = {}, size_of_val(&f) = {} byte (1 con trỏ)",
        f(5),
        g(5),
        size_of_val(&f)
    );
    let table: [fn(i32) -> i32; 3] = [|x| x + 1, double, |x| x * x]; // bảng callback
    for (i, op) in table.iter().enumerate() {
        println!("[6] table[{i}](7) = {}", op(7));
    }

    // ── 7. Truyền closure làm đối số (xem trước) ───────────────────
    println!(
        "[7] apply(|x| x * 10, 4) = {}, apply(double, 4) = {}",
        apply(|x| x * 10, 4),
        apply(double, 4)
    );

    // ── 8. Embedded: sắp xếp mẫu cảm biến theo khóa ────────────────
    let mut readings = [(3_u8, 27.5_f32), (1, 25.0), (2, 31.2)]; // (sensor_id, temp)
    readings.sort_by_key(|&(id, _)| id); // closure trả về KHÓA để so sánh
    println!("[8] sort by id   : {readings:?}");
    readings.sort_by(|a, b| b.1.total_cmp(&a.1)); // nhiệt độ giảm dần
    println!("[8] sort by temp ↓: {readings:?}");
}

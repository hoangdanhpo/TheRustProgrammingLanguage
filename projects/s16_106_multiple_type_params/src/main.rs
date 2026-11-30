//! Section 16 - Bài 106: Function with multiple generic type parameters
//! Chạy: cargo run -q -p s16_106_multiple_type_params
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::fmt::{Debug, Display};
use std::ops::Add;

// ── 1. MỘT tham số kiểu T dùng 2 lần → 2 đối số phải CÙNG kiểu ──────
#[allow(clippy::vec_init_then_push)] // giữ y hệt slide; clippy khuyên vec![a, b]
fn combine<T>(a: T, b: T) -> Vec<T> {
    let mut v = Vec::new();
    v.push(a);
    v.push(b);
    v
}
// combine(3, 4.0);
//     ⛔ error[E0308]: mismatched types — expected integer, found floating-point number

// ── 2. HAI tham số kiểu T, U → có thể khác nhau (hoặc giống nhau) ───
fn combine2<T, U>(a: T, b: U) -> (T, U) {
    (a, b)
}

fn swap<T, U>(pair: (T, U)) -> (U, T) {
    (pair.1, pair.0)
}

fn type_names<T, U>(_: &T, _: &U) -> (&'static str, &'static str) {
    (std::any::type_name::<T>(), std::any::type_name::<U>())
}

// ── 3. Bound riêng cho từng tham số + where ─────────────────────────
fn print_pair<T, U>(a: T, b: U)
where
    T: Display,
    U: Debug,
{
    println!("[3] a = {a} (Display), b = {b:?} (Debug)");
}

// ── 4. T và U liên quan nhau (nâng cao, xem trước) ──────────────────
fn add<T, U>(a: T, b: U) -> T
where
    T: Add<U, Output = T>, // "T cộng được với U và kết quả là T"
{
    a + b
}

// ── 5. Không suy ra được T → cần ghi rõ ─────────────────────────────
fn make<T: Default>() -> T {
    T::default()
}

// ── 6. Embedded: trộn ADC thô (u16) với hệ số (f32) ──────────────────
fn scale<T, U>(raw: T, factor: U) -> f32
where
    T: Into<f32>,
    U: Into<f32>,
{
    raw.into() * factor.into()
}
// scale(5_i32, 1.0_f32);
//     ⛔ error[E0277]: the trait bound `f32: From<i32>` is not satisfied (i32 → f32 có thể mất chính xác)

fn main() {
    // 1
    println!("[1] combine(3, 4) = {:?}", combine(3, 4));
    println!(
        "[1] combine(String, String) = {:?}",
        combine("hello".to_string(), "world".to_string())
    );

    // 2
    let t1 = combine2(3, "three");
    let t2 = combine2("two", 2.0);
    let t3 = combine2("one", "two".to_string());
    println!("[2] {t1:?}\n[2] {t2:?}\n[2] {t3:?}");
    println!(
        "[2] combine2(3, 4) = {:?} (T = U = i32 vẫn được)",
        combine2(3, 4)
    );
    println!("[2] kiểu của t2: {:?}", type_names(&t2.0, &t2.1));
    println!("[2] swap((1, 'x')) = {:?}", swap((1, 'x')));

    // 3
    print_pair("sensor", [1, 2, 3]);

    // 4
    println!("[4] add(2, 3) = {}", add(2, 3));
    println!("[4] add(1.5, 2.0) = {}", add(1.5, 2.0));

    // 5
    // let x = make();
    //     ⛔ error[E0283]: type annotations needed
    let x: u32 = make();
    let y = make::<String>(); // turbofish
    println!("[5] make::<u32>() = {x}, make::<String>() = {y:?}");

    // 6
    let mv = scale(2048_u16, 0.805_f32); // 12-bit ADC * mV/count
    println!("[6] scale(2048_u16, 0.805_f32) = {mv} mV");
    println!("[6] scale(100_u8, 2_u16) = {}", scale(100_u8, 2_u16));
}

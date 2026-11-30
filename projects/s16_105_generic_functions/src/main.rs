//! Section 16 - Bài 105: Generics syntax and Writing generic functions
//! Chạy: cargo run -q -p s16_105_generic_functions
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::fmt::Display;

// ── 1. Hàm KHÔNG generic: chỉ nhận slice i32 ────────────────────────
fn find_max_i32(v: &[i32]) -> Option<i32> {
    let mut max = v[0]; // ⚠️ slice rỗng → panic: index out of bounds
    for n in v {
        // n: &i32 → phải *n
        if *n > max {
            max = *n;
        }
    }
    Some(max)
}
// find_max_i32(&[1.5_f32, 2.5]);
//     ⛔ error[E0308]: mismatched types — expected `&[i32]`, found `&[f32; 2]`

// ── 2. Hàm GENERIC: <T> + trait bound ───────────────────────────────
// fn find_max_element(v: &[T]) -> Option<T>                → ⛔ E0425: cannot find type `T` in this scope
// fn find_max_element<T>(v: &[T]) -> Option<T>             → ⛔ E0369: binary operation `>` cannot be applied to type `T`
// fn find_max_element<T: PartialOrd>(v: &[T]) -> Option<T> → ⛔ E0508 / E0507: cannot move out of ... (T có thể không Copy)
fn find_max_element<T>(v: &[T]) -> Option<T>
where
    T: PartialOrd + Copy, // T phải so sánh được VÀ copy được
{
    if v.is_empty() {
        return None; // slide: xử lý slice rỗng trước
    }
    let mut max = v[0];
    for &n in v {
        // pattern &n: "mở" &T → n: T
        if n > max {
            max = n;
        }
    }
    Some(max)
}

// ── 3. Không cần Copy: trả về THAM CHIẾU ─────────────────────────────
fn find_max_ref<T: PartialOrd>(v: &[T]) -> Option<&T> {
    let mut max = v.first()?; // slice rỗng → return None ngay (Bài 91)
    for n in v {
        if n > max {
            max = n;
        }
    }
    Some(max)
}

// ── 4. Bằng chứng monomorphization: mỗi kiểu một bản hàm riêng ──────
fn show_type<T: Display>(x: T) {
    println!(
        "[4] show_type::<{}>({x})  (hàm này có {} byte tham số)",
        std::any::type_name::<T>(),
        size_of::<T>()
    );
}

// ── 5. Embedded: clamp dùng chung cho mọi kiểu so sánh được ─────────
fn clamp<T: PartialOrd>(x: T, lo: T, hi: T) -> T {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}

fn main() {
    // 1
    println!(
        "[1] find_max_i32(&[3, 9, 2]) = {:?}",
        find_max_i32(&[3, 9, 2])
    );

    // 2
    let ints = [10, 45, 7, 33];
    let floats = [1.5_f32, -2.0, 9.25, 3.0];
    println!("[2] ints   → {:?}", find_max_element(&ints));
    println!("[2] floats → {:?}", find_max_element(&floats));
    println!("[2] chars  → {:?}", find_max_element(&['r', 'u', 's', 't']));
    let empty: [i32; 0] = [];
    println!("[2] empty  → {:?}", find_max_element(&empty));
    println!(
        "[2] turbofish find_max_element::<f32> → {:?}",
        find_max_element::<f32>(&floats)
    );

    // 3
    let names = vec![
        String::from("apple"),
        String::from("kiwi"),
        String::from("mango"),
    ];
    println!(
        "[3] find_max_ref(&Vec<String>) → {:?}",
        find_max_ref(&names)
    );
    // find_max_element(&names);
    //     ⛔ error[E0277]: the trait bound `String: Copy` is not satisfied

    // 4
    show_type(42_u8);
    show_type(3.5_f64);
    show_type("hello");

    // 5
    let pwm: u8 = clamp(130, 0, 100);
    let temp: i16 = clamp(-55, -40, 125);
    let volt: f32 = clamp(3.47, 0.0, 3.3);
    println!("[5] clamp: pwm = {pwm}, temp = {temp}, volt = {volt}");
}

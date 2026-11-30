//! Section 19 - Bài 133: Types of Closures
//! Chạy: cargo run -q -p s19_133_closure_types
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::any::type_name_of_val;
use std::mem::size_of_val;

fn on_led(arg: u8) {
    println!("[5]   LED ← {arg}");
}
fn on_pwm(arg: u8) {
    println!("[5]   PWM ← {arg}%");
}

fn main() {
    let y = 1;

    // ── 1. Hai closure GIỐNG HỆT nhau vẫn là 2 KIỂU khác nhau ───────
    let c1 = |x: i32| x + y;
    let c2 = |x: i32| x + y;
    // let v = vec![c1, c2];
    //   ⛔ error[E0308]: mismatched types — expected closure, found a different closure
    //      note: no two closures, even if identical, have the same type
    //      help: consider boxing your closure and/or using it as a trait object
    println!("[1] type c1 = {}", type_name_of_val(&c1));
    println!("[1] type c2 = {}", type_name_of_val(&c2));
    println!(
        "[1] (tên in ra giống nhau, nhưng compiler coi là 2 kiểu khác) size c1 = {}, c2 = {}",
        size_of_val(&c1),
        size_of_val(&c2)
    );

    // ── 2. Sửa: Box<dyn Fn> → cùng một kiểu ─────────────────────────
    let b1: Box<dyn Fn(i32) -> i32> = Box::new(|x| x + y);
    let b2: Box<dyn Fn(i32) -> i32> = Box::new(|x| x * 10 + y);
    let v: Vec<Box<dyn Fn(i32) -> i32>> = vec![b1, b2];
    println!("[2] v[0](5) = {}, v[1](5) = {}", v[0](5), v[1](5));

    // ── 3. Closure KHÔNG capture → cùng ép về fn pointer ────────────
    let n1 = |x: i32| x + 1;
    let n2 = |x: i32| x + 2;
    let fns = [n1, n2]; // ✅ compile: cả hai được ép về fn(i32) -> i32
    println!(
        "[3] fns[0](5) = {}, fns[1](5) = {}, kiểu phần tử = {}",
        fns[0](5),
        fns[1](5),
        std::any::type_name::<fn(i32) -> i32>()
    );
    let explicit: fn(i32) -> i32 = |x| x + 1;
    println!("[3] explicit(5) = {}", explicit(5));

    // ── 4. Cùng MỘT closure nhân bản → cùng kiểu ────────────────────
    let same = [c1, c1]; // c1 chỉ mượn &y → Copy → nhân bản được, cùng kiểu
    // [c2.clone(), c2] cũng được, nhưng clippy::clone_on_copy nhắc: closure này là Copy, không cần .clone()
    println!(
        "[4] same[0](5) = {}, same[1](5) = {}",
        same[0](5),
        same[1](5)
    );
    let _ = c2;

    // ── 5. Không heap: mảng &dyn Fn / fn pointer (embedded) ─────────
    let gain = 2;
    let scale = |x: i32| x * gain;
    let offset = |x: i32| x + 100;
    let pipeline: [&dyn Fn(i32) -> i32; 2] = [&scale, &offset];
    let mut v = 7;
    for stage in pipeline {
        v = stage(v);
    }
    println!("[5] pipeline (scale → offset) 7 → {v}");

    let handlers: [fn(u8); 2] = [on_led, on_pwm]; // bảng handler theo command id
    for (cmd_id, arg) in [(0_usize, 1_u8), (1, 75)] {
        println!("[5] command {cmd_id}:");
        handlers[cmd_id](arg);
    }
}

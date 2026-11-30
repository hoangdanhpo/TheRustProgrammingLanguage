//! Section 21 - Bài 180: Mutating Rc<T>
//! Chạy: cargo run -q -p s21_180_mutating_rc
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::ops::{Deref, DerefMut};
use std::rc::Rc;

// ── (bổ sung) Smart pointer tự viết: thanh ghi giả ────────────────────
struct Reg<T> {
    value: T,
    writes: u32, // đếm số lần bị ghi
}

impl<T> Reg<T> {
    fn new(value: T) -> Self {
        Reg { value, writes: 0 }
    }
}

impl<T> Deref for Reg<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> DerefMut for Reg<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.writes += 1; // mỗi lần lấy &mut là một lần "ghi"
        &mut self.value
    }
}

fn takes_str(s: &str) -> usize {
    s.len()
}

fn main() {
    // ── 1. Box: Deref + DerefMut ────────────────────────────────────────
    let mut data = Box::new(50);
    println!("[1] Box: *data = {}", *data); // Deref
    *data += 49; // DerefMut
    println!("[1] Box: sau *data += 49 → {}", *data);

    // ── 2. Rc: chỉ Deref ────────────────────────────────────────────────
    let rc_data = Rc::new(50);
    println!("[2] Rc: *rc_data = {}", *rc_data); // Deref OK
    // let mut rc_data = Rc::new(50); *rc_data += 49;
    //     ⛔ error[E0594]: cannot assign to data in an `Rc`
    //        help: trait `DerefMut` is required to modify through a dereference,
    //              but it is not implemented for `Rc<i32>`
    //     (kèm warning: variable does not need to be mutable)

    // ── 3. get_mut (chi tiết ở Bài 179) ─────────────────────────────────
    let mut rc_data = rc_data;
    if let Some(v) = Rc::get_mut(&mut rc_data) {
        *v += 49;
    }
    println!("[3] get_mut khi một mình → {rc_data}");

    // ── 4. (bổ sung) make_mut: clone-on-write ───────────────────────────
    let mut a = Rc::new(String::from("v1"));
    let b = Rc::clone(&a);
    println!(
        "[4] trước make_mut: strong(a) = {}, ptr_eq = {}",
        Rc::strong_count(&a),
        Rc::ptr_eq(&a, &b)
    );
    Rc::make_mut(&mut a).push_str("-patched"); // đang chia sẻ → clone rồi sửa
    println!(
        "[4] sau make_mut:  a = {a}, b = {b}, strong(a) = {}, strong(b) = {}, ptr_eq = {}",
        Rc::strong_count(&a),
        Rc::strong_count(&b),
        Rc::ptr_eq(&a, &b)
    );

    // ── 5. (bổ sung) *x là đường tắt của Deref::deref / DerefMut::deref_mut
    let mut ctrl = Reg::new(0u32);
    *ctrl |= 1 << 3; // = *DerefMut::deref_mut(&mut ctrl) |= ...
    *ctrl |= 1 << 0;
    let read = *ctrl; // = *Deref::deref(&ctrl)
    println!(
        "[5] Reg: value = {read:#06b}, count_ones() = {} (auto-deref method), writes = {}",
        ctrl.count_ones(),
        ctrl.writes
    );

    // ── 6. (bổ sung) Deref coercion: &Rc<String> → &String → &str ───────
    let name = Rc::new(String::from("SPI1"));
    let boxed = Box::new(String::from("I2C0"));
    println!(
        "[6] takes_str(&rc) = {}, takes_str(&boxed) = {}",
        takes_str(&name),
        takes_str(&boxed)
    );
}

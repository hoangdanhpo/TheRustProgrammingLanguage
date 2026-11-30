//! Section 21 - Bài 168: Raw Pointers (*mut T và *const T)
//! Chạy: cargo run -q -p s21_168_raw_pointers
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::ptr;

fn main() {
    // ── 1. *mut T: con trỏ thô có quyền ghi (ví dụ trên slide) ─────────
    let mut x = 5;
    let raw_ptr = &mut x as *mut i32; // tạo raw pointer: AN TOÀN, không cần unsafe
    // println!("{}", *raw_ptr);
    //     ⛔ error[E0133]: dereference of raw pointer is unsafe and requires unsafe block
    // SAFETY: raw_ptr trỏ tới x còn sống trong scope, đúng kiểu, không ai khác truy cập.
    unsafe {
        println!("[1] raw_ptr points to: {}", *raw_ptr);
        *raw_ptr = 10;
        println!("[1] raw_ptr points to: {}", *raw_ptr);
    }
    println!("[1] x = {x}");

    // let y = 10;
    // let bad = &y as *mut i32;
    //     ⛔ error[E0606]: casting `&i32` as `*mut i32` is invalid

    // ── 2. *const T: "không ghi qua con trỏ này" ───────────────────────
    let a = 10;
    let ptr = &a as *const i32;
    // unsafe { *ptr = 30; }
    //     ⛔ error[E0594]: cannot assign to `*ptr`, which is behind a `*const` pointer
    // SAFETY: ptr trỏ tới a còn sống.
    unsafe {
        println!("[2] *ptr = {}", *ptr);
    }

    // let mut → con trỏ đổi được địa chỉ (giống `const int *p` trong C)
    let b = 20;
    let mut movable = &a as *const i32;
    // SAFETY: a và b đều còn sống.
    unsafe {
        print!("[2] movable -> {}", *movable);
        movable = &b;
        println!(", sau khi gán lại -> {}", *movable);
    }

    // ── 3. (bổ sung) &raw const / &raw mut, addr_of! ────────────────────
    let mut reg = 0u32;
    let p1 = &raw const reg; // *const u32, không qua reference trung gian
    let p2 = ptr::addr_of!(reg); // macro cũ, tương đương
    println!("[3] &raw const == addr_of!: {}", p1 == p2);
    let p3 = &raw mut reg; // *mut u32
    // SAFETY: p3 trỏ tới reg còn sống; không có reference nào khác đang mượn reg.
    unsafe {
        *p3 |= 0b1010;
    }
    println!("[3] reg = {reg:#06b}");

    // ── 4. (bổ sung) null, is_null, in địa chỉ ──────────────────────────
    let null_p: *const i32 = ptr::null();
    let null_m: *mut i32 = ptr::null_mut();
    println!(
        "[4] null_p.is_null() = {}, null_m.is_null() = {}",
        null_p.is_null(),
        null_m.is_null()
    );
    let same = raw_ptr == &raw mut x;
    println!("[4] raw_ptr = {raw_ptr:p}, trỏ đúng x? {same}");

    // ── 5. (bổ sung) Số học con trỏ trên mảng: ptr.add(n) ───────────────
    let samples: [u16; 4] = [100, 200, 300, 400];
    let base = samples.as_ptr(); // *const u16
    let mut sum = 0u32;
    for i in 0..samples.len() {
        // SAFETY: i < len nên base.add(i) vẫn nằm trong mảng.
        let v = unsafe { *base.add(i) };
        sum += u32::from(v);
    }
    println!("[5] sum = {sum}");
    // SAFETY: phần tử 1 và 2 nằm trong mảng.
    unsafe {
        println!(
            "[5] base = {:p}, base.add(1) = {:p} (cách {} byte)",
            base,
            base.add(1),
            (base.add(1) as usize) - (base as usize)
        );
    }

    // ── 6. (bổ sung) Raw pointer -> reference: &*ptr ────────────────────
    let value = 42;
    let rp = &raw const value;
    // SAFETY: rp trỏ tới value còn sống suốt thời gian dùng r.
    let r: &i32 = unsafe { &*rp };
    println!("[6] r = {r}");

    // ── 7. (bổ sung) Mô phỏng thanh ghi MMIO bằng volatile ──────────────
    // Trên MCU thật: const GPIO_OUT: *mut u32 = 0x5000_0504 as *mut u32;
    // Trên PC, địa chỉ đó là UB → dùng một biến cục bộ làm "thanh ghi giả".
    let mut fake_gpio_out: u32 = 0;
    let gpio_out = &raw mut fake_gpio_out;
    set_pin(gpio_out, 3);
    set_pin(gpio_out, 5);
    // SAFETY: gpio_out trỏ tới biến cục bộ còn sống.
    let now = unsafe { ptr::read_volatile(gpio_out) };
    println!("[7] GPIO_OUT = {now:#010b}");

    // ── 8. (bổ sung) unsafe fn: thân hàm vẫn cần unsafe {} (edition 2024)
    let data = 7;
    // SAFETY: &data là con trỏ hợp lệ.
    let got = unsafe { read_raw(&data) };
    println!("[8] read_raw = {got}");
}

/// Bật bit `pin` trong "thanh ghi" mà `reg` trỏ tới.
fn set_pin(reg: *mut u32, pin: u32) {
    // SAFETY: caller đảm bảo reg trỏ tới vùng nhớ u32 hợp lệ (trong demo là biến cục bộ).
    unsafe {
        let old = ptr::read_volatile(reg);
        ptr::write_volatile(reg, old | (1 << pin));
    }
}

/// # Safety
/// `p` phải khác null, căn chỉnh đúng và trỏ tới i32 còn sống.
unsafe fn read_raw(p: *const i32) -> i32 {
    // Edition 2024: thiếu khối unsafe này → warning[E0133] (unsafe_op_in_unsafe_fn)
    // SAFETY: điều kiện đã nêu ở doc comment.
    unsafe { *p }
}

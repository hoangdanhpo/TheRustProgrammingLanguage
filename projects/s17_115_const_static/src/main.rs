//! Section 17 - Bài 115: Const. and Static variables
//! Chạy: cargo run -q -p s17_115_const_static
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex};

// ── 1. const: giá trị biết lúc compile, được "dán" vào chỗ dùng ─────
const MAX_VALUE: u32 = 100;
const GREETING: &str = "Hello"; // &'static str
// const NO_TYPE = 100;
//     ⛔ error: missing type for `const` item
const GPIOA_BASE: usize = 0x4002_0000; // embedded: địa chỉ thanh ghi
const fn kib(n: usize) -> usize {
    n * 1024 // const fn: chạy được lúc compile
}
const BUF_SIZE: usize = kib(4);

// let x = 5;
//     ⛔ error: expected item, found keyword `let`  (let không dùng ở global)

// ── 2. static: MỘT địa chỉ cố định, sống suốt chương trình ('static) ─
static GLOBAL_VALUE: i32 = 42;
static SINE_TABLE: [u8; 8] = [128, 218, 255, 218, 128, 37, 0, 37]; // bảng tra trong flash

// ── 3. static mut: phải unsafe ──────────────────────────────────────
static mut COUNTER: i32 = 0;

// ── 4. Cách an toàn (không unsafe) ─────────────────────────────────
static ATOMIC_COUNTER: AtomicU32 = AtomicU32::new(0);
static LOG: Mutex<Vec<&str>> = Mutex::new(Vec::new());
static BOOT_MSG: LazyLock<String> = LazyLock::new(|| {
    println!("      (LazyLock: khởi tạo lần đầu dùng)");
    format!("boot #{}", MAX_VALUE)
});

fn main() {
    println!("[1] MAX_VALUE = {MAX_VALUE}, GREETING = {GREETING}, BUF_SIZE = {BUF_SIZE}");
    println!("[1] GPIOA_BASE = {GPIOA_BASE:#010X}");
    // let n = 5; const M: i32 = n * 2;
    //     ⛔ error[E0435]: attempt to use a non-constant value in a constant

    // Địa chỉ
    println!(
        "[2] &GLOBAL_VALUE: {:p} {:p} → ptr::eq = {}",
        &GLOBAL_VALUE,
        &GLOBAL_VALUE,
        std::ptr::eq(&GLOBAL_VALUE, &GLOBAL_VALUE)
    );
    println!(
        "[2] &MAX_VALUE:    {:p} {:p} → ptr::eq = {} (const: KHÔNG đảm bảo)",
        &MAX_VALUE,
        &MAX_VALUE,
        std::ptr::eq(&MAX_VALUE, &MAX_VALUE)
    );
    println!("[2] SINE_TABLE[2] = {}", SINE_TABLE[2]);

    // ── 3. static mut ──
    // COUNTER += 1;
    //     ⛔ error[E0133]: use of mutable static is unsafe and requires unsafe block
    // unsafe { COUNTER += 1; println!("{}", COUNTER); }
    //     ⛔ error: creating a shared reference to mutable static   (edition 2024)
    unsafe {
        COUNTER += 1;
    }
    let v = unsafe { COUNTER }; // đọc theo GIÁ TRỊ (copy), không tạo reference
    println!("[3] COUNTER = {v}");

    // ── 4. An toàn: Atomic / Mutex / LazyLock ──
    let handles: Vec<_> = (0..4)
        .map(|_| {
            std::thread::spawn(|| {
                for _ in 0..1000 {
                    ATOMIC_COUNTER.fetch_add(1, Ordering::Relaxed);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    println!(
        "[4] ATOMIC_COUNTER (4 thread × 1000) = {}",
        ATOMIC_COUNTER.load(Ordering::Relaxed)
    );
    LOG.lock().unwrap().push("init");
    LOG.lock().unwrap().push("run");
    println!("[4] LOG = {:?}", LOG.lock().unwrap());
    println!("[4] trước khi dùng BOOT_MSG");
    println!("[4] BOOT_MSG = {}", *BOOT_MSG);
    println!("[4] BOOT_MSG lần 2 = {}", *BOOT_MSG);
}

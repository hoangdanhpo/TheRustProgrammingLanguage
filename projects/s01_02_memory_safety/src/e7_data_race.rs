//! 7. DATA RACE
//!
//! ❌ C (FreeRTOS / pthread / ISR):
//! ```c
//! volatile uint32_t counter = 0;
//! void task_a(void *p) { for (int i = 0; i < 1000; i++) counter++; }
//! void task_b(void *p) { for (int i = 0; i < 1000; i++) counter++; }
//! // 💥 counter++ = đọc → cộng → ghi (3 bước). Hai task chen nhau
//! //    → kết quả < 2000, sai ngẫu nhiên, rất khó debug.
//! ```
//! 🔧 Cách fix C: mutex, atomic, tắt interrupt. Nhưng KHÔNG có gì bắt bạn phải lock.
//!
//! ✅ Rust:
//!    • Borrowing rules áp dụng cả giữa các thread: nhiều người đọc HOẶC 1 người ghi.
//!    • Mutex<T> BỌC luôn dữ liệu → phải lock mới lấy được dữ liệu ra.
//!    • Biến global có thể sửa (`static mut`) chỉ dùng được trong `unsafe`.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

// ⛔ Biến global mutable như trong C:
// static mut COUNTER: u32 = 0;
// fn inc() { COUNTER += 1; }
//     error[E0133]: use of mutable static is unsafe and requires unsafe block

pub fn run() {
    // ⛔ Hai thread cùng ghi một biến không có bảo vệ:
    // let mut counter = 0;
    // thread::scope(|s| {
    //     s.spawn(|| counter += 1);
    //     s.spawn(|| counter += 1);
    // });
    //     error[E0499]: cannot borrow `counter` as mutable more than once at a time

    // ✅ Cách 1: Mutex — dữ liệu nằm BÊN TRONG mutex
    let counter = Mutex::new(0u32);
    thread::scope(|s| {
        // thread::scope: các thread chắc chắn kết thúc trước khi ra khỏi khối này
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..1000 {
                    let mut value = counter.lock().unwrap(); // lock → mới lấy được dữ liệu
                    *value += 1;
                } // ← hết scope → tự unlock (RAII), không thể quên unlock
            });
        }
    });
    println!("[mutex]  4 thread × 1000 = {}", counter.lock().unwrap());

    // ✅ Cách 2: Atomic — thao tác "đọc-cộng-ghi" không thể bị chen ngang
    let atomic = AtomicU32::new(0);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..1000 {
                    atomic.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!(
        "[atomic] 4 thread × 1000 = {}",
        atomic.load(Ordering::Relaxed)
    );
}

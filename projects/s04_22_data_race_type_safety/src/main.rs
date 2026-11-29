//! Section 4 - Bài 22: What does Rust's memory safety mean? Part-3
//!   Data race · dangling reference giữa các thread · uninitialized memory · type confusion
//!
//! Chạy: cargo run -q -p s04_22_data_race_type_safety
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    demo_threads_borrow();
    demo_data_race_fixed();
    demo_uninitialized();
    demo_type_confusion();
    demo_strict_typing();
}

// ── 1. Thread mượn dữ liệu của main → nguy cơ dangling reference ────
fn demo_threads_borrow() {
    println!("── [1] Thread đọc dữ liệu của main ──");
    let data = String::from("dữ liệu của main thread");

    // Code trong bài giảng (KHÔNG compile):
    // let h1 = thread::spawn(|| println!("{data}"));
    // let h2 = thread::spawn(|| println!("{data}"));
    //     ⛔ error[E0373]: closure may outlive the current function,
    //        but it borrows `data`, which is owned by the current function
    //   → thread có thể chạy LÂU HƠN main, lúc đó `data` đã bị hủy → tham chiếu treo

    // ✅ Cách sửa 1: `move` + Arc — mỗi thread GIỮ một phần quyền sở hữu
    let shared = Arc::new(data);
    let mut handles = vec![];
    for id in 1..=2 {
        let d = Arc::clone(&shared);
        handles.push(thread::spawn(move || {
            println!("[1] thread {id} (Arc): {d}");
        }));
    }
    for h in handles {
        h.join().unwrap(); // đợi thread chạy xong theo thứ tự
    }

    // ✅ Cách sửa 2: thread::scope — compiler biết chắc thread kết thúc TRƯỚC khi ra khỏi scope
    thread::scope(|s| {
        s.spawn(|| println!("[1] thread trong scope đọc: {shared}"));
    });
}

// ── 2. Data race: nhiều thread cùng GHI một biến ─────────────────────
fn demo_data_race_fixed() {
    println!("── [2] Data race → phải đồng bộ ──");
    // let mut counter = 0;
    // thread::scope(|s| {
    //     s.spawn(|| counter += 1);
    //     s.spawn(|| counter += 1);
    // });
    //     ⛔ error[E0499]: cannot borrow `counter` as mutable more than once at a time

    // ✅ Mutex: muốn đọc/ghi phải lock() trước
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..10 {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                *c.lock().unwrap() += 1; // lock → sửa → tự unlock khi hết câu lệnh
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!(
        "[2] Mutex  : 10 thread × 1000 lần += 1 → {}",
        *counter.lock().unwrap()
    );

    // ✅ Atomic: cho biến đơn giản, không cần lock
    let atomic = AtomicU32::new(0);
    thread::scope(|s| {
        for _ in 0..10 {
            s.spawn(|| {
                for _ in 0..1000 {
                    atomic.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!(
        "[2] Atomic : 10 thread × 1000 lần += 1 → {}",
        atomic.load(Ordering::Relaxed)
    );
}

// ── 3. Không thể đọc bộ nhớ chưa khởi tạo ───────────────────────────
fn demo_uninitialized() {
    println!("── [3] Uninitialized memory ──");
    // let x: i32;
    // println!("{x}");
    //     ⛔ error[E0381]: used binding `x` isn't initialized
    #[allow(clippy::needless_late_init)] // cố ý tách khai báo và gán để minh họa
    let x: i32; // khai báo trước, gán sau: được, miễn là gán TRƯỚC khi đọc
    x = 42;
    println!("[3] x = {x}  (Rust không có giá trị rác)");
}

// ── 4. Type confusion ───────────────────────────────────────────────
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug)]
struct Circle {
    radius: f32,
    area: f32,
}

fn print_shape_point(p: &Point) {
    println!("[4] Point  {{ x: {}, y: {} }}", p.x, p.y);
}

fn print_shape_circle(c: &Circle) {
    println!("[4] Circle {{ radius: {}, area: {} }}", c.radius, c.area);
}

fn demo_type_confusion() {
    println!("── [4] Type confusion ──");
    let point = Point { x: 10, y: 20 };
    let circle = Circle {
        radius: 1.5,
        area: 7.07,
    };

    print_shape_point(&point);
    print_shape_circle(&circle);
    // print_shape_circle(&point);
    //     ⛔ error[E0308]: mismatched types — expected `&Circle`, found `&Point`
    // print_shape_circle(&point as &Circle);
    //     ⛔ error[E0605]: non-primitive cast: `&Point` as `&Circle`

    // Code C trong bài giảng đọc 2 số int như thể 2 số float.
    // Để thấy C in ra gì, ta "đọc bit của i32 như f32" một cách CÓ CHỦ ĐÍCH (an toàn):
    println!(
        "[4] Nếu đọc nhầm Point{{10, 20}} thành Circle (như C): radius = {:e}, area = {:e}",
        f32::from_bits(point.x as u32),
        f32::from_bits(point.y as u32)
    );
    println!(
        "[4] Bit của 10_i32 = {:#010X}, bit của 10.0_f32 = {:#010X} → cùng 4 byte, khác hẳn nhau",
        10_i32,
        10.0_f32.to_bits()
    );
}

// ── 5. Kiểm tra kiểu nghiêm ngặt: u8 không tự thành u32 ─────────────
fn process(value: u32) {
    println!("[5] process({value})");
}

fn demo_strict_typing() {
    println!("── [5] Strict typing ──");
    let data: u8 = 42;
    // process(data);
    //     ⛔ error[E0308]: mismatched types — expected `u32`, found `u8`
    //        (dù u8 "vừa" trong u32; đây KHÔNG phải lint, không tắt được bằng #[allow])
    process(data as u32); // ✅ ép kiểu tường minh
    process(u32::from(data)); // ✅ cách "chuẩn" hơn: From — chỉ có khi đổi kiểu không mất dữ liệu
}

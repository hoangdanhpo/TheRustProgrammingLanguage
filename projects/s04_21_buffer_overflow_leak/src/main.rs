//! Section 4 - Bài 21: What does Rust's memory safety mean? Part-2
//!   Buffer overflow → panic · stack unwinding · panic hook + catch_unwind · memory leak
//!
//! Chạy:
//!   cargo run -q -p s04_21_buffer_overflow_leak            → các demo, chương trình chạy tới cuối
//!   cargo run -q -p s04_21_buffer_overflow_leak -- panic   → demo của bài giảng: panic và dừng

use std::cell::RefCell;
use std::panic;
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicBool, Ordering};

/// Biến toàn cục: bật khi có panic (giống cờ fail-safe trong firmware)
static FAIL_SAFE_MODE: AtomicBool = AtomicBool::new(false);

fn main() {
    if std::env::args().nth(1).as_deref() == Some("panic") {
        demo_buffer_overflow(); // panic → chương trình dừng, exit code 101
        println!("Dòng này không bao giờ được in");
        return;
    }

    demo_panic_hook_catch_unwind();
    demo_unwinding_drop();
    demo_memory_leak();
}

// ── 1. Buffer overflow: Rust kiểm tra biên lúc chạy → panic ─────────
fn demo_buffer_overflow() {
    let buffer = [1, 2, 3, 4, 5]; // 5 phần tử: index hợp lệ 0..=4
    let n = buffer.len() * 2; // 10: tính lúc chạy (hằng số thì compiler bắt ngay lúc compile)
    #[allow(clippy::needless_range_loop)] // cố ý duyệt bằng index để gây tràn
    for i in 0..n {
        println!("buffer[{i}] = {}", buffer[i]); // i = 5 → panic: index out of bounds
    }
}

// ── 2. Panic hook + catch_unwind: bắt panic, chương trình chạy tiếp ─
fn demo_panic_hook_catch_unwind() {
    println!("── [2] panic hook + catch_unwind ──");

    // Cài hook: chạy NGAY khi có panic (thay cho thông báo mặc định)
    panic::set_hook(Box::new(|info| {
        FAIL_SAFE_MODE.store(true, Ordering::SeqCst);
        eprintln!("⚠️  [hook] Panic bắt được: {info}");
        eprintln!("⚠️  [hook] → Chuyển sang FAIL-SAFE MODE");
    }));

    // Bọc đoạn code có thể panic trong catch_unwind (nhận vào 1 closure: || { ... })
    let result = panic::catch_unwind(|| {
        demo_buffer_overflow();
    });

    println!(
        "[2] catch_unwind trả về: {}",
        if result.is_err() {
            "Err (đã panic)"
        } else {
            "Ok"
        }
    );
    println!(
        "[2] FAIL_SAFE_MODE = {} → chương trình VẪN CHẠY TIẾP ✅",
        FAIL_SAFE_MODE.load(Ordering::SeqCst)
    );

    let _ = panic::take_hook(); // gỡ hook, trả về hook mặc định
}

// ── 3. Stack unwinding: panic vẫn gọi drop() để dọn tài nguyên ──────
struct Resource(&'static str);

impl Drop for Resource {
    fn drop(&mut self) {
        println!("[3] 🧹 drop(): giải phóng {}", self.0);
    }
}

fn demo_unwinding_drop() {
    println!("── [3] stack unwinding ──");
    panic::set_hook(Box::new(|_| {})); // tắt thông báo panic cho gọn output
    let _ = panic::catch_unwind(|| {
        let _file = Resource("file log.txt");
        let _heap = Box::new(Resource("buffer trên heap"));
        println!("[3] Đã cấp phát 2 tài nguyên, giờ panic...");
        panic!("lỗi giả lập");
    });
    let _ = panic::take_hook();
    println!("[3] Unwinding xong: cả 2 tài nguyên đã được drop (thứ tự ngược lại)");
}

// ── 4. Memory leak: hiếm, nhưng VẪN có thể xảy ra ───────────────────
struct Node {
    name: &'static str,
    next: RefCell<Option<Rc<Node>>>, // Rc = con trỏ đếm tham chiếu (strong)
}

impl Drop for Node {
    fn drop(&mut self) {
        println!("[4] 🧹 drop Node {}", self.name);
    }
}

struct WeakNode {
    name: &'static str,
    next: RefCell<Option<Weak<WeakNode>>>, // Weak = KHÔNG tăng strong count
}

impl Drop for WeakNode {
    fn drop(&mut self) {
        println!("[4] 🧹 drop WeakNode {}", self.name);
    }
}

fn demo_memory_leak() {
    println!("── [4] memory leak ──");

    // 4a. Vòng tham chiếu Rc: A → B → A → không bao giờ về 0 → LEAK
    {
        let a = Rc::new(Node {
            name: "A",
            next: RefCell::new(None),
        });
        let b = Rc::new(Node {
            name: "B",
            next: RefCell::new(Some(Rc::clone(&a))),
        });
        *a.next.borrow_mut() = Some(Rc::clone(&b)); // khép vòng
        println!(
            "[4a] Rc cycle: strong(A) = {}, strong(B) = {}",
            Rc::strong_count(&a),
            Rc::strong_count(&b)
        );
    } // a, b ra khỏi scope: count 2 → 1, KHÔNG về 0 → không có dòng "drop Node" nào!
    println!("[4a] Ra khỏi scope nhưng A, B KHÔNG được drop → memory leak 💧");

    // 4b. Sửa bằng Weak: một chiều dùng Weak → không tạo vòng strong
    {
        let a = Rc::new(WeakNode {
            name: "A",
            next: RefCell::new(None),
        });
        let b = Rc::new(WeakNode {
            name: "B",
            next: RefCell::new(Some(Rc::downgrade(&a))),
        });
        *a.next.borrow_mut() = Some(Rc::downgrade(&b));
        println!(
            "[4b] Weak: strong(A) = {}, weak(A) = {}",
            Rc::strong_count(&a),
            Rc::weak_count(&a)
        );
    } // strong count về 0 → drop bình thường
    println!("[4b] Dùng Weak → không leak ✅");

    // 4c. Leak CÓ CHỦ ĐÍCH
    let forgotten = Resource("Resource bị mem::forget");
    std::mem::forget(forgotten); // bảo Rust: đừng gọi drop() → không có dòng "drop()" nào
    let leaked: &'static mut [u8; 4] = Box::leak(Box::new([0xDE, 0xAD, 0xBE, 0xEF]));
    println!("[4c] mem::forget: không drop · Box::leak → &'static: {leaked:02X?}");
}

//! 6. MEMORY LEAK (rò rỉ bộ nhớ) — Rust chỉ "mostly avoided"
//!
//! ❌ C:
//! ```c
//! void handle(void) {
//!     char *buf = malloc(1024);
//!     if (error) return;       // 💥 quên free → mỗi lần lỗi mất 1KB
//!     free(buf);
//! }
//! ```
//! 🔧 Cách fix C/C++: free ở mọi nhánh return, dùng valgrind; C++ dùng RAII/smart pointer.
//!
//! ✅ Rust: RAII là MẶC ĐỊNH — owner hết scope là tự giải phóng, kể cả khi return sớm.
//! ⚠️ Nhưng Rust KHÔNG cam kết 100%: vòng tham chiếu `Rc` vẫn leak được.
//!    Leak không gây UB (không hỏng bộ nhớ) nên Rust coi nó là "safe".

use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Res(&'static str);

impl Drop for Res {
    fn drop(&mut self) {
        println!("  🗑️  giải phóng {}", self.0);
    }
}

/// Return sớm vẫn giải phóng đúng — khác với ví dụ C ở trên.
fn handle(error: bool) {
    let _buf = Res("buf");
    if error {
        println!("  lỗi → return sớm");
        return; // ← _buf vẫn tự được giải phóng
    }
    println!("  xử lý xong");
}

/// Node có con trỏ MẠNH (Rc) tới node khác.
struct Node {
    name: &'static str,
    next: RefCell<Option<Rc<Node>>>, // RefCell: cho phép sửa bên trong Rc (học sau)
}

/// Node có con trỏ YẾU (Weak) tới node khác — không giữ node kia sống.
struct WeakNode {
    name: &'static str,
    next: RefCell<Option<Weak<WeakNode>>>,
}

impl Drop for Node {
    fn drop(&mut self) {
        println!("  🗑️  giải phóng Node {}", self.name);
    }
}

impl Drop for WeakNode {
    fn drop(&mut self) {
        println!("  🗑️  giải phóng WeakNode {}", self.name);
    }
}

pub fn run() {
    println!("[raii] return sớm:");
    handle(true);
    println!("[raii] chạy bình thường:");
    handle(false);

    // ⚠️ LEAK: A → B và B → A bằng Rc. Bộ đếm không bao giờ về 0.
    println!("\n[rc cycle] A ⇄ B bằng Rc (con trỏ mạnh):");
    {
        let a = Rc::new(Node {
            name: "A",
            next: RefCell::new(None),
        });
        let b = Rc::new(Node {
            name: "B",
            next: RefCell::new(None),
        });
        *a.next.borrow_mut() = Some(Rc::clone(&b));
        *b.next.borrow_mut() = Some(Rc::clone(&a));
        println!(
            "  số owner: A = {}, B = {}",
            Rc::strong_count(&a),
            Rc::strong_count(&b)
        );
    }
    println!("  → KHÔNG có dòng 'giải phóng' nào: A và B bị LEAK!");

    // ✅ Fix: một chiều dùng Weak (≈ std::weak_ptr), không tăng bộ đếm
    println!("\n[weak] B → A bằng Weak thay vì Rc:");
    {
        let a = Rc::new(WeakNode {
            name: "A",
            next: RefCell::new(None),
        });
        let b = Rc::new(WeakNode {
            name: "B",
            next: RefCell::new(None),
        });
        *b.next.borrow_mut() = Some(Rc::downgrade(&a)); // con trỏ yếu
        println!(
            "  số owner: A = {}, B = {}",
            Rc::strong_count(&a),
            Rc::strong_count(&b)
        );
    }
    println!("  → cả hai đều được giải phóng ✅");
}

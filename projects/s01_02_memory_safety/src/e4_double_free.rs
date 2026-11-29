//! 4. DOUBLE FREE
//!
//! ❌ C:
//! ```c
//! int *a = malloc(sizeof(int));
//! int *b = a;      // copy con trỏ: giờ cả a và b đều "nghĩ" mình là chủ
//! free(a);
//! free(b);         // 💥 free cùng vùng nhớ 2 lần → hỏng heap allocator
//! ```
//! 🔧 Cách fix C: gán NULL sau free (free(NULL) không làm gì).
//! 🔧 C++: std::unique_ptr cấm copy. Nhưng sau std::move(a), `a` vẫn dùng được
//!    (lúc này là nullptr) → lại quay về lỗi null.
//!
//! ✅ Rust — OWNERSHIP:
//!    • Mỗi giá trị có ĐÚNG 1 owner.
//!    • `let b = a;` = CHUYỂN (move) quyền sở hữu, `a` không dùng được nữa.
//!    • Chỉ owner cuối cùng giải phóng, ĐÚNG 1 LẦN, tự động.

use std::rc::Rc;

/// Một "buffer" giả lập, in ra khi được cấp phát / giải phóng để ta quan sát.
struct Buffer {
    name: String,
}

impl Buffer {
    fn new(name: &str) -> Buffer {
        println!("  📦 cấp phát {name}");
        Buffer {
            name: name.to_string(),
        }
    }
}

/// `Drop` giống destructor C++: tự chạy khi owner ra khỏi scope.
impl Drop for Buffer {
    fn drop(&mut self) {
        println!("  🗑️  giải phóng {}", self.name);
    }
}

/// `Clone` = copy sâu: tạo một vùng nhớ MỚI, độc lập.
impl Clone for Buffer {
    fn clone(&self) -> Buffer {
        Buffer::new(&format!("{} (bản copy)", self.name))
    }
}

pub fn run() {
    // --- Ví dụ 1: MOVE — chuyển quyền sở hữu ---
    println!("[move] let b = a;");
    {
        let a = Buffer::new("A");
        let b = a; // quyền sở hữu chuyển từ a sang b, KHÔNG copy dữ liệu

        // drop(a);
        //     error[E0382]: use of moved value: `a`
        // drop(b);
        // drop(b);
        //     error[E0382]: use of moved value: `b`   (free 2 lần cũng bị chặn)

        println!("  đang dùng {}", b.name);
    } // ← chỉ b là owner → giải phóng ĐÚNG 1 LẦN
    println!();

    // --- Ví dụ 2: CLONE — muốn 2 bản thật sự thì copy sâu ---
    println!("[clone] let b = a.clone();");
    {
        let a = Buffer::new("B");
        let b = a.clone(); // 2 vùng nhớ riêng biệt → 2 owner riêng
        println!("  có {} và {}", a.name, b.name);
    } // ← mỗi bản được giải phóng 1 lần (thứ tự ngược với lúc tạo)
    println!();

    // --- Ví dụ 3: Rc — nhiều chủ cùng chia sẻ 1 vùng nhớ (≈ shared_ptr) ---
    println!("[rc] nhiều owner dùng chung");
    {
        let a = Rc::new(Buffer::new("C"));
        println!("  số owner = {}", Rc::strong_count(&a));
        {
            let b = Rc::clone(&a); // KHÔNG copy dữ liệu, chỉ tăng bộ đếm
            println!("  số owner = {} (thêm b)", Rc::strong_count(&b));
        } // b hết scope → bộ đếm giảm, chưa giải phóng
        println!("  số owner = {} (b đã hết scope)", Rc::strong_count(&a));
    } // ← bộ đếm về 0 → giải phóng ĐÚNG 1 LẦN
}

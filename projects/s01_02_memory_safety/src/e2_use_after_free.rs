//! 2. USE AFTER FREE
//!
//! ❌ C:
//! ```c
//! char *name = malloc(16);
//! strcpy(name, "Danh");
//! free(name);
//! printf("%s", name);      // 💥 đọc vùng nhớ đã trả lại → rác hoặc crash
//! ```
//! 🔧 Cách fix của C: `free(name); name = NULL;` rồi luôn kiểm tra NULL.
//!
//! ✅ Rust — OWNERSHIP: giá trị đã bị giải phóng (hoặc đã chuyển chủ)
//!    thì biến cũ KHÔNG dùng được nữa → lỗi compile.

/// Hàm nhận QUYỀN SỞ HỮU `s`. Khi hàm kết thúc, `s` bị giải phóng.
fn consume(s: String) {
    println!("[consume] nhận \"{s}\" rồi giải phóng nó khi hàm kết thúc");
}

/// Hàm chỉ MƯỢN `s` (dấu &), không giải phóng nó.
fn borrow(s: &str) {
    println!("[borrow]  chỉ mượn \"{s}\", chủ vẫn giữ nguyên");
}

pub fn run() {
    let name = String::from("Danh"); // cấp phát trên heap

    // ⛔ Dùng sau khi giải phóng:
    // drop(name);              // giải phóng (giống free)
    // println!("{name}");
    //     error[E0382]: borrow of moved value: `name`

    // ✅ Chỉ cho mượn → dùng tiếp thoải mái
    borrow(&name);
    borrow(&name);

    // ✅ Chuyển quyền sở hữu vào hàm → sau đó `name` không còn dùng được
    consume(name);
    // println!("{name}");      // ⛔ E0382: `name` đã chuyển (move) vào consume()

    println!("[run]     compiler đảm bảo không ai dùng `name` sau khi nó bị free");
}

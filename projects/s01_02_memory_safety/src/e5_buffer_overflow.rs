//! 5. BUFFER OVERFLOW
//!
//! ❌ C:
//! ```c
//! int arr[5] = {1, 2, 3, 4, 5};
//! arr[10] = 99;            // 💥 ghi đè lên vùng nhớ khác trên stack, C không kiểm tra
//!
//! char buf[8];
//! strcpy(buf, "chuoi dai hon 8 ky tu");   // 💥 tràn buffer → lỗ hổng bảo mật kinh điển
//! ```
//! 🔧 Cách fix C/C++: tự kiểm tra độ dài, dùng strncpy/snprintf, vector::at().
//!
//! ✅ Rust: mảng/slice LUÔN biết độ dài của nó.
//!    • Index biết trước lúc compile → lỗi compile.
//!    • Index chỉ biết lúc chạy    → PANIC (dừng có kiểm soát), không ghi đè bộ nhớ.
//!    ⚠️ Lưu ý: kiểm tra này chủ yếu diễn ra lúc CHẠY, không phải lúc compile.

use std::hint::black_box;

/// Slice `&[i32]` = con trỏ + độ dài (fat pointer). Hàm luôn biết arr dài bao nhiêu,
/// khác với C phải truyền thêm tham số `len`.
fn sum(arr: &[i32]) -> i32 {
    let mut total = 0;
    for x in arr {
        // ✅ Dùng iterator: không cần index → không thể vượt ra ngoài
        total += x;
    }
    total
}

pub fn run() {
    let arr = [1, 2, 3, 4, 5];

    // ⛔ Index cố định, compiler biết trước là sai:
    // println!("{}", arr[10]);
    //     error: this operation will panic at runtime

    println!(
        "[len]      arr có {} phần tử, tổng = {}",
        arr.len(),
        sum(&arr)
    );

    // ✅ Cách an toàn: .get() trả về Option, không bao giờ panic
    let i = black_box(10); // black_box: giả lập giá trị chỉ biết lúc chạy
    match arr.get(i) {
        Some(v) => println!("[get]      arr[{i}] = {v}"),
        None => println!("[get]      arr[{i}] không tồn tại → None"),
    }

    // Index sai lúc chạy → PANIC. Ta "bắt" panic lại ở đây chỉ để quan sát.
    // (Thông báo "panicked at ... index out of bounds" bên dưới là CỐ Ý.)
    let result = std::panic::catch_unwind(|| arr[i]);
    if result.is_err() {
        println!("[panic]    arr[{i}] → chương trình dừng có kiểm soát, bộ nhớ không bị ghi đè");
    }

    // ✅ Chuỗi trong Rust tự quản lý độ dài, không có strcpy tràn buffer
    let mut s = String::with_capacity(8);
    s.push_str("chuoi dai hon 8 ky tu"); // tự cấp phát thêm khi cần
    println!("[string]   \"{s}\" (dài {} byte)", s.len());
}

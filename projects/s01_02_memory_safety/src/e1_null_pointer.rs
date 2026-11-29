//! 1. NULL POINTER DEREFERENCE
//!
//! ❌ C:
//! ```c
//! int *find(int *arr, int len, int target) {
//!     for (int i = 0; i < len; i++)
//!         if (arr[i] == target) return &arr[i];
//!     return NULL;                    // không tìm thấy
//! }
//! int *p = find(arr, 5, 99);
//! printf("%d", *p);                   // 💥 p == NULL → crash / HardFault
//! ```
//! 🔧 Cách fix của C: nhớ `if (p != NULL)`. Quên thì compiler vẫn cho qua.
//!
//! ✅ Rust: không có NULL. "Có thể không có" phải dùng `Option<T>`,
//!    và compiler bắt xử lý trường hợp `None`.

/// Trả về vị trí của `target`, hoặc `None` nếu không có.
/// Nhìn kiểu trả về là biết ngay: hàm này CÓ THỂ không có kết quả.
fn find(arr: &[i32], target: i32) -> Option<usize> {
    for (i, &value) in arr.iter().enumerate() {
        if value == target {
            return Some(i);
        }
    }
    None
}

pub fn run() {
    let arr = [10, 20, 30, 40, 50];

    // ⛔ Không dùng thẳng Option như một con số được:
    // let pos = find(&arr, 30);
    // let next = pos + 1;
    //     error[E0369]: cannot add `{integer}` to `Option<usize>`

    // ⛔ Không có reference "rỗng": biến phải được gán trước khi dùng
    // let r: &i32;
    // println!("{}", *r);
    //     error[E0381]: used binding `r` isn't initialized

    // ✅ Cách 1: match — xử lý đầy đủ cả 2 trường hợp
    for target in [30, 99] {
        match find(&arr, target) {
            Some(i) => println!("[match]     tìm thấy {target} ở vị trí {i}"),
            None => println!("[match]     không có {target} trong mảng"),
        }
    }

    // ✅ Cách 2: if let — chỉ quan tâm khi có giá trị
    if let Some(i) = find(&arr, 50) {
        println!("[if let]    50 ở vị trí {i}");
    }

    // ✅ Cách 3: dùng giá trị mặc định khi không có
    let pos = find(&arr, 99).unwrap_or(999);
    println!("[unwrap_or] vị trí của 99 = {pos} (999 là giá trị mặc định khi không tìm thấy)");
}

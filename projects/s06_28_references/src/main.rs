//! Section 6 - Bài 28: References
//! Chạy: cargo run -q -p s06_28_references
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Tạo reference bằng & ─────────────────────────────────────
    let value: i32 = 42; // referent (giá trị được trỏ tới)
    let ref_of_value = &value; // reference: kiểu &i32 (≈ con trỏ C)
    println!(
        "[1] value: {}, ref_of_value: {}",
        type_of(&value),
        type_of(&ref_of_value)
    );

    // ── 2. Dereference: thủ công (*) và tự động ─────────────────────
    println!("[2] *ref_of_value = {}", *ref_of_value); // manual dereferencing
    println!("[2]  ref_of_value = {}", ref_of_value); // automatic: Display in ra GIÁ TRỊ, không in địa chỉ

    // let tmp: i32 = ref_of_value;
    //     ⛔ error[E0308]: mismatched types — expected `i32`, found `&i32`
    let tmp: i32 = *ref_of_value; // ✅ phải * để lấy giá trị
    print_value(tmp);
    print_value(*ref_of_value); // ✅ hàm nhận i32 → truyền *ref

    // ── 3. In địa chỉ bằng {:p} ─────────────────────────────────────
    println!(
        "[3] {{:p}} ref_of_value  = {:p}  ← địa chỉ của value (nội dung của reference)",
        ref_of_value
    );
    println!("[3] {{:p}} &value        = {:p}  ← cùng địa chỉ", &value);
    println!(
        "[3] {{:p}} &ref_of_value = {:p}  ← địa chỉ của CHÍNH biến reference",
        &ref_of_value
    );

    // ── 4. Kích thước: reference = 1 con trỏ ────────────────────────
    println!(
        "[4] size_of::<i32>() = {} byte, size_of::<&i32>() = {} byte (máy 64-bit)",
        size_of::<i32>(),
        size_of::<&i32>()
    );

    // ── 5. Reference immutable mặc định ─────────────────────────────
    // *ref_of_value = 100;
    //     ⛔ error[E0594]: cannot assign to `*ref_of_value`, which is behind a `&` reference

    // ── 6. Reference không bao giờ null: muốn "có thể không có" → Option ─
    let maybe: Option<&i32> = None; // ≈ con trỏ NULL, nhưng BẮT BUỘC kiểm tra
    match maybe {
        Some(r) => println!("[6] có giá trị {r}"),
        None => println!("[6] Option<&i32> = None (Rust không có reference null)"),
    }
}

fn print_value(val: i32) {
    println!("[2] print_value: {val}");
}

fn type_of<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}

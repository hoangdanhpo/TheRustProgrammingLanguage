//! Section 3 - Bài 17: Array and array iteration
//! Chạy: cargo run -q -p s03_17_arrays
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Tạo mảng: kiểu [T; N] tự suy ra hoặc ghi rõ ──────────────
    let my_array = [2.5, 4.0, 3.8]; // không ghi kiểu → [f64; 3]
    let my_array2: [f64; 3] = [2.5, 4.0, 3.8]; // ghi rõ → giống hệt
    let ops = ['+', '-']; // mảng char → [char; 2]
    let mixed = [1, 2, 3_u8, 67, 89]; // 1 phần tử là u8 → CẢ MẢNG là [u8; 5]
    println!("[1] my_array  = {my_array:?}  : {}", type_name(&my_array));
    println!("[1] my_array2 = {my_array2:?}  : {}", type_name(&my_array2));
    println!("[1] ops       = {ops:?}       : {}", type_name(&ops));
    println!("[1] mixed     = {mixed:?} : {}", type_name(&mixed));
    // let wrong: [f64; 4] = [2.5, 4.0, 3.8];
    //     ⛔ error[E0308]: mismatched types — expected an array with a size of 4, found one with a size of 3

    // ── 2. Kích thước phải là HẰNG SỐ lúc compile ───────────────────
    // let n = 4;
    // let buf = [0_u8; n];
    //     ⛔ error[E0435]: attempt to use a non-constant value in a constant
    const BUF_SIZE: usize = 4; // const → OK
    let small_buf = [0_u8; BUF_SIZE];
    println!("[2] small_buf = {small_buf:?}");
    // Muốn đổi kích thước lúc chạy → Vec (học sau)
    let mut v = vec![1, 2, 3];
    v.push(4);
    println!("[2] Vec có thể push: {v:?}");

    // ── 3. In mảng: {:?} / {:#?} (Debug trait), không dùng được {} ───
    let my_array = [1, 2, 3];
    // println!("{}", my_array);
    //     ⛔ error[E0277]: `[{integer}; 3]` doesn't implement `std::fmt::Display`
    println!("[3] {{:?}}  → {my_array:?}");
    println!("[3] {{:#?}} → {my_array:#?}");

    // ── 4. Repeat expression: [V; N] = giá trị V lặp lại N lần ──────
    let array2: [i32; 10] = [0; 10]; // 10 số 0
    let array3 = [5_u8; 4]; // [5, 5, 5, 5]
    let floats = [4.5; 10]; // 10 phần tử 4.5
    let buffer = [0_u8; 1024]; // buffer 1 KB, tất cả = 0 (không cần gõ 1024 số 0!)
    println!("[4] array2 = {array2:?}");
    println!("[4] array3 = {array3:?}");
    println!("[4] floats = {floats:?}");
    println!(
        "[4] buffer: {} phần tử, {} byte, 8 phần tử đầu = {:?}",
        buffer.len(),
        size_of_val(&buffer),
        &buffer[..8] // slice: lấy 8 phần tử đầu (học sau)
    );
    // Không có [0; 1024] với `_u8` → mặc định i32 → 4096 byte!
    let buffer_i32 = [0; 1024];
    println!(
        "[4] [0; 1024] không suffix: {} byte",
        size_of_val(&buffer_i32)
    );

    // ── 5. Truy cập phần tử: index bắt đầu từ 0 ─────────────────────
    let array1 = [5, 4, 3, 2, 1];
    let element = array1[3]; // phần tử thứ 4
    println!("[5] array1[3] = {element}");
    // array1[3] = 10;
    //     ⛔ error[E0594]: cannot assign to `array1[_]`, as `array1` is not declared as mutable

    let mut array2 = [5_u8; 5]; // `mut` → được sửa
    array2[4] = 10;
    println!("[5] array2 = {array2:?}"); // [5, 5, 5, 5, 10]

    // Truy cập ngoài phạm vi
    // println!("{}", array1[5]);
    //     ⛔ error: this operation will panic at runtime — index out of bounds: the len is 5 but the index is 5
    let idx = array1.len(); // giá trị tính lúc chạy
    match array1.get(idx) {
        Some(x) => println!("[5] array1.get({idx}) = {x}"),
        None => println!("[5] array1.get({idx}) = None (ngoài phạm vi, không crash)"),
    }

    // ── 6. Duyệt mảng bằng for ... in ───────────────────────────────
    // Ví dụ trong bài giảng (Rust Playground → 297)
    let my_array = [10, -67, 88, -5, -2, 99, 132, 42]; // [i32; 8]
    let mut sum = 0; // `mut` vì sẽ cộng dồn
    for e in my_array {
        // e = loop variable, lần lượt = 10, -67, 88... (kiểu i32)
        sum += e; // = sum = sum + e;
    }
    println!("[6] sum = {sum}");

    // Ví dụ trên slide
    let my_array = [56, 78, -67, 56, 89, 45];
    let mut sum = 0;
    #[allow(clippy::assign_op_pattern)] // giữ y hệt slide; clippy khuyên viết `sum += i`
    for i in my_array {
        sum = sum + i;
    }
    println!("[6] Sum is {sum}");

    // Cần cả chỉ số lẫn giá trị → .iter().enumerate()
    print!("[6] ");
    for (index, value) in my_array.iter().enumerate() {
        print!("[{index}]={value} ");
    }
    println!();

    // Gọn nhất: method có sẵn
    println!(
        "[6] sum() = {}, max() = {:?}, min() = {:?}, contains(&89) = {}",
        my_array.iter().sum::<i32>(),
        my_array.iter().max(),
        my_array.iter().min(),
        my_array.contains(&89)
    );

    // ── 7. Mảng 2 chiều ──────────────────────────────────────────────
    let matrix: [[u8; 3]; 2] = [[1, 2, 3], [4, 5, 6]];
    println!("[7] matrix = {matrix:?}, matrix[1][2] = {}", matrix[1][2]);
}

/// Tên kiểu của biến (chỉ để học)
fn type_name<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}

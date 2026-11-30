//! Section 13 - Bài 72: Option<T> type
//! Chạy: cargo run -q -p s13_72_option
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::mem::size_of;

fn main() {
    // ── 1. Tạo Option: Some / None có sẵn trong prelude ─────────────
    let v1 = Option::Some(20); // viết đầy đủ
    let v1b = Some(20); // viết gọn — Option, Some, None có sẵn, không cần `use`
    let v2: Option<String> = Some(String::from("hello"));
    let v3: Option<i32> = None; // None cần biết T
    let v4 = Option::<i32>::None; // hoặc turbofish ::<i32>
    // let v5 = None;
    //     ⛔ error[E0282]: type annotations needed for `Option<_>`
    println!("[1] v1 = {v1:?}, v1b = {v1b:?}, v2 = {v2:?}, v3 = {v3:?}, v4 = {v4:?}");
    // println!("{}", v1);
    //     ⛔ error[E0277]: `Option<{integer}>` doesn't implement `std::fmt::Display`

    // ── 2. Trả về -1 khi không tìm thấy (kiểu C) → nguy hiểm ────────
    let my_array = [5, 6, 7, 88, 9];
    println!(
        "[2] find_value_c_style(88) = {}",
        find_value_c_style(&my_array, 88)
    );
    println!(
        "[2] find_value_c_style(100) = {}",
        find_value_c_style(&my_array, 100)
    );
    let bad_index = find_value_c_style(&my_array, 100) as usize; // quên kiểm tra -1!
    println!("[2] -1 as usize = {bad_index}");
    // my_array[bad_index]
    //     → panic: index out of bounds: the len is 5 but the index is 18446744073709551615

    // ── 3. Trả về Option → BẮT BUỘC xử lý trường hợp không có ───────
    // my_array[find_value(&my_array, 6) as usize]
    //     ⛔ error[E0605]: non-primitive cast: `Option<i32>` as `usize`
    for target in [6, 100] {
        if let Some(i) = find_value(&my_array, target) {
            println!("[3] {target} found at index {i}");
        } else {
            println!("[3] {target}: Value not found in the array");
        }
    }
    // Bản tốt hơn: index trả về luôn là usize (không cần ép kiểu)
    match find_index(&my_array, 88) {
        Some(i) => println!(
            "[3] find_index(88) = Some({i}) → my_array[{i}] = {}",
            my_array[i]
        ),
        None => println!("[3] not found"),
    }

    // ── 4. Một vài method hay dùng (xem trước) ──────────────────────
    let found = find_index(&my_array, 7);
    let missing = find_index(&my_array, 100);
    println!(
        "[4] is_some = {}, is_none = {}",
        found.is_some(),
        missing.is_none()
    );
    println!(
        "[4] unwrap_or(999): found → {}, missing → {}",
        found.unwrap_or(999),
        missing.unwrap_or(999)
    );
    println!(
        "[4] map(|i| i * 10): found → {:?}, missing → {:?}",
        found.map(|i| i * 10),
        missing.map(|i| i * 10)
    );
    println!("[4] found.unwrap() = {}", found.unwrap()); // OK vì chắc chắn Some
    // missing.unwrap()
    //     → panic: called `Option::unwrap()` on a `None` value

    // ── 5. Bạn đã gặp Option từ trước ───────────────────────────────
    println!(
        "[5] char::from_u32(0x41) = {:?}, char::from_u32(0xD800) = {:?}",
        char::from_u32(0x41),
        char::from_u32(0xD800)
    );
    println!(
        "[5] \"Rust\".chars().nth(1) = {:?}, nth(10) = {:?}",
        "Rust".chars().nth(1),
        "Rust".chars().nth(10)
    );

    // ── 6. Embedded: FIFO nhận dữ liệu ──────────────────────────────
    let mut rx_fifo = vec![b'K', b'O'];
    while let Some(byte) = rx_fifo.pop() {
        // while let: lặp tới khi pop() trả None (học kỹ ở phần vòng lặp)
        println!("[6] got {:?}", byte as char);
    }
    println!("[6] pop() khi rỗng = {:?}", rx_fifo.pop());

    // ── 7. Kích thước: Option có tốn thêm bộ nhớ không? ─────────────
    println!(
        "[7] u32 = {}, Option<u32> = {} | &u32 = {}, Option<&u32> = {} | Box<u32> = {}, Option<Box<u32>> = {}",
        size_of::<u32>(),
        size_of::<Option<u32>>(),
        size_of::<&u32>(),
        size_of::<Option<&u32>>(),
        size_of::<Box<u32>>(),
        size_of::<Option<Box<u32>>>()
    );
}

/// Kiểu C: trả -1 nếu không thấy
fn find_value_c_style(arr: &[i32], target: i32) -> i32 {
    for (index, &value) in arr.iter().enumerate() {
        if value == target {
            return index as i32; // index là usize → phải ép (không ép: E0308 expected i32, found usize)
        }
    }
    -1
}

/// Bản bài giảng: Option<i32>
fn find_value(arr: &[i32], target: i32) -> Option<i32> {
    for (index, &value) in arr.iter().enumerate() {
        if value == target {
            return Some(index as i32);
        }
    }
    None
}

/// Bản cải tiến: Option<usize> — đúng kiểu của index, không cần `as`
fn find_index(arr: &[i32], target: i32) -> Option<usize> {
    for (index, &value) in arr.iter().enumerate() {
        if value == target {
            return Some(index);
        }
    }
    None
}

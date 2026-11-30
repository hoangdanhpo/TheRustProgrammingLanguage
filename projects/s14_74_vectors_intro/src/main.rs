//! Section 14 - Bài 74: Introduction to Vectors
//! Chạy: cargo run -q -p s14_74_vectors_intro
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[allow(clippy::vec_init_then_push)]
fn main() {
    // ── 1. Vec::new() + push (ví dụ trên slide) ─────────────────────
    // (clippy vec_init_then_push khuyên viết vec![1, 2, 3, 4, 5]; giữ như slide → #[allow] trên main)
    let mut v = Vec::new(); // kiểu CHƯA biết...
    v.push(1); // ...tới đây compiler suy ra Vec<i32>
    v.push(2);
    v.push(3);
    v.push(4);
    v.push(5);
    print!("[1] for i in v:");
    for i in &v {
        print!(" {i}");
    }
    println!("  (kiểu: {})", std::any::type_name_of_val(&v));
    // let v = Vec::new();   (không dùng gì thêm)
    //     ⛔ error[E0282]: type annotations needed for `Vec<_>`

    // ── 2. Ghi rõ kiểu; Vec rỗng chưa cấp phát heap ─────────────────
    let mut typed: Vec<i32> = Vec::new();
    println!(
        "[2] Vec::new(): len = {}, capacity = {} (chưa cấp phát heap)",
        typed.len(),
        typed.capacity()
    );
    typed.push(42);
    println!(
        "[2] sau push(42): len = {}, capacity = {}",
        typed.len(),
        typed.capacity()
    );
    // let v = vec![1, 2]; v.push(3);
    //     ⛔ error[E0596]: cannot borrow `v` as mutable, as it is not declared as mutable

    // ── 3. Macro vec! ───────────────────────────────────────────────
    let a = vec![1, 2, 3];
    let zeros = vec![0u8; 8]; // 8 số 0 (giống [0u8; 8] nhưng trên heap)
    let empty: Vec<f32> = vec![]; // rỗng → phải ghi kiểu
    println!("[3] vec![1, 2, 3] = {a:?}, vec![0u8; 8] = {zeros:?}, vec![] = {empty:?}");

    // ── 4. Array → Vec ──────────────────────────────────────────────
    let arr = [1, 2, 3, 4]; // [i32; 4]
    let vec1 = arr.to_vec(); // Vec<i32>
    let vec2 = Vec::from(arr);
    let vec3 = Vec::from([1, 2, 3, 4]);
    let vec4 = Vec::from([10; 5]); // [giá trị; số lượng]
    println!(
        "[4] to_vec = {vec1:?}, from(arr) = {vec2:?}, from([..]) = {vec3:?}, from([10; 5]) = {vec4:?}"
    );

    // ── 5. In Vec: {:?}, không dùng {} ──────────────────────────────
    // println!("{}", a);
    //     ⛔ error[E0277]: `Vec<{integer}>` doesn't implement `std::fmt::Display`
    println!("[5] {{:?}} → {a:?}");

    // ── 6. Mọi phần tử CÙNG kiểu ────────────────────────────────────
    // let mut m = vec![1, 2]; m.push(3.5);
    //     ⛔ error[E0308]: mismatched types
    let names: Vec<String> = vec!["UART".to_string(), "SPI".to_string()];
    println!("[6] Vec<String> = {names:?}");

    // ── 7. Tăng trưởng và with_capacity (chi tiết ở Bài 75) ─────────
    let mut grow: Vec<i32> = Vec::new();
    let mut caps = vec![];
    for i in 0..10 {
        grow.push(i);
        caps.push(grow.capacity());
    }
    println!("[7] capacity sau mỗi push 0..10: {caps:?}");
    let mut pre: Vec<i32> = Vec::with_capacity(10);
    for i in 0..10 {
        pre.push(i);
    }
    println!(
        "[7] with_capacity(10): len = {}, capacity = {} (cấp phát 1 lần)",
        pre.len(),
        pre.capacity()
    );

    // ── 8. Vec có thể pop / co lại lúc chạy (array thì không) ────────
    let last = grow.pop();
    println!("[8] pop() = {last:?}, còn lại len = {}", grow.len());
}

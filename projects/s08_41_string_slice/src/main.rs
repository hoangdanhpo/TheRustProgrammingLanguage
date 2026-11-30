//! Section 8 - Bài 41: Slice of a String
//! Chạy: cargo run -q -p s08_41_string_slice
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Nhắc lại: slice của mảng = &[T] (2 word: ptr + len) ──────
    let arr = [10, 20, 30, 40, 50, 60];
    let arr_slice = &arr[1..5];
    println!(
        "[1] &arr[1..5] = {arr_slice:?} : {} ({} byte)",
        std::any::type_name_of_val(&arr_slice),
        size_of::<&[i32]>()
    );

    // ── 2. Slice của String = &str ──────────────────────────────────
    let s1 = String::from("hello");
    let s2 = &s1[0..=3]; // byte 0..=3 → "hell"
    println!(
        "[2] &s1[0..=3] = {s2:?} : {} ({} byte)",
        std::any::type_name_of_val(&s2),
        size_of::<&str>()
    );
    println!("[2] s2 trỏ vào heap của s1? {}", s2.as_ptr() == s1.as_ptr());

    // ── 3. String literal cũng là &str: ptr vào vùng read-only + len ─
    let lit = "hello!";
    println!(
        "[3] \"hello!\" : {} — ptr = {:p}, len = {}",
        std::any::type_name_of_val(&lit),
        lit.as_ptr(),
        lit.len()
    );

    // ── 4. &mut [i32]: sửa phần tử qua slice được ───────────────────
    let mut nums = [1, 2, 3, 4, 5]; // mảng phải `mut`
    let part = &mut nums[1..3]; // VÀ phải mượn `&mut`
    part[0] = 99;
    println!("[4] sau khi part[0] = 99: nums = {nums:?}");
    // let part = &nums[1..3]; part[0] = 99;
    //     ⛔ error[E0594]: cannot assign to `part[_]`, which is behind a `&` reference
    // (nums không có mut) let part = &mut nums[1..3];
    //     ⛔ error[E0596]: cannot borrow `nums` as mutable, as it is not declared as mutable

    // ── 5. &mut str: KHÔNG index để gán ký tự được ──────────────────
    let mut hello = String::from("hello");
    let h: &mut str = hello.as_mut_str();
    // h[0] = 'H';
    //     ⛔ error[E0277]: the type `str` cannot be indexed by `{integer}`
    h.make_ascii_uppercase(); // &mut str chỉ cho phép các thao tác GIỮ ĐÚNG UTF-8
    println!("[5] sau make_ascii_uppercase(): {hello}");

    // Vì sao? Ranh giới ký tự UTF-8 không đều nhau:
    let mixed = "h∞llo";
    println!(
        "[5] {mixed:?}: {} ký tự, {} byte → byte 1..4 là '∞', không phải 'h' cũng không phải 'l'",
        mixed.chars().count(),
        mixed.len()
    );
}

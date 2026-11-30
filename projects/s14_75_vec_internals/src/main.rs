//! Section 14 - Bài 75: Vectors under the hood
//! Chạy: cargo run -q -p s14_75_vec_internals
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[allow(clippy::vec_init_then_push)] // cố ý: tạo rỗng rồi push để quan sát capacity
fn main() {
    // ── 1. Vec trên stack = 3 word: ptr, len, capacity ──────────────
    println!(
        "[1] size_of::<Vec<i32>>() = {} byte · size_of::<Vec<u8>>() = {} · size_of::<Vec<String>>() = {}",
        size_of::<Vec<i32>>(),
        size_of::<Vec<u8>>(),
        size_of::<Vec<String>>()
    );

    // ── 2. Theo dõi len / capacity / địa chỉ heap khi push ──────────
    let mut v: Vec<i32> = Vec::new();
    println!(
        "[2] Vec::new(): len = {}, cap = {} (chưa có heap)",
        v.len(),
        v.capacity()
    );
    println!("[2]  push | len | cap | heap bytes | ptr                | ");
    let mut last_ptr = v.as_ptr();
    for i in 1..=20 {
        v.push(i);
        let moved = if v.as_ptr() != last_ptr {
            "← địa chỉ đổi"
        } else {
            ""
        };
        last_ptr = v.as_ptr();
        println!(
            "[2] {i:5} | {:3} | {:3} | {:10} | {:18p} | {moved}",
            v.len(),
            v.capacity(),
            v.capacity() * size_of::<i32>(),
            v.as_ptr()
        );
    }

    // ── 3. Capacity đầu tiên phụ thuộc kích thước phần tử ───────────
    let mut a: Vec<u8> = Vec::new();
    a.push(1);
    let mut b: Vec<i32> = Vec::new();
    b.push(1);
    let mut c: Vec<[u8; 2000]> = Vec::new();
    c.push([0; 2000]);
    println!(
        "[3] capacity sau push đầu tiên: Vec<u8> = {}, Vec<i32> = {}, Vec<[u8; 2000]> = {}",
        a.capacity(),
        b.capacity(),
        c.capacity()
    );

    // ── 4. with_capacity: cấp phát 1 lần, không cấp phát lại ────────
    let mut w: Vec<i32> = Vec::with_capacity(100);
    let start = w.as_ptr();
    for i in 0..100 {
        w.push(i);
    }
    println!(
        "[4] with_capacity(100) + 100 push: cap = {}, địa chỉ không đổi? {}",
        w.capacity(),
        start == w.as_ptr()
    );

    // ── 5. reserve / shrink_to_fit ──────────────────────────────────
    let mut r: Vec<i32> = vec![1, 2, 3];
    r.reserve(50); // đảm bảo còn chỗ cho ÍT NHẤT 50 phần tử nữa
    println!(
        "[5] sau reserve(50): len = {}, cap = {}",
        r.len(),
        r.capacity()
    );
    r.shrink_to_fit(); // trả bớt bộ nhớ thừa
    println!(
        "[5] sau shrink_to_fit(): len = {}, cap = {}",
        r.len(),
        r.capacity()
    );

    // ── 6. Borrow checker chặn "con trỏ treo sau realloc" ────────────
    let mut d = vec![1, 2, 3];
    let first = &d[0];
    println!("[6] first = {first}");
    // let first = &d[0];
    // d.push(4);               // có thể realloc → first trỏ vào vùng nhớ đã giải phóng
    // println!("{first}");
    //     ⛔ error[E0502]: cannot borrow `d` as mutable because it is also borrowed as immutable
    d.push(4); // OK: `first` không còn được dùng sau dòng println ở trên
    println!("[6] d = {d:?}");
}

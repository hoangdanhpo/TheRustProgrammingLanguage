//! Section 14 - Bài 78: Vector methods: push(), pop(), shrink_to_fit()
//! Chạy: cargo run -q -p s14_78_vec_push_pop
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[allow(clippy::vec_init_then_push)] // cố ý: tạo rỗng rồi push như bài giảng
fn main() {
    // ── 1. push: thêm vào CUỐI, len += 1 ────────────────────────────
    let mut numbers = Vec::new(); // chưa biết kiểu...
    numbers.push(1); // ...giờ là Vec<i32>
    numbers.push(2);
    numbers.push(3);
    println!("[1] {numbers:?} len = {}", numbers.len());

    // Vec các mảng: mọi phần tử phải CÙNG kiểu [i32; 3]
    let mut grid = Vec::new();
    grid.push([1, 2, 3]);
    // grid.push([4]);
    //     ⛔ error[E0308]: mismatched types — expected an array with a size of 3, found one with a size of 1
    grid.push([4, 5, 6]);
    println!("[1] {grid:?}");

    // push MOVE giá trị vào Vec
    let mut names = Vec::new();
    let name = String::from("sensor-1");
    names.push(name);
    // println!("{name}");
    //     ⛔ error[E0382]: borrow of moved value: `name`
    println!("[1] names = {names:?}");

    // ── 2. pop: lấy phần tử CUỐI → Option<T> ────────────────────────
    let a = numbers.pop().unwrap(); // chỉ dùng unwrap khi CHẮC CHẮN Vec không rỗng
    println!("[2] pop().unwrap() = {a}, còn {numbers:?}");
    if let Some(val) = numbers.pop() {
        println!("[2] if let: {val}");
    } else {
        println!("[2] Vec is empty");
    }
    match numbers.pop() {
        Some(val) => println!("[2] match: {val}"),
        None => println!("[2] Vec is empty"),
    }
    match numbers.pop() {
        Some(val) => println!("[2] match: {val}"),
        None => println!("[2] match: Vec is empty → None, không panic"),
    }

    // ── 3. pop giảm len nhưng KHÔNG giảm capacity ───────────────────
    let mut v: Vec<i32> = Vec::with_capacity(10);
    v.push(1);
    v.push(2);
    v.push(3);
    println!("[3] sau 3 push: len = {}, cap = {}", v.len(), v.capacity());
    v.pop();
    println!("[3] sau pop:    len = {}, cap = {}", v.len(), v.capacity());
    v.push(3);
    v.shrink_to_fit();
    println!(
        "[3] shrink_to_fit: len = {}, cap = {}",
        v.len(),
        v.capacity()
    );

    // ── 4. Bổ sung: truncate, clear, insert, remove, extend ─────────
    let mut w = vec![10, 20, 30, 40, 50];
    let cap0 = w.capacity();
    w.truncate(3);
    println!("[4] truncate(3) → {w:?} (cap {} → {})", cap0, w.capacity());
    w.insert(1, 15); // dịch các phần tử phía sau → O(n)
    println!("[4] insert(1, 15) → {w:?}");
    let r = w.remove(0); // dịch lên → O(n)
    println!("[4] remove(0) = {r} → {w:?}");
    w.extend([60, 70]);
    println!("[4] extend([60, 70]) → {w:?}");
    w.clear();
    println!(
        "[4] clear() → len = {}, cap = {} (giữ bộ nhớ)",
        w.len(),
        w.capacity()
    );

    // ── 5. Vec làm STACK (LIFO): while let + pop ────────────────────
    let mut pending = vec!["INIT_UART", "INIT_SPI", "START_ADC"];
    pending.push("READ_SENSOR");
    while let Some(cmd) = pending.pop() {
        println!("[5] xử lý lệnh: {cmd}"); // vào sau → ra trước
    }
}

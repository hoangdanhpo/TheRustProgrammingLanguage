//! Section 10 - Bài 51: Different ways of Iteration using for..in loop
//! Chạy: cargo run -q -p s10_51_for_iteration
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. for dừng khi iterator trả None ────────────────────────────
    let nums = [10, 20];
    let mut it = nums.iter();
    println!("[1] next() = {:?}", it.next()); // Some(10)
    println!("[1] next() = {:?}", it.next()); // Some(20)
    println!("[1] next() = {:?}  ← for loop dừng ở đây", it.next()); // None

    // ── 2. Cách 1: BY VALUE — for s in words ─────────────────────────
    let words = [
        "hello".to_string(),
        "world".to_string(),
        "how".to_string(),
        "are".to_string(),
        "you".to_string(),
    ];
    print!("[2] by value      :");
    for s in words {
        // s: String — mỗi phần tử bị MOVE ra khỏi mảng
        print!(" {}", s.to_uppercase());
    }
    println!();
    // println!("{:?}", words);
    //     ⛔ error[E0382]: borrow of moved value: `words`
    //        help: consider iterating over a slice of the `[String; 5]`'s content
    //              to avoid moving into the `for` loop

    // ── 3. Cách 2: BY REFERENCE — for s in &words ────────────────────
    let words = ["hello".to_string(), "world".to_string(), "how".to_string()];
    print!("[3] by &reference :");
    for s in &words {
        // s: &String — chỉ MƯỢN, mảng vẫn còn
        print!(" {}", s.to_uppercase());
    }
    println!();
    println!("[3] words vẫn dùng được: {words:?}");

    // ── 4. Cách 3: BY MUTABLE REFERENCE — for s in &mut words ────────
    let mut words = ["hello".to_string(), "world".to_string(), "how".to_string()];
    for s in &mut words {
        // s: &mut String — sửa TẠI CHỖ phần tử trong mảng
        if s == "hello" {
            // so sánh tham chiếu → so sánh GIÁ TRỊ
            s.push_str(" good morning"); // tự deref khi gọi method
            // (*s).push_str(" good morning");  ← cũng đúng, nhưng không cần
        }
    }
    println!("[4] sau &mut      : {words:?}");

    // ── 5. Tương đương bằng method (bổ sung) ─────────────────────────
    let mut v = [1, 2, 3];
    let by_ref: Vec<&i32> = v.iter().collect(); //      ≈ for x in &v
    println!("[5] iter()      → {by_ref:?}");
    for x in v.iter_mut() {
        //                                                 ≈ for x in &mut v
        *x *= 10;
    }
    println!("[5] iter_mut()  → {v:?}");
    let owned: Vec<i32> = v.into_iter().collect(); //     ≈ for x in v
    println!("[5] into_iter() → {owned:?}");

    // into_iter() trên mảng String: lấy QUYỀN SỞ HỮU (slide 232)
    let words = ["hello".to_string(), "world".to_string()];
    let mut iterator = words.into_iter();
    let first = iterator.next();
    println!("[5] into_iter().next() = {first:?}");
    // println!("{:?}", words);
    //     ⛔ error[E0382]: borrow of moved value: `words`
}

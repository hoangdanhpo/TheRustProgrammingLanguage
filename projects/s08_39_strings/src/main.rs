//! Section 8 - Bài 39: Strings in Rust
//! Chạy: cargo run -q -p s08_39_strings
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. String literal (&str): nằm sẵn trong binary, không sửa được ─
    let greeting = "Hello World"; // kiểu &'static str
    println!("[1] greeting = {greeting}");
    // greeting.push_str("!");
    //     ⛔ error[E0599]: no method named `push_str` found for reference `&str` in the current scope
    println!(
        "[1] size_of::<&str>() = {} byte (con trỏ + độ dài), greeting.len() = {}",
        size_of::<&str>(),
        greeting.len()
    );

    // ── 2. String: nằm trên heap, thay đổi được lúc chạy ────────────
    let mut greeting = String::from("Good morning"); // ví dụ trên slide
    greeting.replace_range(5.., "evening"); // thay từ byte 5 tới hết
    greeting.push_str(", world!"); // nối thêm
    println!("[2] {greeting}");
    // let s = String::from("hi"); s.push_str("!");
    //     ⛔ error[E0596]: cannot borrow `s` as mutable, as it is not declared as mutable

    // ── 3. Các cách tạo String ──────────────────────────────────────
    let empty = String::new(); // :: → associated function ("static method")
    let a = String::from("Hello, world!"); // From trait
    let b = "Hello, world!".to_string(); // ToString trait
    let c: String = "Hello, world!".into(); // Into trait (bổ sung)
    let num = 2.5_f64.to_string(); // mọi kiểu có Display đều có to_string()
    println!(
        "[3] empty = {empty:?} (len {}, capacity {})",
        empty.len(),
        empty.capacity()
    );
    println!("[3] a == b == c ? {}  · num = {num:?}", a == b && b == c);

    // ── 4. Bộ nhớ: String = 3 word trên stack + buffer trên heap ─────
    let msg = String::from("hello");
    println!(
        "[4] size_of::<String>() = {} byte = 3 word × 8",
        size_of::<String>()
    );
    println!(
        "[4] msg: ptr = {:p} (heap), len = {}, capacity = {}",
        msg.as_ptr(),
        msg.len(),
        msg.capacity()
    );
    println!(
        "[4] literal \"hello\" nằm ở {:p} (vùng read-only của binary)",
        "hello".as_ptr()
    );

    // ── 5. String tự lớn lên: capacity tăng → có thể cấp phát lại ────
    let mut grow = String::new();
    let mut last_ptr = grow.as_ptr();
    for word in ["a", "bc", "defg", "hijklmno", "pqrstuvwxyz"] {
        grow.push_str(word);
        let moved = if grow.as_ptr() != last_ptr {
            "← địa chỉ heap đổi"
        } else {
            ""
        };
        last_ptr = grow.as_ptr();
        println!(
            "[5] push_str({word:12?}) len = {:2}, capacity = {:2} {moved}",
            grow.len(),
            grow.capacity()
        );
    }

    // ── 6. Hết scope → heap tự được giải phóng (drop) ───────────────
    {
        let inner = String::from("tạm thời");
        println!("[6] trong scope: {inner}");
    } // ← inner.drop() được compiler chèn vào đây, giải phóng heap
    // println!("{inner}");   ⛔ error[E0425]: cannot find value `inner` in this scope

    // ── 7. Move (shallow copy): s2 = s1 → s1 MẤT quyền sở hữu ────────
    let s1 = String::from("hello");
    let heap_of_s1 = s1.as_ptr();
    let s2 = s1; // chỉ copy 3 word (ptr, len, cap), KHÔNG copy heap
    println!(
        "[7] s2 = {s2}, s2 dùng chung heap cũ? {}",
        s2.as_ptr() == heap_of_s1
    );
    // println!("{s1}");
    //     ⛔ error[E0382]: borrow of moved value: `s1`
    //        move occurs because `s1` has type `String`, which does not implement the `Copy` trait

    // ── 8. Clone (deep copy): cấp phát heap MỚI, cả 2 đều dùng được ──
    let s3 = s2.clone();
    println!(
        "[8] s2 = {s2} @ {:p} · s3 = {s3} @ {:p} → khác vùng heap",
        s2.as_ptr(),
        s3.as_ptr()
    );

    // ── 9. Kiểu đơn giản trên stack: Copy, không phải move ──────────
    let n1 = 10;
    let n2 = n1; // i32 có Copy trait → n1 vẫn dùng được
    println!("[9] n1 = {n1}, n2 = {n2}");
}

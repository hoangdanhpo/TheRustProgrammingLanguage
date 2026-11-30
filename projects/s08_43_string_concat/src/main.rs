//! Section 8 - Bài 43: String concatenation
//! Chạy: cargo run -q -p s08_43_string_concat
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. push_str / push: nối vào CHÍNH String đó (cần mut) ────────
    let mut s = String::new();
    s.push_str("Good");
    s.push(' '); // push 1 char
    s += "morning"; // += &str (bổ sung)
    println!("[1] {s:?}");
    // let s = String::new(); s.push_str("Good");
    //     ⛔ error[E0596]: cannot borrow `s` as mutable, as it is not declared as mutable

    // ── 2. Toán tử +: String + &str ─────────────────────────────────
    let s1 = String::from("Good "); // KHÔNG cần mut
    let s2 = String::from("morning");
    // let s3 = s1 + s2;
    //     ⛔ error[E0308]: mismatched types — expected `&str`, found `String`
    //        help: consider borrowing here: `&s2`
    let heap_s1 = s1.as_ptr();
    let s3 = s1 + &s2; // &String → &str (deref coercion)
    println!("[2] s1 + &s2 = {s3:?}");
    println!(
        "[2] s3 dùng lại buffer heap của s1? {}",
        s3.as_ptr() == heap_s1
    );
    // println!("{s1}");
    //     ⛔ error[E0382]: borrow of moved value: `s1`  (s1 đã bị move vào phép +)
    println!("[2] s2 vẫn dùng được: {s2:?}");

    let s4 = s3 + ", " + "have a nice day" + "!"; // chuỗi nhiều phép +
    println!("[2] {s4:?}");

    // ── 3. &str + &str: không được ──────────────────────────────────
    // let x = "Good " + "morning";
    //     ⛔ error[E0369]: cannot add `&str` to `&str`
    //        help: create an owned `String` from a string reference
    let x = "Good ".to_owned() + "morning";
    println!("[3] \"Good \".to_owned() + \"morning\" = {x:?}");

    // ── 4. format!: tạo String MỚI, không move ai ───────────────────
    let a = String::from("Hello");
    let b = String::from("Rust");
    let c = format!("{a}, {b}!");
    println!("[4] format! = {c:?} · a = {a:?}, b = {b:?} vẫn dùng được");

    // ── 5. Embedded: nối sẵn capacity để tránh cấp phát nhiều lần ───
    let mut frame = String::with_capacity(32);
    let cap_before = frame.capacity();
    for part in ["$GPGGA", ",123519", ",4807.038", ",N"] {
        frame.push_str(part);
    }
    println!(
        "[5] {frame:?} len = {}, capacity trước/sau = {cap_before}/{}",
        frame.len(),
        frame.capacity()
    );
}

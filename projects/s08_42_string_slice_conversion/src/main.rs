//! Section 8 - Bài 42: Converting String to Slice and vice versa
//! Chạy: cargo run -q -p s08_42_string_slice_conversion

/// Hàm nhận &str: dùng được cho CẢ String lẫn string literal
fn print_string(s: &str) {
    println!("    print_string nhận: {s:?}");
}

fn main() {
    // ── 1. String → &str ────────────────────────────────────────────
    let mut s = String::from("Hello Rust");

    let a: &str = &s[..]; // cách 1: slice toàn bộ
    let b: &str = s.as_str(); // cách 2: as_str()
    let c: &String = &s; // cách 3: &String (chưa phải &str!)
    println!("[1] &s[..] = {a:?}, s.as_str() = {b:?}, &s = {c:?}");
    println!(
        "[1] kiểu: {} | {} | {}",
        std::any::type_name_of_val(&a),
        std::any::type_name_of_val(&b),
        std::any::type_name_of_val(&c)
    );

    // Deref coercion: truyền &String vào chỗ cần &str → tự chuyển
    print_string(&s); // &String → &str
    print_string(s.as_str());
    print_string("literal"); // &'static str

    // &mut str: cần s là `mut`
    let m: &mut str = s.as_mut_str();
    m.make_ascii_uppercase();
    println!("[1] sau as_mut_str().make_ascii_uppercase(): {s}");

    // ── 2. &str → String (cấp phát heap MỚI, copy nội dung) ─────────
    let lit = "embedded";
    let s1 = lit.to_string();
    let s2 = String::from(lit);
    let s3 = lit.to_owned(); // bổ sung
    let s4: String = lit.into(); // bổ sung
    println!("[2] to_string / from / to_owned / into → {s1}, {s2}, {s3}, {s4}");
    println!(
        "[2] lit @ {:p} (read-only) · s1 @ {:p} (heap) → khác nhau, đã COPY",
        lit.as_ptr(),
        s1.as_ptr()
    );
}

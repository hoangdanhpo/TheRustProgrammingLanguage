//! Section 3 - Bài 15: char data type (+ bool)
//! Chạy: cargo run -q -p s03_15_char_bool
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. char = Unicode Scalar Value (USV), luôn 4 byte ───────────
    let a_upper = 'A';
    let a_lower = 'a';
    let inf = '∞';
    println!(
        "[1] '{a_upper}' = {}, '{a_lower}' = {}, '{inf}' = {} (size_of::<char>() = {} byte)",
        a_upper as u32,
        a_lower as u32,
        inf as u32,
        size_of::<char>()
    );
    // let c = 'ab';
    //     ⛔ error: character literal may only contain one codepoint

    // ── 2. Tạo char từ USV bằng '\u{...}' (hex, KHÔNG có 0x) ─────────
    let infinity_symbol = '\u{221E}';
    println!(
        "[2] symbol = {infinity_symbol}, usv = {} = {:#X}",
        infinity_symbol as u32, infinity_symbol as u32
    );

    // Ví dụ trên Wikipedia: ® (U+00AE)
    let tm = '®'; // dán thẳng ký tự
    let tm2 = '\u{00AE}'; // hoặc dùng USV
    println!(
        "[2] tm = {tm} (USV {:X}), tm2 = {tm2}, bằng nhau? {}",
        tm as i32,
        tm == tm2
    );

    // Chữ "ka" ở 3 ngôn ngữ
    let ka_in_kannada = '\u{C95}'; // ಕ
    let ka_in_hindi = '\u{915}'; // क
    let ka_in_chinese = '\u{5f00}'; // 开
    println!("[2] {ka_in_kannada}\n    {ka_in_hindi}\n    {ka_in_chinese}");

    // Tiếng Việt cũng là Unicode
    let d = 'đ';
    println!("[2] '{d}' = U+{:04X}", d as u32);

    // ── 3. Không phải số nào cũng là char hợp lệ ────────────────────
    // let c = '\u{D800}';    ⛔ error: invalid unicode character escape (surrogate)
    // let c = '\u{110000}';  ⛔ error: invalid unicode character escape (> 10FFFF)

    // ── 4. u32 → char: KHÔNG dùng `as`, phải dùng char::from_u32 ────
    let usv_of_inf = 0x221e_u32;
    // println!("{}", usv_of_inf as char);
    //     ⛔ error[E0604]: only `u8` can be cast as `char`, not `u32`
    if let Some(inf_symbol) = char::from_u32(usv_of_inf) {
        println!("[4] symbol = {inf_symbol}");
    } else {
        println!("[4] Not a valid Unicode scalar value");
    }

    let bad = 0xD800_u32; // nằm trong vùng surrogate → không phải char
    match char::from_u32(bad) {
        Some(c) => println!("[4] {bad:#X} → {c}"),
        None => println!("[4] {bad:#X} → None (Not a valid Unicode scalar value)"),
    }

    // ── 5. Một vài method hữu ích của char ──────────────────────────
    let ch = 'x';
    println!(
        "[5] '{ch}'.is_alphabetic() = {}, '7'.is_ascii_digit() = {}, '{ch}'.to_ascii_uppercase() = '{}'",
        ch.is_alphabetic(),
        '7'.is_ascii_digit(),
        ch.to_ascii_uppercase()
    );
    println!(
        "[5] Số byte khi mã hóa UTF-8: 'A' = {}, 'đ' = {}, '∞' = {}, '😀' = {}",
        'A'.len_utf8(),
        'đ'.len_utf8(),
        '∞'.len_utf8(),
        '😀'.len_utf8()
    );

    // ── 6. bool ─────────────────────────────────────────────────────
    let is_raining = true;
    if is_raining {
        println!("[6] Bring an umbrella!");
    } else {
        println!("[6] Enjoy the sunshine!");
    }

    let temp = 32;
    let is_hot = temp > 30 && !is_raining; // so sánh + && || ! đều trả về bool
    println!(
        "[6] is_hot = {is_hot}, size_of::<bool>() = {} byte, true as i32 = {}",
        size_of::<bool>(),
        true as i32
    );
    // let x = 1; if x { }
    //     ⛔ error[E0308]: mismatched types — expected `bool`, found integer
    // let b = 1 as bool;
    //     ⛔ error[E0054]: cannot cast `i32` as `bool`
    let flag = 1;
    println!("[6] flag != 0 = {}", flag != 0); // ✅ muốn "số khác 0 là true" thì phải viết rõ
}

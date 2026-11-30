//! Section 8 - Bài 40: Strings and UTF-8 format
//! Chạy: cargo run -q -p s08_40_utf8
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. ASCII: mỗi ký tự 1 byte trong UTF-8 ──────────────────────
    let s1 = String::from("hello");
    println!(
        "[1] {s1:?}: len = {} byte, {} ký tự, bytes = {:02X?}",
        s1.len(),
        s1.chars().count(),
        s1.as_bytes()
    );

    // ── 2. Chuỗi trên slide: ASCII + ∞ + emoji + chữ Kannada ─────────
    let s = String::from("hello+∞+😊+ರ");
    println!(
        "[2] {s:?}: len = {} byte nhưng chỉ {} ký tự",
        s.len(),
        s.chars().count()
    );
    println!("[2] bytes = {:02X?}", s.as_bytes());

    // ── 3. Từng ký tự: USV (4 byte trong char) → 1..4 byte UTF-8 ────
    for c in s.chars() {
        let mut buf = [0u8; 4];
        let encoded = c.encode_utf8(&mut buf);
        println!(
            "[3] '{c}' U+{:04X} → {} byte UTF-8: {:02X?}",
            c as u32,
            c.len_utf8(),
            encoded.as_bytes()
        );
    }

    // ── 4. Slide ghi emoji là U+263A — kiểm tra lại ─────────────────
    for c in ['☺', '😊'] {
        println!("[4] '{c}' U+{:04X} → {} byte", c as u32, c.len_utf8());
    }

    // ── 5. Mã hóa ∞ (U+221E) bằng tay theo quy tắc UTF-8 ────────────
    let cp = '∞' as u32; // 0x221E = 0010 0010 0001 1110
    let b0 = 0b1110_0000 | ((cp >> 12) & 0x0F) as u8; // 1110xxxx ← 4 bit cao
    let b1 = 0b1000_0000 | ((cp >> 6) & 0x3F) as u8; // 10xxxxxx ← 6 bit giữa
    let b2 = 0b1000_0000 | (cp & 0x3F) as u8; // 10xxxxxx ← 6 bit thấp
    println!(
        "[5] ∞ tự mã hóa = [{b0:02X}, {b1:02X}, {b2:02X}]  (Rust: {:02X?})",
        "∞".as_bytes()
    );

    // ── 6. Không index được s[0] ─────────────────────────────────────
    // let c = s[0];
    //     ⛔ error[E0277]: the type `str` cannot be indexed by `{integer}`
    //        note: you can use `.chars().nth()` or `.bytes().nth()`
    println!(
        "[6] s.chars().nth(6) = {:?}, s.as_bytes().get(6) = {:?}, &s[0..5] = {:?}",
        s.chars().nth(6),
        s.as_bytes().get(6).map(|b| format!("{b:#04X}")),
        &s[0..5]
    );
    // &s[7..8] → panic: start byte index 7 is not a char boundary; it is inside '∞' (bytes 6..9 of string)
    println!(
        "[6] s.is_char_boundary(6) = {}, (7) = {}",
        s.is_char_boundary(6),
        s.is_char_boundary(7)
    );
    println!("[6] s.get(7..8) = {:?} (không panic)", s.get(7..8));

    // ── 7. Tiếng Việt ───────────────────────────────────────────────
    let vn = "Xin chào Việt Nam";
    println!(
        "[7] {vn:?}: {} ký tự nhưng {} byte",
        vn.chars().count(),
        vn.len()
    );
}

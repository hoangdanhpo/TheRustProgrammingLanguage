//! Section 8 - Bài 44: String Indexing
//! Chạy: cargo run -q -p s08_44_string_indexing
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    let s = String::from("hello");

    // ── 1. s[0]: không được ─────────────────────────────────────────
    // let c = s[0];
    //     ⛔ error[E0277]: the type `str` cannot be indexed by `{integer}`

    // ── 2. chars(): iterator lấy từng ký tự ─────────────────────────
    let mut it = s.chars(); // Chars: struct có implement Iterator
    println!(
        "[2] next() = {:?}, {:?}, {:?} ...",
        it.next(),
        it.next(),
        it.next()
    );
    println!("[2] s.chars().nth(1) = {:?}", s.chars().nth(1)); // Some('e')
    if let Some(c) = s.chars().nth(1) {
        println!("[2] ký tự thứ 1 = '{c}'");
    } else {
        println!("[2] no character");
    }
    match s.chars().nth(100) {
        Some(c) => println!("[2] nth(100) = {c}"),
        None => println!("[2] nth(100) = None → không panic"),
    }

    // ── 3. as_bytes(): nhìn chuỗi dưới dạng &[u8] (không copy) ──────
    let s1 = String::from("hello+∞");
    let bytes: &[u8] = s1.as_bytes();
    print!("[3] as_bytes() =");
    for b in bytes {
        print!(" {b:#04X}");
    }
    println!("  ('+' = 0x2B, '∞' = 3 byte)");

    // ── 4. into_bytes(): String → Vec<u8>, String bị move ───────────
    let owned = String::from("abc");
    let v: Vec<u8> = owned.into_bytes();
    println!("[4] into_bytes() = {v:?}");
    // println!("{owned}");
    //     ⛔ error[E0382]: borrow of moved value: `owned`  (`owned` moved due to this method call)

    // ── 5. Chữ Hindi "कंप्यूटर" (computer) ─────────────────────────
    let hindi = "कंप्यूटर";
    println!(
        "[5] {hindi}: {} char, {} byte",
        hindi.chars().count(),
        hindi.len()
    );
    for (i, c) in hindi.char_indices() {
        println!(
            "[5]   byte {i:2}: '{c}' U+{:04X} ({} byte)",
            c as u32,
            c.len_utf8()
        );
    }

    // ── 6. Slice theo byte: phải đúng ranh giới ký tự ───────────────
    println!("[6] &s1[6..=8] = {:?}", &s1[6..=8]); // đúng 3 byte của '∞'
    println!(
        "[6] is_char_boundary(6) = {}, (7) = {}",
        s1.is_char_boundary(6),
        s1.is_char_boundary(7)
    );
    // &s1[6..8] → panic: end byte index 8 is not a char boundary; it is inside '∞' (bytes 6..9 of string)
    println!("[6] s1.get(6..8) = {:?} (an toàn, trả None)", s1.get(6..8));

    let ascii = "FIRMWARE";
    println!(
        "[6] chuỗi ASCII: &ascii[0..4] = {:?} (luôn an toàn)",
        &ascii[0..4]
    );
}

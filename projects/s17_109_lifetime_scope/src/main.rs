//! Section 17 - Bài 109: Lifetimes — scope vs lifetime
//! Chạy: cargo run -q -p s17_109_lifetime_scope
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Scope vs lifetime: reference không được sống lâu hơn referent ─
    // let reference;
    // {
    //     let value = 5;
    //     reference = &value;
    // }                          // value chết ở đây
    // println!("{reference}");   // ...nhưng reference vẫn được dùng
    //     ⛔ error[E0597]: `value` does not live long enough

    // ✅ Sửa 1: dùng reference TRONG lúc value còn sống
    let reference;
    {
        let value = 5;
        reference = &value;
        println!("[1] trong block: reference = {reference}");
    }

    // ✅ Sửa 2: cho value sống lâu hơn (đưa ra ngoài block)
    let value = 5;
    let reference = &value;
    {
        println!("[1] value sống ở main: reference = {reference}");
    }

    // ✅ Sửa 3: copy GIÁ TRỊ ra (không giữ reference)
    let copied;
    {
        let value = 5;
        copied = value; // i32 là Copy
    }
    println!("[1] copy giá trị ra ngoài: {copied}");

    // ── 2. NLL: lifetime của reference kết thúc ở lần dùng cuối (Bài 29) ─
    let mut n = 10;
    let r = &n;
    println!("[2] r = {r}"); // lần dùng cuối của r
    n += 1; // ✅ OK: r đã "hết hạn"
    println!("[2] n = {n}");

    // ── 3. Hàm trả về reference: phải "mượn" từ tham số ─────────────
    // fn extend_string(original: &mut String, data: &str) -> &str
    //     ⛔ error[E0106]: missing lifetime specifier
    //        help: this function's return type contains a borrowed value, but the
    //        signature does not say whether it is borrowed from `original` or `data`
    // (sửa ở Bài 110)

    // fn make() -> &i32 { let y = 50; &y }
    //     ⛔ error[E0106]: missing lifetime specifier
    //        help: ... but there is no value for it to be borrowed from
    // fn foo(x: &i32) -> &i32 { let y = 50; &y }
    //     ⛔ error[E0515]: cannot return reference to local variable `y`
    println!(
        "[3] first_byte(&[0xAA, 0xBB]) = {:#04X}",
        first_byte(&[0xAA, 0xBB])
    );

    // ── 4. Trả về giá trị SỞ HỮU thay vì reference ──────────────────
    println!("[4] make_owned() = {}", make_owned());
}

/// Một input reference → output mượn từ nó (compiler tự hiểu, Bài 111)
fn first_byte(buf: &[u8]) -> &u8 {
    &buf[0]
}

/// Không có gì để mượn → trả giá trị sở hữu (String), không trả &str
fn make_owned() -> String {
    String::from("owned")
}

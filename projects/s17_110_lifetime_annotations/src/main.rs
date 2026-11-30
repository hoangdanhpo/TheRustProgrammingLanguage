//! Section 17 - Bài 110: Lifetime annotations example
//! Chạy: cargo run -q -p s17_110_lifetime_annotations
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── 1. Một input reference → không cần annotation ───────────────────
fn foo(x: &i32) -> &i32 {
    x
    // let y = 50; &y
    //     ⛔ error[E0515]: cannot return reference to local variable `y`
}

/// Literal được "nâng" thành 'static (nằm trong vùng read-only của binary)
fn literal() -> &'static i32 {
    &50
}

// ── 2. Hai input → phải chỉ rõ output mượn từ ai ────────────────────
// fn bar(x: &i32, y: &i32) -> &i32 { x }
//     ⛔ error[E0106]: missing lifetime specifier
//        help: ... the signature does not say whether it is borrowed from `x` or `y`
fn bar<'a>(x: &'a i32, _y: &i32) -> &'a i32 {
    x
    // y
    //     ⛔ error[E0621]: explicit lifetime required in the type of `y`
}

// ── 3. Có thể trả x HOẶC y → cần lifetime CHUNG ─────────────────────
fn find_smallest_number<'a>(x: &'a i32, y: &'a i32) -> &'a i32 {
    if x < y { x } else { y }
}
// fn find_smallest_number<'a, 'b>(x: &'a i32, y: &'b i32) -> &'a i32 { if x < y { x } else { y } }
//     ⛔ error: lifetime may not live long enough
//        function was supposed to return data with lifetime `'a` but it is returning data with lifetime `'b`
// fn f<'a, 'b>(x: &'a 'b i32)
//     ⛔ error: expected type, found lifetime   (một reference chỉ có MỘT lifetime)

/// Luôn trả x → output chỉ gắn với 'a
#[allow(clippy::needless_lifetimes)] // ghi rõ 'a, 'b để minh họa (clippy: 'b có thể bỏ)
fn first<'a, 'b>(x: &'a i32, _y: &'b i32) -> &'a i32 {
    x
}

// ── 4. Sửa extend_string (Bài 109) ──────────────────────────────────
fn extend_string<'a>(original: &'a mut String, data: &str) -> &'a str {
    original.push_str(data);
    original // &'a mut String → &'a str (reborrow, chỉ đọc)
}

// ── 5. Embedded: zero-copy — payload là slice NẰM TRONG buffer RX ───
/// frame = [header 2 byte | payload ... | checksum 1 byte]
#[allow(clippy::needless_lifetimes)] // ghi rõ để thấy payload gắn với frame (elision cũng tự hiểu)
fn get_frame_payload<'a>(frame: &'a [u8]) -> &'a [u8] {
    &frame[2..frame.len() - 1]
}

fn main() {
    println!("[1] foo(&7) = {}, literal() = {}", foo(&7), literal());
    println!("[2] bar(&1, &2) = {}", bar(&1, &2));

    // ── 3. 'a chung = phần GIAO của 2 lifetime (cái ngắn hơn) ───────
    let i = 10;
    {
        let j = 20;
        let result = find_smallest_number(&i, &j); // dùng TRONG block: OK
        println!("[3] find_smallest_number(10, 20) = {result} (dùng trong block)");
    }
    // let result;
    // {
    //     let j = 20;
    //     result = find_smallest_number(&i, &j);
    // }
    // println!("{result}");
    //     ⛔ error[E0597]: `j` does not live long enough

    let result;
    {
        let j = 20;
        result = first(&i, &j); // output chỉ gắn với i → được dùng ngoài block
    }
    println!("[3] first(&i, &j) dùng ngoài block = {result}");

    // ── 4 ──
    let mut s1 = String::from("hello");
    let s2 = String::from("world");
    let result = extend_string(&mut s1, &s2);
    println!("[4] extend_string = {result}");

    // ── 5 ──
    let rx_buf = [0xAA, 0x55, 0x01, 0x02, 0x03, 0x00];
    let payload = get_frame_payload(&rx_buf);
    println!("[5] payload = {payload:02X?} (trỏ vào rx_buf, không copy)");
}

//! Section 11 - Bài 58: ref keyword
//! Chạy: cargo run -q -p s11_58_ref_keyword
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Sửa lỗi Bài 57 bằng `ref` ────────────────────────────────
    let the_date = (
        String::from("Monday"),
        String::from("June"),
        String::from("2023"),
    );
    match the_date {
        (ref day, ..) if day == "Sunday" => println!("[1] It's Sunday"),
        (ref day, ..) => println!(
            "[1] day = {day:?} : {} (MƯỢN, không move)",
            std::any::type_name_of_val(&day)
        ),
    }
    println!("[1] the_date vẫn dùng được: {the_date:?}");

    // ── 2. Destructuring với let ─────────────────────────────────────
    // let (x, y, z) = the_date;
    // println!("{:?}", the_date);
    //     ⛔ error[E0382]: borrow of partially moved value: `the_date`
    let (ref x, ref y, _) = the_date; // x, y: &String
    println!("[2] let (ref x, ref y, _) → x = {x:?}, y = {y:?}");
    let (a, b, _) = &the_date; // cách hiện đại: destructure THAM CHIẾU → a, b: &String
    println!(
        "[2] let (a, b, _) = &the_date → a = {a:?}, b = {b:?} : {}",
        std::any::type_name_of_val(&a)
    );
    println!("[2] the_date vẫn còn: {the_date:?}");

    // ── 3. `ref mut`: sửa tại chỗ qua pattern ───────────────────────
    let mut log = (String::from("BOOT"), 0_u32);
    {
        let (ref mut msg, ref mut count) = log; // msg: &mut String, count: &mut u32
        msg.push_str(" OK");
        *count += 1;
    }
    println!("[3] sau ref mut: {log:?}");
    let (msg, count) = &mut log; // cách hiện đại tương đương
    msg.push_str(" + WIFI");
    *count += 1;
    println!("[3] sau &mut log: {log:?}");

    // ── 4. `ref x` (bên pattern) vs `&x` (bên pattern) ──────────────
    let value = 5;
    #[allow(clippy::toplevel_ref_arg)] // cố ý: minh họa `ref` ở đầu pattern
    let ref r = value; // r: &i32 — TẠO tham chiếu (clippy: toplevel_ref_arg → nên viết `let r = &value;`)
    let &d = &value; // d: i32  — BÓC tham chiếu ra (destructure &)
    println!(
        "[4] `let ref r = value` → r : {} · `let &d = &value` → d : {}",
        std::any::type_name_of_val(&r),
        std::any::type_name_of_val(&d)
    );

    // ── 5. Embedded: xem frame lớn mà không move ────────────────────
    let frame = ([0x55_u8; 64], String::from("sensor-7"), 0xBEEF_u16);
    let (ref data, ref name, crc) = frame; // data: &[u8; 64] (không copy 64 byte), crc: u16 (Copy)
    println!(
        "[5] {name}: {} byte, byte đầu {:#04X}, crc {crc:#06X} · frame.1 vẫn còn: {:?}",
        data.len(),
        data[0],
        frame.1
    );
}

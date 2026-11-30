//! Section 11 - Bài 57: Tuple matching and Move
//! Chạy: cargo run -q -p s11_57_tuple_match_move
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Ví dụ trong bài giảng: match làm MOVE một phần tuple ──────
    let the_date = (
        String::from("Monday"),
        String::from("June"),
        String::from("2023"),
    );
    // match the_date {
    //     (day, ..) if day == "Sunday" => println!("It's Sunday"),
    //     _ => (),
    // }
    // println!("{:?}", the_date);
    //     ⛔ error[E0382]: borrow of partially moved value: `the_date`
    //        --- value partially moved here
    //        note: partial move occurs because `the_date.0` has type `String`,
    //              which does not implement the `Copy` trait
    //        help: borrow this binding in the pattern to avoid moving the value
    println!("[1] the_date = {the_date:?} (đoạn match ở trên bị comment vì không compile)");

    // ── 2. Cách sửa A: match trên THAM CHIẾU &the_date ──────────────
    match &the_date {
        (day, ..) if day == "Sunday" => println!("[2] It's Sunday"),
        (day, ..) => println!("[2] day = {day:?} : {}", std::any::type_name_of_val(&day)),
    }
    println!("[2] the_date vẫn còn nguyên: {the_date:?}");

    // ── 3. Cách sửa B: pattern KHÔNG bind String (`_`, `..`, Copy) ───
    let the_date2 = ("Sunday".to_string(), 25, "June".to_string());
    // Bài giảng viết bằng match + `_ => ()`; clippy (single_match) khuyên dùng if let — tác dụng như nhau
    if let (_, date @ 25, ..) = the_date2 {
        // `_` không bind, i32 là Copy, `..` bỏ qua → không move gì
        println!("[3] it's {date}");
    }
    println!("[3] the_date2 vẫn dùng được: {the_date2:?}");

    // ── 4. Bẫy: `_` KHÔNG move, nhưng `_x` CÓ move ──────────────────
    let t = (String::from("payload"), 1);
    let (_, n) = t; // `_` = bỏ qua, không đụng tới phần tử
    println!("[4] sau `let (_, n) = t`: t = {t:?}, n = {n}");
    // let (_x, _) = t;
    // println!("{:?}", t);
    //     ⛔ error[E0382]: borrow of partially moved value: `t`   (`_x` là biến thật, chỉ tắt warning unused)

    // ── 5. Cách cuối cùng: clone (tốn bộ nhớ) ───────────────────────
    let (day, ..) = the_date.clone(); // match 1 arm → clippy khuyên viết thành let
    println!("[5] bản clone: day = {day:?}");
    println!("[5] the_date gốc: {the_date:?}");

    // ── 6. Embedded: kiểm tra frame nhận được mà KHÔNG lấy mất buffer ─
    let rx_frame = (0xA5_u8, String::from("TEMP=25.3"), 0x3C_u8); // (header, payload, crc)
    // match trả true/false → clippy khuyên dùng matches! (Bài 33)
    let ok = matches!(&rx_frame, (0xA5, payload, _) if payload.starts_with("TEMP"));
    println!("[6] frame hợp lệ? {ok} · vẫn log được cả frame: {rx_frame:?}");
}

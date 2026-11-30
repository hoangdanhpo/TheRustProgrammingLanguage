//! Section 11 - Bài 56: Pattern matching with tuples
//! Chạy: cargo run -q -p s11_56_tuple_patterns
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. So sánh tuple: theo thứ tự từ điển (từ phần tử 0) ────────
    let tuple1 = (2, 'a', 3.5);
    let tuple2 = (8, 'a', 1.0);
    let tuple3 = (2, 'a', 9.9);
    let tuple4 = (5, 'x', true);
    let tuple5 = (5, 'z', true);
    let tuple6 = (5, 'x', true);
    if tuple1 < tuple2 {
        println!("[1] tuple1 is smaller  (2 < 8, dừng ngay ở phần tử 0)");
    }
    if tuple1 != tuple3 {
        println!("[1] Tuples are not equal  (khác ở phần tử 2: 3.5 vs 9.9)");
    }
    if tuple5 > tuple4 {
        println!("[1] tuple5 is bigger  (phần tử 0 bằng nhau, phần tử 1: 'z' > 'x')");
    }
    if tuple4 == tuple6 {
        println!("[1] Tuples are equal");
    }

    // ── 2. Guard: pattern khớp VÀ điều kiện đúng thì arm mới chạy ────
    for received_data in [(1, "payload", 5), (0, "payload", 5), (3, "payload", 12)] {
        match received_data {
            (a, b, c) if a > 0 && c < 10 => println!("[2] {received_data:?} → process {b:?}"),
            _ => println!("[2] {received_data:?} → bỏ qua (guard sai)"),
        }
    }

    // ── 3. Giá trị cụ thể trong pattern ─────────────────────────────
    for tup in [(5, "SOP", 8), (5, "EOP", 8)] {
        match tup {
            (_, "SOP", _) => println!("[3] {tup:?} → Middle element is 'SOP' (valid data)"),
            _ => println!("[3] {tup:?} → Middle element is not 'SOP'"),
        }
    }
    // Thiếu arm `_`:
    //     ⛔ error[E0004]: non-exhaustive patterns: `(_, &_, _)` not covered
    // Pattern 3 phần tử cho tuple 4 phần tử:
    //     ⛔ error[E0308]: mismatched types — expected a tuple with 4 elements, found one with 3 elements

    let t = (1, 7, true);
    // Cách dài: guard KHÔNG được tính vào exhaustiveness
    // match t { (a, b, c) if a == 1 && c => ... }
    //     ⛔ error[E0004]: non-exhaustive patterns: `(_, _, _)` not covered
    // Gọn hơn: viết giá trị cụ thể ngay trong pattern.
    // `match t { (1, b, true) => ..., _ => () }` → clippy (single_match) khuyên dùng if let:
    if let (1, b, true) = t {
        println!("[3] (1, b, true) khớp, b = {b}");
    }

    // ── 4. Range + binding @ ────────────────────────────────────────
    for t in [(0, 0, 25), (0, 0, 41), (0, 0, 30)] {
        match t {
            (_, _, x @ 10..=40) => println!("[4] {t:?} → Last element is {x} (trong 10..=40)"),
            _ => println!("[4] {t:?} → không khớp"),
        }
    }
    // (_, _, 30) chỉ kiểm tra; (_, _, x @ 30) kiểm tra VÀ giữ lại giá trị trong x
    if let (_, _, x @ 30) = (0, 0, 30) {
        println!("[4] x @ 30 → vẫn dùng được x = {x}");
    }

    // ── 5. Rest pattern `..` ────────────────────────────────────────
    let big = (1, 2, 3, 4, 5);
    match big {
        (_, _, c, ..) if c > 2 => println!("[5] (_, _, c, ..) với c = {c} > 2"),
        _ => println!("[5] không khớp"),
    }
    let tup = (10, "hello", 2.5, true, 'a');
    match tup {
        (a @ 10, b @ "hello", ..) => println!("[5] The first and second element: {a} and {b}."),
        _ => println!("[5] The tuple does not match the pattern."),
    }
    let (first, .., last) = big; // `..` ở giữa cũng được
    println!("[5] (first, .., last) = ({first}, {last})");
    // (.., x, ..)
    //     ⛔ error: `..` can only be used once per tuple pattern

    // ── 6. Move khi match → xem Bài 57 (s11_57_tuple_match_move) ──

    // ── 7. Embedded: giải mã frame (cmd, len, payload) ──────────────
    for frame in [(0x01_u8, 2_u8, 0x0A0B_u16), (0x02, 1, 0x00FF), (0x7F, 0, 0)] {
        let action = match frame {
            (0x01, 2, value) => format!("SET_PWM duty = {value:#06X}"),
            (0x02, _, level @ 0..=0xFF) => format!("SET_LED level = {level}"),
            (cmd, ..) => format!("UNKNOWN cmd {cmd:#04X}"),
        };
        println!("[7] {frame:02X?} → {action}");
    }
}

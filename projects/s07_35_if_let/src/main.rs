//! Section 7 - Bài 35: Using if..else if..else and if let..else if let..else
//! Chạy: cargo run -q -p s07_35_if_let
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. if..else if..else ladder: đúng ĐẦU TIÊN thì chạy, bỏ phần còn lại ─
    for temp_c in [95, 72, 40, -5] {
        let level = if temp_c >= 90 {
            "CRITICAL → shutdown"
        } else if temp_c >= 70 {
            "HIGH → fan 100%"
        } else if temp_c >= 0 {
            "NORMAL"
        } else {
            "BELOW ZERO → heater on" // else cuối: bắt mọi trường hợp còn lại
        };
        println!("[1] {temp_c:>3}°C → {level}");
    }

    // ── 2. if let: match với MỘT pattern ────────────────────────────
    for point in [(0, 0), (3, 0)] {
        #[allow(clippy::equatable_if_let)]
        // giữ dạng `if let` như bài giảng (pedantic sẽ gợi ý `point == (0, 0)`)
        let msg = if let (0, 0) = point {
            "Point is 0"
        } else {
            "Point is not zero"
        };
        println!("[2] {point:?} → {msg}");
    }
    // if let 0 = point { ... }
    //     ⛔ error[E0308]: mismatched types — expected `({integer}, {integer})`, found integer

    // Tương đương với match:
    let point = (0, 0);
    match point {
        (0, 0) => println!("[2] (match) Point is 0"),
        _ => println!("[2] (match) Point is not zero"),
    }

    // ── 3. `@` binding: kiểm tra khoảng VÀ lấy giá trị ra ───────────
    for point in [(5, 3), (5, 4), (5, 9)] {
        if let (_, y @ 1..=4) = point {
            println!("[3] {point:?}: y = {y} is within the range 1..=4");
        } else {
            println!("[3] {point:?}: y is out of range 1..=4");
        }
    }
    // Khoảng MỞ (không gồm 4): bài giảng báo "exclusive range pattern syntax is experimental",
    // nhưng từ Rust 1.80 đã được ổn định → compile bình thường:
    for point in [(5, 3), (5, 4)] {
        if let (_, y @ 1..4) = point {
            println!("[3] {point:?}: y = {y} is within 1..4 (không gồm 4)");
        } else {
            println!("[3] {point:?}: y is out of 1..4");
        }
    }

    // ── 4. if let .. else if let .. else ────────────────────────────
    for point in [(0, 0), (0, 7), (2, 9)] {
        if let (0, 0) = point {
            println!("[4] {point:?}: at origin");
        } else if let (0, y) = point {
            println!("[4] {point:?}: on the y axis, y = {y}");
        } else {
            println!("[4] {point:?}: somewhere else");
        }
    }

    // ── 5. Embedded (bổ sung): lệnh nhận được dạng (cmd, value) ─────
    for (cmd, value) in [(b'P', 75_u8), (b'P', 150), (b'S', 0)] {
        if let (b'P', duty @ 0..=100) = (cmd, value) {
            println!("[5] PWM duty = {duty}%");
        } else if let (b'P', bad) = (cmd, value) {
            println!("[5] PWM duty {bad} out of range → ignored");
        } else {
            println!("[5] cmd {:?} not handled", cmd as char);
        }
    }

    // ── 6. Xem trước: if let Some(...) với Option (FIFO rỗng / có dữ liệu) ─
    let mut rx_fifo = vec![b'O', b'K']; // Vec: học sau
    for _ in 0..3 {
        if let Some(byte) = rx_fifo.pop() {
            println!("[6] got byte {:?}", byte as char);
        } else {
            println!("[6] FIFO empty");
        }
    }
}

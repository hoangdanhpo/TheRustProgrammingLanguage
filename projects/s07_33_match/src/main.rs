//! Section 7 - Bài 33: The 'match' statement
//! Chạy: cargo run -q -p s07_33_match
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Cú pháp cơ bản + catch-all `_` ───────────────────────────
    for x in [1_u8, 2, 5] {
        match x {
            1 => println!("[1] {x} → one"),
            2 => println!("[1] {x} → two"),
            _ => println!("[1] {x} → Something else"), // catch-all (≈ default)
        }
    }
    // Thiếu `_`:
    //     ⛔ error[E0004]: non-exhaustive patterns: `0_u8` and `3_u8..=u8::MAX` not covered

    // ── 2. Arm dạng block: nhiều câu lệnh, không cần dấu , ──────────
    let x = 2;
    match x {
        1 => {
            println!("[2] one");
            println!("[2] (arm 1, câu lệnh thứ 2)");
        }
        2 => {
            println!("[2] two");
            println!("[2] (arm 2, câu lệnh thứ 2)");
        }
        _ => {
            println!("[2] Something else");
        }
    }

    // ── 3. Ví dụ tuple: pattern + guard (if) ────────────────────────
    for point in [(3, -7), (0, 0), (3, 3)] {
        match point {
            (_, y) if y < 0 => {
                // `_` = không quan tâm phần tử đầu
                println!("[3] {point:?}: The second item is negative ({y}) → take action 1");
            }
            (0, 0) => println!("[3] {point:?}: Both items are zero → take action 2"),
            _ => println!("[3] {point:?}: All fine"),
        }
    }
    // (x, y) if y < 0 => ...   (x không dùng tới)
    //     ⚠️ warning: unused variable: `x`  → đổi thành `_` hoặc `_x`
    // 0 => ...                 (pattern phải CÙNG KIỂU với giá trị)
    //     ⛔ error[E0308]: mismatched types — expected `({integer}, {integer})`, found integer

    // ── 4. match là EXPRESSION + gộp arm bằng `|` ───────────────────
    for array1 in [[1, 2, 3, 4], [1, -2, 3, 4]] {
        #[allow(clippy::match_like_matches_macro)] // giữ dạng match như bài giảng
        let invalid_array = match array1 {
            [n, _, _, _] | [_, n, _, _] | [_, _, n, _] | [_, _, _, n] if n < 0 => true,
            _ => false,
        };
        if invalid_array {
            println!("[4] {array1:?}: Array is invalid");
        } else {
            println!("[4] {array1:?}: Array is valid");
        }

        // 🔧 Clippy: "match expression looks like `matches!` macro"
        let invalid_array2 = matches!(
            array1,
            [n, _, _, _] | [_, n, _, _] | [_, _, n, _] | [_, _, _, n] if n < 0
        );
        println!("[4] matches!(...) = {invalid_array2}");
    }

    // ── 5. Bổ sung: range pattern + gán giá trị (embedded) ──────────
    for rx_byte in [b'1', b'0', b'?', 0x7F] {
        let action = match rx_byte {
            b'1' => "LED ON",
            b'0' => "LED OFF",
            b'?' => "SEND STATUS",
            0x00..=0x1F | 0x7F => "control char → ignore",
            _ => "unknown command",
        };
        println!("[5] rx = {rx_byte:#04X} → {action}");
    }

    // ── 6. Bổ sung: state machine với enum — match PHẢI đủ mọi trạng thái ─
    let mut state = State::Idle;
    for _ in 0..4 {
        state = match state {
            State::Idle => State::Measuring,
            State::Measuring => State::Sending,
            State::Sending => State::Idle,
            // Thêm State::Error vào enum mà quên xử lý ở đây
            //     ⛔ error[E0004]: non-exhaustive patterns: `State::Error` not covered
        };
        println!("[6] state → {state:?}");
    }
}

#[derive(Debug)]
enum State {
    Idle,
    Measuring,
    Sending,
}

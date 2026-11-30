//! Section 15 - Bài 92: Converting Option<T> to Result<T, E> type
//!
//! Chạy (lỗi như bài giảng): cargo run -q -p s15_92_option_to_result
//! Chạy (thành công):        cargo run -q -p s15_92_option_to_result -- ok
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// Dữ liệu trong biến thể lỗi (vd Nack(u8)) chỉ được đọc qua {:?} → rustc báo
// "field `0` is never read" (bỏ qua derive(Debug)). Tắt cho file demo này.
#![allow(dead_code)]

fn add_strings(s1: &str, s2: &str) -> Option<String> {
    if s1.is_empty() || s2.is_empty() {
        return None;
    }
    Some(format!("{s1}{s2}"))
}

fn make_error() -> String {
    println!("      (make_error() được gọi)");
    "Strings cannot be empty".to_string()
}

// ── Embedded: parser frame dùng ok_or ────────────────────────────────
#[derive(Debug)]
enum FrameError {
    Empty,
    OutOfRange(usize),
}

fn checksum_byte(frame: &[u8], i: usize) -> Result<u8, FrameError> {
    let first = frame.first().ok_or(FrameError::Empty)?; // Option<&u8> → Result
    let b = frame.get(i).ok_or(FrameError::OutOfRange(i))?;
    Ok(first ^ b)
}

fn main() -> Result<(), String> {
    // ── 1. ok_or: Some(v) → Ok(v), None → Err(lỗi bạn đưa vào) ───────
    println!("[1] Some(5).ok_or(\"x\") = {:?}", Some(5).ok_or("x"));
    println!("[1] None.ok_or(\"x\")    = {:?}", None::<i32>.ok_or("x"));

    // ── 2. ok_or (eager) vs ok_or_else (lazy) ───────────────────────
    println!("[2] Some + ok_or(make_error()):");
    let _ = Some("hi".to_string()).ok_or(make_error()); // make_error chạy DÙ là Some
    println!("[2] Some + ok_or_else(make_error):");
    let _ = Some("hi".to_string()).ok_or_else(make_error); // KHÔNG chạy vì là Some
    println!("[2] None + ok_or_else(make_error):");
    let _ = None::<String>.ok_or_else(make_error); // chạy vì là None

    // ── 3. Chiều ngược lại: Result → Option ──────────────────────────
    let good: Result<u8, String> = Ok(7);
    let bad: Result<u8, String> = Err("boom".into());
    println!(
        "[3] Ok(7).ok() = {:?}, Err.ok() = {:?}",
        good.clone().ok(),
        bad.clone().ok()
    );
    println!(
        "[3] Ok(7).err() = {:?}, Err.err() = {:?}",
        good.err(),
        bad.err()
    );

    // ── 4. Embedded: get(i).ok_or(...)? ──────────────────────────────
    let frame = [0xAA, 0x01, 0x02];
    println!(
        "[4] checksum_byte(frame, 2) = {:?}",
        checksum_byte(&frame, 2)
    );
    println!(
        "[4] checksum_byte(frame, 9) = {:?}",
        checksum_byte(&frame, 9)
    );
    println!("[4] checksum_byte([], 0)    = {:?}", checksum_byte(&[], 0));

    // ── 5. Bài giảng: ? trên Option trong main trả Result ────────────
    let ok_mode = std::env::args().nth(1).as_deref() == Some("ok");
    let s1 = if ok_mode {
        String::from("Good ")
    } else {
        String::new()
    };
    let s2 = String::from("Morning");
    // let result = add_strings(&s1, &s2)?;
    //     ⛔ error[E0277]: the `?` operator can only be used on `Result`s, not `Option`s,
    //                     in a function that returns `Result`
    let result = add_strings(&s1, &s2).ok_or("Strings cannot be empty".to_string())?;
    println!("[5] {result}");
    Ok(())
}

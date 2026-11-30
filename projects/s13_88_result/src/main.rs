//! Section 13 - Bài 88: Enum Result<T, E> (giới thiệu)
//! Chạy: cargo run -q -p s13_88_result
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── Kiểu lỗi tự định nghĩa bằng enum ────────────────────────────────
#[derive(Debug, PartialEq)]
enum SensorError {
    NotConnected,    // raw = 0x0000
    OutOfRange(u16), // giá trị thô vượt giới hạn ADC 12-bit
    Saturated,       // raw = 0x0FFF
}

/// Chia số nguyên — lỗi khi chia cho 0
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("division by zero")) // Err(..) — có sẵn trong prelude
    } else {
        Ok(a / b) // Ok(..)
    }
}

/// Đổi giá trị ADC thô (12-bit) → nhiệt độ °C: 0..4095 ↔ -40..125 °C
fn read_temperature(raw: u16) -> Result<f32, SensorError> {
    match raw {
        0 => Err(SensorError::NotConnected),
        0x0FFF => Err(SensorError::Saturated),
        1..=0x0FFE => Ok(-40.0 + f32::from(raw) * 165.0 / 4095.0),
        _ => Err(SensorError::OutOfRange(raw)),
    }
}

fn main() {
    // ── 1. Tạo và in Result ─────────────────────────────────────────
    let ok: Result<i32, String> = Ok(5);
    let err: Result<i32, String> = Err("bad".to_string());
    println!("[1] ok = {ok:?}, err = {err:?}"); // chỉ có Debug, không có Display
    // let r = Ok(5);
    //     ⛔ error[E0282]: type annotations needed for `Result<i32, _>`  (chưa biết E)

    // ── 2. Hàm trả Result + xử lý bằng match ────────────────────────
    for (a, b) in [(10, 2), (10, 0)] {
        match divide(a, b) {
            Ok(q) => println!("[2] {a} / {b} = {q}"),
            Err(e) => println!("[2] {a} / {b} → error: {e}"),
        }
    }
    // divide(10, 0);   (bỏ qua kết quả)
    //     ⚠️ warning: unused `Result` that must be used
    //        note: this `Result` may be an `Err` variant, which should be handled

    // ── 3. Lỗi là enum → biết CHÍNH XÁC lỗi gì ──────────────────────
    for raw in [2048_u16, 0, 0x0FFF, 5000] {
        match read_temperature(raw) {
            Ok(t) => println!("[3] raw {raw:#06X} → {t:.1} °C"),
            Err(SensorError::NotConnected) => println!("[3] raw {raw:#06X} → sensor not connected"),
            Err(SensorError::Saturated) => println!("[3] raw {raw:#06X} → ADC saturated"),
            Err(SensorError::OutOfRange(v)) => println!("[3] raw {raw:#06X} → out of range ({v})"),
        }
    }
    if let Ok(t) = read_temperature(1000) {
        println!("[3] if let Ok: {t:.1} °C");
    }

    // ── 4. Thư viện chuẩn cũng trả Result ───────────────────────────
    println!("[4] \"42\".parse::<u32>()  = {:?}", "42".parse::<u32>());
    println!("[4] \"abc\".parse::<u32>() = {:?}", "abc".parse::<u32>());
    println!("[4] u8::try_from(200) = {:?}", u8::try_from(200_i32));
    println!("[4] u8::try_from(300) = {:?}", u8::try_from(300_i32));
    // "abc".parse::<u32>().unwrap()
    //     → panic: called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
    // u8::try_from(300).expect("value too big for u8")
    //     → panic: value too big for u8: TryFromIntError(PosOverflow)

    // ── 5. Một vài method (xem trước) ───────────────────────────────
    let r = divide(9, 3);
    println!(
        "[5] is_ok = {}, is_err = {}, unwrap_or(0) cho lỗi = {}, .ok() = {:?}",
        r.is_ok(),
        r.is_err(),
        divide(1, 0).unwrap_or(0),
        divide(1, 0).ok() // Result → Option (mất thông tin lỗi)
    );
}

//! Section 15 - Bài 94: unwrap_err() (+ unwrap_or, unwrap_or_else, unwrap_or_default)
//!
//! Chạy:                        cargo run -q -p s15_94_unwrap_err_or
//! Case panic unwrap_err:       cargo run -q -p s15_94_unwrap_err_or -- panic
//! Test:                        cargo test -p s15_94_unwrap_err_or
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn add_strings(s1: &str, s2: &str) -> Result<String, String> {
    if s1.is_empty() || s2.is_empty() {
        return Err("Strings cannot be empty".to_string());
    }
    Ok(format!("{s1}{s2}"))
}

/// Biến thể bài giảng: kiểu lỗi đổi thành i32 — unwrap_or KHÔNG quan tâm kiểu lỗi
fn add_strings_code(s1: &str, s2: &str) -> Result<String, i32> {
    if s1.is_empty() || s2.is_empty() {
        return Err(10);
    }
    Ok(format!("{s1}{s2}"))
}

// ── Embedded: đọc hiệu chuẩn từ EEPROM, lỗi thì dùng mặc định ────────
#[derive(Debug, Clone, Copy)]
struct Calib {
    offset: i16,
    gain: u16,
}

const DEFAULT_CALIB: Calib = Calib {
    offset: 0,
    gain: 1000,
};

fn read_calib(eeprom_ok: bool) -> Result<Calib, &'static str> {
    if eeprom_ok {
        Ok(Calib {
            offset: -12,
            gain: 1023,
        })
    } else {
        Err("EEPROM CRC mismatch")
    }
}

fn expensive_default() -> String {
    println!("      (expensive_default() được gọi)");
    "fallback".to_string()
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("panic") {
        let _ = add_strings("a", "b").unwrap_err(); // Ok → PANIC
    }

    // ── 1. unwrap_err: lấy giá trị Err ───────────────────────────────
    let error = add_strings("", "b").unwrap_err();
    println!("[1] unwrap_err() = {error}");
    // let o: Option<u8> = None; o.unwrap_err();
    //     ⛔ error[E0599]: no method named `unwrap_err` found for enum `Option<T>`

    // ── 2. unwrap_or: giá trị dự phòng CÙNG KIỂU T ───────────────────
    let s = add_strings("", "b").unwrap_or("Something went wrong".to_string());
    println!("[2] unwrap_or = {s}");
    // add_strings("a", "b").unwrap_or(10);
    //     ⛔ error[E0308]: mismatched types (fallback phải là String, không phải số)
    let s = add_strings_code("", "b").unwrap_or("Err là i32 cũng được".to_string());
    println!("[2] unwrap_or (Err: i32) = {s}");

    // ── 3. eager vs lazy ─────────────────────────────────────────────
    println!("[3] Ok + unwrap_or(expensive_default()):");
    let _ = add_strings("a", "b").unwrap_or(expensive_default()); // vẫn gọi!
    println!("[3] Ok + unwrap_or_else(|_| expensive_default()):");
    let _ = add_strings("a", "b").unwrap_or_else(|_| expensive_default()); // không gọi
    let logged = add_strings("", "b").unwrap_or_else(|e| {
        println!("      log lỗi: {e}"); // closure NHẬN giá trị lỗi
        String::new()
    });
    println!("[3] unwrap_or_else dùng lỗi → {logged:?}");
    println!(
        "[3] unwrap_or_default = {:?}",
        add_strings("", "b").unwrap_or_default()
    );

    // ── 4. Embedded: fallback hiệu chuẩn mặc định ────────────────────
    for ok in [true, false] {
        let c = read_calib(ok).unwrap_or(DEFAULT_CALIB);
        println!("[4] EEPROM ok={ok} → offset={}, gain={}", c.offset, c.gain);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unwrap_err_checks_exact_error() {
        assert_eq!("Strings cannot be empty", add_strings("", "x").unwrap_err());
    }

    #[test]
    #[allow(clippy::redundant_pattern_matching)] // clippy khuyên .is_err(); giữ để minh họa matches!
    fn matches_macro_checks_variant_only() {
        assert!(matches!(add_strings("", "x"), Err(_)));
    }

    #[test]
    #[should_panic(expected = "called `Result::unwrap_err()` on an `Ok` value")]
    fn unwrap_err_on_ok_panics() {
        add_strings("a", "b").unwrap_err();
    }

    #[test]
    fn expect_err_with_message() {
        let e = add_strings("", "").expect_err("empty input must fail");
        assert!(e.contains("empty"));
    }
}

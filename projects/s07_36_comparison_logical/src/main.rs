//! Section 7 - Bài 36: Comparison and logical operators
//! Chạy: cargo run -q -p s07_36_comparison_logical
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Toán tử so sánh: == != > < >= <= → luôn trả về bool ─────
    let a = 10;
    let b = 20;
    let c = a == b;
    println!("[1] a == b → {c}");
    let c = b > a;
    println!("[1] b > a  → {c}");
    println!(
        "[1] a != b → {}, a <= 10 → {}, a >= 11 → {}",
        a != b,
        a <= 10,
        a >= 11
    );
    if c {
        // lưu kết quả vào biến bool rồi dùng trong if
        println!("[1] c is true");
    }

    // Hai vế phải cùng kiểu:
    // 5_u8 == 5_i32
    //     ⛔ error[E0308]: mismatched types — expected `u8`, found `i32`
    println!("[1] 5_u8 as i32 == 5_i32 → {}", 5_u8 as i32 == 5_i32);

    // ── 2. So sánh struct: cần trait PartialEq / PartialOrd ─────────
    // struct P { x: i32 }  ...  a == b
    //     ⛔ error[E0369]: binary operation `==` cannot be applied to type `P`
    //        help: consider annotating `P` with `#[derive(PartialEq)]`
    let v1 = Version { major: 1, minor: 4 };
    let v2 = Version {
        major: 1,
        minor: 10,
    };
    println!("[2] {v1:?} == {v2:?} → {}, v1 < v2 → {}", v1 == v2, v1 < v2);

    // ── 3. Số thực: NaN không bằng chính nó ─────────────────────────
    let nan = f64::NAN;
    #[allow(clippy::eq_op)] // cố ý so sánh nan với chính nó
    let same = nan == nan;
    println!(
        "[3] NaN == NaN → {same}, NaN < 1.0 → {}, NaN > 1.0 → {}, is_nan() → {}",
        nan < 1.0,
        nan > 1.0,
        nan.is_nan()
    );

    // ── 4. Toán tử logic: ! && || — CHỈ nhận bool ──────────────────
    let t = true;
    let f = false;
    println!("[4] !t = {}, t && f = {}, t || f = {}", !t, t && f, t || f);
    println!(
        "[4] !(t && f) = {}, !(t && f) || t = {}",
        !(t && f),
        !(t && f) || t
    );
    // let c = t && 10;
    //     ⛔ error[E0308]: mismatched types — expected `bool`, found integer
    // if !a { }   (a là số)
    //     ⛔ error[E0308]: mismatched types — expected `bool`, found integer

    println!("[4] Bảng chân trị:");
    println!("     A     |   B   | A && B | A || B |  !A");
    for x in [false, true] {
        for y in [false, true] {
            println!(
                "    {x:5}  | {y:5} | {:6} | {:6} | {:5}",
                x && y,
                x || y,
                !x
            );
        }
    }

    // ── 5. Short-circuit: vế phải có thể KHÔNG được tính ────────────
    println!("[5] false && check(..):");
    let r1 = false && check("vế phải của &&");
    println!("[5]   → {r1} (check() không được gọi)");
    println!("[5] true || check(..):");
    let r2 = true || check("vế phải của ||");
    println!("[5]   → {r2} (check() không được gọi)");
    println!("[5] true && check(..):");
    let r3 = true && check("vế phải của &&");
    println!("[5]   → {r3}");

    // ── 6. Logic (bool) vs bitwise (số nguyên) — embedded ───────────
    const OVER_TEMP: u8 = 1 << 0; // 0b0000_0001
    const OVER_CURRENT: u8 = 1 << 1; // 0b0000_0010
    const UNDER_VOLT: u8 = 1 << 2; // 0b0000_0100
    let status: u8 = OVER_CURRENT | UNDER_VOLT; // | bitwise OR: bật 2 cờ
    println!("[6] status = {status:#010b}");
    println!(
        "[6] !status (bitwise NOT trên u8, KHÔNG phải ~) = {:#010b}",
        !status
    );
    // ~status
    //     ⛔ error: `~` cannot be used as a unary operator — help: use `!` to perform bitwise not

    let over_current = status & OVER_CURRENT != 0; // & ưu tiên hơn != (khác C! xem Bài 15)
    let over_temp = status & OVER_TEMP != 0;
    let any_fault = over_current || over_temp || status & UNDER_VOLT != 0; // || trên bool
    println!("[6] over_current = {over_current}, over_temp = {over_temp}, any_fault = {any_fault}");

    // ── 7. Kiểm tra khoảng (range check) cảm biến ───────────────────
    for adc in [100_u16, 2048, 4000] {
        #[allow(clippy::manual_range_contains)] // giữ dạng && để so sánh
        let in_range = adc >= 200 && adc <= 3900; // clippy gợi ý: (200..=3900).contains(&adc)
        let in_range2 = (200..=3900).contains(&adc);
        println!("[7] adc = {adc:4} → in_range = {in_range} / {in_range2}");
    }
}

/// In ra khi được gọi — để thấy short-circuit
fn check(label: &str) -> bool {
    println!("[5]   check() được gọi: {label}");
    true
}

#[derive(Debug, PartialEq, PartialOrd)] // so sánh lần lượt theo thứ tự field: major rồi minor
struct Version {
    major: u8,
    minor: u8,
}

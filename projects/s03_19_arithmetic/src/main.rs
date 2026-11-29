//! Section 3 - Bài 19: Arithmetic operators and short hand notations
//! Chạy: cargo run -q -p s03_19_arithmetic
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. 5 toán tử số học: + - * / % ──────────────────────────────
    let a = 17;
    let b = 5;
    println!(
        "[1] {a} + {b} = {}, {a} - {b} = {}, {a} * {b} = {}, {a} / {b} = {}, {a} % {b} = {}",
        a + b,
        a - b,
        a * b,
        a / b,
        a % b
    );

    // ── 2. Hai toán hạng phải CÙNG KIỂU (không tự ép / không promote) ─
    let arg1: u8 = 5;
    let arg2: i32 = 30;
    // let r = arg1 / arg2;
    //     ⛔ error[E0308]: mismatched types — expected `u8`, found `i32`
    //     ⛔ error[E0277]: cannot divide `u8` by `i32`
    //        help: the trait `Div<i32>` is not implemented for `u8`
    let r = arg1 as i32 / arg2; // ✅ tự ép cho cùng kiểu
    println!("[2] (arg1 as i32) / arg2 = {r}  (giống C: 5/30 = 0)");

    // ── 3. Chia số nguyên: CẮT về phía 0 ────────────────────────────
    println!("[3] 7 / 2 = {}, -7 / 2 = {}", 7 / 2, -7 / 2); // 3, -3 (không phải -4)
    println!("[3] 7.0 / 2.0 = {}", 7.0 / 2.0); // số thực thì chia bình thường

    // ── 4. Modulus % = phần dư ──────────────────────────────────────
    let arg1 = 5;
    let arg2 = 30;
    let rem = arg1 % arg2; // 5 chia 30 được 0 lần, dư 5
    println!("[4] 5 % 30 = {rem}");
    println!("[4] 30 % 30 = {}, 31 % 30 = {}", 30 % 30, 31 % 30); // 0, 1
    println!(
        "[4] -7 % 3 = {}, (-7i32).rem_euclid(3) = {}",
        -7 % 3,
        (-7i32).rem_euclid(3)
    ); // dấu theo số bị chia (giống C) / luôn dương

    // ── 5. % để "quay vòng" chỉ số: điều khiển LED theo pattern ─────
    let patterns = [1, 0, 1, 1, 0, 0, 1, 0]; // 1 = đèn sáng, 0 = đèn tắt
    let mut i = 0;
    print!("[5] LED: ");
    // Bài giảng dùng `loop { }` chạy vô hạn + delay 1 giây.
    // Ở đây chỉ lặp 20 lần, không delay, để chương trình kết thúc.
    for _ in 0..20 {
        control_light(patterns[i]);
        i += 1;
        i %= patterns.len(); // i = 8 → 8 % 8 = 0 → quay về đầu mảng
    }
    println!();

    // ── 6. Shorthand: += -= *= /= %= ────────────────────────────────
    let mut a = 5; // phải `mut` vì sẽ gán lại
    a += 3; // a = a + 3 → 8
    println!("[6] a += 3 → {a}");
    a -= 2; // 6
    println!("[6] a -= 2 → {a}");
    a *= 5; // 30
    println!("[6] a *= 5 → {a}");
    a /= 4; // 7 (chia nguyên)
    println!("[6] a /= 4 → {a}");
    a %= 4; // 3
    println!("[6] a %= 4 → {a}");
    // a++;
    //     ⛔ error: Rust has no postfix increment operator  → dùng a += 1

    // ── 7. Tràn số (overflow) ───────────────────────────────────────
    let x: u8 = 250;
    // let y = x + 10;   (giá trị biết lúc compile)
    //     ⛔ error: this arithmetic operation will overflow
    // Lúc chạy (bản debug): panic 'attempt to add with overflow'
    // Muốn chọn hành vi rõ ràng → dùng method:
    println!(
        "[7] 250u8 + 10: wrapping = {}, checked = {:?}, saturating = {}, overflowing = {:?}",
        x.wrapping_add(10),
        x.checked_add(10),
        x.saturating_add(10),
        x.overflowing_add(10)
    );
    println!("[7] 250u8 + 5: checked = {:?}", x.checked_add(5));

    // ── 8. Chia cho 0 ───────────────────────────────────────────────
    // println!("{}", 5 / 0);
    //     ⛔ error: this operation will panic at runtime — attempt to divide `5_i32` by zero
    println!(
        "[8] 5.checked_div(0) = {:?}, 5.0 / 0.0 = {}",
        5_i32.checked_div(0),
        5.0_f64 / 0.0
    );
}

/// Giả lập bật/tắt LED (thật trên MCU sẽ là ghi GPIO)
fn control_light(state: u8) {
    print!("{}", if state == 1 { '●' } else { '○' });
}

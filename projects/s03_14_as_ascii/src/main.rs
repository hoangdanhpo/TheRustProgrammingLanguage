//! Section 3 - Bài 14: 'as' keyword and storing ASCII values
//! Chạy: cargo run -q -p s03_14_as_ascii
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

/// Trả về TÊN KIỂU của một biến (chỉ dùng để học / debug).
fn type_of<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}

fn main() {
    // ── 1. Suffix: ghi kiểu ngay trên con số ────────────────────────
    let num1 = 100u8; // giống: let num1: u8 = 100;
    let num2 = 0xffff_u32;
    let num3 = 0.5_f32;
    println!(
        "[1] num1 = {num1} ({}), num2 = {num2} ({}), num3 = {num3} ({})",
        type_of(&num1),
        type_of(&num2),
        type_of(&num3)
    );
    // let s = 5_string;
    //     ⛔ error: invalid suffix `string` for number literal  (chỉ dùng kiểu SỐ nguyên thủy)

    // ── 2. Underscore literal: dấu _ chỉ để dễ đọc ──────────────────
    let x = 1_000_000; // = 1000000
    let y = 0xff_ff_ff_ff_u32; // = 0xffffffff
    #[allow(clippy::inconsistent_digit_grouping)]
    // ví dụ y hệt slide; clippy khuyên nhóm đều: 3.142_356_f32
    let z = 3_.1423_56_f32; // = 3.142356
    let reg = 0b1010_0000_u8; // embedded: tách nibble cho dễ đọc thanh ghi
    println!("[2] x = {x}, y = {y:#x}, z = {z}, reg = {reg:#010b}");

    // ── 3. Byte literal b'..': lưu MÃ ASCII vào u8 ──────────────────
    let ascii_code_of_plus = b'+'; // u8 = 43
    println!(
        "[3] b'+' = {ascii_code_of_plus}  ({})",
        type_of(&ascii_code_of_plus)
    );
    let crlf = b"\r\n"; // byte STRING b"..": nhiều byte ASCII → &[u8; 2] (embedded: gửi qua UART)
    println!("[3] b\"\\r\\n\" = {crlf:?}  ({})", type_of(&crlf));
    // let c = b100;
    //     ⛔ error[E0425]: cannot find value `b100` in this scope  (b chỉ đi với '..')
    // let c = b'é';
    //     ⛔ error: non-ASCII character in byte literal
    // let c = '+'_u8;
    //     ⛔ error: suffixes on char literals are invalid

    // ── 4. Từ mã ASCII → ký tự: `as char` (chỉ từ u8) ───────────────
    let code = 43; // không ghi kiểu → i32
    // println!("{}", code as char);
    //     ⛔ error[E0604]: only `u8` can be cast as `char`, not `i32`
    println!("[4] {code} as u8 as char = '{}'", code as u8 as char); // ✅ cách 1
    let code_u8: u8 = 43; // ✅ cách 2: cho nó là u8 ngay từ đầu
    println!("[4] {code_u8} as char = '{}'", code_u8 as char);
    println!("[4] b'A' = {}, b'a' = {}", b'A', b'a'); // clippy: dùng b'A' thay vì 'A' as u8
    println!("[4] (b'a' - 32) as char = '{}'", (b'a' - 32) as char); // a → A

    // ── 5. b'+' (u8) vs '+' (char) ──────────────────────────────────
    let bx = b'+'; // u8   — 1 byte, mã ASCII
    let cy = '+'; // char — 4 byte, Unicode Scalar Value
    println!(
        "[5] bx = {bx} ({}, {} byte) | cy = '{cy}' ({}, {} byte, U+{:04X})",
        type_of(&bx),
        size_of_val(&bx),
        type_of(&cy),
        size_of_val(&cy),
        cy as u32
    );
    let heart = '❤'; // char chứa được cả Unicode, u8 thì không
    println!("[5] heart = '{heart}' = U+{:04X}", heart as u32);

    // ── 6. `as` có thể làm MẤT dữ liệu — bạn phải tự chịu ──────────
    let big: i32 = 300;
    println!("[6] 300 as u8       = {}", big as u8); // 300 - 256 = 44 (cắt bit cao)
    let neg: i32 = -1;
    println!("[6] -1 as u8        = {}", neg as u8); // 0xFFFFFFFF → giữ 0xFF = 255
    println!("[6] 3.99 as i32     = {}", 3.99_f64 as i32); // cắt phần thập phân, không làm tròn
    println!("[6] 300.0 as u8     = {}", 300.0_f64 as u8); // float → int: kẹp về MAX = 255
    println!("[6] -5.0 as u8      = {}", -5.0_f64 as u8); // kẹp về MIN = 0
    #[allow(clippy::cast_nan_to_int)] // cố ý cast NaN chỉ để quan sát
    let nan_cast = f64::NAN as i32; // NaN → 0
    println!("[6] f64::NAN as i32 = {nan_cast}");
}

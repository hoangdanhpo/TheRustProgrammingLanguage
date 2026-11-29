//! Section 2 - Bài 9: Printing in hex and binary formats
//! Chạy: cargo run -q -p s02_09_hex_binary
//! Code gốc của khóa: niekiran-Rust/examples/print_float_hex_binary_006

fn main() {
    // ── 1. Số thực: chọn số chữ số thập phân ─────────────────────────
    // Giữ đúng giá trị của slide; Clippy (Bài 8) sẽ chê 3.14159 ≈ PI nên phải allow
    #[allow(clippy::approx_constant)]
    let real_value = 3.14159; // không ghi kiểu → mặc định là f64 (double)
    println!("With 2 decimal places value would be {:.2}", real_value);
    println!("With 6 decimal places value would be {:.6}", real_value);
    println!(
        "int part of the real value {} is {}",
        real_value, real_value as i32
    );

    // ── 2. Hệ 16 (hex) ───────────────────────────────────────────────
    let decimal_num = 6789;
    let output1 = format!(
        "decimal number {} in hex is {:#X}",
        decimal_num, decimal_num
    );
    let output2 = format!(
        "decimal number {} in hex is {:#x}",
        decimal_num, decimal_num
    );
    let output3 = format!("decimal number {} in hex is {:x}", decimal_num, decimal_num);
    println!("{}\n{}\n{}", output1, output2, output3);

    // ── 3. Hệ 2 (binary) ─────────────────────────────────────────────
    println!("decimal number {num} in binary is {num:#b}", num = 6789);
    println!("decimal number {} in binary is {:b}", 6789, 6789);

    // ── 4. Thêm: hệ 8 (octal) ────────────────────────────────────────
    println!("decimal number {0} in octal is {0:#o}", 6789);

    // ── 5. Thêm cho embedded: độ rộng cố định + đệm số 0 ──────────────
    let reg: u32 = 0x1A85;
    println!("REG = {:#010X}", reg); // 0x + 8 chữ số hex = 10 ký tự
    println!("REG = {:#034b}", reg); // 0b + 32 bit
    let status: u8 = 0b0000_0101;
    println!("STATUS = {:08b}", status); // đủ 8 bit, đệm 0 bên trái

    // ── 6. In ký tự đặc biệt: escape bằng \ ──────────────────────────
    // println!("David says, "Programming is fun"");  // ⛔ lỗi: " kết thúc chuỗi quá sớm
    println!("David says, \"Programming is fun\""); // ✅ \" = dấu nháy kép
    // println!("C:\My computer\My folder");          // ⛔ lỗi: \M không phải escape hợp lệ
    println!("C:\\My computer\\My folder\\"); // ✅ \\ = một dấu \
    println!("Tab:\t|  Brace: {{ }}  Backslash-n: \\n"); // {{ }} = dấu { }, \\n = chữ \n (không xuống dòng)
}

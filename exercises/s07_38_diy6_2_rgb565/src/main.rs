//! Section 7 - Bài 38: Exercise-diy-6.2 — RGBA8888 (32-bit) → RGB565 (16-bit)
//!
//! Chạy:      echo 0xABCDEFEE | cargo run -q -p s07_38_diy6_2_rgb565
//! Chạy test: cargo test -p s07_38_diy6_2_rgb565

use std::io;
use std::io::Write; // cần cho io::stdout().flush()

fn read_user_input() -> String {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input.trim().to_string()
}

/// "0xABCDEFEE" / "0XABCDEFEE" / "ABCDEFEE" → 0xABCDEFEE
fn parse_hex_to_u32(hex_str: &str) -> u32 {
    let clean_hex_str = hex_str.trim_start_matches("0x").trim_start_matches("0X");
    u32::from_str_radix(clean_hex_str, 16).expect("Failed to parse hex")
}

/// RRRRRRRR GGGGGGGG BBBBBBBB AAAAAAAA  →  RRRRR GGGGGG BBBBB
fn rgba8888_to_rgb565(rgba: u32) -> u16 {
    // 1) Tách từng kênh 8-bit: dịch về bit 0 rồi giữ 8 bit thấp
    let red = (rgba >> 24) & 0xFF;
    let green = (rgba >> 16) & 0xFF;
    let blue = (rgba >> 8) & 0xFF;
    // (alpha = rgba & 0xFF → bỏ qua)

    // 2) Giữ các bit CAO NHẤT: R 5 bit, G 6 bit, B 5 bit, rồi đặt vào đúng vị trí
    let red_565 = (red >> 3) << 11; // bit 15..11
    let green_565 = (green >> 2) << 5; // bit 10..5
    let blue_565 = blue >> 3; // bit 4..0

    // 3) Ghép bằng OR
    (red_565 | green_565 | blue_565) as u16 // ≤ 0xFFFF nên `as u16` không mất dữ liệu
}

fn main() {
    print!("Enter RGBA8888 data in hex format: ");
    io::stdout().flush().expect("Failed to flush stdout"); // print! không có \n → phải flush (Bài 5)

    let input = read_user_input();
    let rgba8888 = parse_hex_to_u32(&input);
    let rgb565 = rgba8888_to_rgb565(rgba8888);
    println!();
    println!("{rgba8888:#X} RGB565 equivalent is {rgb565:#X}");

    // In từng bước để thấy rõ phép biến đổi
    let (r, g, b) = (
        (rgba8888 >> 24) & 0xFF,
        (rgba8888 >> 16) & 0xFF,
        (rgba8888 >> 8) & 0xFF,
    );
    println!("  R = {r:#010b} → 5 bit cao {:05b}", r >> 3);
    println!("  G = {g:#010b} → 6 bit cao {:06b}", g >> 2);
    println!("  B = {b:#010b} → 5 bit cao {:05b}", b >> 3);
    println!(
        "  RGB565 = {:05b} {:06b} {:05b} = {rgb565:#X}",
        r >> 3,
        g >> 2,
        b >> 3
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_from_exercise() {
        assert_eq!(0xAE7D, rgba8888_to_rgb565(0xABCD_EFEE));
    }

    #[test]
    fn pure_colors() {
        assert_eq!(0xF800, rgba8888_to_rgb565(0xFF00_00FF)); // đỏ
        assert_eq!(0x07E0, rgba8888_to_rgb565(0x00FF_00FF)); // xanh lá
        assert_eq!(0x001F, rgba8888_to_rgb565(0x0000_FFFF)); // xanh dương
        assert_eq!(0xFFFF, rgba8888_to_rgb565(0xFFFF_FF00)); // trắng (alpha không ảnh hưởng)
        assert_eq!(0x0000, rgba8888_to_rgb565(0x0000_00FF)); // đen
    }

    #[test]
    fn parse_with_and_without_prefix() {
        assert_eq!(0xABCD_EFEE, parse_hex_to_u32("0xABCDEFEE"));
        assert_eq!(0xABCD_EFEE, parse_hex_to_u32("0XabcdEFEE"));
        assert_eq!(0xABCD_EFEE, parse_hex_to_u32("ABCDEFEE"));
    }

    #[test]
    #[should_panic(expected = "Failed to parse hex")]
    fn parse_invalid_hex_panics() {
        parse_hex_to_u32("0xGHIJ");
    }
}

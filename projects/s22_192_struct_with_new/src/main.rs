//! Section 22 - Bài 192: Generating boilerplate codes
//! Chạy: cargo run -q -p s22_192_struct_with_new
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

mod struct_utils;

// ── 1. Một lời gọi → 2 struct + 2 impl new() ────────────────────────
make_struct_with_new!(
    struct Point {
        x: i32,
        y: i32,
        z: i32,
    },
    struct Dimension {
        length: f64,
        width: f64,
        height: f64,
    }
);
// make_struct_with_new!(struct Wrapper<T> { v: T });
//     ⛔ error: no rules expected `<` — matcher đơn giản không hỗ trợ generic

// Thêm method bằng một impl block bình thường khác (được phép nhiều impl)
impl Dimension {
    fn volume(&self) -> f64 {
        self.length * self.width * self.height
    }
}

// ── 2. (bổ sung) attribute + pub ────────────────────────────────────
make_struct_ex! {
    #[derive(Debug, Clone)]
    pub struct UartConfig {
        pub baud: u32,
        pub tx_pin: u8,
        pub rx_pin: u8,
    }

    #[derive(Debug)]
    pub struct SpiConfig {
        pub freq_hz: u32,
        pub mode: u8,
    }
}

// ── 3. (bổ sung) impl trait cho nhiều kiểu ─────────────────────────
trait Describe {
    fn describe() -> String;
}
impl_describe!(u8, u16, u32, f64);

fn main() {
    let p = Point::new(100, 200, 300);
    println!("[1] Point = ({}, {}, {})", p.x, p.y, p.z);
    let d = Dimension::new(2.0, 3.0, 4.0);
    println!(
        "[1] Dimension = {} x {} x {} → volume = {}",
        d.length,
        d.width,
        d.height,
        d.volume()
    );

    let uart = UartConfig::new(115_200, 17, 16);
    let spi = SpiConfig::new(8_000_000, 0);
    println!("[2] {:?}", uart.clone());
    println!("[2] {spi:?}");

    for s in [
        <u8 as Describe>::describe(),
        <u16 as Describe>::describe(),
        <u32 as Describe>::describe(),
        <f64 as Describe>::describe(),
    ] {
        println!("[3] {s}");
    }
}

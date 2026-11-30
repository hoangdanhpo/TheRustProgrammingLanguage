//! Section 20 - Bài 158: Packages and Crates
//! Binary crate MẶC ĐỊNH của package (gốc: src/main.rs) — tên binary = tên package.
//!
//! Chạy: cargo run -q -p s20_158_package_layout
//!       cargo run -q -p s20_158_package_layout --bin calibrate
//!       cargo run -q -p s20_158_package_layout --bin report

// Gọi library crate CÙNG package bằng tên package (dấu `-` sẽ thành `_`)
use s20_158_package_layout::{VREF_MV, sensor_to_mv};

fn main() {
    println!("[main] Ứng dụng chính (src/main.rs)");
    for raw in [0_u16, 2048, 4095] {
        println!(
            "[main] ADC {raw:4} → {:4} mV (Vref = {VREF_MV} mV)",
            sensor_to_mv(raw)
        );
    }
}

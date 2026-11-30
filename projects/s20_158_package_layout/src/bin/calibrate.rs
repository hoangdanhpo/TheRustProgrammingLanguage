//! Binary crate phụ: src/bin/calibrate.rs → binary tên `calibrate`
//! Chạy: cargo run -q -p s20_158_package_layout --bin calibrate

use s20_158_package_layout::{calibrate, sensor_to_mv};

fn main() {
    println!("[calibrate] Công cụ hiệu chuẩn (src/bin/calibrate.rs)");
    let (gain, offset) = (1010, -20); // gain 1.010, offset -20 mV
    for raw in [1000_u16, 2000, 3000] {
        let mv = sensor_to_mv(raw);
        println!(
            "[calibrate] raw {raw} → {mv} mV → sau hiệu chuẩn {} mV",
            calibrate(mv, gain, offset)
        );
    }
}

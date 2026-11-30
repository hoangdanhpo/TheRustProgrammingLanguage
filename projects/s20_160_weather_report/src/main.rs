//! Section 20 - Bài 160: Package structuring rules
//! Binary chính (src/main.rs) — tên exe đổi thành `s20_160_weather_app` bằng [[bin]]
//!
//! Chạy: cargo run -q -p s20_160_weather_report                       (default-run)
//!       cargo run -q -p s20_160_weather_report --bin s20_160_report_app
//!       cargo run -q -p s20_160_weather_report --bin s20_160_alert

use s20_160_weather_report::get_temperature; // hàm phải là `pub` trong lib.rs

fn main() {
    println!("[weather_app] Hanoi: {} °C", get_temperature("Hanoi"));
}

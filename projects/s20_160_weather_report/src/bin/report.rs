//! Binary phụ: src/bin/report.rs → tên exe `s20_160_report_app` (đặt trong [[bin]])

use s20_160_weather_report::get_temperature;

fn main() {
    for city in ["Hanoi", "Da Lat", "Hue"] {
        println!("[report_app] {city:<7} {:>5.1} °C", get_temperature(city));
    }
}

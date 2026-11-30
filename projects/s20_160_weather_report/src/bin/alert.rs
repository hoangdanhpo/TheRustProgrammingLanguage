//! Binary phụ: src/bin/alert.rs → tên exe `s20_160_alert` (đặt trong [[bin]])

use s20_160_weather_report::{HEAT_ALERT_C, get_temperature};

fn main() {
    let t = get_temperature("Hanoi");
    if t > HEAT_ALERT_C {
        println!("[alert] ⚠ Hanoi {t} °C > {HEAT_ALERT_C} °C: cảnh báo nắng nóng!");
    }
}

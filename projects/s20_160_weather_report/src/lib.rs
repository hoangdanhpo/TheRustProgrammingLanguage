//! Library crate của package: hàm dùng chung cho mọi binary.

/// Nhiệt độ giả lập của một thành phố (°C)
pub fn get_temperature(city: &str) -> f32 {
    match city {
        "Hanoi" => 31.5,
        "Da Lat" => 18.0,
        _ => 25.0,
    }
}

/// Ngưỡng cảnh báo nắng nóng
pub const HEAT_ALERT_C: f32 = 30.0;

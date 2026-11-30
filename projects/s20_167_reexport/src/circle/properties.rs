//! Module `circle::properties` — chi tiết bên trong, người dùng không cần biết

/// Độ dài cung: L = r · θ (θ: radian)
pub fn arc_length(radius: f64, angle_rad: f64) -> f64 {
    radius * angle_rad
}

/// Diện tích hình quạt: A = r² · θ / 2
pub fn sector_area(radius: f64, angle_rad: f64) -> f64 {
    radius * radius * angle_rad / 2.0
}

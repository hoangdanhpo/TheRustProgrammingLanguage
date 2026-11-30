//! Module `circle::properties` — src/circle/properties.rs

use super::Circle; // Circle nằm ở module cha (circle)

// Thêm method cho Circle từ một module KHÁC (cùng crate) — hợp lệ.
// Method này pub → gọi được ở mọi nơi thấy Circle, dù module `properties` có private hay không.
impl Circle {
    pub fn circumference(&self) -> f64 {
        2.0 * std::f64::consts::PI * self.radius
    }
}

/// Độ dài cung: L = r · θ, với θ tính bằng RADIAN
pub fn arc_length(radius: f64, angle_rad: f64) -> f64 {
    radius * angle_rad
}

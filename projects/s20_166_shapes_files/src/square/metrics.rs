//! Module `square::metrics` — src/square/metrics.rs

use super::Square;

/// Đường chéo hình vuông: side · √2
pub fn diagonal(s: &Square) -> f64 {
    s.side * std::f64::consts::SQRT_2
}

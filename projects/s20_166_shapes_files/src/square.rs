//! Module `square` — kiểu MỚI (Rust 2018+): src/square.rs + thư mục src/square/ cho module con.
//! Không cần mod.rs; đây là cách được khuyên dùng hiện nay.

pub mod metrics; // compiler tìm src/square/metrics.rs

pub struct Square {
    pub side: f64,
}

impl Square {
    pub fn area(&self) -> f64 {
        self.side * self.side
    }
}

//! Module `circle` — kiểu thư mục: src/circle/mod.rs (tên file BẮT BUỘC là mod.rs)
//! Nội dung = phần thân của `mod circle { ... }` cũ, KHÔNG có vỏ `mod circle {}`.

// Khai báo module con: compiler tìm src/circle/properties.rs
pub mod properties;
// (viết `mod properties;` — không pub) → main gọi circle::properties::arc_length
//     ⛔ error[E0603]: module `properties` is private

pub struct Circle {
    pub radius: f64,
}

impl Circle {
    pub fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

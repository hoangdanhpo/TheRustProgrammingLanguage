//! Module `circle` — mặt tiền (facade) của phần hình tròn.

// Khai báo module con (PRIVATE): compiler biên dịch properties.rs như một phần của circle
mod properties;

// Re-export: đưa vào scope VÀ công khai dưới tên circle::arc_length
pub use properties::arc_length;
// Re-export kèm đổi tên
pub use properties::sector_area as sector;

// Chỉ `use` (không pub) thì KHÔNG re-export:
//   use properties::arc_length;   → main gọi circle::arc_length
//     ⛔ error[E0603]: function import `arc_length` is private

pub struct Circle {
    pub radius: f64,
}

impl Circle {
    pub fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

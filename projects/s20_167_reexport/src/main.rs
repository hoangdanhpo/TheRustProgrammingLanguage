//! Section 20 - Bài 167: Re-exporting (pub use)
//! Chạy: cargo run -q -p s20_167_reexport
//!
//!   crate (main.rs)
//!    ├── circle                (src/circle/mod.rs)
//!    │    ├── properties       (src/circle/properties.rs) — PRIVATE, ẩn khỏi người dùng
//!    │    ├── pub use properties::arc_length;              ← re-export
//!    │    └── pub use properties::sector_area as sector;   ← re-export + đổi tên
//!    └── prelude               (gom các item hay dùng: mẫu "prelude"/facade)
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

mod circle;

/// Mẫu prelude: gom những thứ hay dùng vào một chỗ → người dùng chỉ cần `use prelude::*;`
mod prelude {
    pub use crate::circle::{Circle, arc_length, sector};
}

use prelude::*;

fn main() {
    let c = Circle { radius: 3.0 };
    let angle = 90.0_f64.to_radians();

    // TRƯỚC: circle::properties::arc_length(..) — phải biết cấu trúc bên trong
    // circle::properties::arc_length(2.0, angle);
    //     ⛔ error[E0603]: module `properties` is private   (properties đã được ẩn)

    // SAU: gọi như thể arc_length nằm ngay trong circle
    println!(
        "[1] circle::arc_length(3, 90°) = {:.3}",
        circle::arc_length(c.radius, angle)
    );
    // Qua prelude: không cần tiền tố
    println!(
        "[2] arc_length (prelude)     = {:.3}",
        arc_length(c.radius, angle)
    );
    // Re-export kèm đổi tên: sector_area → sector
    println!(
        "[3] sector (đổi tên)         = {:.3}",
        sector(c.radius, angle)
    );
    println!("[4] area                     = {:.3}", c.area());
}

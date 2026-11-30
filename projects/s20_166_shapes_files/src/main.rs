//! Section 20 - Bài 166: Organizing modules into separate files
//! Chạy: cargo run -q -p s20_166_shapes_files
//!
//! Cây module:                     File:
//!   crate (main.rs)                 src/main.rs
//!    ├── circle                     src/circle/mod.rs        (kiểu mod.rs — bài giảng)
//!    │    └── properties (pub)      src/circle/properties.rs
//!    └── square                     src/square.rs            (kiểu mới, Rust 2018+)
//!         └── metrics (pub)         src/square/metrics.rs
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// Khai báo module: compiler tìm circle.rs HOẶC circle/mod.rs cạnh file này
mod circle;
mod square;
// (thiếu 2 dòng trên) circle::Circle
//     ⛔ error[E0433]: cannot find module or crate `circle` in this scope

use std::f64::consts::PI;

fn main() {
    let c = circle::Circle { radius: 3.0 };
    println!("[1] circle area          = {:.3}", c.area());
    // circumference() định nghĩa trong module PRIVATE? — vẫn gọi được vì Circle là pub
    println!("[1] circle circumference = {:.3}", c.circumference());

    // arc_length nhận RADIAN — bài giảng truyền độ, phải đổi: 90° → π/2
    let angle_deg: f64 = 90.0;
    println!(
        "[2] arc_length(r=3, {angle_deg}°) = {:.3}",
        circle::properties::arc_length(3.0, angle_deg.to_radians())
    );
    // (khi circle/mod.rs ghi `mod properties;` không pub)
    //     ⛔ error[E0603]: module `properties` is private
    println!(
        "[2] (truyền nhầm 90 như là radian: {:.3} — sai!)",
        circle::properties::arc_length(3.0, 90.0)
    );
    println!("[2] kiểm tra: π·r/2 = {:.3}", PI * 3.0 / 2.0);

    let s = square::Square { side: 3.0 };
    println!("[3] square area     = {:.3}", s.area());
    println!("[3] square diagonal = {:.3}", square::metrics::diagonal(&s));
}

//! Section 18 - Bài 121: Trait bounds
//! Chạy: cargo run -q -p s18_121_trait_bounds
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::fmt::Display;
use std::ops::{Add, Div, Mul};

struct Rectangle<T> {
    width: T,
    height: T,
}

// impl<T> Rectangle<T> { fn area(&self) -> T { self.width * self.height } }
//     ⛔ error[E0369]: cannot multiply `T` by `T`
// impl<T: Mul<Output = T>> Rectangle<T> { ... }
//     ⛔ error[E0507]: cannot move out of `self.width` which is behind a shared reference
impl<T> Rectangle<T>
where
    T: Mul<Output = T> + Copy, // T nhân được (kết quả cũng là T) VÀ copy được
{
    fn area(&self) -> T {
        self.width * self.height
    }
}

// Method có bound RIÊNG: chỉ tồn tại khi T: Display
impl<T: Display> Rectangle<T> {
    fn describe(&self) -> String {
        format!("{} x {}", self.width, self.height)
    }
}

/// Cách khác không cần Copy: lấy luôn quyền sở hữu (self)
fn area_consume<T: Mul<Output = T>>(r: Rectangle<T>) -> T {
    r.width * r.height
}

/// impl Trait ở vị trí tham số = đường tắt cho <T: Display>
fn show(x: impl Display) -> String {
    format!("<{x}>")
}

/// Trả về impl Trait: "một kiểu nào đó có Display", người gọi không cần biết cụ thể
fn status_text(ok: bool) -> impl Display {
    if ok { "OK" } else { "FAIL" }
}

/// Embedded: trung bình cho mọi kiểu số
fn average<T>(samples: &[T]) -> T
where
    T: Copy + Add<Output = T> + Div<Output = T> + From<u8>,
{
    let mut sum = T::from(0);
    for &s in samples {
        sum = sum + s; // ⚠️ với u16, tổng có thể TRÀN (debug: panic)
    }
    sum / T::from(samples.len() as u8)
}

fn main() {
    let r_int = Rectangle {
        width: 4,
        height: 5,
    };
    let r_f = Rectangle {
        width: 2.5,
        height: 4.0,
    };
    println!("[1] area i32 = {}, area f64 = {}", r_int.area(), r_f.area());
    println!("[1] describe = {}", r_int.describe());

    let r_s = Rectangle {
        width: String::from("a"),
        height: String::from("b"),
    };
    // r_s.area();
    //     ⛔ error[E0599]: the method `area` exists for struct `Rectangle<String>`, but its trait bounds were not satisfied
    println!(
        "[2] Rectangle<String> vẫn tạo được, có describe = {}",
        r_s.describe()
    );

    println!(
        "[3] area_consume = {}",
        area_consume(Rectangle {
            width: 3,
            height: 7
        })
    );
    println!(
        "[4] show(42) = {}, show(\"hi\") = {}, status = {}",
        show(42),
        show("hi"),
        status_text(true)
    );

    let adc: [u16; 4] = [500, 510, 490, 520];
    let temps: [f32; 3] = [24.5, 25.0, 25.5];
    println!(
        "[5] average u16 = {}, average f32 = {}",
        average(&adc),
        average(&temps)
    );
}

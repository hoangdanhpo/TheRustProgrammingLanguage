//! Section 21 - Bài 174: Storing heterogeneous data in a Vector using Box<dyn Trait>
//! Chạy: cargo run -q -p s21_174_hetero_vec
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::f64::consts::PI;

trait Shape {
    fn draw(&self);
    fn area(&self) -> f64; // (bổ sung)
}

struct Circle {
    radius: f64,
}

struct Square {
    side: f64,
}

impl Shape for Circle {
    fn draw(&self) {
        println!("    Drawing a circle with radius {}", self.radius);
    }
    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }
}

impl Shape for Square {
    fn draw(&self) {
        println!("    Drawing a square with side {}", self.side);
    }
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

// ── (bổ sung) Phương án enum: tập kiểu ĐÓNG, không heap, không vtable ──
enum ShapeEnum {
    Circle(Circle),
    Square(Square),
}

impl ShapeEnum {
    fn area(&self) -> f64 {
        match self {
            ShapeEnum::Circle(c) => c.area(),
            ShapeEnum::Square(s) => s.area(),
        }
    }
}

/// (bổ sung) Trả về danh sách hình tạo trong hàm → phải là Box (owned)
fn default_shapes() -> Vec<Box<dyn Shape>> {
    vec![
        Box::new(Circle { radius: 0.5 }),
        Box::new(Square { side: 1.0 }),
    ]
}
// fn default_shapes() -> Vec<&'static dyn Shape> { let c = Circle{radius: 0.5}; vec![&c] }
//     ⛔ error[E0515]: cannot return value referencing local variable `c`

fn main() {
    // ── 1. Vec<dyn Shape>: KHÔNG được ───────────────────────────────────
    // let shapes: Vec<dyn Shape> = vec![Circle { radius: 1.0 }, Square { side: 2.0 }];
    //     ⛔ error[E0277]: the size for values of type `dyn Shape` cannot be known at compilation time
    //     ⛔ error[E0308]: mismatched types: expected `Circle`, found `Square`

    // ── 2. Cách 1: Vec<&dyn Shape> ──────────────────────────────────────
    println!("[2] Vec<&dyn Shape>:");
    let shapes: Vec<&dyn Shape> = vec![&Circle { radius: 1.0 }, &Square { side: 2.0 }];
    for shape in shapes.iter() {
        shape.draw();
    }
    // Giá trị chỉ biết lúc chạy → temporary không được "promote" → cần biến riêng
    let r = 3.0;
    // let bad: Vec<&dyn Shape> = vec![&Circle { radius: r }];  (rồi dùng bad)
    //     ⛔ error[E0716]: temporary value dropped while borrowed
    let c = Circle { radius: r };
    let sq = Square { side: r };
    let shapes_rt: Vec<&dyn Shape> = vec![&c, &sq];
    for shape in &shapes_rt {
        shape.draw();
    }

    // ── 3. Cách 2: Vec<Box<dyn Shape>> (sở hữu, sống độc lập) ──────────
    println!("[3] Vec<Box<dyn Shape>>:");
    let mut boxed: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 1.0 }),
        Box::new(Square { side: 2.0 }),
    ];
    boxed.push(Box::new(Circle { radius: 2.0 })); // thêm lúc chạy
    boxed.extend(default_shapes());
    for shape in &boxed {
        shape.draw();
    }
    let total: f64 = boxed.iter().map(|s| s.area()).sum();
    println!("[3] {} hình, tổng diện tích = {total:.2}", boxed.len());

    // ── 4. (bổ sung) Bộ nhớ ─────────────────────────────────────────────
    println!(
        "[4] mỗi phần tử Box<dyn Shape> = {} B, Circle = {} B, Square = {} B",
        size_of::<Box<dyn Shape>>(),
        size_of::<Circle>(),
        size_of::<Square>()
    );
    for (i, s) in boxed.iter().take(3).enumerate() {
        let data = &raw const **s as *const ();
        println!("[4] boxed[{i}] → dữ liệu heap ở {data:p}");
    }

    // ── 5. (bổ sung) Phương án enum ─────────────────────────────────────
    let shapes_enum = [
        ShapeEnum::Circle(Circle { radius: 1.0 }),
        ShapeEnum::Square(Square { side: 2.0 }),
    ];
    let total_enum: f64 = shapes_enum.iter().map(ShapeEnum::area).sum();
    println!(
        "[5] enum: size_of::<ShapeEnum>() = {} B, tổng diện tích = {total_enum:.2} (không heap)",
        size_of::<ShapeEnum>()
    );
}

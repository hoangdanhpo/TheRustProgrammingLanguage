//! Section 18 - Bài 123: Boxing the DST
//! Chạy: cargo run -q -p s18_123_box_dyn
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

trait Shape {
    fn area(&self) -> f64;
}

struct Circle {
    radius: f64,
}

struct Rectangle {
    width: f64,
    height: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

impl Drop for Circle {
    fn drop(&mut self) {
        println!("    🧹 drop Circle(r = {})", self.radius);
    }
}

impl Drop for Rectangle {
    fn drop(&mut self) {
        println!("    🧹 drop Rectangle({} x {})", self.width, self.height);
    }
}

/// Bài giảng: nhận Box theo giá trị → LẤY quyền sở hữu, drop khi hàm kết thúc
fn print_area(shape: Box<dyn Shape>) {
    println!("    area = {:.2}", shape.area()); // tự deref; (*shape).area() cũng được
}

/// Bổ sung: chỉ mượn → Vec không bị tiêu thụ
fn print_area_ref(shape: &dyn Shape) {
    println!("    area = {:.2}", shape.area());
}

// Bổ sung: enum dispatch — không cần heap (hợp với MCU)
enum AnyShape {
    Circle(Circle),
    Rect(Rectangle),
}

impl AnyShape {
    fn area(&self) -> f64 {
        match self {
            AnyShape::Circle(c) => c.area(),
            AnyShape::Rect(r) => r.area(),
        }
    }
}

fn main() {
    // ── 1. Vec<&dyn Shape> chỉ MƯỢN ─────────────────────────────────
    let circle = Circle { radius: 1.0 };
    let rectangle = Rectangle {
        width: 2.0,
        height: 3.0,
    };
    let borrowed: Vec<&dyn Shape> = vec![&circle, &rectangle];
    println!("[1] Vec<&dyn Shape> (mượn):");
    for s in &borrowed {
        print_area_ref(*s);
    }
    println!("[1] circle.radius vẫn dùng được: {}", circle.radius);

    // ── 2. Box<T>: đặt giá trị lên heap ─────────────────────────────
    let a = Box::new(10);
    println!(
        "[2] Box::new(10) = {a}, heap @ {:p} · size_of::<Box<i32>>() = {}",
        &*a,
        size_of::<Box<i32>>()
    );
    println!(
        "[2] size_of: Box<dyn Shape> = {}, Box<[u8]> = {} (fat pointer)",
        size_of::<Box<dyn Shape>>(),
        size_of::<Box<[u8]>>()
    );

    // ── 3. Vec<Box<dyn Shape>>: SỞ HỮU các trait object ────────────
    let c2 = Circle { radius: 3.0 };
    let r2 = Rectangle {
        width: 4.0,
        height: 5.0,
    };
    let vec_of_shapes: Vec<Box<dyn Shape>> = vec![Box::new(c2), Box::new(r2)];
    // println!("{}", c2.radius);
    //     ⛔ error[E0382]: borrow of moved value: `c2`
    println!("[3] duyệt bằng tham chiếu (Vec còn nguyên):");
    for shape in &vec_of_shapes {
        print_area_ref(shape.as_ref()); // hoặc &**shape
    }
    println!("[3] duyệt theo giá trị như bài giảng (Vec bị tiêu thụ, mỗi Box drop sau khi in):");
    for shape in vec_of_shapes {
        print_area(shape);
    }

    // ── 4. Enum dispatch: không heap, không vtable ──────────────────
    let shapes = [
        AnyShape::Circle(Circle { radius: 0.5 }),
        AnyShape::Rect(Rectangle {
            width: 1.0,
            height: 1.0,
        }),
    ];
    println!(
        "[4] enum dispatch: {:.2}, {:.2} · size_of::<AnyShape>() = {}",
        shapes[0].area(),
        shapes[1].area(),
        size_of::<AnyShape>()
    );
    println!("[5] hết main → drop các biến còn lại:");
}

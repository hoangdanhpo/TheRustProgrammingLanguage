//! Section 18 - Bài 122: Trait objects and Virtual table
//! Chạy: cargo run -q -p s18_122_trait_objects_vtable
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

fn print_area(shape: &dyn Shape) {
    println!("    area = {:.2}", shape.area()); // dynamic dispatch qua vtable
}

// Bổ sung: trait KHÔNG dyn-compatible
// trait Cloner { fn dup(&self) -> Self; }
// fn f(x: &dyn Cloner) {}
//     ⛔ error[E0038]: the trait `Cloner` is not dyn compatible

/// Logger nhận BẤT KỲ đích ghi nào: String, UART, RTT...
fn log_line(out: &mut dyn std::fmt::Write, msg: &str) {
    let _ = writeln!(out, "[LOG] {msg}");
}

fn main() {
    let circle = Circle { radius: 3.0 };
    let rectangle = Rectangle {
        width: 4.0,
        height: 5.0,
    };

    // let v = vec![circle, rectangle];       ⛔ error[E0308]: mismatched types
    // let v = vec![&circle, &rectangle];     ⛔ error[E0308]: mismatched types
    // let v: Vec<dyn Shape> = Vec::new();
    //     ⛔ error[E0277]: the size for values of type `dyn Shape` cannot be known at compilation time

    let vec_of_shapes: Vec<&dyn Shape> = vec![&circle, &rectangle]; // &Circle → &dyn Shape
    println!("[1] Vec<&dyn Shape>:");
    for shape in &vec_of_shapes {
        print_area(*shape);
    }

    println!(
        "[2] size_of: Circle = {}, Rectangle = {}, &Circle = {}, &dyn Shape = {}",
        size_of::<Circle>(),
        size_of::<Rectangle>(),
        size_of::<&Circle>(),
        size_of::<&dyn Shape>()
    );
    println!(
        "[2] size_of_val qua &dyn (đọc từ vtable): circle = {}, rectangle = {}",
        size_of_val(vec_of_shapes[0]),
        size_of_val(vec_of_shapes[1])
    );
    println!(
        "[2] data ptr: circle @ {:p}, rectangle @ {:p} (trỏ vào biến trên stack)",
        vec_of_shapes[0] as *const dyn Shape as *const u8,
        vec_of_shapes[1] as *const dyn Shape as *const u8
    );

    let mut buf = String::new();
    log_line(&mut buf, "boot ok");
    log_line(&mut buf, "sensor ready");
    print!("[3] &mut dyn Write → String:\n{buf}");
}

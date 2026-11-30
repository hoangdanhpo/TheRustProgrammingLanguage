//! Section 18 - Bài 124: Memory layout of Box<dyn Trait>
//! Chạy: cargo run -q -p s18_124_box_dyn_layout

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

fn data_ptr(b: &dyn Shape) -> *const u8 {
    b as *const dyn Shape as *const u8 // bỏ phần vtable, chỉ giữ địa chỉ dữ liệu
}

fn main() {
    let boxed_circle = Box::new(Circle { radius: 3.0 }) as Box<dyn Shape>; // ép kiểu tường minh
    let boxed_rect: Box<dyn Shape> = Box::new(Rectangle {
        width: 4.0,
        height: 5.0,
    });

    // ── 1. Kích thước: Box<dyn> là fat pointer, dữ liệu KHÔNG chứa vptr ─
    println!(
        "[1] size_of: Circle = {}, Rectangle = {} (không có vptr ẩn bên trong)",
        size_of::<Circle>(),
        size_of::<Rectangle>()
    );
    println!(
        "[1] size_of::<Box<Circle>>() = {}, size_of::<Box<dyn Shape>>() = {} (data ptr + vtable ptr)",
        size_of::<Box<Circle>>(),
        size_of::<Box<dyn Shape>>()
    );
    println!(
        "[1] size_of_val(&*boxed_circle) = {}, size_of_val(&*boxed_rect) = {} (đọc từ vtable)",
        size_of_val(&*boxed_circle),
        size_of_val(&*boxed_rect)
    );

    // ── 2. Vec<Box<dyn Shape>>: buffer chứa các fat pointer 16 byte ───
    let vec_of_shapes: Vec<Box<dyn Shape>> = vec![boxed_circle, boxed_rect];
    println!(
        "[2] Vec buffer @ {:p}, len {} × {} byte = {} byte",
        vec_of_shapes.as_ptr(),
        vec_of_shapes.len(),
        size_of::<Box<dyn Shape>>(),
        vec_of_shapes.len() * size_of::<Box<dyn Shape>>()
    );
    for (i, s) in vec_of_shapes.iter().enumerate() {
        println!(
            "[2]   phần tử {i} @ {:p} → dữ liệu heap riêng @ {:p} ({} byte), area = {:.2}",
            s,
            data_ptr(s.as_ref()),
            size_of_val(s.as_ref()),
            s.area()
        );
    }

    // ── 3. Cùng kiểu → dùng chung một vtable (so phần metadata) ─────
    let c1: Box<dyn Shape> = Box::new(Circle { radius: 1.0 });
    let c2: Box<dyn Shape> = Box::new(Circle { radius: 2.0 });
    let r1: Box<dyn Shape> = Box::new(Rectangle {
        width: 1.0,
        height: 1.0,
    });
    println!(
        "[3] 2 Circle khác dữ liệu? {} · cùng kích thước theo vtable? {} · Circle vs Rectangle kích thước: {} vs {}",
        data_ptr(c1.as_ref()) != data_ptr(c2.as_ref()),
        size_of_val(c1.as_ref()) == size_of_val(c2.as_ref()),
        size_of_val(c1.as_ref()),
        size_of_val(r1.as_ref())
    );
}

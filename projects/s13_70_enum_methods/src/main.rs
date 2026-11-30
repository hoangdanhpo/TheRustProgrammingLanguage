//! Section 13 - Bài 70: Methods and associated functions of an Enum
//! Chạy: cargo run -q -p s13_70_enum_methods
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::f32::consts::PI;

#[derive(Debug)]
struct Rectangle {
    x: f32,
    y: f32,
    h: f32,
    w: f32,
}

impl Rectangle {
    /// Associated function của struct (constructor)
    fn new(x: f32, y: f32, h: f32, w: f32) -> Self {
        Self { x, y, h, w }
    }
}

#[derive(Debug)]
enum Shape {
    Circle { x: f32, y: f32, radius: f32 },
    Rectangle(Rectangle),
    Square(f32, f32, f32), // (x, y, side)
}

impl Shape {
    // ── Associated functions (không có self) → gọi bằng Shape::tên(...) ─
    fn new_circle(x: f32, y: f32, radius: f32) -> Shape {
        Shape::Circle { x, y, radius } // field init shorthand: x thay cho x: x
    }
    // fn new_circle(...) -> Shape::Circle { ... }
    //     ⛔ error[E0573]: expected type, found variant `Shape::Circle`
    //        help: try using the variant's enum   (variant KHÔNG phải là kiểu)

    fn new_rectangle(x: f32, y: f32, h: f32, w: f32) -> Self {
        Self::Rectangle(Rectangle::new(x, y, h, w)) // Self = Shape
    }

    fn new_square(x: f32, y: f32, side: f32) -> Self {
        Self::Square(x, y, side)
    }

    // ── Methods (có self) → gọi bằng instance.tên(...) ──────────────
    /// &self = self: &Self → chỉ ĐỌC
    fn area(&self) -> f32 {
        match self {
            // self là &Shape → r là &f32; f32 * &f32 vẫn được (Mul<&f32> for f32)
            Shape::Circle { radius: r, .. } => PI * r * r,
            Shape::Rectangle(rec) => rec.h * rec.w, // rec: &Rectangle, tự deref khi .h
            Shape::Square(_, _, s) => s * s,
        }
    }

    /// Vị trí (x, y) của hình
    fn position(&self) -> (f32, f32) {
        match self {
            Self::Circle { x, y, .. } | Self::Square(x, y, _) => (*x, *y),
            Self::Rectangle(rec) => (rec.x, rec.y),
        }
    }

    /// &mut self → được SỬA dữ liệu bên trong variant
    fn translate(&mut self, dx: f32, dy: f32) {
        match self {
            Self::Circle { x, y, .. } | Self::Square(x, y, _) => {
                *x += dx; // x: &mut f32 → phải * để ghi
                *y += dy;
            }
            Self::Rectangle(rec) => {
                rec.x += dx;
                rec.y += dy;
            }
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Self::Circle { .. } => "Circle",
            Self::Rectangle(_) => "Rectangle",
            Self::Square(..) => "Square",
        }
    }
}

// ── Embedded: state machine + parser ────────────────────────────────
#[derive(Debug, Clone, Copy, PartialEq)]
enum LedState {
    Off,
    On,
    Blinking { period_ms: u32 },
}

#[derive(Debug, Clone, Copy)]
enum Event {
    ButtonShort,
    ButtonLong,
}

impl LedState {
    /// Nhận self THEO GIÁ TRỊ (LedState là Copy) → trả về trạng thái mới
    fn next(self, event: Event) -> LedState {
        match (self, event) {
            (LedState::Off, Event::ButtonShort) => LedState::On,
            (LedState::On, Event::ButtonShort) => LedState::Off,
            (_, Event::ButtonLong) => LedState::Blinking { period_ms: 500 },
            (LedState::Blinking { .. }, Event::ButtonShort) => LedState::Off,
        }
    }
}

#[derive(Debug)]
enum Command {
    Reset,
    Status,
    SetLevel(u8),
}

impl Command {
    /// Associated function: byte nhận từ UART → Some(lệnh) / None (byte lạ)
    fn from_byte(b: u8) -> Option<Command> {
        match b {
            b'R' => Some(Command::Reset),
            b'?' => Some(Command::Status),
            b'0'..=b'9' => Some(Command::SetLevel(b - b'0')),
            _ => None,
        }
    }
}

fn main() {
    // ── 1. Associated function + method ────────────────────────────
    let new_shape = Shape::new_circle(0.0, 2.0, 4.5);
    println!("[1] {new_shape:?}");
    println!("[1] area = {}", new_shape.area());

    // ── 2. Các constructor khác + method dùng chung ────────────────
    let mut shapes = [
        Shape::new_circle(0.0, 2.0, 4.5),
        Shape::new_rectangle(1.0, 1.0, 2.0, 3.0),
        Shape::new_square(5.0, 5.0, 4.0),
    ];
    for s in &shapes {
        println!(
            "[2] {:<9} area = {:>7.3}, position = {:?}",
            s.name(),
            s.area(),
            s.position()
        );
    }

    // ── 3. &mut self: dời mọi hình đi (10, -1) ─────────────────────
    for s in &mut shapes {
        s.translate(10.0, -1.0);
    }
    for s in &shapes {
        println!("[3] {:<9} new position = {:?}", s.name(), s.position());
    }

    // ── 4. Embedded: state machine ─────────────────────────────────
    let mut led = LedState::Off;
    for ev in [
        Event::ButtonShort,
        Event::ButtonShort,
        Event::ButtonLong,
        Event::ButtonShort,
    ] {
        let new = led.next(ev);
        println!("[4] {led:?} --{ev:?}--> {new:?}");
        led = new;
    }

    // ── 5. Embedded: parser lệnh ───────────────────────────────────
    for b in *b"R7?x" {
        // byte string (Bài 14) → [u8; 4]
        let action = match Command::from_byte(b) {
            Some(Command::Reset) => "reset MCU".to_string(),
            Some(Command::Status) => "send status".to_string(),
            Some(Command::SetLevel(level)) => format!("set level = {level}"),
            None => "unknown byte → ignore".to_string(),
        };
        println!("[5] {:?} → {action}", b as char);
    }
}

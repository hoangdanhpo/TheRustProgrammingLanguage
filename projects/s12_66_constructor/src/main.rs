//! Section 12 - Bài 66: Associated function as Constructor of a Struct
//! Chạy: cargo run -q -p s12_66_constructor
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// Field của Point chỉ được đọc qua {:?} → rustc báo "never read" (bỏ qua derive(Debug)).
#![allow(dead_code)]

#[derive(Debug)]
struct Point {
    x: f32,
    y: f32,
}

impl Point {
    /// Associated function: KHÔNG có self → gọi bằng `Point::from_tuple(..)`
    fn from_tuple(t: &(f32, f32)) -> Point {
        Point { x: t.0, y: t.1 }
    }
}

#[derive(Debug, Default)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    /// Constructor theo quy ước: tên `new`, trả về `Self` (= Rectangle)
    fn new(width: u32, height: u32) -> Self {
        Self { width, height } // field init shorthand
    }

    /// Constructor thứ hai: tên KHÁC (không có overloading)
    fn new_with_default() -> Self {
        Self::default() // cần #[derive(Default)]
    }
    // fn new() -> Self { ... }
    //     ⛔ error[E0592]: duplicate definitions with name `new`

    /// Constructor có kiểm tra: từ chối cạnh bằng 0 (xem trước Option)
    fn try_new(width: u32, height: u32) -> Option<Self> {
        if width == 0 || height == 0 {
            None
        } else {
            Some(Self { width, height })
        }
    }

    /// Method: có &self → gọi bằng `rect.area()`
    fn area(&self) -> f32 {
        // self.width * self.height
        //     ⛔ error[E0308]: mismatched types — expected `f32`, found `u32`
        self.width as f32 * self.height as f32 // ép TỪNG cạnh trước → không tràn u32
    }
}

// ── Embedded: driver có constructor ──────────────────────────────────
#[derive(Debug)]
struct Uart {
    instance: u8,
    baud: u32,
}

impl Uart {
    /// `const fn`: gọi được lúc compile → dùng cho biến `static`
    const fn new(instance: u8, baud: u32) -> Self {
        Self { instance, baud }
    }
}

static DEBUG_UART: Uart = Uart::new(1, 115_200); // khởi tạo lúc compile

fn main() {
    // ── 1. Associated function vs method ─────────────────────────────
    let tup = (3.0, 4.0);
    let p = Point::from_tuple(&tup); // :: trên KIỂU
    println!("[1] Point::from_tuple(&{tup:?}) = {p:?}");
    let s = String::from("hi"); // String::from / String::new cũng là associated fn
    println!("[1] String::from(\"hi\").len() = {}", s.len()); // . trên INSTANCE

    // ── 2. Khởi tạo trực tiếp vs constructor ─────────────────────────
    let r1 = Rectangle {
        width: 10,
        height: 20,
    };
    let r2 = Rectangle::new(10, 20);
    let r3 = Rectangle::new_with_default();
    println!("[2] trực tiếp = {r1:?}");
    println!("[2] new(10, 20) = {r2:?}, area = {}", r2.area());
    println!("[2] new_with_default() = {r3:?}");

    // ── 3. Constructor kiểm tra đầu vào ──────────────────────────────
    println!("[3] try_new(4, 5) = {:?}", Rectangle::try_new(4, 5));
    println!("[3] try_new(0, 5) = {:?}", Rectangle::try_new(0, 5));

    // ── 4. Ép kiểu: ép từng cạnh TRƯỚC khi nhân ──────────────────────
    let big = Rectangle::new(70_000, 70_000);
    println!(
        "[4] area() = {} · (w*h) dạng u32: checked_mul = {:?} (tràn!)",
        big.area(),
        big.width.checked_mul(big.height)
    );

    // ── 5. Embedded: static driver tạo bằng const fn ──────────────────
    let gps = Uart::new(2, 9_600);
    println!("[5] static DEBUG_UART = {DEBUG_UART:?}");
    println!("[5] gps = UART{} @ {} baud", gps.instance, gps.baud);
}

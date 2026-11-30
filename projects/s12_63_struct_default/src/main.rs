//! Section 12 - Bài 63: Struct and Default trait
//! Chạy: cargo run -q -p s12_63_struct_default
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// Field chỉ được đọc qua {:?} → rustc vẫn báo "never read" (derive(Debug) bị bỏ qua
// khi phân tích code chết). Tắt cho file demo này.
#![allow(dead_code)]

// ── 1. derive(Default): mọi field nhận giá trị mặc định của kiểu ─────
#[derive(Debug, Default)]
struct Person {
    name: String,    // ""
    age: u8,         // 0
    is_active: bool, // false
    height: f32,     // 0.0
    initial: char,   // '\0'
}
// struct Engine { hp: u32 }                   // KHÔNG có Default
// #[derive(Default)] struct Car { engine: Engine, speed: u32 }
//     ⛔ error[E0277]: the trait bound `Engine: Default` is not satisfied

// ── 2. Struct update syntax ──────────────────────────────────────────
#[derive(Debug)]
struct Process {
    name: String,
    pid: u32,
    group: u32,
}

// ── 3. Tự viết Default (xem trước impl) ─────────────────────────────
#[derive(Debug, Clone, Copy, PartialEq)]
enum Parity {
    None,
    Even,
}

#[derive(Debug)]
struct UartConfig {
    baud: u32,
    data_bits: u8,
    parity: Parity,
    stop_bits: u8,
}

impl Default for UartConfig {
    fn default() -> Self {
        // giá trị mặc định do MÌNH chọn, không phải 0
        UartConfig {
            baud: 115_200,
            data_bits: 8,
            parity: Parity::None,
            stop_bits: 1,
        }
    }
}

fn main() {
    // ── 1. Person::default() ─────────────────────────────────────────
    let user = Person::default();
    println!("[1] {user:?}");

    // Giá trị thật cho vài field, còn lại mặc định
    let p1 = Person {
        name: String::from("Rahul"),
        age: 35,
        ..Default::default() // KHÔNG có dấu phẩy sau dòng này
    };
    // ..Default::default(),
    //     ⛔ error: cannot use a comma after the base struct
    println!("[1] {p1:?}");
    let _: Person = Default::default(); // cách viết khác: kiểu lấy từ chú thích

    // ── 2. Struct update syntax: ..instance_khác ─────────────────────
    let process1 = Process {
        name: String::from("p1"),
        pid: 1,
        group: 1,
    };
    // name ghi rõ → chỉ COPY pid, group (u32) từ process1 → process1 còn nguyên
    let process2 = Process {
        name: String::from("p2"),
        ..process1
    };
    println!("[2] process1 = {process1:?}");
    println!("[2] process2 = {process2:?}");

    // Chỉ những field CHƯA ghi mới lấy từ base: ở đây là name → name bị MOVE
    let process3 = Process {
        pid: 30,
        group: 3,
        ..process2
    };
    println!("[2] process3 = {process3:?}");
    println!(
        "[2] process2.pid vẫn dùng được = {} (field Copy)",
        process2.pid
    );
    // println!("{:?}", process2);
    //     ⛔ error[E0382]: borrow of partially moved value: `process2`
    //        (process2.name đã bị move sang process3)

    // ── 3. Embedded: cấu hình UART với default tự chọn ───────────────
    let console = UartConfig::default();
    let gps = UartConfig {
        baud: 9_600, // chỉ đổi baud, phần còn lại giữ mặc định
        ..Default::default()
    };
    let modbus = UartConfig {
        parity: Parity::Even,
        ..UartConfig::default()
    };
    println!("[3] console = {console:?}");
    println!("[3] gps     = {gps:?}");
    println!("[3] modbus  = {modbus:?}");
}

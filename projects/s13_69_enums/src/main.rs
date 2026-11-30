//! Section 13 - Bài 69: Defining an Enum in Rust
//! Chạy: cargo run -q -p s13_69_enums
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::mem::size_of;

// ── 1. Enum đơn giản: chỉ có tên các variant ────────────────────────
#[derive(Debug, PartialEq, Clone, Copy)]
enum GameState {
    Restart,
    End,
    Pause,
}

// ── 2. Enum có dữ liệu đi kèm (associated data) ─────────────────────
#[derive(Debug, PartialEq)] // PartialEq để dùng được ==
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug, PartialEq)]
#[allow(dead_code)] // MovingDown chưa được tạo ở đâu → warning "never constructed"
enum CarStatus {
    MovingUp { speed: u32, x: i32, y: i32 }, // dữ liệu có tên (anonymous struct)
    MovingDown(u32, i32, i32),               // dữ liệu kiểu tuple
    NotMoving(Point),                        // dữ liệu là một struct
    NotWorking,                              // không có dữ liệu
}

// ── 3. Embedded: state machine ──────────────────────────────────────
#[derive(Debug)]
enum AdcState {
    Idle,
    Sampling { channel: u8 },
    Error(u8), // mã lỗi
}

// ── 4. Embedded: C-like enum với giá trị cố định (repr) ─────────────
#[repr(u8)] // mỗi variant chiếm đúng 1 byte, giá trị do ta chọn
#[derive(Debug, Clone, Copy)]
#[allow(clippy::upper_case_acronyms)] // tên thanh ghi theo datasheet
enum Register {
    CTRL = 0x20,
    STATUS = 0x27,
    DATA = 0x28,
}

fn main() {
    // ── 1. Tạo instance: TênEnum::TênVariant ───────────────────────
    let state = GameState::Pause;
    println!("[1] state = {state:?}");
    println!(
        "[1] GameState as u8: Restart = {}, End = {}, Pause = {}",
        GameState::Restart as u8,
        GameState::End as u8,
        GameState::Pause as u8
    );
    // let g: GameState = 1;
    //     ⛔ error[E0308]: mismatched types — không gán số nguyên vào enum được (khác C)

    // ── 2. Enum có dữ liệu ─────────────────────────────────────────
    let mut current_car_status = CarStatus::NotMoving(Point { x: 0, y: 0 });
    println!("[2] {current_car_status:?}");
    current_car_status = CarStatus::MovingUp {
        speed: 100,
        x: -67,
        y: 78,
    };
    println!("[2] {current_car_status:?}");
    // CarStatus::MovingUp(100)
    //     ⛔ error[E0533]: expected value, found struct variant `CarStatus::MovingUp`
    //        (variant dữ liệu có tên → phải dùng { speed: .., x: .., y: .. })

    // ── 3. So sánh bằng == (cần #[derive(PartialEq)] cho enum VÀ Point) ─
    // Thiếu derive trên enum:
    //     ⛔ error[E0369]: binary operation `==` cannot be applied to type `CarStatus`
    // Có derive trên enum nhưng thiếu trên Point:
    //     ⛔ error[E0369]: binary operation `==` cannot be applied to type `&Point`
    if current_car_status == CarStatus::NotWorking {
        println!("[3] Car is not working");
    } else {
        println!("[3] current_car_status != NotWorking");
    }
    // if current_car_status == CarStatus::MovingUp { .. } { }
    //     ⛔ error[E0533]: expected value, found struct variant `CarStatus::MovingUp`
    //        → `==` cần một GIÁ TRỊ đầy đủ, không phải "mẫu"; dùng match / if let / matches!
    println!(
        "[3] matches!(.., CarStatus::MovingUp {{ .. }}) = {}",
        matches!(current_car_status, CarStatus::MovingUp { .. })
    );

    // ── 4. match: lấy dữ liệu ra khỏi variant ──────────────────────
    for status in [
        CarStatus::MovingUp {
            speed: 100,
            x: -67,
            y: 78,
        },
        CarStatus::NotMoving(Point { x: 5, y: 9 }),
        CarStatus::NotWorking,
    ] {
        match status {
            CarStatus::MovingUp { speed, .. } => {
                // `..` = bỏ qua các field còn lại (x, y)
                println!("[4] Car is moving up with speed {speed}");
            }
            CarStatus::NotMoving(Point { x, .. }) => {
                println!("[4] Car is not moving and x is {x}");
            }
            _ => println!("[4] Car is not moving up"),
        }
    }

    // ── 5. Embedded: state machine với dữ liệu trong trạng thái ────
    let mut adc = AdcState::Idle;
    for step in 0..4 {
        adc = match adc {
            AdcState::Idle => AdcState::Sampling { channel: 0 },
            AdcState::Sampling { channel } if channel < 2 => AdcState::Sampling {
                channel: channel + 1,
            },
            AdcState::Sampling { .. } => AdcState::Error(0xE1),
            AdcState::Error(code) => {
                println!("[5] lỗi {code:#X} → reset về Idle");
                AdcState::Idle
            }
        };
        println!("[5] step {step}: {adc:?}");
    }
    // Thiếu arm AdcState::Error(..):
    //     ⛔ error[E0004]: non-exhaustive patterns: `AdcState::Error(_)` not covered

    // ── 6. Embedded: địa chỉ thanh ghi bằng #[repr(u8)] ────────────
    for reg in [Register::CTRL, Register::STATUS, Register::DATA] {
        println!("[6] {reg:?} → address {:#04X}", reg as u8);
    }
    // CarStatus::NotWorking as u8
    //     ⛔ error[E0605]: non-primitive cast: `CarStatus` as `u8`  (enum có dữ liệu không ép được)

    // ── 7. Kích thước trong bộ nhớ ─────────────────────────────────
    println!(
        "[7] size_of: GameState = {}, Register = {}, Point = {}, CarStatus = {}, AdcState = {}",
        size_of::<GameState>(),
        size_of::<Register>(),
        size_of::<Point>(),
        size_of::<CarStatus>(),
        size_of::<AdcState>()
    );
    println!(
        "[7] size_of: Option<u8> = {}, Option<&u32> = {} (= &u32: {})",
        size_of::<Option<u8>>(),
        size_of::<Option<&u32>>(),
        size_of::<&u32>()
    );
}

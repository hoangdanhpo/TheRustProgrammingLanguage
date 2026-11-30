# Section 13: Enums

> Slide: `rust-part-1-...pdf` trang 294–320 (phần "Enums").

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 69 | Defining an Enum in Rust | [Bài 69](#bài-69-defining-an-enum-in-rust) | [s13_69_enums](../projects/s13_69_enums/src/main.rs) |
| 70 | Methods and associated functions of an Enum | [Bài 70](#bài-70-methods-and-associated-functions-of-an-enum) | [s13_70_enum_methods](../projects/s13_70_enum_methods/src/main.rs) |
| 71 | Pattern matching using Enums | [Bài 71](#bài-71-pattern-matching-using-enums) | [s13_71_enum_patterns](../projects/s13_71_enum_patterns/src/main.rs) |
| 72 | Option<T> type | [Bài 72](#bài-72-optiont-type) | [s13_72_option](../projects/s13_72_option/src/main.rs) |
| 73 | Option<T> Usage | [Bài 73](#bài-73-optiont-usage) | [s13_73_option_usage](../projects/s13_73_option_usage/src/main.rs) |
| 88 | Enum Result<T, E> (trên Udemy nằm sau các bài Vector/HashMap) | [Bài 88](#bài-88-enum-resultt-e) | [s13_88_result](../projects/s13_88_result/src/main.rs) |

➡️ [Tổng kết Section 13](#-tổng-kết-section-13-enums)

---

## Bài 69: Defining an Enum in Rust

> Slide: trang 295–303.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Định nghĩa `enum` và tạo instance bằng `TênEnum::TênVariant`
- Gắn **dữ liệu đi kèm** (associated data) cho variant theo 3 kiểu: tuple, có tên, struct
- Biết khi nào `==` dùng được với enum và khi nào phải dùng `match` / `if let` / `matches!`
- Hiểu enum Rust là **tagged union an toàn**: so sánh với `enum` + `union` của C, kích thước trong bộ nhớ, `#[repr(u8)]`

### 1. Enum là gì?
- **Enum** (enumeration): một **kiểu dữ liệu mới**, mà mỗi giá trị của nó là **đúng MỘT** trong số các **variant** (biến thể) đã liệt kê.
- Điểm mạnh của Rust: **mỗi variant có thể mang dữ liệu riêng** → biểu diễn được dữ liệu phức tạp bằng **một kiểu duy nhất**.
- Enum cũng có **method** giống struct (học ở bài sau).

```rust
enum GameState {
    Restart,
    End,
    Pause,
}

enum CarStatus {
    MovingUp(u32, u32, u32),   // variant này có dữ liệu đi kèm
    MovingDown,
    NotMoving,
}
```

**Tạo instance** (slide trang 299): `TênEnum::TênVariant`, kèm dữ liệu nếu variant yêu cầu:
```rust
let state = GameState::Pause;                 // kiểu của state: GameState
let s = CarStatus::MovingUp(100, 5, 7);       // phải đủ 3 giá trị
let s = CarStatus::MovingUp(100);
// ⛔ error[E0061]: this enum variant takes 3 arguments but 1 argument was supplied
```

### 2. Quy tắc đặt tên (slide trang 298)
| Thành phần | Quy ước | Ví dụ |
|---|---|---|
| Tên enum | `UpperCamelCase` (PascalCase) | `CarStatus`, `GameState` |
| Tên variant | `UpperCamelCase` | `MovingUp`, `NotWorking` |
| (so với field của struct) | `snake_case` | `speed`, `max_rpm` |

Đặt sai thì compiler cảnh báo (đã chạy thử):
```
warning: type `car_status` should have an upper camel case name
warning: variant `moving_up` should have an upper camel case name
```

### 3. Dữ liệu đi kèm (associated data): 3 kiểu
```rust
struct Point { x: i32, y: i32 }

enum CarStatus {
    MovingUp { speed: u32, x: i32, y: i32 },   // ① dữ liệu CÓ TÊN (anonymous struct)
    MovingDown(u32, i32, i32),                 // ② dữ liệu kiểu TUPLE
    NotMoving(Point),                          // ③ dữ liệu là một STRUCT có sẵn
    NotWorking,                                // không có dữ liệu
}
```
| Kiểu | Cú pháp | Tạo instance |
|---|---|---|
| ① Có tên | `MovingUp { speed: u32, x: i32, y: i32 }` | `CarStatus::MovingUp { speed: 100, x: -67, y: 78 }` |
| ② Tuple | `MovingDown(u32, i32, i32)` | `CarStatus::MovingDown(100, -67, 78)` |
| ③ Struct | `NotMoving(Point)` | `CarStatus::NotMoving(Point { x: 0, y: 0 })` |

- ① gọi là cú pháp **"anonymous struct"** (slide trang 302): giống khai báo struct nhưng không đặt tên struct. Dùng **ngoặc nhọn `{ }`**.
- Kiểu ① **rõ nghĩa hơn** kiểu ②: `MovingUp(100, -67, 78)` thì phải đoán 100 là gì, còn `{ speed: 100, x: -67, y: 78 }` thì đọc là hiểu.
- Variant có tên mà tạo bằng `( )`:
  ```rust
  CarStatus::MovingUp(100)
  // ⛔ error[E0533]: expected value, found struct variant `CarStatus::MovingUp`
  ```

**Struct vs enum khi tạo instance** (slide trang 300–301):
| | Struct | Enum |
|---|---|---|
| Có gì | **TẤT CẢ** các field cùng lúc | **MỘT** variant tại một thời điểm |
| Khi tạo | Phải điền **mọi** field | Chọn **một** variant + dữ liệu của variant đó |
| Ví dụ | `Point { x: 1.0, y: 2.0 }` | `Shape::Circle { x: 0.0, y: 0.0, radius: 1.0 }` |

```
struct Point  = x  VÀ  y                (AND: có cả hai)
enum Shape    = Circle  HOẶC  Rectangle (OR: chỉ một trong hai)
```

**Đổi variant:** biến `mut` gán được sang variant khác, kể cả khi dữ liệu khác hẳn:
```rust
let mut current_car_status = CarStatus::NotMoving(Point { x: 0, y: 0 });
current_car_status = CarStatus::MovingUp { speed: 100, x: -67, y: 78 };
```

### 4. So sánh enum bằng `==`
```rust
if current_car_status == CarStatus::NotWorking { ... }
```
Các lỗi gặp lần lượt (đã chạy thử):

| Tình huống | Lỗi |
|---|---|
| Enum **chưa** `#[derive(PartialEq)]` | ⛔ `error[E0369]: binary operation '==' cannot be applied to type 'CarStatus'` · `help: consider annotating 'CarStatus' with #[derive(PartialEq)]` |
| Enum có derive nhưng **`Point` thì chưa** | ⛔ `error[E0369]: binary operation '==' cannot be applied to type '&Point'` |
| Derive cho **cả hai** | ✅ compile |

**Vì sao `Point` cũng cần?** So sánh `NotMoving(p1) == NotMoving(p2)` thì phải so sánh `p1 == p2`. Code do `derive` sinh ra cần **mọi dữ liệu bên trong** cũng so sánh được (trait `PartialEq`, Bài 36).

⚠️ **`==` không dùng với "mẫu"** của variant có dữ liệu:
```rust
if current_car_status == CarStatus::MovingUp { .. } { }
// ⛔ error[E0533]: expected value, found struct variant `CarStatus::MovingUp`
```
`==` cần một **giá trị đầy đủ** ở vế phải (vd `CarStatus::MovingUp { speed: 100, x: -67, y: 78 }`), không thể viết "MovingUp với dữ liệu bất kỳ". Muốn hỏi "**có phải variant MovingUp không?**" thì dùng **pattern matching**:
```rust
matches!(current_car_status, CarStatus::MovingUp { .. })   // true / false (Bài 33)
```

| Cần | Dùng |
|---|---|
| So với variant **không có dữ liệu** (`NotWorking`) | `==` (sau khi `derive(PartialEq)`) |
| Hỏi "có phải variant X không?" (bỏ qua dữ liệu) | `matches!(v, Enum::X { .. })` |
| Lấy dữ liệu ra / xử lý từng variant | **`match`** / `if let` ✅ cách chuẩn |

### 5. `match` với enum: lấy dữ liệu ra
```rust
match current_car_status {
    CarStatus::MovingUp { speed, .. } => {
        println!("Car is moving up with speed {speed}");
    }
    CarStatus::NotMoving(Point { x, .. }) => {
        println!("Car is not moving and x is {x}");
    }
    _ => println!("Car is not moving up"),
}
```
- `{ speed, .. }`: lấy field `speed` ra thành biến cùng tên. **`..`** = bỏ qua các field còn lại.
- `NotMoving(Point { x, .. })`: pattern **lồng nhau**: mở enum, rồi mở tiếp struct bên trong.
- Không dùng `..` mà lấy cả `x`, `y` nhưng không dùng tới → ⚠️ `warning: unused variable: 'x'`.

**Exhaustive** (Bài 33) đặc biệt có ích với enum. Slide trang 303: `match` liệt kê **đủ mọi variant** thì **không cần `_`**:
```rust
match current_state {
    ButtonState::Pressed => ...,
    ButtonState::NotPressed => ...,
    ButtonState::Bouncing(ms) => println!("Button is bouncing for {} ms", ms),
}   // đủ 3 variant → không cần catch-all
```

### 6. Các warning hay gặp khi học enum
Khi viết code thử, rất nhiều warning xuất hiện (đã chạy thử):
```
warning: unused variable: `x`
warning: value assigned to `current_car_status` is never read
warning: fields `x` and `y` are never read
warning: field `0` is never read
warning: variants `MovingDown` and `NotWorking` are never constructed
```
Đây là warning **dead code** (code không bao giờ được dùng), không phải lỗi. Khi đang học, có thể tắt:
- Cho một item: `#[allow(dead_code)]` đặt trên `enum` (slide trang 303 cũng làm vậy)
- Cho cả file: `#![allow(dead_code, unused_variables)]` ở **dòng đầu** file (`#!` = áp dụng cho cả module/crate)

Code thật thì **nên để warning hiện** để phát hiện code thừa.

### 7. 🆚 So với C: Rust enum = tagged union an toàn
**C `enum` chỉ là tên đặt cho số nguyên:**
```c
enum GameState { RESTART, END, PAUSE };   // = 0, 1, 2
enum GameState g = 1;                     // ✅ C cho gán số
g = 42;                                   // ✅ C vẫn cho! giá trị không thuộc enum nào
```
```rust
let g: GameState = 1;
// ⛔ error[E0308]: mismatched types
```

**Muốn variant mang dữ liệu, C phải tự làm "tagged union":**
```c
typedef struct {
    enum { MOVING_UP, NOT_MOVING, NOT_WORKING } tag;   // đang là variant nào
    union {
        struct { uint32_t speed; int32_t x, y; } moving_up;
        struct Point not_moving;
    } data;                                            // dữ liệu dùng chung vùng nhớ
} CarStatus;

CarStatus s;
s.tag = NOT_WORKING;
printf("%u", s.data.moving_up.speed);   // ❌ C cho đọc! tag nói NOT_WORKING mà đọc MOVING_UP → rác
```
Rust **chính là tagged union đó**, nhưng **compiler đảm bảo tag và dữ liệu luôn khớp**:
- Chỉ lấy được `speed` khi đã `match` đúng variant `MovingUp`, nên **không thể đọc nhầm** dữ liệu.
- `match` thiếu variant thì **lỗi compile** (C `switch`: chỉ `-Wswitch` cảnh báo cho enum, và mất cảnh báo khi có `default`).

```
Bộ nhớ của CarStatus (16 byte, đã đo bằng size_of):
┌──────────────┬──────────────┬──────────────┬──────────────┐
│ tag (+ pad)  │ speed / Point│      x       │      y       │
│ 4 byte       │ 4 byte       │ 4 byte       │ 4 byte       │
└──────────────┴──────────────┴──────────────┴──────────────┘
  variant nào    ◄────── vùng dữ liệu = variant LỚN NHẤT (MovingUp: 12 byte) ──────►
```

Kích thước thật (output `[7]`):
| Kiểu | `size_of` | Giải thích |
|---|---|---|
| `GameState` (3 variant, không dữ liệu) | 1 | Chỉ có tag |
| `Point` | 8 | 2 × `i32` |
| `CarStatus` | 16 | tag + variant lớn nhất (12 byte) + padding để căn lề 4 byte |
| `AdcState` (`Sampling { channel: u8 }`, `Error(u8)`) | 2 | tag 1 byte + 1 byte dữ liệu |
| `Option<u8>` | 2 | tag + `u8` |
| `Option<&u32>` | **8** | **Bằng `&u32`**: reference không bao giờ null, nên Rust dùng giá trị 0 làm `None`, **không tốn thêm byte** ("niche optimization") |

### 8. C-like enum: `as` và `#[repr(u8)]` (bổ sung)
Enum **không có dữ liệu** ép sang số được bằng `as`. Mặc định giá trị là 0, 1, 2...:
```rust
GameState::End as u8   // 1
```
Enum **có dữ liệu** thì không:
```rust
CarStatus::NotWorking as u8
// ⛔ error[E0605]: non-primitive cast: `CarStatus` as `u8`
```

**`#[repr(u8)]` + giá trị tự chọn**: hợp cho **địa chỉ thanh ghi / mã lệnh** trong embedded:
```rust
#[repr(u8)]                 // bố cục bộ nhớ: đúng 1 byte, giống C
enum Register {
    CTRL = 0x20,
    STATUS = 0x27,
    DATA = 0x28,
}
i2c_write(Register::CTRL as u8, value);   // chỉ truyền được thanh ghi HỢP LỆ
```
🆚 C: `#define REG_CTRL 0x20` hoặc `enum { REG_CTRL = 0x20 }`. Nhưng hàm `i2c_write(uint8_t reg, ...)` nhận **mọi** số, truyền nhầm `0x99` cũng không sao. Với Rust, nếu hàm nhận `reg: Register` thì **chỉ** truyền được các thanh ghi đã khai báo.

> 💡 **Embedded:** enum có dữ liệu là cách tự nhiên để viết **state machine**, khi mỗi trạng thái mang theo thông tin của riêng nó:
> ```rust
> enum AdcState {
>     Idle,
>     Sampling { channel: u8 },   // đang lấy mẫu kênh nào
>     Error(u8),                  // mã lỗi
> }
> ```
> Trong C bạn cần `enum state` + các biến toàn cục `current_channel`, `error_code`, và phải **tự nhớ** biến nào hợp lệ ở trạng thái nào. Ở đây dữ liệu **gắn liền** với trạng thái: không thể đọc `channel` khi đang ở `Error`.

### 9. 💻 Code đầy đủ
📄 [projects/s13_69_enums/src/main.rs](../projects/s13_69_enums/src/main.rs) · chạy: `cargo run -q -p s13_69_enums`

```rust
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
```

**Output:**
```
[1] state = Pause
[1] GameState as u8: Restart = 0, End = 1, Pause = 2
[2] NotMoving(Point { x: 0, y: 0 })
[2] MovingUp { speed: 100, x: -67, y: 78 }
[3] current_car_status != NotWorking
[3] matches!(.., CarStatus::MovingUp { .. }) = true
[4] Car is moving up with speed 100
[4] Car is not moving and x is 5
[4] Car is not moving up
[5] step 0: Sampling { channel: 0 }
[5] step 1: Sampling { channel: 1 }
[5] step 2: Sampling { channel: 2 }
[5] step 3: Error(225)
[6] CTRL → address 0x20
[6] STATUS → address 0x27
[6] DATA → address 0x28
[7] size_of: GameState = 1, Register = 1, Point = 8, CarStatus = 16, AdcState = 2
[7] size_of: Option<u8> = 2, Option<&u32> = 8 (= &u32: 8)
```
> 📝 Ở bước `[5] step 3: Error(225)`, `{:?}` in số ở hệ 10 (`0xE1` = 225).

### 🏋️ Bài tập
**Bài 1** (slide trang 296, nút nhấn bị dội phím): với `enum ButtonState { Pressed, NotPressed, Bouncing(u32) }` (`u32` = số ms đang dội), viết `fn describe(state: &ButtonState) -> String`. Nếu `Bouncing` dưới 20 ms thì "wait", từ 20 ms trở lên thì "check hardware!".

```
Tín hiệu nút nhấn thực tế (slide trang 296):
          ┌─┐┌┐ ┌──────────────────────┐ ┌┐┌─┐
 ─────────┘ └┘└─┘                      └─┘└┘ └──────────
          ◄─────►                        ◄─────►
          Bouncing                       Bouncing
```

**Bài 2 (embedded):** mô hình hóa sự kiện UART bằng enum: nhận được 1 byte, timeout (kèm số ms đã chờ), lỗi (kèm mã lỗi và cờ overrun). Viết hàm xử lý: byte `'\n'` → xử lý lệnh, byte khác → lưu lại, timeout → xóa buffer, lỗi overrun → reset FIFO, lỗi khác → in mã lỗi.

**Lời giải** (cả 2 bài):
```rust
// ===== BT1: ButtonState (slide trang 296)
enum ButtonState {
    Pressed,
    NotPressed,
    Bouncing(u32), // số ms đang dội phím
}

fn describe(state: &ButtonState) -> String {
    match state {
        ButtonState::Pressed => "Button is pressed".to_string(),
        ButtonState::NotPressed => "Button not pressed".to_string(),
        ButtonState::Bouncing(ms) if *ms < 20 => format!("Bouncing for {ms} ms → wait"),
        ButtonState::Bouncing(ms) => format!("Bouncing for {ms} ms → too long, check hardware!"),
    }
}

// ===== BT2: sự kiện UART
#[derive(Debug)]
enum UartEvent {
    ByteReceived(u8),
    Timeout { waited_ms: u32 },
    Error { code: u8, overrun: bool },
}

fn handle(ev: &UartEvent) -> String {
    match ev {
        UartEvent::ByteReceived(b'\n') => "end of line → process command".to_string(),
        UartEvent::ByteReceived(b) => format!("store byte {:?}", *b as char),
        UartEvent::Timeout { waited_ms } => format!("timeout after {waited_ms} ms → flush buffer"),
        UartEvent::Error { overrun: true, .. } => "overrun → reset FIFO".to_string(),
        UartEvent::Error { code, .. } => format!("error code {code:#04X}"),
    }
}

fn main() {
    for s in [
        ButtonState::Pressed,
        ButtonState::NotPressed,
        ButtonState::Bouncing(5),
        ButtonState::Bouncing(50),
    ] {
        println!("[BT1] {}", describe(&s));
    }
    for ev in [
        UartEvent::ByteReceived(b'A'),
        UartEvent::ByteReceived(b'\n'),
        UartEvent::Timeout { waited_ms: 100 },
        UartEvent::Error {
            code: 0x08,
            overrun: true,
        },
        UartEvent::Error {
            code: 0x02,
            overrun: false,
        },
    ] {
        println!("[BT2] {ev:?} → {}", handle(&ev));
    }
}
```
Output thật:
```
[BT1] Button is pressed
[BT1] Button not pressed
[BT1] Bouncing for 5 ms → wait
[BT1] Bouncing for 50 ms → too long, check hardware!
[BT2] ByteReceived(65) → store byte 'A'
[BT2] ByteReceived(10) → end of line → process command
[BT2] Timeout { waited_ms: 100 } → timeout after 100 ms → flush buffer
[BT2] Error { code: 8, overrun: true } → overrun → reset FIFO
[BT2] Error { code: 2, overrun: false } → error code 0x02
```
Điểm cần chú ý:
- Bài 1: `ButtonState::Bouncing(ms) if *ms < 20`: guard trên dữ liệu của variant. `*ms` vì `state` là tham chiếu `&ButtonState`, nên `ms` là `&u32`.
- Bài 2: `UartEvent::ByteReceived(b'\n')` khớp **giá trị cụ thể** bên trong variant, nên phải đứng **trước** `ByteReceived(b)`. `Error { overrun: true, .. }` khớp theo **giá trị của một field**.

### ❓ Quiz
**Câu 1.** Một giá trị kiểu `enum CarStatus` có thể đồng thời là `MovingUp` và `NotWorking` không?
A. Có  B. Không, luôn đúng MỘT variant

**Câu 2.** Tên variant nên đặt theo kiểu nào?
A. `snake_case`  B. `UpperCamelCase`

**Câu 3.** `CarStatus::MovingUp(100)` với `MovingUp { speed: u32 }` thì sao?
A. Tạo được  B. ⛔ `E0533 expected value, found struct variant`

**Câu 4.** `NotMoving(Point)`: enum đã `derive(PartialEq)` nhưng `Point` thì chưa. `==` báo gì?
A. Không lỗi  B. ⛔ `E0369 ... cannot be applied to type '&Point'`

**Câu 5.** Muốn kiểm tra "có phải `MovingUp` không, tốc độ bao nhiêu cũng được" thì dùng gì?
A. `s == CarStatus::MovingUp { .. }`  B. `matches!(s, CarStatus::MovingUp { .. })`

**Câu 6.** `size_of::<Option<&u32>>()` trên máy 64-bit bằng bao nhiêu?
A. 8  B. 16

**Câu 7.** Trong C, `enum Color c = 42;` (42 không thuộc enum) thì sao? Còn trong Rust?
A. C compile được, Rust báo lỗi `E0308`  B. Cả hai đều lỗi

**Câu 8.** `#[repr(u8)] enum Register { CTRL = 0x20 }`: `Register::CTRL as u8` bằng?
A. 0  B. 0x20

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Enum = "HOẶC", struct = "VÀ" |
| 2 | **B** | Enum và variant đều `UpperCamelCase` |
| 3 | **B** | Variant có tên phải tạo bằng `{ speed: 100 }` |
| 4 | **B** | Dữ liệu bên trong cũng phải so sánh được |
| 5 | **B** | `==` cần giá trị đầy đủ, không nhận mẫu |
| 6 | **A** | Niche optimization: dùng null làm `None` |
| 7 | **A** | C enum = số nguyên, Rust enum = kiểu riêng |
| 8 | **B** | Giá trị discriminant tự chọn |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Định nghĩa | `enum Tên { A, B(u32), C { x: i32 } }`: giá trị là **đúng một** variant |
| Tạo instance | `Tên::A`, `Tên::B(5)`, `Tên::C { x: 1 }` · đặt tên `UpperCamelCase` |
| Dữ liệu đi kèm | Tuple `B(u32, i32)` · có tên `C { speed: u32 }` (rõ nghĩa hơn) · struct `D(Point)` |
| `==` | Cần `#[derive(PartialEq)]` cho enum **và** mọi kiểu dữ liệu bên trong · chỉ so với **giá trị đầy đủ** |
| Kiểm tra variant | `matches!(v, Tên::C { .. })` · lấy dữ liệu: `match` / `if let` với `{ speed, .. }` |
| Exhaustive | `match` liệt kê đủ variant thì không cần `_`. Thiếu thì `E0004` |
| So với C | C enum = số nguyên, tagged union phải tự làm và dễ đọc nhầm · Rust enum = **tagged union an toàn** |
| Bộ nhớ | tag + variant lớn nhất + padding · `Option<&T>` = `&T` (niche) |
| Embedded | `#[repr(u8)]` + `= 0x20` cho thanh ghi/mã lệnh · enum có dữ liệu cho **state machine** |

> 🔑 **Ý quan trọng nhất:** enum Rust gộp **"đang ở trạng thái nào"** và **"dữ liệu của trạng thái đó"** vào một kiểu, và compiler bảo đảm không bao giờ đọc nhầm dữ liệu của trạng thái khác. Đó là thứ mà `enum` + `union` của C không làm được.

---

## Bài 70: Methods and associated functions of an Enum

> Slide: trang 304 ("Methods and associate functions of an Enum").

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Viết `impl` cho enum: **associated function** (constructor) và **method** (`&self`, `&mut self`, `self`)
- Dùng `match self` bên trong method để xử lý từng variant
- Hiểu vì sao trong `match self` các biến bind ra là **reference** (`&f32`) mà phép toán vẫn chạy
- Dùng `Self` thay cho tên enum. Áp dụng cho state machine và parser lệnh

### 1. `impl` cho enum: giống hệt struct
```rust
enum Shape {
    Circle { x: f32, y: f32, radius: f32 },
    Rectangle(Rectangle),            // dữ liệu là struct
    Square(f32, f32, f32),           // (x, y, side)
}

impl Shape {
    // associated function: KHÔNG có self → gọi bằng Shape::new_circle(...)
    fn new_circle(x: f32, y: f32, radius: f32) -> Shape {
        Shape::Circle { x, y, radius }    // field init shorthand: x thay cho x: x
    }

    // method: CÓ self → gọi bằng shape.area()
    fn area(&self) -> f32 {
        match self {
            Shape::Circle { radius: r, .. } => PI * r * r,
            Shape::Rectangle(rec) => rec.h * rec.w,
            Shape::Square(_, _, s) => s * s,
        }
    }
}

let new_shape = Shape::new_circle(0.0, 2.0, 4.5);
println!("{}", new_shape.area());     // 63.617252
```

| | Associated function | Method |
|---|---|---|
| Tham số đầu | **Không** có `self` | `self` / `&self` / `&mut self` |
| Gọi | `Shape::new_circle(...)` | `shape.area()` |
| Dùng cho | Constructor (`new_...`), parser (`from_byte`) | Thao tác trên một giá trị cụ thể |
| 🆚 C++ | `static` method | method thường |

### 2. ⚠️ Lỗi của giảng viên: kiểu trả về là variant
```rust
fn new_circle(x: f32, y: f32, radius: f32) -> Shape::Circle { ... }
// ⛔ error[E0573]: expected type, found variant `Shape::Circle`
//    help: try using the variant's enum
```
**Variant không phải là kiểu**: chỉ có `Shape` là kiểu, còn `Shape::Circle` là một **giá trị có thể** của kiểu đó. Kiểu trả về phải là `Shape` (hoặc `Self`).
```
Kiểu:      Shape
Giá trị:   Shape::Circle{..} │ Shape::Rectangle(..) │ Shape::Square(..)
```
🆚 Trong C, `struct Circle` là một kiểu riêng. Rust không có kiểu riêng cho từng variant.

### 3. `match self`: binding là reference
`area(&self)` nhận **`&Shape`** (`&self` là viết tắt của `self: &Self`). Khi `match` trên một reference, các biến lấy ra cũng là **reference**:
```
match self            (self: &Shape)
  Shape::Circle { radius: r, .. }   →   r: &f32     (KHÔNG copy, chỉ mượn)
  Shape::Rectangle(rec)             →   rec: &Rectangle
  Shape::Square(_, _, s)            →   s: &f32
```
**Thế thì `PI * r * r` (f32 × &f32) sao vẫn chạy?** Vì thư viện chuẩn **cài sẵn** `impl Mul<&f32> for f32` (giống Bài 30: `i32 + &i32`). Còn `rec.h`: toán tử `.` **tự deref** reference. Trong lời giải viết `*x`, `*y` khi cần **giá trị** `f32` (vd để tạo tuple trả về).

### 4. `Self`: tên thay thế cho kiểu đang `impl`
Trong `impl Shape`, **`Self` = `Shape`**. Dùng được ở kiểu trả về, khi tạo giá trị, và trong pattern:
```rust
fn new_square(x: f32, y: f32, side: f32) -> Self {
    Self::Square(x, y, side)
}
match self {
    Self::Circle { .. } => "Circle",
    ...
}
```
Lợi ích: đổi tên enum thì không phải sửa mọi chỗ.

### 5. Bài tập giảng viên giao: `new_rectangle`, `new_square` + dùng `x`, `y`
```rust
impl Rectangle {
    fn new(x: f32, y: f32, h: f32, w: f32) -> Self { Self { x, y, h, w } }
}

impl Shape {
    fn new_rectangle(x: f32, y: f32, h: f32, w: f32) -> Self {
        Self::Rectangle(Rectangle::new(x, y, h, w))   // gọi constructor của struct
    }
    fn new_square(x: f32, y: f32, side: f32) -> Self {
        Self::Square(x, y, side)
    }
}
```
Field `x`, `y` chưa được đọc ở đâu thì có warning `fields 'x' and 'y' are never read`. Thêm 2 method dùng tới chúng:
```rust
fn position(&self) -> (f32, f32) {
    match self {
        Self::Circle { x, y, .. } | Self::Square(x, y, _) => (*x, *y),   // `|` gộp 2 variant (Bài 33)
        Self::Rectangle(rec) => (rec.x, rec.y),
    }
}

fn translate(&mut self, dx: f32, dy: f32) {      // &mut self → được SỬA
    match self {
        Self::Circle { x, y, .. } | Self::Square(x, y, _) => {
            *x += dx;                            // x: &mut f32 → * để ghi vào
            *y += dy;
        }
        Self::Rectangle(rec) => {
            rec.x += dx;
            rec.y += dy;
        }
    }
}
```
- Pattern `|` gộp **2 variant khác nhau** được, miễn là các biến cùng tên có **cùng kiểu** (`x`, `y` đều là `&f32` / `&mut f32`).
- Với `&mut self`, binding là **`&mut f32`**: sửa trực tiếp dữ liệu **bên trong** enum.

> 🔧 Giảng viên dùng `3.14` trước, sau đó đổi sang `std::f32::consts::PI`. Với `3.14`, clippy báo **lỗi** (lint mức deny, Bài 8): `error: approximate value of 'f{32, 64}::consts::PI' found`.

### 6. 💡 Embedded: enum + method (bổ sung)
**State machine:** method `next(self, event)` trả về trạng thái mới:
```rust
impl LedState {
    fn next(self, event: Event) -> LedState {
        match (self, event) {                    // match trên TUPLE (trạng thái, sự kiện)
            (LedState::Off, Event::ButtonShort) => LedState::On,
            (LedState::On, Event::ButtonShort) => LedState::Off,
            (_, Event::ButtonLong) => LedState::Blinking { period_ms: 500 },
            (LedState::Blinking { .. }, Event::ButtonShort) => LedState::Off,
        }
    }
}
```
Bảng chuyển trạng thái nằm **gọn trong một `match`**. Thiếu một tổ hợp (trạng thái, sự kiện) nào thì compiler báo `E0004`.

**Parser lệnh:** associated function trả `Option`:
```rust
impl Command {
    fn from_byte(b: u8) -> Option<Command> {
        match b {
            b'R' => Some(Command::Reset),
            b'?' => Some(Command::Status),
            b'0'..=b'9' => Some(Command::SetLevel(b - b'0')),
            _ => None,                            // byte lạ → None
        }
    }
}
```
🆚 C: `int parse_cmd(uint8_t b, cmd_t *out)` trả `-1` khi lỗi + con trỏ out. Rust gói cả "có/không" lẫn "giá trị" vào một `Option<Command>`.

### 7. 💻 Code đầy đủ
📄 [projects/s13_70_enum_methods/src/main.rs](../projects/s13_70_enum_methods/src/main.rs) · chạy: `cargo run -q -p s13_70_enum_methods`

```rust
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
```

**Output:**
```
[1] Circle { x: 0.0, y: 2.0, radius: 4.5 }
[1] area = 63.617252
[2] Circle    area =  63.617, position = (0.0, 2.0)
[2] Rectangle area =   6.000, position = (1.0, 1.0)
[2] Square    area =  16.000, position = (5.0, 5.0)
[3] Circle    new position = (10.0, 1.0)
[3] Rectangle new position = (11.0, 0.0)
[3] Square    new position = (15.0, 4.0)
[4] Off --ButtonShort--> On
[4] On --ButtonShort--> Off
[4] Off --ButtonLong--> Blinking { period_ms: 500 }
[4] Blinking { period_ms: 500 } --ButtonShort--> Off
[5] 'R' → reset MCU
[5] '7' → set level = 7
[5] '?' → send status
[5] 'x' → unknown byte → ignore
```

### 🏋️ Bài tập
**Bài 1:** thêm method `perimeter(&self) -> f32` (chu vi) cho `enum Shape { Circle { radius: f32 }, Rectangle { h: f32, w: f32 }, Square(f32) }`.
- **Lời giải:**
  ```rust
  impl Shape {
      fn perimeter(&self) -> f32 {
          match self {
              Shape::Circle { radius } => 2.0 * PI * radius,
              Shape::Rectangle { h, w } => 2.0 * (h + w),
              Shape::Square(s) => 4.0 * s,
          }
      }
  }
  ```
  Output thật:
  ```
  [70-1] perimeter = 6.283
  [70-1] perimeter = 10.000
  [70-1] perimeter = 16.000
  ```
  `h + w` với `h, w: &f32` vẫn cộng được (`&f32 + &f32` cũng có sẵn trong thư viện chuẩn).

**Bài 2 (embedded):** thêm method `to_byte(&self) -> u8` cho `Command` (chiều ngược lại của `from_byte`), rồi kiểm tra "đi rồi về" (round-trip): `from_byte(cmd.to_byte()) == Some(cmd)`.
- **Lời giải:**
  ```rust
  fn to_byte(&self) -> u8 {
      match self {
          Command::Reset => b'R',
          Command::Status => b'?',
          Command::SetLevel(n) => b'0' + n,
      }
  }
  ```
  Output thật:
  ```
  [70-2] Reset → 'R' → Some(Reset)
  [70-2] Status → '?' → Some(Status)
  [70-2] SetLevel(7) → '7' → Some(SetLevel(7))
  ```

### ❓ Quiz
**Câu 1.** `fn new_circle(..) -> Shape::Circle` thì sao?
A. OK  B. ⛔ `E0573 expected type, found variant`

**Câu 2.** Trong `impl Shape`, `Self` là gì?
A. Giá trị hiện tại  B. Kiểu `Shape`

**Câu 3.** `fn area(&self)`: trong `match self { Shape::Square(_, _, s) => .. }` thì `s` có kiểu gì?
A. `f32`  B. `&f32`

**Câu 4.** Gọi associated function `new_circle` thế nào?
A. `shape.new_circle(..)`  B. `Shape::new_circle(..)`

**Câu 5.** Muốn method **sửa** tọa độ bên trong variant thì dùng?
A. `&self`  B. `&mut self`

**Câu 6.** `3.14 * r * r` thì clippy báo gì?
A. Không gì  B. Lỗi `approx_constant`: dùng `std::f32::consts::PI`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Variant không phải kiểu |
| 2 | **B** | `Self` = kiểu đang được `impl` |
| 3 | **B** | Match trên `&Shape` thì binding là reference |
| 4 | **B** | Không có `self` thì gọi qua tên kiểu `::` |
| 5 | **B** | Binding thành `&mut f32`, ghi bằng `*x += dx` |
| 6 | **B** | Lint mức deny, là **lỗi** chứ không phải warning |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `impl Enum` | Giống struct: associated function (không `self`) + method (`&self`, `&mut self`, `self`) |
| Kiểu trả về | Là **enum** (`Shape` / `Self`), **không phải variant** (`E0573`) |
| `match self` | Trên `&self` thì binding là `&T` · trên `&mut self` thì `&mut T`, sửa bằng `*x += ..` |
| `Self` | Tên thay cho kiểu đang `impl`: `-> Self`, `Self::Circle { .. }` |
| Embedded | `fn next(self, ev) -> State` cho state machine · `fn from_byte(b) -> Option<Cmd>` cho parser |

> 🔑 **Ý quan trọng nhất:** method của enum gần như luôn là **một `match self`**: mỗi variant xử lý một kiểu, và compiler bảo đảm không bỏ sót variant nào.

---

## Bài 71: Pattern matching using Enums

> Slide: trang 305–310.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Khớp **giá trị cụ thể** bên trong variant và hiểu vì sao phải exhaustive
- Dùng `_`, `..`, `@`, range, guard trong pattern của enum
- Hiểu vì sao `"Sunday"` không khớp được với `String` và cách xử lý bằng guard
- Biết `match` trên `&enum` thì **không move** dữ liệu

### 1. Khớp giá trị cụ thể và exhaustive
```rust
enum LightState {
    On { brightness: u8 },
    Off,
}

let bulb = LightState::On { brightness: 180 };
match bulb {
    LightState::On { brightness: 180 } => println!("The light is on at brightness 180"),
    LightState::Off => println!("The light is off"),
}
// ⛔ error[E0004]: non-exhaustive patterns:
//    `LightState::On { brightness: 0_u8..=179_u8 }` and
//    `LightState::On { brightness: 181_u8..=u8::MAX }` not covered
```
`On { brightness: 180 }` chỉ phủ **một** giá trị của `u8`. Còn `0..=179` và `181..=255` chưa được xử lý (slide trang 307: *"Non-exhaustive match. Fix it!"*).

**3 cách sửa:**
| Arm thêm vào | Ý nghĩa |
|---|---|
| `LightState::On { .. } => ...` | Mọi `On`, bỏ qua dữ liệu |
| `LightState::On { brightness: _ } => ...` | Như trên, viết rõ field |
| `LightState::On { brightness: level } => ...` | Mọi `On`, **lấy** độ sáng ra dùng |

Arm cụ thể (`180`) phải đứng **trước** arm tổng quát, vì `match` kiểm tra từ trên xuống.

**Chỉ quan tâm một trường hợp** thì dùng `if let` (Bài 35):
```rust
if let LightState::On { brightness: 200 } = state {
    println!("brightness is exactly 200");
}
```

### 2. Range, `@` và `matches!` trong pattern của enum
```rust
let desc = match bulb {
    LightState::On { brightness: 0..=50 } => "dim".to_string(),
    LightState::On { brightness: b @ 51..=200 } => format!("normal ({b})"),   // @: kiểm tra + lấy giá trị
    LightState::On { .. } => "bright".to_string(),
    LightState::Off => "off".to_string(),
};
matches!(bulb, LightState::On { brightness: 200..=255 })   // true / false
```

### 3. Wildcard với dữ liệu kiểu tuple: `_` và `..`
Slide trang 309–310:
```rust
enum MyEnum {
    VariantA(i32, i32),
    VariantB(String),
    VariantC(bool, f64),
}
```
| Pattern | Ý nghĩa |
|---|---|
| `MyEnum::VariantA(_, _)` | VariantA, bỏ qua **cả hai** phần tử |
| `MyEnum::VariantA(..)` | VariantA, bỏ qua **mọi** phần tử (không cần đếm) |
| `MyEnum::VariantA(_, b)` | Bỏ phần tử 1, lấy phần tử 2 vào `b` |
| `MyEnum::VariantA(_, 20)` | Phần tử 2 phải **bằng 20** |
| `MyEnum::VariantA(_, b @ 20)` | Phần tử 2 bằng 20 **và** lấy vào `b` |
| `MyEnum::VariantA(first, ..)` | Lấy phần tử đầu, bỏ phần còn lại |
| `MyEnum::VariantC(true, _)` | Phần tử 1 phải là `true` |

### 4. ⚠️ Dữ liệu là `String`: không khớp được với `"Sunday"`
```rust
let e = MyEnum::VariantB("Sunday".to_string());
match e {
    MyEnum::VariantB("Sunday") => ...,
    // ⛔ error[E0308]: mismatched types — expected `String`, found `&str`
    //    help: consider converting the `String` to a `&str` using `.as_str()`
    _ => ...,
}
```
Pattern chỉ chứa được **literal** (`"Sunday"` là `&str`), mà dữ liệu bên trong là `String` (hai kiểu khác nhau, Bài 26).

**Cách 1: dùng `&str` trong enum**, nhưng enum chứa reference thì **cần lifetime**:
```rust
enum MyEnum { VariantB(&str) }
// ⛔ error[E0106]: missing lifetime specifier
enum MyEnum<'a> { VariantB(&'a str) }   // ✅ (lifetime: học sau)
```
**Cách 2 (giảng viên chọn): giữ `String`, dùng guard:**
```rust
match &e {
    MyEnum::VariantB(s) if s == "Sunday" => println!("it's Sunday!"),   // String == &str: được
    MyEnum::VariantB(s) => println!("just {s}"),                          // "Monday" rơi xuống đây
    _ => ...
}
```

### 5. Match trên `&enum`: không move (bổ sung)
```rust
let e = MyEnum::VariantB("Sunday".to_string());
match e { MyEnum::VariantB(s) => println!("{s}"), _ => {} }   // s lấy QUYỀN SỞ HỮU String → e bị move
match e { ... }
// ⛔ error[E0382]: use of moved value
//    help: borrow this binding in the pattern to avoid moving the value
```
Sửa: `match &e { ... }` (hoặc duyệt `for item in &items`). Khi đó `s: &String`, chỉ **mượn**, và `e` vẫn dùng được sau `match` (nhắc lại phần ownership và borrowing).

```
match e     → s: String   (MOVE: lấy ra khỏi e, e không dùng được nữa)
match &e    → s: &String  (BORROW: chỉ nhìn, e còn nguyên)
```

### 6. 💡 Embedded: kiểm tra hợp lệ ngay trong pattern (bổ sung)
```rust
match cmd {
    Cmd::SetPwm { channel: ch @ 0..=3, duty: d @ 0..=100 } => set_pwm(ch, d),   // chỉ chạy khi HỢP LỆ
    Cmd::SetPwm { channel: 4.., .. } => error("invalid channel"),
    Cmd::SetPwm { duty, .. } => error(duty),
    Cmd::Stop => stop_all(),
}

match reading {
    Reading::Temp(t @ -40..=125) => ok(t),     // giới hạn đo của cảm biến
    Reading::Temp(t) => fault(t),
    ...
}
```
🆚 C: `if (cmd.type == SET_PWM && cmd.channel <= 3 && cmd.duty <= 100) {...}`: dễ quên một điều kiện. Ở Rust, các ràng buộc nằm **ngay cạnh** variant, và `match` buộc phải xử lý cả trường hợp **không hợp lệ**.

### 7. 💻 Code đầy đủ
📄 [projects/s13_71_enum_patterns/src/main.rs](../projects/s13_71_enum_patterns/src/main.rs) · chạy: `cargo run -q -p s13_71_enum_patterns`

```rust
//! Section 13 - Bài 71: Pattern matching using Enums
//! Chạy: cargo run -q -p s13_71_enum_patterns
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug, Clone, Copy)]
enum LightState {
    On { brightness: u8 },
    Off,
}

#[derive(Debug)]
enum MyEnum {
    VariantA(i32, i32),
    VariantB(String),
    VariantC(bool, f64),
}

#[derive(Debug)]
enum Cmd {
    SetPwm { channel: u8, duty: u8 },
    Stop,
}

#[derive(Debug)]
enum Reading {
    Temp(i16),
    Humidity(u8),
}

fn main() {
    // ── 1. Khớp GIÁ TRỊ CỤ THỂ trong variant ───────────────────────
    for bulb in [
        LightState::On { brightness: 180 },
        LightState::On { brightness: 30 },
        LightState::Off,
    ] {
        match bulb {
            LightState::On { brightness: 180 } => {
                println!("[1] The light is on at brightness 180")
            }
            // Thiếu arm dưới đây:
            //   ⛔ error[E0004]: non-exhaustive patterns:
            //      `LightState::On { brightness: 0_u8..=179_u8 }` and
            //      `LightState::On { brightness: 181_u8..=u8::MAX }` not covered
            LightState::On { brightness: level } => {
                println!("[1] The light is on at brightness {level}")
            }
            LightState::Off => println!("[1] The light is off"),
        }
    }

    // ── 2. Khoảng (range) + @ trong pattern của enum ───────────────
    for bulb in [
        LightState::On { brightness: 20 },
        LightState::On { brightness: 120 },
        LightState::On { brightness: 250 },
        LightState::Off,
    ] {
        let desc = match bulb {
            LightState::On { brightness: 0..=50 } => "dim".to_string(),
            LightState::On {
                brightness: b @ 51..=200,
            } => format!("normal ({b})"),
            LightState::On { .. } => "bright".to_string(),
            LightState::Off => "off".to_string(),
        };
        println!(
            "[2] {bulb:?} → {desc}, matches!(200..=255) = {}",
            matches!(
                bulb,
                LightState::On {
                    brightness: 200..=255
                }
            )
        );
    }

    // ── 3. if let: chỉ quan tâm MỘT pattern ─────────────────────────
    let state = LightState::On { brightness: 200 };
    if let LightState::On { brightness: 200 } = state {
        println!("[3] if let: brightness is exactly 200");
    } else {
        println!("[3] if let: something else");
    }

    // ── 4. Wildcard: _ và .. với dữ liệu kiểu tuple ────────────────
    let items = [
        MyEnum::VariantA(10, 20),
        MyEnum::VariantA(1, 2),
        MyEnum::VariantB("Sunday".to_string()),
        MyEnum::VariantB("Monday".to_string()),
        MyEnum::VariantC(true, 2.5),
        MyEnum::VariantC(false, 9.75),
    ];
    for item in &items {
        // item: &MyEnum → mọi biến bind ra đều là reference, KHÔNG move dữ liệu
        match item {
            MyEnum::VariantA(_, b @ 20) => println!("[4] VariantA: second field is exactly {b}"),
            MyEnum::VariantA(first, ..) => {
                println!("[4] VariantA: first field {first}, rest ignored")
            }
            // MyEnum::VariantB("Sunday") => ...
            //   ⛔ error[E0308]: mismatched types — expected `String`, found `&str`
            MyEnum::VariantB(s) if s == "Sunday" => println!("[4] VariantB: it's Sunday!"),
            MyEnum::VariantB(s) => println!("[4] VariantB: just {s}"),
            MyEnum::VariantC(true, _) => println!("[4] VariantC with first field true"),
            MyEnum::VariantC(false, f) => println!("[4] VariantC with second field {f}"),
        }
    }
    println!(
        "[4] items vẫn dùng được sau match (vì match trên &items): {}",
        items.len()
    );

    // ── 5. Bỏ qua TOÀN BỘ dữ liệu: VariantA(..) / VariantA(_, _) ────
    let count_a = items
        .iter()
        .filter(|e| matches!(e, MyEnum::VariantA(..)))
        .count();
    println!("[5] số VariantA = {count_a}");

    // ── 6. Embedded: kiểm tra hợp lệ NGAY TRONG pattern ─────────────
    for cmd in [
        Cmd::SetPwm {
            channel: 2,
            duty: 75,
        },
        Cmd::SetPwm {
            channel: 7,
            duty: 50,
        },
        Cmd::SetPwm {
            channel: 1,
            duty: 150,
        },
        Cmd::Stop,
    ] {
        let result = match cmd {
            Cmd::SetPwm {
                channel: ch @ 0..=3,
                duty: d @ 0..=100,
            } => format!("PWM{ch} = {d}%"),
            Cmd::SetPwm { channel: 4.., .. } => "invalid channel".to_string(),
            Cmd::SetPwm { duty, .. } => format!("invalid duty {duty}"),
            Cmd::Stop => "all PWM off".to_string(),
        };
        println!("[6] {cmd:?} → {result}");
    }

    for r in [
        Reading::Temp(25),
        Reading::Temp(300),
        Reading::Humidity(55),
        Reading::Humidity(130),
    ] {
        let msg = match r {
            Reading::Temp(t @ -40..=125) => format!("temp OK {t}°C"),
            Reading::Temp(t) => format!("temp sensor fault ({t})"),
            Reading::Humidity(h @ 0..=100) => format!("humidity OK {h}%"),
            Reading::Humidity(h) => format!("humidity sensor fault ({h})"),
        };
        println!("[6] {r:?} → {msg}");
    }
}
```

**Output:**
```
[1] The light is on at brightness 180
[1] The light is on at brightness 30
[1] The light is off
[2] On { brightness: 20 } → dim, matches!(200..=255) = false
[2] On { brightness: 120 } → normal (120), matches!(200..=255) = false
[2] On { brightness: 250 } → bright, matches!(200..=255) = true
[2] Off → off, matches!(200..=255) = false
[3] if let: brightness is exactly 200
[4] VariantA: second field is exactly 20
[4] VariantA: first field 1, rest ignored
[4] VariantB: it's Sunday!
[4] VariantB: just Monday
[4] VariantC with first field true
[4] VariantC with second field 9.75
[4] items vẫn dùng được sau match (vì match trên &items): 6
[5] số VariantA = 2
[6] SetPwm { channel: 2, duty: 75 } → PWM2 = 75%
[6] SetPwm { channel: 7, duty: 50 } → invalid channel
[6] SetPwm { channel: 1, duty: 150 } → invalid duty 150
[6] Stop → all PWM off
[6] Temp(25) → temp OK 25°C
[6] Temp(300) → temp sensor fault (300)
[6] Humidity(55) → humidity OK 55%
[6] Humidity(130) → humidity sensor fault (130)
```

### 🏋️ Bài tập
**Bài 1 (embedded):** viết `fn pwm_value(state: &LightState) -> u16`: `Off` hoặc `On { brightness: 0 }` → 0, ngược lại đổi độ sáng 0..=255 sang thang **0..=1000**.
- **Lời giải:**
  ```rust
  fn pwm_value(state: &LightState) -> u16 {
      match state {
          LightState::Off | LightState::On { brightness: 0 } => 0,
          // u16 * 1000 có thể tràn (255 * 1000 > 65535) → tính bằng u32 rồi mới ép về u16
          LightState::On { brightness } => (u32::from(*brightness) * 1000 / 255) as u16,
      }
  }
  ```
  Output thật (Off, 0, 128, 255):
  ```
  [71-1] pwm = 0
  [71-1] pwm = 0
  [71-1] pwm = 501
  [71-1] pwm = 1000
  ```
  ⚠️ **Bug thật gặp khi viết lời giải:** bản đầu tiên dùng `u16::from(*brightness) * 1000`. Chạy lên thì **panic** `attempt to multiply with overflow`, vì `128 * 1000 = 128000 > 65535` (Bài 19). Trong C, `uint16_t` sẽ âm thầm quay vòng và cho ra độ sáng sai.

**Bài 2 (embedded):** `enum Packet { Ack(u8), Data { id: u8, len: u8 }, Nack }`. `Data` chỉ hợp lệ khi `len` trong `1..=64`, `len = 0` thì bỏ gói rỗng, `len > 64` thì bỏ vì quá dài.
- **Lời giải:**
  ```rust
  fn check(p: &Packet) -> String {
      match p {
          Packet::Ack(seq) => format!("ACK #{seq}"),
          Packet::Data { id, len: l @ 1..=64 } => format!("DATA id={id} len={l} OK"),
          Packet::Data { len: 0, .. } => "DATA empty → drop".to_string(),
          Packet::Data { len, .. } => format!("DATA len={len} too long → drop"),
          Packet::Nack => "NACK → resend".to_string(),
      }
  }
  ```
  Output thật:
  ```
  [71-2] ACK #3
  [71-2] DATA id=1 len=10 OK
  [71-2] DATA empty → drop
  [71-2] DATA len=200 too long → drop
  [71-2] NACK → resend
  ```

### ❓ Quiz
**Câu 1.** `match bulb { On { brightness: 180 } => .., Off => .. }` có compile không?
A. Có  B. Không: các giá trị `0..=179` và `181..=255` chưa được phủ

**Câu 2.** `VariantA(..)` khác `VariantA(_, _)` thế nào?
A. Giống nhau về kết quả, `..` không cần đếm số phần tử  B. `..` chỉ bỏ phần tử cuối

**Câu 3.** `VariantB(String)`: arm `VariantB("Sunday")` thì sao?
A. Khớp khi chuỗi là "Sunday"  B. ⛔ mismatched types: expected `String`, found `&str`

**Câu 4.** Cách giảng viên chọn để kiểm tra chuỗi "Sunday"?
A. Đổi sang `&str` + lifetime  B. Giữ `String` + guard `if s == "Sunday"`

**Câu 5.** `b @ 20` trong pattern nghĩa là gì?
A. Gán 20 cho b  B. Giá trị phải bằng 20, và được lấy vào biến `b`

**Câu 6.** Muốn `match` mà không làm mất (move) `String` bên trong enum thì sao?
A. `match e`  B. `match &e`

**Câu 7.** `matches!(bulb, LightState::On { brightness: 200..=255 })` trả về gì?
A. `bool`  B. `Option<u8>`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `E0004`, compiler còn chỉ ra khoảng thiếu |
| 2 | **A** | `..` = "phần còn lại", bao nhiêu cũng được |
| 3 | **B** | Pattern literal là `&str` |
| 4 | **B** | `String == &str` so sánh được |
| 5 | **B** | Binding `@` |
| 6 | **B** | Binding thành `&String`, chỉ mượn |
| 7 | **A** | `matches!` luôn trả `bool` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Giá trị cụ thể | `On { brightness: 180 }` chỉ phủ 1 giá trị, phải thêm `On { .. }` / `On { brightness: b }` |
| Wildcard | `_` bỏ một phần tử · `..` bỏ phần còn lại · `VariantA(..)` bỏ hết |
| Ràng buộc | Range `0..=50` · binding `b @ 51..=200` · guard `if s == "Sunday"` |
| `String` trong enum | Literal `"x"` không khớp `String` → dùng guard (hoặc `&'a str` + lifetime) |
| `&enum` | `match &e` thì binding là reference, không move |
| Một pattern | `if let` · chỉ cần `bool`: `matches!` |
| Embedded | Kiểm tra kênh/duty/giới hạn cảm biến **ngay trong pattern** |

> 🔑 **Ý quan trọng nhất:** pattern của enum vừa **chọn variant**, vừa **kiểm tra dữ liệu**, vừa **lấy dữ liệu ra**, tất cả trong một dòng, và compiler bắt bạn xử lý cả trường hợp còn lại.

---

## Bài 72: Option<T> type

> Slide: trang 311–315.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu `Option<T>` là gì, vì sao Rust không có `null`
- Tạo `Some(..)` / `None`, biết vì sao `let v = None;` báo lỗi
- Chuyển hàm kiểu C "trả -1 khi không tìm thấy" sang **`Option`**
- Biết các method cơ bản: `is_some`, `is_none`, `unwrap`, `unwrap_or`, `map`

### 1. `Option<T>` là gì?
```rust
pub enum Option<T> {
    None,       // không có giá trị
    Some(T),    // có giá trị kiểu T
}
```
- Một **enum bình thường** trong thư viện chuẩn (`std::option::Option`), có 2 variant.
- **`T`** là **tham số kiểu generic**: `Option<i32>`, `Option<String>`, `Option<char>`... (generic học sau).
- Mục đích: **thay thế `null`**. Một giá trị **có thể có hoặc không**, và Rust **bắt buộc** bạn xử lý trường hợp "không có".

> 📝 Giảng viên nói `core::option` dùng cho "hosted environment". Chính xác là ngược lại: **`core`** là thư viện lõi dùng được ở môi trường **không có hệ điều hành** (bare-metal / `#![no_std]`, firmware MCU), còn **`std`** dành cho môi trường có OS (hosted). `std::option::Option` thực chất chính là `core::option::Option` được export lại. Vì vậy `Option` **dùng được trong firmware `no_std`**.

### 2. Tạo `Option`
```rust
let v1 = Option::Some(20);                     // viết đầy đủ
let v1 = Some(20);                             // ✅ viết gọn
let v2: Option<String> = Some(String::from("hello"));
let v3: Option<i32> = None;                    // None: phải cho biết T
let v4 = Option::<i32>::None;                  // hoặc "turbofish" ::<i32>
```
- **Không cần** `use std::option::Option;`. `Option`, `Some`, `None` nằm trong **prelude**: tập các tên Rust tự import vào mọi file (slide trang 314, [doc prelude](https://doc.rust-lang.org/std/prelude/index.html)).
- `None` một mình thì compiler **không biết `T` là gì**:
  ```rust
  let v3 = None;
  // ⛔ error[E0282]: type annotations needed for `Option<_>`
  ```

**In ra:** `Option` có `Debug` nhưng **không có `Display`**:
```rust
println!("{}", v1);
// ⛔ error[E0277]: `Option<{integer}>` doesn't implement `std::fmt::Display`
println!("{:?}", v1);   // Some(20)
```

### 3. Vấn đề: hàm "tìm kiếm" kiểu C trả `-1`
```rust
fn find_value(arr: &[i32], target: i32) -> i32 {
    for (index, &value) in arr.iter().enumerate() {
        if value == target {
            return index as i32;     // index là usize; không `as` → E0308 expected `i32`, found `usize`
        }
    }
    -1                               // "không tìm thấy"
}
```
Người gọi **quên kiểm tra** `-1`:
```rust
let i = find_value(&my_array, 100) as usize;   // -1 as usize = 18446744073709551615 !
my_array[i]
// → panic: index out of bounds: the len is 5 but the index is 18446744073709551615
```
```
-1 (i32)  =  0xFFFF_FFFF  →  as usize (64-bit)  →  0xFFFF_FFFF_FFFF_FFFF = 18 446 744 073 709 551 615
```
Rust còn có **bounds check** nên chỉ panic. Trong C thì đây là **đọc ngoài vùng nhớ** (UB).

### 4. Giải pháp: trả về `Option`
```rust
fn find_value(arr: &[i32], target: i32) -> Option<i32> {
    for (index, &value) in arr.iter().enumerate() {
        if value == target {
            return Some(index as i32);
        }
    }
    None
}
```
Giờ **không thể** dùng kết quả như một số được:
```rust
my_array[find_value(&my_array, 6) as usize]
// ⛔ error[E0605]: non-primitive cast: `Option<i32>` as `usize`
```
Bắt buộc phải "mở hộp":
```rust
if let Some(i) = find_value(&my_array, 6) {
    println!("found at index {i}");
} else {
    println!("Value not found in the array");
}
```
```
           ┌─────────────┐
 find ───► │ Option<i32> │ ──► chỉ lấy được i32 bên trong khi đã kiểm tra là Some
           └─────────────┘     (match / if let / unwrap_or ...)
```
> 💡 **Cải tiến (bổ sung):** trả `Option<usize>` thay vì `Option<i32>`. Index vốn là `usize`, nên khỏi phải `as` hai lần (`as i32` rồi lại `as usize`).

### 5. 🆚 So với C: các cách báo "không có giá trị"
| C | Vấn đề | Rust |
|---|---|---|
| Trả `NULL` | Quên kiểm tra → **dereference NULL** → crash/HardFault | `Option<&T>` |
| Trả `-1` / giá trị đặc biệt | Quên kiểm tra → dùng `-1` như dữ liệu thật | `Option<T>` |
| `errno` | Quên đọc → bỏ sót lỗi | `Result<T, E>` (bài sau) |
| Tham số con trỏ out + `bool` | Dùng `*out` khi hàm trả `false` → rác | `Option<T>` |

**`Option` có tốn bộ nhớ không?** (đo bằng `size_of`, output `[7]`):
| Kiểu | Size | Ghi chú |
|---|---|---|
| `u32` → `Option<u32>` | 4 → **8** | Thêm tag + padding |
| `&u32` → `Option<&u32>` | 8 → **8** | **Không tốn thêm**: reference không bao giờ null, nên giá trị 0 được dùng làm `None` |
| `Box<u32>` → `Option<Box<u32>>` | 8 → **8** | Tương tự |

Nghĩa là `Option<&T>` **có cùng bố cục bộ nhớ với con trỏ C** (`NULL` = `None`), nhưng compiler **bắt buộc kiểm tra**. Đây là "null pointer optimization".

### 6. Các method hay dùng (xem trước)
| Method | `Some(2)` | `None` |
|---|---|---|
| `is_some()` | `true` | `false` |
| `is_none()` | `false` | `true` |
| `unwrap()` | `2` | ⚠️ **panic**: `called 'Option::unwrap()' on a 'None' value` |
| `expect("msg")` | `2` | panic với thông báo `msg` |
| `unwrap_or(999)` | `2` | `999` |
| `map(\|i\| i * 10)` | `Some(20)` | `None` |

`unwrap()` chỉ dùng khi **chắc chắn** là `Some`, hoặc trong test/code thử nghiệm. Firmware thật nên dùng `match` / `if let` / `unwrap_or`.

**Bạn đã gặp `Option` từ trước:** `char::from_u32(0xD800)` → `None` (Bài 15), `"Rust".chars().nth(10)` → `None`.

> 💡 **Embedded:**
> - `fifo.pop() -> Option<u8>`: FIFO rỗng thì `None`. `while let Some(byte) = rx_fifo.pop() { ... }` đọc tới khi hết.
> - `find_device(addr) -> Option<Device>`: không có thiết bị trên bus I2C thì `None`.
> - `sensor.try_read() -> Option<Sample>`: chưa có mẫu mới thì `None` (không cần cờ `data_ready` riêng).

### 7. 💻 Code đầy đủ
📄 [projects/s13_72_option/src/main.rs](../projects/s13_72_option/src/main.rs) · chạy: `cargo run -q -p s13_72_option`

```rust
//! Section 13 - Bài 72: Option<T> type
//! Chạy: cargo run -q -p s13_72_option
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::mem::size_of;

fn main() {
    // ── 1. Tạo Option: Some / None có sẵn trong prelude ─────────────
    let v1 = Option::Some(20); // viết đầy đủ
    let v1b = Some(20); // viết gọn — Option, Some, None có sẵn, không cần `use`
    let v2: Option<String> = Some(String::from("hello"));
    let v3: Option<i32> = None; // None cần biết T
    let v4 = Option::<i32>::None; // hoặc turbofish ::<i32>
    // let v5 = None;
    //     ⛔ error[E0282]: type annotations needed for `Option<_>`
    println!("[1] v1 = {v1:?}, v1b = {v1b:?}, v2 = {v2:?}, v3 = {v3:?}, v4 = {v4:?}");
    // println!("{}", v1);
    //     ⛔ error[E0277]: `Option<{integer}>` doesn't implement `std::fmt::Display`

    // ── 2. Trả về -1 khi không tìm thấy (kiểu C) → nguy hiểm ────────
    let my_array = [5, 6, 7, 88, 9];
    println!(
        "[2] find_value_c_style(88) = {}",
        find_value_c_style(&my_array, 88)
    );
    println!(
        "[2] find_value_c_style(100) = {}",
        find_value_c_style(&my_array, 100)
    );
    let bad_index = find_value_c_style(&my_array, 100) as usize; // quên kiểm tra -1!
    println!("[2] -1 as usize = {bad_index}");
    // my_array[bad_index]
    //     → panic: index out of bounds: the len is 5 but the index is 18446744073709551615

    // ── 3. Trả về Option → BẮT BUỘC xử lý trường hợp không có ───────
    // my_array[find_value(&my_array, 6) as usize]
    //     ⛔ error[E0605]: non-primitive cast: `Option<i32>` as `usize`
    for target in [6, 100] {
        if let Some(i) = find_value(&my_array, target) {
            println!("[3] {target} found at index {i}");
        } else {
            println!("[3] {target}: Value not found in the array");
        }
    }
    // Bản tốt hơn: index trả về luôn là usize (không cần ép kiểu)
    match find_index(&my_array, 88) {
        Some(i) => println!(
            "[3] find_index(88) = Some({i}) → my_array[{i}] = {}",
            my_array[i]
        ),
        None => println!("[3] not found"),
    }

    // ── 4. Một vài method hay dùng (xem trước) ──────────────────────
    let found = find_index(&my_array, 7);
    let missing = find_index(&my_array, 100);
    println!(
        "[4] is_some = {}, is_none = {}",
        found.is_some(),
        missing.is_none()
    );
    println!(
        "[4] unwrap_or(999): found → {}, missing → {}",
        found.unwrap_or(999),
        missing.unwrap_or(999)
    );
    println!(
        "[4] map(|i| i * 10): found → {:?}, missing → {:?}",
        found.map(|i| i * 10),
        missing.map(|i| i * 10)
    );
    println!("[4] found.unwrap() = {}", found.unwrap()); // OK vì chắc chắn Some
    // missing.unwrap()
    //     → panic: called `Option::unwrap()` on a `None` value

    // ── 5. Bạn đã gặp Option từ trước ───────────────────────────────
    println!(
        "[5] char::from_u32(0x41) = {:?}, char::from_u32(0xD800) = {:?}",
        char::from_u32(0x41),
        char::from_u32(0xD800)
    );
    println!(
        "[5] \"Rust\".chars().nth(1) = {:?}, nth(10) = {:?}",
        "Rust".chars().nth(1),
        "Rust".chars().nth(10)
    );

    // ── 6. Embedded: FIFO nhận dữ liệu ──────────────────────────────
    let mut rx_fifo = vec![b'K', b'O'];
    while let Some(byte) = rx_fifo.pop() {
        // while let: lặp tới khi pop() trả None (học kỹ ở phần vòng lặp)
        println!("[6] got {:?}", byte as char);
    }
    println!("[6] pop() khi rỗng = {:?}", rx_fifo.pop());

    // ── 7. Kích thước: Option có tốn thêm bộ nhớ không? ─────────────
    println!(
        "[7] u32 = {}, Option<u32> = {} | &u32 = {}, Option<&u32> = {} | Box<u32> = {}, Option<Box<u32>> = {}",
        size_of::<u32>(),
        size_of::<Option<u32>>(),
        size_of::<&u32>(),
        size_of::<Option<&u32>>(),
        size_of::<Box<u32>>(),
        size_of::<Option<Box<u32>>>()
    );
}

/// Kiểu C: trả -1 nếu không thấy
fn find_value_c_style(arr: &[i32], target: i32) -> i32 {
    for (index, &value) in arr.iter().enumerate() {
        if value == target {
            return index as i32; // index là usize → phải ép (không ép: E0308 expected i32, found usize)
        }
    }
    -1
}

/// Bản bài giảng: Option<i32>
fn find_value(arr: &[i32], target: i32) -> Option<i32> {
    for (index, &value) in arr.iter().enumerate() {
        if value == target {
            return Some(index as i32);
        }
    }
    None
}

/// Bản cải tiến: Option<usize> — đúng kiểu của index, không cần `as`
fn find_index(arr: &[i32], target: i32) -> Option<usize> {
    for (index, &value) in arr.iter().enumerate() {
        if value == target {
            return Some(index);
        }
    }
    None
}
```

**Output:**
```
[1] v1 = Some(20), v1b = Some(20), v2 = Some("hello"), v3 = None, v4 = None
[2] find_value_c_style(88) = 3
[2] find_value_c_style(100) = -1
[2] -1 as usize = 18446744073709551615
[3] 6 found at index 1
[3] 100: Value not found in the array
[3] find_index(88) = Some(3) → my_array[3] = 88
[4] is_some = true, is_none = true
[4] unwrap_or(999): found → 2, missing → 999
[4] map(|i| i * 10): found → Some(20), missing → None
[4] found.unwrap() = 2
[5] char::from_u32(0x41) = Some('A'), char::from_u32(0xD800) = None
[5] "Rust".chars().nth(1) = Some('u'), nth(10) = None
[6] got 'O'
[6] got 'K'
[6] pop() khi rỗng = None
[7] u32 = 4, Option<u32> = 8 | &u32 = 8, Option<&u32> = 8 | Box<u32> = 8, Option<Box<u32>> = 8
```

### 🏋️ Bài tập
**Bài 1:** viết `fn first_even(arr: &[i32]) -> Option<i32>`: số chẵn đầu tiên, hoặc `None`.
- **Lời giải:**
  ```rust
  fn first_even(arr: &[i32]) -> Option<i32> {
      for &x in arr {
          if x % 2 == 0 {
              return Some(x);
          }
      }
      None
  }
  ```
  Output thật:
  ```
  [72-1] first_even([1,3,8,10]) = Some(8), first_even([1,3]) = None
  ```
  🔧 Clippy gợi ý viết bằng iterator: `arr.iter().find(|&&x| x % 2 == 0).copied()` (lint `manual_find`, sẽ học ở phần iterator).

**Bài 2 (embedded):** tìm tên thiết bị I2C theo địa chỉ trong bảng `[(u8, &str)]`.
- **Lời giải:**
  ```rust
  fn find_device<'a>(addr: u8, devices: &[(u8, &'a str)]) -> Option<&'a str> {
      for &(a, name) in devices {
          if a == addr {
              return Some(name);
          }
      }
      None
  }
  ```
  Output thật (`bus = [(0x48, "TMP102"), (0x68, "MPU6050"), (0x76, "BME280")]`):
  ```
  [72-2] 0x68 → Some("MPU6050"), 0x50 → None
  ```

### ❓ Quiz
**Câu 1.** `Option<T>` có mấy variant?
A. 1  B. 2 (`Some(T)`, `None`)  C. 3

**Câu 2.** Có cần `use std::option::Option;` không?
A. Có  B. Không, `Option`/`Some`/`None` có trong prelude

**Câu 3.** `let v = None;` thì sao?
A. OK  B. ⛔ `E0282 type annotations needed`

**Câu 4.** `println!("{}", Some(5));`?
A. In `5`  B. ⛔ `Option` không có `Display`, phải dùng `{:?}`

**Câu 5.** `find_value(..) as usize` với hàm trả `Option<i32>`?
A. OK  B. ⛔ `E0605 non-primitive cast`

**Câu 6.** `None::<i32>.unwrap()` thì sao?
A. Trả 0  B. Panic: `called 'Option::unwrap()' on a 'None' value`

**Câu 7.** `size_of::<Option<&u32>>()` so với `size_of::<&u32>()`?
A. Lớn hơn  B. Bằng nhau

**Câu 8.** Dùng được `Option` trong firmware `#![no_std]` không?
A. Không  B. Có (`core::option`)

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `enum Option<T> { None, Some(T) }` |
| 2 | **B** | Prelude tự import |
| 3 | **B** | Compiler không biết `T` |
| 4 | **B** | Chỉ có `Debug` |
| 5 | **B** | Phải mở hộp bằng `match`/`if let` |
| 6 | **B** | Đã chạy thử |
| 7 | **B** | Null pointer optimization |
| 8 | **B** | `Option` nằm trong `core` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Định nghĩa | `enum Option<T> { None, Some(T) }`: có hoặc không có giá trị, **thay cho `null`** |
| Tạo | `Some(20)` · `let v: Option<i32> = None;` · `Option::<i32>::None` · có sẵn trong prelude |
| In | `{:?}` (không có `{}`) |
| Lợi ích | Không thể dùng giá trị khi chưa kiểm tra (`as usize` báo lỗi `E0605`) → hết bug quên kiểm tra `-1`/`NULL` |
| Mở hộp | `match` · `if let Some(x)` · `unwrap_or(v)` · `unwrap()` (panic nếu `None`) |
| Bộ nhớ | `Option<&T>` = `&T` (niche) · `Option<u32>` = 8 byte |
| Embedded | `fifo.pop()`, `find_device()`, `try_read()` → `Option` · dùng được trong `no_std` (`core`) |

> 🔑 **Ý quan trọng nhất:** `Option` biến "có thể không có giá trị" từ một **quy ước** (C: `-1`, `NULL`) thành một **kiểu dữ liệu**. Compiler không cho bạn quên kiểm tra.

---

## Bài 73: Option<T> Usage

> Slide: trang 316–317.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Viết hàm trả `Option` cho bài toán thực tế: phần tử **dài nhất** của mảng
- Hiểu `&[&str]`, lý do cần lifetime `'a` khi trả về `&str`
- Hiểu vì sao `longest.is_none() || ... longest.unwrap()` an toàn (short-circuit)
- Xử lý kết quả bằng `match`, `if let`, `unwrap_or`, **let-else**. Viết unit test cho mọi trường hợp

### 1. Đề bài (slide trang 316)
Viết hàm trả về **chuỗi dài nhất** trong mảng các chuỗi. Kiểu trả về là `Option`: **`None`** nếu mảng rỗng, **`Some(longest_string)`** nếu có.

```rust
let strings = ["Apple", "Banana", "Kiwi", "Mango"];
let biggest_item = find_biggest_item(&strings);   // Some("Banana")
```

### 2. Tham số `&[&str]`
- `strings` có kiểu `[&str; 4]` (mảng 4 string slice).
- `&strings` tự chuyển thành **slice** `&[&str]`, giống `[i32; 4]` → `&[i32]` (phần slice) → hàm nhận được mảng **mọi độ dài**.

### 3. Lời giải của bài giảng
```rust
fn find_biggest_item<'a>(strings: &[&'a str]) -> Option<&'a str> {
    let mut longest: Option<&str> = None;
    for item in strings {
        if longest.is_none() || item.len() > longest.unwrap().len() {
            longest = Some(item);
        }
    }
    longest
}
```

**Từng bước** với `["Apple", "Banana", "Kiwi", "Mango"]`:
| item | `longest` trước | Điều kiện | `longest` sau |
|---|---|---|---|
| Apple | `None` | `is_none()` = true | `Some("Apple")` |
| Banana | `Some("Apple")` | 6 > 5 | `Some("Banana")` |
| Kiwi | `Some("Banana")` | 4 > 6? không | giữ nguyên |
| Mango | `Some("Banana")` | 5 > 6? không | giữ nguyên |

**Vì sao `unwrap()` ở đây an toàn?**
- Giảng viên viết 2 nhánh `if` / `else if` trước rồi gộp lại bằng `||`.
- Nhờ **short-circuit** (Bài 36): khi `longest.is_none()` đúng thì vế phải **không được chạy**, nên `unwrap()` chỉ được gọi khi chắc chắn là `Some`.
- `unwrap()` lấy `self` theo giá trị (**tiêu thụ** Option), nhưng `Option<&str>` là kiểu `Copy`, nên `longest` vẫn dùng tiếp được.

**Hai lỗi gặp khi viết** (đã chạy thử):
| Thiếu | Lỗi |
|---|---|
| Lifetime `<'a>` | ⛔ `error[E0106]: missing lifetime specifier` · *"this function's return type contains a borrowed value, but the signature does not say which one of `strings`'s **2 lifetimes** it is borrowed from"* |
| `: Option<&str>` khi khai báo `longest` | ⛔ `error[E0282]: type annotations needed for 'Option<_>'` (`.unwrap().len()` được gọi khi compiler chưa biết `T`) |

**Vì sao cần `'a`?** `&[&str]` chứa **2 reference**: `&` của slice và `&` của từng chuỗi bên trong. Kết quả `&str` mượn từ cái nào? Compiler không tự đoán được, nên phải ghi rõ: kết quả sống cùng **các chuỗi bên trong** (`'a`). Học kỹ ở phần lifetime.

### 4. Mảng rỗng và `unwrap()`
```rust
let empty: [&str; 0] = [];      // phải ghi kiểu: `let empty = [];` → error[E0282]
let biggest_item = find_biggest_item(&empty);   // None
biggest_item.unwrap();
// → panic: called `Option::unwrap()` on a `None` value
```
**Xử lý đúng:**
```rust
match biggest_item {
    Some(v) => println!("longest = {v}"),
    None => println!("array is empty"),
}

if let Some(v) = biggest_item { ... } else { ... }

find_biggest_item(&empty).unwrap_or("none")     // giá trị mặc định
```
**let-else** (bổ sung): lấy giá trị ra, nếu không có thì **thoát sớm**:
```rust
let Some(v) = find_biggest_item(strings) else {
    println!("nothing to print");
    return;                                // nhánh else BẮT BUỘC phải thoát (return/break/panic)
};
println!("longest = {v}");                 // v dùng được ở đây
```
🆚 Giống mẫu "kiểm tra rồi return sớm" (guard clause) trong C: `if (p == NULL) return;`.

### 5. ⚠️ Khi có nhiều chuỗi dài bằng nhau (bổ sung)
Cách "idiomatic" với iterator (xem trước):
```rust
strings.iter().max_by_key(|s| s.len()).copied()
```
**Kết quả khác** vòng lặp khi có chuỗi dài bằng nhau (đã chạy và test):
| Cách | `["Kiwi", "Pear", "Fig"]` |
|---|---|
| Vòng lặp (`>`) | `Some("Kiwi")`: giữ chuỗi **đầu tiên** |
| `max_by_key` | `Some("Pear")`: trả chuỗi **cuối cùng** trong số dài nhất |

Đổi cách viết code có thể đổi kết quả. Đó là lý do cần **unit test** cho trường hợp này.

### 6. Unit test (Section 5)
```rust
#[test] fn empty_array_returns_none() { assert_eq!(None, find_biggest_item(&[])); }
#[test] fn single_item_returns_it() { assert_eq!(Some("Kiwi"), find_biggest_item(&["Kiwi"])); }
#[test] fn normal_case_returns_longest() { ... Some("Banana") ... }
#[test] fn ties_loop_returns_first_iter_returns_last() { ... }
```

> 💡 **Embedded:** cùng một mẫu cho "tìm phần tử tốt nhất, có thể không có":
> - Thiết bị BLE có **RSSI mạnh nhất** sau khi scan: scan không thấy gì thì `None`.
> - **Mẫu ADC lớn nhất** trong buffer: buffer rỗng thì `None`.
> - **Trung bình** của buffer: rỗng thì `None` (thay vì chia cho 0).

### 7. 💻 Code đầy đủ
📄 [projects/s13_73_option_usage/src/main.rs](../projects/s13_73_option_usage/src/main.rs) · chạy: `cargo run -q -p s13_73_option_usage` · test: `cargo test -p s13_73_option_usage`

```rust
//! Section 13 - Bài 73: Option<T> Usage
//! Bài tập: trả về chuỗi DÀI NHẤT trong mảng — None nếu mảng rỗng.
//!
//! Chạy:      cargo run -q -p s13_73_option_usage
//! Chạy test: cargo test -p s13_73_option_usage

/// Bản bài giảng.
/// `<'a>`: chuỗi trả về "sống" cùng các chuỗi trong mảng đầu vào (lifetime — học sau).
/// Không có 'a:
///   ⛔ error[E0106]: missing lifetime specifier
///      help: this function's return type contains a borrowed value, but the signature
///            does not say which one of `strings`'s 2 lifetimes it is borrowed from
fn find_biggest_item<'a>(strings: &[&'a str]) -> Option<&'a str> {
    let mut longest: Option<&str> = None;
    // Bỏ `: Option<&str>`:
    //   ⛔ error[E0282]: type annotations needed for `Option<_>`
    //      (vì .unwrap().len() được gọi khi compiler chưa biết T)
    for item in strings {
        // `||` short-circuit: is_none() đúng → KHÔNG chạy vế phải → unwrap() an toàn
        if longest.is_none() || item.len() > longest.unwrap().len() {
            longest = Some(item);
        }
    }
    longest
}

/// Cách "idiomatic" (xem trước iterator) — CHÚ Ý: khi bằng nhau trả về phần tử CUỐI
fn find_biggest_item_iter<'a>(strings: &[&'a str]) -> Option<&'a str> {
    strings.iter().max_by_key(|s| s.len()).copied()
}

/// Embedded: thiết bị BLE có RSSI mạnh nhất (RSSI âm, càng gần 0 càng mạnh)
fn strongest_device(scan: &[(u8, i8)]) -> Option<(u8, i8)> {
    let mut best: Option<(u8, i8)> = None;
    for &(addr, rssi) in scan {
        match best {
            Some((_, best_rssi)) if best_rssi >= rssi => {} // giữ nguyên
            _ => best = Some((addr, rssi)),
        }
    }
    best
}

fn main() {
    // ── 1. Mảng có dữ liệu ─────────────────────────────────────────
    let strings = ["Apple", "Banana", "Kiwi", "Mango"]; // [&str; 4] → tự thành &[&str]
    let biggest_item = find_biggest_item(&strings);
    println!("[1] biggest_item = {biggest_item:?}");
    println!("[1] unwrap() = {}", biggest_item.unwrap()); // chắc chắn có → unwrap OK

    // ── 2. Mảng rỗng → None ────────────────────────────────────────
    let empty: [&str; 0] = []; // phải ghi kiểu: `let empty = [];` → error[E0282]
    let biggest_item = find_biggest_item(&empty);
    println!("[2] biggest_item = {biggest_item:?}");
    // biggest_item.unwrap()
    //     → panic: called `Option::unwrap()` on a `None` value

    // ── 3. Xử lý an toàn ───────────────────────────────────────────
    match biggest_item {
        Some(v) => println!("[3] match: longest = {v}"),
        None => println!("[3] match: array is empty"),
    }
    if let Some(v) = find_biggest_item(&strings) {
        println!("[3] if let: longest = {v}");
    } else {
        println!("[3] if let: array is empty");
    }
    println!(
        "[3] unwrap_or: {}",
        find_biggest_item(&empty).unwrap_or("none")
    );
    print_longest(&strings);
    print_longest(&empty);

    // ── 4. Khi có nhiều chuỗi dài bằng nhau ────────────────────────
    let ties = ["Kiwi", "Pear", "Fig"];
    println!(
        "[4] ties {ties:?}: loop → {:?}, max_by_key → {:?}",
        find_biggest_item(&ties),
        find_biggest_item_iter(&ties)
    );

    // ── 5. Embedded: thiết bị BLE mạnh nhất ────────────────────────
    let scan = [(0x11, -80), (0x22, -45), (0x33, -60)];
    println!("[5] strongest = {:?}", strongest_device(&scan));
    println!("[5] empty scan → {:?}", strongest_device(&[]));
}

/// let-else: lấy giá trị ra, hoặc return sớm
fn print_longest(strings: &[&str]) {
    let Some(v) = find_biggest_item(strings) else {
        println!("[3] let-else: nothing to print");
        return;
    };
    println!("[3] let-else: longest = {v}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_array_returns_none() {
        assert_eq!(None, find_biggest_item(&[]));
    }

    #[test]
    fn single_item_returns_it() {
        assert_eq!(Some("Kiwi"), find_biggest_item(&["Kiwi"]));
    }

    #[test]
    fn normal_case_returns_longest() {
        assert_eq!(
            Some("Banana"),
            find_biggest_item(&["Apple", "Banana", "Kiwi", "Mango"])
        );
    }

    #[test]
    fn ties_loop_returns_first_iter_returns_last() {
        let ties = ["Kiwi", "Pear", "Fig"];
        assert_eq!(Some("Kiwi"), find_biggest_item(&ties));
        assert_eq!(Some("Pear"), find_biggest_item_iter(&ties));
    }

    #[test]
    fn strongest_device_cases() {
        assert_eq!(None, strongest_device(&[]));
        assert_eq!(
            Some((0x22, -45)),
            strongest_device(&[(0x11, -80), (0x22, -45), (0x33, -60)])
        );
    }
}
```

**Output:**
```
[1] biggest_item = Some("Banana")
[1] unwrap() = Banana
[2] biggest_item = None
[3] match: array is empty
[3] if let: longest = Banana
[3] unwrap_or: none
[3] let-else: longest = Banana
[3] let-else: nothing to print
[4] ties ["Kiwi", "Pear", "Fig"]: loop → Some("Kiwi"), max_by_key → Some("Pear")
[5] strongest = Some((34, -45))
[5] empty scan → None
```
> 📝 `strongest = Some((34, -45))`: `{:?}` in địa chỉ ở hệ 10 (`0x22` = 34).

**Output** `cargo test -p s13_73_option_usage`:
```
running 5 tests
test tests::normal_case_returns_longest ... ok
test tests::empty_array_returns_none ... ok
test tests::single_item_returns_it ... ok
test tests::strongest_device_cases ... ok
test tests::ties_loop_returns_first_iter_returns_last ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### 🏋️ Bài tập
**Bài 1 (embedded):** `fn max_sample(buf: &[u16]) -> Option<u16>`: mẫu ADC lớn nhất, `None` nếu buffer rỗng. Dùng đúng mẫu `is_none() || ... unwrap()` của bài.
- **Lời giải:**
  ```rust
  fn max_sample(buf: &[u16]) -> Option<u16> {
      let mut max: Option<u16> = None;
      for &s in buf {
          if max.is_none() || s > max.unwrap() {
              max = Some(s);
          }
      }
      max
  }
  ```
  Output thật:
  ```
  [73-1] max_sample = Some(4095), empty → None
  ```

**Bài 2 (embedded):** `fn average(buf: &[u16]) -> Option<f32>`: trung bình, `None` nếu rỗng (không chia cho 0).
- **Lời giải:**
  ```rust
  fn average(buf: &[u16]) -> Option<f32> {
      if buf.is_empty() {
          return None;
      }
      let mut sum: u32 = 0;                 // cộng dồn bằng u32 để không tràn u16
      for &s in buf {
          sum += u32::from(s);
      }
      Some(sum as f32 / buf.len() as f32)
  }
  ```
  Output thật:
  ```
  [73-2] average = Some(250.25), empty → None
  ```

### ❓ Quiz
**Câu 1.** Mảng rỗng thì `find_biggest_item` trả gì?
A. `Some("")`  B. `None`

**Câu 2.** Trong `longest.is_none() || item.len() > longest.unwrap().len()`, vì sao `unwrap()` không panic?
A. Vì `unwrap` không bao giờ panic  B. Short-circuit: `is_none()` đúng thì vế phải không chạy

**Câu 3.** `fn f(strings: &[&str]) -> Option<&str>` báo lỗi gì?
A. `E0106 missing lifetime specifier`  B. Không lỗi

**Câu 4.** `let empty = [];` thì sao?
A. OK  B. ⛔ `E0282`: phải ghi kiểu, vd `[&str; 0]`

**Câu 5.** `["Kiwi", "Pear"]` với `max_by_key(|s| s.len())` trả?
A. `Kiwi`  B. `Pear` (phần tử cuối trong số dài nhất)

**Câu 6.** `let Some(v) = opt else { ... };`: nhánh `else` phải làm gì?
A. Gì cũng được  B. Phải thoát (`return`, `break`, `panic!`...)

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Đúng yêu cầu đề |
| 2 | **B** | `\|\|` short-circuit (Bài 36) |
| 3 | **A** | 2 lifetime ở input, compiler không chọn được |
| 4 | **B** | Không biết kiểu phần tử |
| 5 | **B** | Đã test (`ties_loop_returns_first_iter_returns_last`) |
| 6 | **B** | Nếu không thì `v` không có giá trị để dùng tiếp |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Mẫu bài toán | "Tìm phần tử tốt nhất, có thể không có" → trả `Option<T>` |
| Tham số | `&[&str]`: mảng tự chuyển thành slice · trả `&str` thì cần `<'a>` (`E0106`) |
| Vòng lặp | `if best.is_none() \|\| x > best.unwrap() { best = Some(x) }`: an toàn nhờ short-circuit |
| Mở hộp | `match` · `if let` · `unwrap_or(..)` · **let-else** `let Some(v) = .. else { return; };` |
| `unwrap()` | `None` thì panic: chỉ dùng khi chắc chắn có giá trị |
| Bẫy | `max_by_key` trả phần tử **cuối** khi bằng nhau, vòng lặp `>` trả phần tử **đầu** → cần test |
| Test | rỗng · 1 phần tử · bình thường · bằng nhau |

> 🔑 **Ý quan trọng nhất:** hàm "tìm kiếm / lớn nhất / trung bình" luôn có trường hợp **không có kết quả** (input rỗng). Trả `Option` buộc người gọi nghĩ tới trường hợp đó, và unit test kiểm chứng nó.

---

## Bài 88: Enum Result<T, E>

> 📝 Trên Udemy bài này đứng **sau** các bài về Vector/HashMap. Nhưng nội dung nối tiếp `Option` (*"In the previous video, you saw the option enum"*) và khép lại chủ đề enum, nên được đặt ở đây. Bài giảng ngắn, chỉ **giới thiệu**. Xử lý lỗi chi tiết (`?`, lan truyền lỗi...) là ở section sau.
>
> Slide: trang 318 ("The 'Result' enum type"), 320.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Phân biệt `Option` (có/không có giá trị) với `Result` (thành công / **thất bại kèm lý do**)
- Viết hàm trả `Result<T, E>`, với `E` là `String` hoặc **enum lỗi tự định nghĩa**
- Xử lý `Result` bằng `match` / `if let`. Biết `unwrap` / `expect` panic khi gặp `Err`
- Hiểu vì sao bỏ qua `Result` sẽ bị cảnh báo (`#[must_use]`)

### 1. `Result<T, E>` là gì?
Docs: *"Result is a type used for returning and propagating errors"*: kiểu dùng để **trả về và truyền lỗi**.
```rust
enum Result<T, E> {
    Ok(T),     // thành công, kèm giá trị kiểu T
    Err(E),    // thất bại, kèm thông tin lỗi kiểu E
}
```
- Generic theo **2 kiểu**: `T` (kiểu kết quả khi thành công) và `E` (kiểu lỗi).
- Giống `Option`, cả `Result` lẫn `Ok`, `Err` đều nằm trong **prelude**: viết thẳng `Ok(..)` / `Err(..)`, không cần `Result::Ok(..)` hay `use`.

| | `Option<T>` | `Result<T, E>` |
|---|---|---|
| Variant | `Some(T)` / `None` | `Ok(T)` / `Err(E)` |
| Ý nghĩa | Có hoặc **không có** giá trị | **Thành công** hoặc **thất bại kèm lý do** |
| Trường hợp "xấu" mang gì? | Không mang gì (`None`) | Mang **thông tin lỗi** (`E`) |
| Ví dụ | Tìm phần tử (có thể không thấy) | Parse chuỗi, đọc file, giao tiếp I2C (có thể lỗi) |

```
Option:  tìm "x"  ──► Some(3)          | None              ← "không có", không cần lý do
Result:  "abc".parse() ──► Ok(42)      | Err(InvalidDigit)  ← "hỏng", và hỏng VÌ SAO
```

### 2. Hàm trả `Result`
```rust
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("division by zero"))
    } else {
        Ok(a / b)
    }
}

match divide(10, 0) {
    Ok(q) => println!("= {q}"),
    Err(e) => println!("error: {e}"),       // error: division by zero
}
```
Giống `Option`:
- In bằng `{:?}` (không có `Display`: `E0277`).
- `let r = Ok(5);` → ⛔ `error[E0282]: type annotations needed for 'Result<i32, _>'`: compiler biết `T = i32` nhưng chưa biết `E`.

### 3. ⭐ Lỗi là enum: biết chính xác lỗi gì
Dùng `String` làm lỗi thì tiện, nhưng người gọi chỉ đọc được **chữ**. Dùng **enum** thì người gọi xử lý được **từng loại lỗi**:
```rust
#[derive(Debug, PartialEq)]
enum SensorError {
    NotConnected,      // raw = 0
    OutOfRange(u16),   // vượt 12-bit, kèm giá trị thô
    Saturated,         // raw = 0x0FFF
}

fn read_temperature(raw: u16) -> Result<f32, SensorError> {
    match raw {
        0 => Err(SensorError::NotConnected),
        0x0FFF => Err(SensorError::Saturated),
        1..=0x0FFE => Ok(-40.0 + f32::from(raw) * 165.0 / 4095.0),
        _ => Err(SensorError::OutOfRange(raw)),
    }
}

match read_temperature(raw) {
    Ok(t) => display(t),
    Err(SensorError::NotConnected) => show_icon("check wiring"),
    Err(SensorError::Saturated) => ...,
    Err(SensorError::OutOfRange(v)) => log(v),
}
```
`match` phải xử lý **mọi** variant lỗi. Thêm một loại lỗi mới mà quên xử lý thì compiler báo (Bài 33).

### 4. Thư viện chuẩn: đã gặp `Result` từ Bài 26
| Hàm | Thành công | Thất bại |
|---|---|---|
| `"42".parse::<u32>()` | `Ok(42)` | `"abc"` → `Err(ParseIntError { kind: InvalidDigit })` |
| `u8::try_from(200_i32)` | `Ok(200)` | `300` → `Err(TryFromIntError(PosOverflow))` |
| `io::stdin().read_line(..)` | `Ok(số byte)` | lỗi I/O |

**`expect` / `unwrap` ở Bài 26 chính là "mở hộp `Result`, gặp `Err` thì panic":**
```
"abc".parse::<u32>().unwrap()
→ panic: called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }

u8::try_from(300).expect("value too big for u8")
→ panic: value too big for u8: TryFromIntError(PosOverflow)
```
`u8::try_from(x)` là bản **an toàn** của `x as u8` (Bài 14): `as` âm thầm cắt bit (`300 as u8 = 44`), còn `try_from` trả `Err`.

### 5. Không được lờ `Result` đi
```rust
divide(10, 0);      // gọi mà không dùng kết quả
// ⚠️ warning: unused `Result` that must be used
//    note: this `Result` may be an `Err` variant, which should be handled
//    help: use `let _ = ...` to ignore the resulting value
```
`Result` được đánh dấu **`#[must_use]`**: compiler nhắc khi bạn **quên** kiểm tra lỗi. Muốn cố ý bỏ qua thì viết rõ `let _ = divide(10, 0);`.

🆚 **So với C:**
```c
int i2c_write(uint8_t addr, const uint8_t *buf, size_t len);   // trả 0 = OK, <0 = lỗi
i2c_write(0x48, buf, 2);                // ❌ bỏ qua mã lỗi → compile im lặng
int fd = open("x", O_RDONLY);           // lỗi → -1, lý do nằm trong errno (biến toàn cục)
```
| C | Rust |
|---|---|
| Mã trả về `int` (0 / -1 / -EIO...), dễ lờ đi | `Result<T, E>` + cảnh báo `must_use` |
| Lý do lỗi nằm ở `errno` toàn cục (bị ghi đè nếu gọi hàm khác) | Lý do lỗi nằm **trong** giá trị `Err(e)` |
| Kết quả qua con trỏ out `int *out` | Kết quả nằm trong `Ok(v)` |
| Đọc kết quả khi đang lỗi → rác | Không lấy được `v` khi chưa kiểm tra `Ok` |

> 💡 **Embedded:**
> - Trong HAL Rust (crate `embedded-hal`), hầu hết thao tác phần cứng trả `Result`: `i2c.write(addr, &buf)` → `Result<(), Error>`. `()` nghĩa là "thành công, không có dữ liệu trả về".
> - API **non-blocking** dùng `nb::Result`: lỗi đặc biệt `WouldBlock` nghĩa là "chưa xong, gọi lại sau" (vd UART chưa có byte).
> - Chuyển mã lỗi kiểu C (từ thanh ghi status, từ thư viện C) thành `enum` lỗi giúp code phía trên `match` được từng trường hợp (Bài tập 2).

**Xem trước:** toán tử **`?`** (`let v = s.parse::<u32>()?;`) để **lan truyền lỗi** lên hàm gọi trong một ký tự. Section sau học kỹ.

### 6. 💻 Code đầy đủ
📄 [projects/s13_88_result/src/main.rs](../projects/s13_88_result/src/main.rs) · chạy: `cargo run -q -p s13_88_result`

```rust
//! Section 13 - Bài 88: Enum Result<T, E> (giới thiệu)
//! Chạy: cargo run -q -p s13_88_result
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── Kiểu lỗi tự định nghĩa bằng enum ────────────────────────────────
#[derive(Debug, PartialEq)]
enum SensorError {
    NotConnected,    // raw = 0x0000
    OutOfRange(u16), // giá trị thô vượt giới hạn ADC 12-bit
    Saturated,       // raw = 0x0FFF
}

/// Chia số nguyên — lỗi khi chia cho 0
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("division by zero")) // Err(..) — có sẵn trong prelude
    } else {
        Ok(a / b) // Ok(..)
    }
}

/// Đổi giá trị ADC thô (12-bit) → nhiệt độ °C: 0..4095 ↔ -40..125 °C
fn read_temperature(raw: u16) -> Result<f32, SensorError> {
    match raw {
        0 => Err(SensorError::NotConnected),
        0x0FFF => Err(SensorError::Saturated),
        1..=0x0FFE => Ok(-40.0 + f32::from(raw) * 165.0 / 4095.0),
        _ => Err(SensorError::OutOfRange(raw)),
    }
}

fn main() {
    // ── 1. Tạo và in Result ─────────────────────────────────────────
    let ok: Result<i32, String> = Ok(5);
    let err: Result<i32, String> = Err("bad".to_string());
    println!("[1] ok = {ok:?}, err = {err:?}"); // chỉ có Debug, không có Display
    // let r = Ok(5);
    //     ⛔ error[E0282]: type annotations needed for `Result<i32, _>`  (chưa biết E)

    // ── 2. Hàm trả Result + xử lý bằng match ────────────────────────
    for (a, b) in [(10, 2), (10, 0)] {
        match divide(a, b) {
            Ok(q) => println!("[2] {a} / {b} = {q}"),
            Err(e) => println!("[2] {a} / {b} → error: {e}"),
        }
    }
    // divide(10, 0);   (bỏ qua kết quả)
    //     ⚠️ warning: unused `Result` that must be used
    //        note: this `Result` may be an `Err` variant, which should be handled

    // ── 3. Lỗi là enum → biết CHÍNH XÁC lỗi gì ──────────────────────
    for raw in [2048_u16, 0, 0x0FFF, 5000] {
        match read_temperature(raw) {
            Ok(t) => println!("[3] raw {raw:#06X} → {t:.1} °C"),
            Err(SensorError::NotConnected) => println!("[3] raw {raw:#06X} → sensor not connected"),
            Err(SensorError::Saturated) => println!("[3] raw {raw:#06X} → ADC saturated"),
            Err(SensorError::OutOfRange(v)) => println!("[3] raw {raw:#06X} → out of range ({v})"),
        }
    }
    if let Ok(t) = read_temperature(1000) {
        println!("[3] if let Ok: {t:.1} °C");
    }

    // ── 4. Thư viện chuẩn cũng trả Result ───────────────────────────
    println!("[4] \"42\".parse::<u32>()  = {:?}", "42".parse::<u32>());
    println!("[4] \"abc\".parse::<u32>() = {:?}", "abc".parse::<u32>());
    println!("[4] u8::try_from(200) = {:?}", u8::try_from(200_i32));
    println!("[4] u8::try_from(300) = {:?}", u8::try_from(300_i32));
    // "abc".parse::<u32>().unwrap()
    //     → panic: called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
    // u8::try_from(300).expect("value too big for u8")
    //     → panic: value too big for u8: TryFromIntError(PosOverflow)

    // ── 5. Một vài method (xem trước) ───────────────────────────────
    let r = divide(9, 3);
    println!(
        "[5] is_ok = {}, is_err = {}, unwrap_or(0) cho lỗi = {}, .ok() = {:?}",
        r.is_ok(),
        r.is_err(),
        divide(1, 0).unwrap_or(0),
        divide(1, 0).ok() // Result → Option (mất thông tin lỗi)
    );
}
```

**Output:**
```
[1] ok = Ok(5), err = Err("bad")
[2] 10 / 2 = 5
[2] 10 / 0 → error: division by zero
[3] raw 0x0800 → 42.5 °C
[3] raw 0x0000 → sensor not connected
[3] raw 0x0FFF → ADC saturated
[3] raw 0x1388 → out of range (5000)
[3] if let Ok: 0.3 °C
[4] "42".parse::<u32>()  = Ok(42)
[4] "abc".parse::<u32>() = Err(ParseIntError { kind: InvalidDigit })
[4] u8::try_from(200) = Ok(200)
[4] u8::try_from(300) = Err(TryFromIntError(PosOverflow))
[5] is_ok = true, is_err = false, unwrap_or(0) cho lỗi = 0, .ok() = None
```

### 🏋️ Bài tập
**Bài 1:** `fn parse_percent(s: &str) -> Result<u8, String>`: chuỗi → phần trăm `0..=100`. Lỗi khi không phải số **hoặc** lớn hơn 100.
- **Lời giải:**
  ```rust
  fn parse_percent(s: &str) -> Result<u8, String> {
      match s.trim().parse::<u8>() {
          Ok(p) if p <= 100 => Ok(p),
          Ok(p) => Err(format!("{p} is greater than 100")),
          Err(e) => Err(format!("'{}' is not a number ({e})", s.trim())),
      }
  }
  ```
  Output thật:
  ```
  [88-1] "75" → Ok(75)
  [88-1] " 100\n" → Ok(100)
  [88-1] "150" → Err("150 is greater than 100")
  [88-1] "abc" → Err("'abc' is not a number (invalid digit found in string)")
  [88-1] "" → Err("'' is not a number (cannot parse integer from empty string)")
  ```
  Lỗi `ParseIntError` có `Display`, nên in bằng `{e}` ra câu dễ đọc (*"invalid digit found in string"*).

**Bài 2 (embedded):** thư viện C trả mã lỗi `u8`: `0` = OK, `1` = NACK, `2` = bus busy, `3` = timeout, khác là unknown. Viết `fn i2c_status_to_result(code: u8) -> Result<(), I2cError>`.
- **Lời giải:**
  ```rust
  #[derive(Debug, PartialEq)]
  enum I2cError { Nack, BusBusy, Timeout, Unknown(u8) }

  fn i2c_status_to_result(code: u8) -> Result<(), I2cError> {
      match code {
          0 => Ok(()),                    // () = thành công, không có dữ liệu
          1 => Err(I2cError::Nack),
          2 => Err(I2cError::BusBusy),
          3 => Err(I2cError::Timeout),
          other => Err(I2cError::Unknown(other)),
      }
  }
  ```
  Output thật:
  ```
  [88-2] code 0 → Ok(())
  [88-2] code 1 → Err(Nack)
  [88-2] code 3 → Err(Timeout)
  [88-2] code 9 → Err(Unknown(9))
  ```

### ❓ Quiz
**Câu 1.** Khác biệt chính giữa `Option` và `Result`?
A. `Result` mang **lý do lỗi** (`Err(E)`), `Option` chỉ báo có/không  B. Không khác

**Câu 2.** Có cần `use std::result::Result;` để viết `Ok(5)` không?
A. Có  B. Không, có trong prelude

**Câu 3.** `"abc".parse::<u32>().unwrap()` thì sao?
A. Trả 0  B. Panic: `called 'Result::unwrap()' on an 'Err' value: ParseIntError { kind: InvalidDigit }`

**Câu 4.** Gọi `divide(10, 0);` mà không dùng kết quả?
A. Không có gì  B. ⚠️ `unused 'Result' that must be used`

**Câu 5.** `u8::try_from(300_i32)` trả gì?
A. `Ok(44)`  B. `Err(TryFromIntError(PosOverflow))`

**Câu 6.** `Result<(), I2cError>`: `Ok(())` nghĩa là gì?
A. Lỗi rỗng  B. Thành công, không có dữ liệu trả về

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Absence vs failure-with-reason |
| 2 | **B** | `Result`, `Ok`, `Err` đều trong prelude |
| 3 | **B** | Đã chạy thử |
| 4 | **B** | `Result` có `#[must_use]` |
| 5 | **B** | Bản an toàn của `as u8` (`300 as u8` = 44) |
| 6 | **B** | `()` = unit (Bài 32) |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Định nghĩa | `enum Result<T, E> { Ok(T), Err(E) }`: thành công kèm `T`, thất bại kèm `E` |
| Prelude | `Result`, `Ok`, `Err` dùng thẳng |
| Kiểu lỗi | `String` (đơn giản) · **enum** (xử lý được từng loại lỗi) |
| Xử lý | `match` / `if let Ok(v)` · `unwrap` / `expect` panic khi `Err` |
| `must_use` | Bỏ qua `Result` thì có warning. Cố ý bỏ qua: `let _ = ...;` |
| So với C | Không còn mã lỗi `int` bị lờ đi hay `errno` toàn cục |
| Embedded | HAL trả `Result<(), Error>` · `nb::Result` (`WouldBlock`) · mã lỗi C → enum |
| Sắp học | Toán tử `?` để lan truyền lỗi |

> 🔑 **Ý quan trọng nhất:** `Option` = "có thể **không có**", `Result` = "có thể **hỏng**, và hỏng vì sao". Cả hai biến điều C chỉ có thể *quy ước* thành thứ **compiler kiểm tra**.

---

## 🏁 Tổng kết Section 13: Enums

| Chủ đề | Nhớ gì |
|---|---|
| Định nghĩa | `enum Tên { A, B(u32), C { x: i32 } }`: giá trị là **đúng một** variant · tên `UpperCamelCase` |
| Dữ liệu đi kèm | Tuple `B(u32, i32)` · có tên `C { speed: u32 }` · struct `D(Point)` · không dữ liệu `A` |
| Bản chất | **Tagged union an toàn**: tag + dữ liệu luôn khớp · kích thước = tag + variant lớn nhất + padding |
| C-like | `#[repr(u8)] enum Reg { CTRL = 0x20 }` · `as u8` (chỉ với enum không dữ liệu) |
| So sánh | `==` cần `#[derive(PartialEq)]` (cả kiểu bên trong) · kiểm tra variant: `matches!(v, E::X { .. })` |
| Method | `impl Enum { fn new_..() -> Self; fn area(&self); fn translate(&mut self) }` · thân thường là `match self` · kiểu trả về là enum, **không phải variant** (`E0573`) |
| Pattern | Giá trị cụ thể · `_` · `..` · `@` · range · guard · `match &e` để không move · phải exhaustive (`E0004`) |
| `Option<T>` | `Some(T)` / `None`: thay `null` / `-1` · `Option<&T>` = `&T` (niche) · có trong `core` (no_std) |
| `Result<T, E>` | `Ok(T)` / `Err(E)`: thay mã lỗi `int` + `errno` · `#[must_use]` · lỗi nên là enum |
| Mở hộp | `match` · `if let` · let-else · `unwrap_or` · `unwrap` / `expect` (panic) |
| Embedded | State machine (enum có dữ liệu + `fn next(self, ev)`) · parser `from_byte -> Option<Cmd>` · thanh ghi `#[repr(u8)]` · HAL trả `Result` |

> 🔑 **Ý chính của cả section:** enum + `match` cho phép mô tả **mọi trạng thái hợp lệ** của dữ liệu ngay trong kiểu, và compiler bắt bạn **xử lý từng trạng thái**, kể cả "không có" (`Option`) và "bị lỗi" (`Result`).

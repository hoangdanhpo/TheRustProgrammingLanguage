# Section 12: Structs

> Slide: `rust-part-1-...pdf` trang 259–293 (phần "11) Structure" trong mục lục PDF; số section trên Udemy lớn hơn 1).

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 61 | Creating and Initializing a struct | [Bài 61](#bài-61-creating-and-initializing-a-struct) | [s12_61_struct_basics](../projects/s12_61_struct_basics/src/main.rs) |
| 62 | Is struct 'move' or 'copy'? | [Bài 62](#bài-62-is-struct-move-or-copy) | [s12_62_struct_move_copy](../projects/s12_62_struct_move_copy/src/main.rs) |
| 63 | Struct and Default trait | [Bài 63](#bài-63-struct-and-default-trait) | [s12_63_struct_default](../projects/s12_63_struct_default/src/main.rs) |
| 64 | Tuple struct and Unit struct | [Bài 64](#bài-64-tuple-struct-and-unit-struct) | [s12_64_tuple_unit_struct](../projects/s12_64_tuple_unit_struct/src/main.rs) |
| 65 | Writing Struct methods | [Bài 65](#bài-65-writing-struct-methods) | [s12_65_struct_methods](../projects/s12_65_struct_methods/src/main.rs) |
| 66 | Associated function as Constructor of a Struct | [Bài 66](#bài-66-associated-function-as-constructor-of-a-struct) | [s12_66_constructor](../projects/s12_66_constructor/src/main.rs) |
| 67 | Pattern matching with Struct | [Bài 67](#bài-67-pattern-matching-with-struct) | [s12_67_struct_patterns](../projects/s12_67_struct_patterns/src/main.rs) |
| 68 | ref and @ usage in pattern matching with Struct | [Bài 68](#bài-68-ref-and--usage-in-pattern-matching-with-struct) | [s12_68_struct_ref_at](../projects/s12_68_struct_ref_at/src/main.rs) |

➡️ [Tổng kết Section 12](#-tổng-kết-section-12-structs)

---

## Bài 61: Creating and Initializing a struct

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Định nghĩa struct có field đặt tên, theo đúng quy ước đặt tên
- Tạo instance (khởi tạo **mọi** field, bằng **tên**) và truy cập field bằng `.`
- Hiểu mutability áp dụng cho **cả** instance
- Biết bố cục bộ nhớ, padding và `#[repr(C)]` cho embedded

### 1. Struct là gì?
**Struct** là kiểu dữ liệu **do người dùng định nghĩa**: gom nhiều dữ liệu liên quan, **có thể khác kiểu**, thành **một đơn vị**, truy cập qua **tên field**.

Ví dụ trong bài giảng: một đối tượng *Person* có các **thuộc tính** (attribute) như tên, tuổi, địa chỉ. **Hành vi** (method) sẽ học ở Bài 65.
```
           Person
┌──────────────────────────┐
│ name    : String         │
│ age     : u32            │
│ address : String         │
└──────────────────────────┘
```

**Ba loại struct** (slide 262):
| Loại | Ví dụ | Bài |
|---|---|---|
| **Named struct**: field có tên | `struct Person { name: String }` | 61 |
| **Tuple struct**: field không tên | `struct Point(i32, i32);` | 64 |
| **Unit struct**: không có field | `struct Marker;` | 64 |

### 2. Định nghĩa struct
```rust
struct Person {
    name: String,      // tên: kiểu,
    age: u32,
    address: String,   // dấu phẩy sau field cuối: được phép (rustfmt luôn thêm)
}                      // KHÔNG có `;` sau dấu }
```
| Quy tắc | Sai thì sao (đã chạy thử) |
|---|---|
| Kiểu của field **bắt buộc**, không suy luận | `struct Person { name, age: u32 }` → ⛔ `error: expected ':', found ','` |
| Không có `;` sau `}` | `struct Person { age: u32 };` → ⛔ `error: expected item, found ';'` |
| Tên struct: **UpperCamelCase** (`SensorData`, `User`, `CustomerDb`) | `struct sensor_data` → ⚠️ `type 'sensor_data' should have an upper camel case name` |
| Tên field: **snake_case** | `Temperature: f32` → ⚠️ `structure field 'Temperature' should have a snake case name` |

🆚 **So với C:**
```c
struct Person {              typedef struct {            // C: muốn bỏ chữ `struct` khi dùng
    char name[32];               ...                     // phải typedef
    uint32_t age;            } Person;
};                           // ← C CẦN dấu ;
```
Rust: tên struct **là** tên kiểu luôn, không cần `typedef`. Sau `}` **không** có `;`.

### 3. Tạo instance và truy cập field
```rust
let person = Person {
    name: String::from("Alice"),
    age: 25,
    address: String::from("123 Main St"),
};                                          // kiểu của person: Person (tự suy ra)
println!("Name: {}", person.name);          // truy cập bằng dấu chấm
```
| Quy tắc | Sai thì sao (đã chạy thử) |
|---|---|
| Phải khởi tạo **đủ mọi** field | Thiếu `address` → ⛔ `error[E0063]: missing field 'address' in initializer of 'Person'` |
| Phải ghi **tên** field | `Person { String::from("A"), 25, ... }` → ⛔ `error: expected one of ',', ':', or '}'` |
| Thứ tự field **không quan trọng** | `Person { age: 36, address: ..., name: ... }` ✅ |

(Muốn khởi tạo nhanh nhiều field thì dùng `Default` và struct update syntax, Bài 63.)

🆚 **So với C:**
| | C | Rust |
|---|---|---|
| Khởi tạo theo vị trí | `struct Person p = {"Alice", 25};` ✅ | ❌ không có |
| Khởi tạo theo tên | `struct Person p = {.age = 25, .name = "Alice"};` (C99 designated initializer) | `Person { age: 25, name: ... }`: luôn là cách này |
| Thiếu field | ✅ compile, field còn lại = **0** (hoặc **rác** nếu là biến local không khởi tạo) | ⛔ **lỗi compile** |

### 4. Mutability: theo **cả** instance
```rust
let mut user = Person { ... };   // `mut` → MỌI field đều sửa được
user.age += 1;
```
| Code | Kết quả (đã chạy thử) |
|---|---|
| `let p = Person {..}; p.age = 2;` | ⛔ `error[E0594]: cannot assign to 'p.age', as 'p' is not declared as mutable` |
| `struct Person { mut age: u32 }` | ⛔ `error: expected '(', found 'age'`: **không có** `mut` riêng cho từng field |

🆚 C cho phép `const` từng field (`struct { const int id; int value; }`). Rust **không**: mutability thuộc về **biến**, không thuộc về field.

### 5. In struct?
`println!("{}", person)` bị lỗi, vì struct chưa có `Display` hay `Debug`. Cần `#[derive(Debug)]` (Bài 62).

### 6. ⭐ Embedded: bố cục bộ nhớ, padding, `#[repr(C)]` (bổ sung)
```rust
struct SensorData { id: u8, temperature: f32, timestamp: u32 }   // gom dữ liệu 1 lần đo
```
Đo bằng `size_of` (đã chạy thử, máy 64-bit):
| Struct | Kích thước | Vì sao |
|---|---|---|
| `{ a: u8, b: u32, c: u8 }`, mặc định | **8** byte | Rust **được phép sắp xếp lại** field: `b, a, c` + 2 byte padding |
| Cùng struct, có `#[repr(C)]` | **12** byte | Giữ **đúng thứ tự** như C: `a` + 3 pad + `b` + `c` + 3 pad |
| `Person` (2 `String` + `u32`) | 56 byte | 24 + 24 + 4 + 4 pad (`String` = ptr + len + cap) |
| `SensorData` | 12 byte | |

```
#[repr(C)] { u8, u32, u8 }:          Rust mặc định (có thể sắp lại):
┌──┬────────┬────────────┬──┬────────┐   ┌────────────┬──┬──┬─────┐
│a │ pad×3  │     b      │c │ pad×3  │   │     b      │a │c │pad×2│
└──┴────────┴────────────┴──┴────────┘   └────────────┴──┴──┴─────┘
  12 byte                                   8 byte
```
> 💡 **Embedded:** khi struct phải **khớp chính xác** một bố cục ngoài (map thanh ghi ngoại vi, header gói tin, gọi hàm C qua FFI, dữ liệu gửi qua DMA), **bắt buộc** dùng `#[repr(C)]`. Thiếu nó thì compiler có thể đổi thứ tự field, và offset sẽ không còn khớp datasheet.

### 7. 💻 Code đầy đủ
📄 [projects/s12_61_struct_basics/src/main.rs](../projects/s12_61_struct_basics/src/main.rs) · chạy: `cargo run -q -p s12_61_struct_basics`

```rust
//! Section 12 - Bài 61: Creating and Initializing a struct
//! Chạy: cargo run -q -p s12_61_struct_basics
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::mem::{align_of, size_of};

// ── 1. Định nghĩa struct (named-field struct) ───────────────────────
// Tên struct: UpperCamelCase · tên field: snake_case
// Mỗi field: `tên: kiểu,` — kiểu BẮT BUỘC, không suy luận
// Sau dấu `}` KHÔNG có `;`
struct Person {
    name: String,
    age: u32,
    address: String,
}
// struct Person { name, age: u32 }
//     ⛔ error: expected `:`, found `,`          (thiếu kiểu)
// struct Person { age: u32 };
//     ⛔ error: expected item, found `;`

// ── Embedded: gom dữ liệu cảm biến thành một kiểu ────────────────────
struct SensorData {
    id: u8,
    temperature: f32,
    timestamp: u32,
}

// ── Bố cục bộ nhớ: Rust tự sắp xếp lại field, #[repr(C)] giữ đúng thứ tự C ─
#[allow(dead_code)] // chỉ dùng để đo kích thước
struct LayoutRust {
    a: u8,
    b: u32,
    c: u8,
}

#[allow(dead_code)]
#[repr(C)] // bố cục GIỐNG HỆT struct C: dùng cho FFI, map thanh ghi
struct LayoutC {
    a: u8,
    b: u32,
    c: u8,
}

fn main() {
    // ── 2. Tạo instance: PHẢI khởi tạo đủ MỌI field, bằng TÊN ─────────
    let person = Person {
        name: String::from("Alice"),
        age: 25,
        address: String::from("123 Main St"),
    };
    // let p = Person { name: String::from("A"), age: 1 };
    //     ⛔ error[E0063]: missing field `address` in initializer of `Person`
    // let p = Person { String::from("A"), 25, String::from("x") };
    //     ⛔ error: expected one of `,`, `:`, or `}` — không khởi tạo theo vị trí

    // ── 3. Truy cập field bằng dấu chấm ──────────────────────────────
    println!("[3] Name: {}", person.name);
    println!("[3] Age: {}", person.age);
    println!("[3] Address: {}", person.address);

    // Thứ tự field khi khởi tạo KHÔNG quan trọng
    let user = Person {
        age: 36,
        address: String::from("Bengaluru"),
        name: "Kiran".to_string(),
    };
    println!("[3] {} ({} tuổi) — {}", user.name, user.age, user.address);

    // ── 4. Mutability: theo CẢ instance, không theo từng field ───────
    let mut user = user; // let mut → MỌI field đều sửa được
    user.age += 1;
    println!("[4] Sinh nhật: {} tuổi", user.age);
    // let p = Person { ... }; p.age = 2;
    //     ⛔ error[E0594]: cannot assign to `p.age`, as `p` is not declared as mutable
    // struct Person { mut age: u32 }
    //     ⛔ error: expected `(`, found `age`   (không có `mut` cho từng field)

    // ── 5. Embedded: SensorData ──────────────────────────────────────
    let reading = SensorData {
        id: 3,
        temperature: 26.5,
        timestamp: 120_000,
    };
    println!(
        "[5] sensor #{} = {:.1} °C @ {} ms",
        reading.id, reading.temperature, reading.timestamp
    );

    // ── 6. Kích thước & padding ──────────────────────────────────────
    println!(
        "[6] {{u8, u32, u8}}: Rust = {} byte, #[repr(C)] = {} byte (align {})",
        size_of::<LayoutRust>(),
        size_of::<LayoutC>(),
        align_of::<LayoutC>()
    );
    println!(
        "[6] size_of::<Person>() = {} byte (2 String × 24 + u32 + padding)",
        size_of::<Person>()
    );
    println!(
        "[6] size_of::<SensorData>() = {} byte",
        size_of::<SensorData>()
    );
}
```

**Output:**
```
[3] Name: Alice
[3] Age: 25
[3] Address: 123 Main St
[3] Kiran (36 tuổi) — Bengaluru
[4] Sinh nhật: 37 tuổi
[5] sensor #3 = 26.5 °C @ 120000 ms
[6] {u8, u32, u8}: Rust = 8 byte, #[repr(C)] = 12 byte (align 4)
[6] size_of::<Person>() = 56 byte (2 String × 24 + u32 + padding)
[6] size_of::<SensorData>() = 12 byte
```

### 🏋️ Bài tập
**Bài 1 (embedded):** định nghĩa `GpioConfig { pin: u8, output: bool, pull_up: bool }`, tạo cấu hình chân 5 là output, không pull-up, rồi in ra.
- **Lời giải:**
  ```rust
  #[derive(Debug)]
  struct GpioConfig { pin: u8, output: bool, pull_up: bool }
  let g = GpioConfig { pin: 5, output: true, pull_up: false };
  println!("{g:?}");   // GpioConfig { pin: 5, output: true, pull_up: false }
  ```

**Bài 2:** vì sao `struct Packet { len: u8, crc: u32 }` có thể không khớp header 5 byte mà thiết bị gửi tới? Sửa thế nào?
- **Lời giải:** Rust có thể sắp xếp lại field và thêm padding, nên kích thước không phải 5. Dùng `#[repr(C)]` sẽ có `len` + 3 byte pad + `crc` = 8 byte, vẫn chưa khớp 5 byte. Muốn khớp tuyệt đối thì `#[repr(C, packed)]`, hoặc parse từng byte bằng `u32::from_le_bytes(...)` (an toàn hơn, sẽ học sau).

### ❓ Quiz
**Câu 1.** `struct P { x: i32 };` (có `;` sau `}`)?
A. Hợp lệ  B. Lỗi `expected item, found ';'`

**Câu 2.** `let p = P {};` với `P` có field `x`?
A. `x = 0`  B. Lỗi `E0063 missing field`

**Câu 3.** Muốn sửa **một** field, cần gì?
A. `mut` trước field trong định nghĩa  B. `let mut` cho instance

**Câu 4.** Struct map thanh ghi ngoại vi cần attribute nào?
A. `#[derive(Debug)]`  B. `#[repr(C)]`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Khác C, Rust không có `;` sau `}` |
| 2 | **B** | Phải khởi tạo mọi field |
| 3 | **B** | Mutability theo cả instance |
| 4 | **B** | Giữ thứ tự và padding giống C |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Định nghĩa | `struct Name { field: Type, ... }` · không `;` sau `}` · kiểu bắt buộc |
| Đặt tên | Struct: `UpperCamelCase` · field: `snake_case` |
| Khởi tạo | Đủ **mọi** field, bằng **tên**, thứ tự tùy ý |
| Truy cập | `instance.field` |
| Mutability | `let mut` → mọi field sửa được · không có `mut` từng field |
| Bố cục | Rust tự sắp xếp field · `#[repr(C)]` để giống C (FFI, thanh ghi) |

---

## Bài 62: Is struct 'move' or 'copy'?

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Khởi tạo field từ biến và dùng **field init shorthand**, viết hàm "constructor" đơn giản
- In struct bằng `#[derive(Debug)]`, `{:?}`, `{:#?}`
- Hiểu struct mặc định là **move**, khi nào được **Copy**, và khác biệt **Copy vs Clone**
- Hiểu **partial move** khi lấy một field `String` ra

### 1. Khởi tạo từ biến, field init shorthand
```rust
let temp_name = String::from("Alice");
let p1 = Person { name: temp_name, age: 25, address: ... };   // tên biến ≠ tên field

let name = String::from("Bob");
let age = 30;
let address = String::from("42 Rust Rd");
let p2 = Person { name, age, address };    // shorthand: tên biến == tên field
```
Hàm tạo instance (slide 264):
```rust
fn create_point(x: i32, y: i32) -> Point {
    Point { x, y }           // = Point { x: x, y: y }
}
```

### 2. In struct: `#[derive(Debug)]`
| Code | Kết quả (đã chạy thử) |
|---|---|
| `println!("{}", p1)` | ⛔ `error[E0277]: 'Person' doesn't implement 'std::fmt::Display'` |
| `println!("{:?}", p1)` (chưa derive) | ⛔ `error[E0277]: 'Person' doesn't implement 'Debug'` · `help: consider annotating 'Person' with '#[derive(Debug)]'` |
| `#[derive(Debug)]` + `{:?}` | `Person { name: "Alice", age: 25, address: "123 Main St" }` |
| `{:#?}` | In đẹp, mỗi field một dòng |

**`#[derive(...)]`** là attribute bảo compiler **tự sinh code** cài đặt trait. Có thể liệt kê nhiều trait: `#[derive(Debug, Clone, Copy, PartialEq, Default)]`.

### 3. ⭐ Gán struct: mặc định là MOVE
```rust
#[derive(Debug)]
struct PointMove { x: i32, y: i32 }   // mọi field là i32 (Copy)...

let a = PointMove { x: 1, y: 2 };
let b = a;                            // ...nhưng vẫn là MOVE
println!("{:?}", a);
// ⛔ error[E0382]: borrow of moved value: `a`
//    move occurs because `a` has type `PointMove`, which does not implement the `Copy` trait
```
Struct **không tự động** là `Copy`, kể cả khi mọi field đều `Copy`. Bạn phải **chủ động** yêu cầu:
```rust
#[derive(Debug, Clone, Copy)]          // Copy BẮT BUỘC đi kèm Clone
struct Point { x: i32, y: i32 }
let pt2 = pt1;                         // COPY → pt1 vẫn dùng được
```
| Thử | Kết quả (đã chạy thử) |
|---|---|
| `#[derive(Debug, Copy)]` (thiếu Clone) | ⛔ `error[E0277]: the trait bound 'Point: Clone' is not satisfied`: Clone là **supertrait** của Copy |
| `#[derive(Clone, Copy)]` trên struct có `String` | ⛔ `error[E0204]: the trait 'Copy' cannot be implemented for this type` |
| `p1.clone()` khi chưa derive Clone | ⛔ `error[E0599]: no method named 'clone' found for struct 'Person'` |

### 4. Copy vs Clone
| | **Copy** | **Clone** |
|---|---|---|
| Khi nào xảy ra | **Ngầm** khi gán / truyền tham số | **Tường minh**: gọi `.clone()` |
| Làm gì | Sao chép **từng bit** (memcpy) | Chạy code tùy ý: với `String` là **cấp phát heap mới** (deep copy) |
| Tự viết lại được không | Không (luôn là bitwise) | Được |
| Áp dụng cho | Chỉ kiểu mà **mọi field** đều Copy (không `String`, `Vec`...) | Hầu hết kiểu |

Với struct chỉ gồm `i32`: `clone()` và Copy **cho cùng kết quả** (slide 270). Với `Person`: `.clone()` tạo `String` mới ở **địa chỉ heap khác** (đã in `{:p}` để kiểm tra).

📖 [What's the difference between Copy and Clone?](https://doc.rust-lang.org/std/marker/trait.Copy.html#whats-the-difference-between-copy-and-clone)

> 🔧 Clippy cảnh báo `clone_on_copy` khi gọi `.clone()` trên kiểu Copy ("không cần"). Trong code mẫu, chỗ đó được `#[allow]` để minh họa.

### 5. Partial move: lấy một field `String` ra
```rust
let n = p1.name;            // String bị MOVE ra khỏi p1
println!("{}", p1.age);     // ✅ field Copy còn dùng được
println!("{:?}", p1);
// ⛔ error[E0382]: borrow of partially moved value: `p1`
//    note: partial move occurs because `p1.name` has type `String`, which does not implement the `Copy` trait
```
Muốn giữ `p1` nguyên vẹn: `let name_1 = p1.name.clone();`.

```
p1: [ name ─┐ | age: 25 | address ─┐ ]      let n = p1.name;
            ▼                       ▼        p1: [ (đã move) | 25 | address ]  ← "partially moved"
         "Alice"                 "123..."    n ──► "Alice"
```

### 6. 🆚 So với C và 💡 Embedded
- C: gán struct (`b = a;`) **luôn là memcpy**. Struct chứa con trỏ thì 2 struct cùng trỏ một vùng nhớ: nguồn gốc của **double free**. Rust tránh bằng move mặc định.
- **Embedded:**
  - Struct cấu hình nhỏ, chỉ gồm số (`UartConfig`, `PinConfig`): `#[derive(Clone, Copy)]` để truyền theo giá trị như C.
  - Struct **lớn** (buffer 1 KB): **đừng** derive Copy, tránh vô tình copy 1 KB lên stack mỗi lần gán. Truyền `&` / `&mut`.

### 7. 💻 Code đầy đủ
📄 [projects/s12_62_struct_move_copy/src/main.rs](../projects/s12_62_struct_move_copy/src/main.rs) · chạy: `cargo run -q -p s12_62_struct_move_copy`

```rust
//! Section 12 - Bài 62: Is struct 'move' or 'copy'?
//! Chạy: cargo run -q -p s12_62_struct_move_copy
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// Một số field chỉ được đọc qua {:?}; rustc BỎ QUA derive(Debug) khi phân tích code chết
// → cảnh báo "field is never read". Tắt cho file demo này.
#![allow(dead_code)]

// ── Struct có field String → không thể Copy ──────────────────────────
#[derive(Debug, Clone)] // Debug: in bằng {:?} · Clone: cho phép .clone()
struct Person {
    name: String,
    age: u32,
    address: String,
}
// #[derive(Clone, Copy)] struct Person { name: String, ... }
//     ⛔ error[E0204]: the trait `Copy` cannot be implemented for this type

// ── Struct chỉ gồm i32 → derive được Copy ────────────────────────────
#[derive(Debug, Clone, Copy)] // Copy BẮT BUỘC đi kèm Clone
struct Point {
    x: i32,
    y: i32,
}
// #[derive(Debug, Copy)] struct Point { ... }
//     ⛔ error[E0277]: the trait bound `Point: Clone` is not satisfied

// ── Struct KHÔNG derive gì: mặc định là MOVE ─────────────────────────
#[derive(Debug)]
struct PointMove {
    x: i32,
    y: i32,
}

/// Hàm "constructor" — field init shorthand: tên biến == tên field
fn create_point(x: i32, y: i32) -> Point {
    Point { x, y } // thay cho Point { x: x, y: y }
}

fn main() {
    // ── 1. Khởi tạo field từ biến + shorthand ────────────────────────
    let temp_name = String::from("Alice");
    let p1 = Person {
        name: temp_name, // tên biến khác tên field → phải ghi `name: temp_name`
        age: 25,
        address: String::from("123 Main St"),
    };
    let name = String::from("Bob");
    let age = 30;
    let address = String::from("42 Rust Rd");
    let p2 = Person { name, age, address }; // shorthand
    println!("[1] {} / {}", p1.name, p2.name);
    println!("[1] create_point(3, 4) = {:?}", create_point(3, 4));

    // ── 2. In struct: {} cần Display, {:?} cần Debug ─────────────────
    // println!("{}", p1);
    //     ⛔ error[E0277]: `Person` doesn't implement `std::fmt::Display`
    // (không có #[derive(Debug)]) println!("{:?}", p1);
    //     ⛔ error[E0277]: `Person` doesn't implement `Debug`
    //        help: consider annotating `Person` with `#[derive(Debug)]`
    println!("[2] {{:?}}  → {p1:?}");
    println!("[2] {{:#?}} → {p1:#?}");

    // ── 3. Move một field String → struct bị "partially moved" ───────
    let p3 = p1.clone(); // clone để còn dùng p1 ở dưới
    let n = p3.name; // String bị MOVE ra khỏi p3
    println!("[3] n = {n}, p3.age vẫn dùng được = {}", p3.age);
    // println!("{:?}", p3);
    //     ⛔ error[E0382]: borrow of partially moved value: `p3`
    let name_1 = p1.name.clone(); // clone field → p1 còn nguyên
    println!("[3] name_1 = {name_1}, p1 vẫn nguyên: {}", p1.name);

    // ── 4. Gán struct: mặc định là MOVE (kể cả khi mọi field là Copy) ─
    let a = PointMove { x: 1, y: 2 };
    let b = a; // MOVE
    // println!("{:?}", a);
    //     ⛔ error[E0382]: borrow of moved value: `a`
    //        move occurs because `a` has type `PointMove`, which does not implement the `Copy` trait
    println!("[4] PointMove: chỉ còn b = {b:?}");

    // ── 5. derive(Clone, Copy) → gán là COPY ─────────────────────────
    let pt1 = Point { x: 10, y: 20 };
    let pt2 = pt1; // COPY (bitwise), pt1 vẫn dùng được
    #[allow(clippy::clone_on_copy)] // cố ý: clippy nhắc kiểu Copy thì không cần .clone()
    let pt3 = pt1.clone(); // Clone tường minh — với i32 thì kết quả như Copy
    println!("[5] pt1 = {pt1:?}, pt2 = {pt2:?}, pt3 = {pt3:?}");

    // ── 6. Person không Copy → muốn có bản thứ 2 phải .clone() ───────
    let user = p1.clone(); // deep copy: cấp phát heap mới cho các String
    // (không derive Clone) let user = p1.clone();
    //     ⛔ error[E0599]: no method named `clone` found for struct `Person`
    println!(
        "[6] p1.name ở {:p}, user.name ở {:p} → 2 vùng heap khác nhau",
        p1.name.as_ptr(),
        user.name.as_ptr()
    );
    let moved = p1; // move: không cấp phát gì, chỉ chuyển quyền sở hữu
    println!("[6] moved = {} (p1 đã bị move)", moved.name);
}
```

**Output:**
```
[1] Alice / Bob
[1] create_point(3, 4) = Point { x: 3, y: 4 }
[2] {:?}  → Person { name: "Alice", age: 25, address: "123 Main St" }
[2] {:#?} → Person {
    name: "Alice",
    age: 25,
    address: "123 Main St",
}
[3] n = Alice, p3.age vẫn dùng được = 25
[3] name_1 = Alice, p1 vẫn nguyên: Alice
[4] PointMove: chỉ còn b = PointMove { x: 1, y: 2 }
[5] pt1 = Point { x: 10, y: 20 }, pt2 = Point { x: 10, y: 20 }, pt3 = Point { x: 10, y: 20 }
[6] p1.name ở 0x11b50ffca60, user.name ở 0x11b50fff300 → 2 vùng heap khác nhau
[6] moved = Alice (p1 đã bị move)
```
(Địa chỉ heap ở dòng `[6]` thay đổi mỗi lần chạy.)

> 📝 File có `#![allow(dead_code)]`: một số field chỉ được đọc qua `{:?}`, mà rustc **bỏ qua** `derive(Debug)` khi phân tích code chết, nên vẫn báo "field is never read".

### 🏋️ Bài tập
**Bài 1:** `struct Rgb { r: u8, g: u8, b: u8 }`: làm sao để `let b = a;` mà `a` vẫn dùng được?
- **Lời giải:** `#[derive(Debug, Clone, Copy)]`. Chạy thử: `Rgb { r: 255, g: 0, b: 0 } Rgb { r: 255, g: 0, b: 0 }`.

**Bài 2:** `struct Song { title: String, secs: u32 }`: tạo `s2` giống `s1` mà `s1` vẫn còn, rồi chuyển `s1` sang `s3`.
- **Lời giải:** `#[derive(Debug, Clone)]` → `let s2 = s1.clone(); let s3 = s1;`. Sau dòng cuối, `s1` không dùng được nữa (đã move), còn `s2` và `s3` độc lập.

### ❓ Quiz
**Câu 1.** `struct P { x: i32 }` (không derive), `let b = a;` thì `a` còn dùng được?
A. Có  B. Không: move

**Câu 2.** `#[derive(Copy)]` thiếu `Clone`?
A. OK  B. Lỗi `E0277 ... Clone is not satisfied`

**Câu 3.** Struct có field `String` derive `Copy` được không?
A. Được  B. Không: `E0204`

**Câu 4.** `let n = p.name;` rồi `p.age`?
A. Lỗi  B. OK: chỉ `p.name` bị move (partial move)

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Struct mặc định không Copy |
| 2 | **B** | Clone là supertrait của Copy |
| 3 | **B** | `String` không Copy |
| 4 | **B** | Field Copy còn dùng được, chỉ cả struct là không |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Shorthand | `Point { x, y }` khi biến trùng tên field |
| In struct | `#[derive(Debug)]` + `{:?}` / `{:#?}` · `{}` cần tự cài `Display` |
| Gán struct | Mặc định **move** · `#[derive(Clone, Copy)]` để copy (mọi field phải Copy) |
| Copy vs Clone | Copy: ngầm, bitwise · Clone: `.clone()`, có thể deep copy heap |
| Partial move | Move 1 field không-Copy → không dùng được cả struct, nhưng field khác vẫn dùng được |

---

## Bài 63: Struct and Default trait

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng `#[derive(Default)]` và `Person::default()`
- Kết hợp giá trị thật với mặc định: `..Default::default()`
- Dùng **struct update syntax** `..other` và hiểu bẫy **move** của nó
- Tự viết `impl Default` với giá trị mặc định riêng (embedded config)

### 1. `#[derive(Default)]`
Struct có nhiều field mà phải ghi đủ từng field thì dài. `Default` cho mỗi field **giá trị mặc định của kiểu**:
```rust
#[derive(Debug, Default)]
struct Person { name: String, age: u8, is_active: bool, height: f32, initial: char }
let user = Person::default();
// Person { name: "", age: 0, is_active: false, height: 0.0, initial: '\0' }
```
| Kiểu | Mặc định |
|---|---|
| Số nguyên / số thực | `0` / `0.0` |
| `bool` | `false` |
| `char` | `'\0'` |
| `String` | `""` |

Điều kiện: **mọi field** phải có `Default`:
```rust
struct Engine { hp: u32 }                         // không có Default
#[derive(Default)] struct Car { engine: Engine, speed: u32 }
// ⛔ error[E0277]: the trait bound `Engine: Default` is not satisfied
```

### 2. Giá trị thật + phần còn lại mặc định
```rust
let p1 = Person {
    name: String::from("Rahul"),
    age: 35,
    ..Default::default()        // các field còn lại: mặc định. KHÔNG có dấu phẩy sau dòng này
};
// ..Default::default(),  →  ⛔ error: cannot use a comma after the base struct
```
`Default::default()` lấy kiểu từ ngữ cảnh (ở đây là `Person`), giống `Person::default()`.

🆚 **So với C:** `struct Person p = { .age = 35 };`: các field không ghi tự **bằng 0**. Rust làm điều tương tự nhưng **có chủ đích**: phải viết `..Default::default()`, và "mặc định" có thể khác 0 (mục 4).

### 3. Struct update syntax: `..instance_khác`
```rust
struct Process { name: String, pid: u32, group: u32 }

let process1 = Process { name: String::from("p1"), pid: 1, group: 1 };
let process2 = Process { name: String::from("p2"), ..process1 };   // pid, group lấy từ process1
let process3 = Process { pid: 30, group: 3, ..process2 };           // chỉ name lấy từ process2
```
- Chỉ những field **chưa ghi** mới lấy từ "base".
- Base phải **cùng kiểu**. `..base` phải ở **cuối**, không có dấu phẩy theo sau.

⚠️ **Bẫy: `..base` MOVE các field không-Copy** (đã chạy thử):
| Trường hợp | Field lấy từ base | Base sau đó |
|---|---|---|
| `process2 = { name: ..., ..process1 }` | `pid`, `group` (u32 → **copy**) | `process1` **còn nguyên** ✅ |
| `process3 = { pid, group, ..process2 }` | `name` (String → **move**) | `process2` bị **partially moved**: `process2.pid` vẫn dùng được, nhưng `println!("{:?}", process2)` → ⛔ `E0382: borrow of partially moved value` |

### 4. ⭐ Tự viết `Default`: mặc định có ý nghĩa (embedded)
`derive(Default)` cho `baud = 0`, vô nghĩa với UART. Tự cài đặt (xem trước `impl`, học kỹ sau):
```rust
impl Default for UartConfig {
    fn default() -> Self {
        UartConfig { baud: 115_200, data_bits: 8, parity: Parity::None, stop_bits: 1 }
    }
}

let console = UartConfig::default();                              // 115200 8N1
let gps     = UartConfig { baud: 9_600, ..Default::default() };   // chỉ đổi baud
let modbus  = UartConfig { parity: Parity::Even, ..UartConfig::default() };
```
> 💡 **Embedded:** mẫu này giống cách HAL C làm `UART_InitTypeDef cfg = {0}; cfg.BaudRate = 9600;`, nhưng giá trị mặc định **an toàn và rõ ràng** thay vì toàn số 0. Các HAL Rust (`esp-hal`, `stm32-hal`...) dùng đúng kiểu `Config { baudrate: 9600, ..Default::default() }`.

### 5. 💻 Code đầy đủ
📄 [projects/s12_63_struct_default/src/main.rs](../projects/s12_63_struct_default/src/main.rs) · chạy: `cargo run -q -p s12_63_struct_default`

```rust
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
```

**Output:**
```
[1] Person { name: "", age: 0, is_active: false, height: 0.0, initial: '\0' }
[1] Person { name: "Rahul", age: 35, is_active: false, height: 0.0, initial: '\0' }
[2] process1 = Process { name: "p1", pid: 1, group: 1 }
[2] process2 = Process { name: "p2", pid: 1, group: 1 }
[2] process3 = Process { name: "p2", pid: 30, group: 3 }
[2] process2.pid vẫn dùng được = 1 (field Copy)
[3] console = UartConfig { baud: 115200, data_bits: 8, parity: None, stop_bits: 1 }
[3] gps     = UartConfig { baud: 9600, data_bits: 8, parity: None, stop_bits: 1 }
[3] modbus  = UartConfig { baud: 115200, data_bits: 8, parity: Even, stop_bits: 1 }
```

### 🏋️ Bài tập
**Bài 1:** `#[derive(Debug, Default)] struct Config { baud: u32, retries: u8, verbose: bool }`: tạo config `baud = 9600`, còn lại mặc định.
- **Lời giải:** `let c = Config { baud: 9600, ..Default::default() };` → `Config { baud: 9600, retries: 0, verbose: false }`.

**Bài 2:** sau `let b = Process { pid: 9, group: 9, ..a };`, `a` còn dùng được không?
- **Lời giải:** không dùng được nguyên struct (`a.name` đã bị move sang `b`), nhưng `a.pid` và `a.group` vẫn đọc được. Muốn giữ `a` nguyên vẹn: `..a.clone()` (cần `derive(Clone)`), hoặc ghi rõ `name` cho `b`.

### ❓ Quiz
**Câu 1.** `char` mặc định là gì?
A. `' '`  B. `'\0'`  C. `'0'`

**Câu 2.** `Person { age: 1, ..Default::default(), }`?
A. OK  B. Lỗi `cannot use a comma after the base struct`

**Câu 3.** `derive(Default)` cho struct có field kiểu không có `Default`?
A. Field đó = 0  B. Lỗi `E0277`

**Câu 4.** `let p2 = P { name: s, ..p1 };` (chỉ còn field `u32` lấy từ `p1`): `p1` còn nguyên không?
A. Có  B. Không

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Đã in thử: `initial: '\0'` |
| 2 | **B** | `..base` phải đứng cuối, không có dấu phẩy |
| 3 | **B** | Mọi field phải có Default |
| 4 | **A** | Chỉ copy field `u32`, không move gì |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `derive(Default)` | `T::default()`: số 0, `false`, `""`, `'\0'` · mọi field phải có Default |
| Một phần mặc định | `T { a: 1, ..Default::default() }` (không có dấu phẩy cuối) |
| Update syntax | `T { a: 1, ..other }` · chỉ field chưa ghi · field không-Copy bị **move** |
| `impl Default` | Mặc định tùy chọn (vd 115200 8N1) · mẫu config của HAL |

---

## Bài 64: Tuple struct and Unit struct

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng **tuple struct**, truy cập `.0 .1`, destructuring
- Hiểu tuple struct tạo **kiểu riêng** (type safety) và mẫu **newtype**
- Biết **unit struct** (kích thước 0) dùng để làm gì
- Truyền struct bằng `&mut` để sửa trong hàm

### 1. Tuple struct: tuple có tên
```rust
struct Point(i32, i32, i32);          // field không tên, kiểu có thể khác nhau
let origin = Point(0, 0, 0);
origin.0                              // truy cập theo vị trí
let Point(x, y, z) = Point(1, 2, 3);  // destructuring
```

### 2. ⭐ Ưu điểm: type safety
```rust
struct Point(i32, i32, i32);
struct Size(i32, i32, i32);          // CÙNG dạng nhưng KHÁC kiểu

fn print_point(p: Point) { ... }
print_point(size);
// ⛔ error[E0308]: mismatched types — expected `Point`, found `Size`

fn print_tuple(t: (i32, i32, i32)) { ... }
print_tuple((7, 8, 9));               // tuple thường: tuple nào cùng dạng cũng nhận
```
Dùng tuple struct khi muốn **một kiểu riêng có tên**, mà đặt tên cho từng field thì thừa (tọa độ, màu RGB...).

### 3. ⭐ Mẫu newtype: chống nhầm đơn vị (bổ sung)
```rust
struct Millivolts(u32);
struct Milliamps(u32);

fn set_dac_output(v: Millivolts) { ... }
set_dac_output(Millivolts(3300));     // ✅
set_dac_output(Milliamps(120));
// ⛔ error[E0308]: mismatched types — expected `Millivolts`, found `Milliamps`
```
**Không tốn gì** lúc chạy: `size_of::<Millivolts>() == size_of::<u32>() == 4` (đã đo).

🆚 **So với C:** `typedef` **không** tạo kiểu mới:
```c
typedef uint32_t mv_t;
typedef uint32_t ma_t;
void set_dac(mv_t v);
ma_t current = 120;
set_dac(current);     // ✅ C compile bình thường → bug nhầm đơn vị
```
> 💡 Bug nhầm đơn vị nổi tiếng: tàu Mars Climate Orbiter (1999) bị mất vì một module dùng pound-force·s, module khác dùng newton·s. Newtype biến loại bug này thành **lỗi compile**.

### 4. Unit struct: không có field
```rust
struct Marker;
let m = Marker;
size_of::<Marker>()   // 0: không tốn byte nào
```
Dùng làm:
- **Marker / trạng thái**: chỉ mang ý nghĩa kiểu, không mang dữ liệu.
- Cài trait cho một "thứ" không cần dữ liệu.
- Placeholder.

> 💡 **Embedded (xem trước):** embedded-hal dùng unit struct làm **typestate**: `Pin<Input>` và `Pin<Output>` là 2 kiểu khác nhau, nên gọi `set_high()` trên chân **Input** sẽ **lỗi compile**. `Input` và `Output` chính là unit struct, không tốn RAM.

### 5. Truyền struct bằng `&mut` để sửa
```rust
fn update_person_age(person: &mut Person, age: u8) {
    person.age = age;          // dấu chấm tự deref
    // (*person).age = age;    // cũng đúng nhưng không cần
}
update_person_age(&mut p, 40);
```
🆚 C: `void update(struct Person *p, uint8_t age) { p->age = age; }`. Rust dùng **cùng dấu `.`** cho cả giá trị lẫn tham chiếu, không có `->`.

### 6. 💻 Code đầy đủ
📄 [projects/s12_64_tuple_unit_struct/src/main.rs](../projects/s12_64_tuple_unit_struct/src/main.rs) · chạy: `cargo run -q -p s12_64_tuple_unit_struct`

```rust
//! Section 12 - Bài 64: Tuple struct and Unit struct
//! Chạy: cargo run -q -p s12_64_tuple_unit_struct
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::mem::size_of;

// ── 1. Tuple struct: tuple CÓ TÊN, field không tên ───────────────────
#[derive(Debug)]
struct Point(i32, i32, i32);

#[derive(Debug)]
struct Size(i32, i32, i32); // CÙNG kiểu field với Point nhưng là kiểu KHÁC

fn print_point(p: Point) {
    println!("[2] print_point: ({}, {}, {})", p.0, p.1, p.2);
}

fn print_tuple(t: (i32, i32, i32)) {
    println!("[2] print_tuple: {t:?}");
}

// ── 3. Newtype: bọc 1 giá trị để có KIỂU RIÊNG (chống nhầm đơn vị) ───
#[derive(Debug, Clone, Copy)]
struct Millivolts(u32);
#[derive(Debug, Clone, Copy)]
struct Milliamps(u32);

fn set_dac_output(v: Millivolts) {
    println!("[3] DAC ← {} mV", v.0);
}

// ── 4. Unit struct: không có field nào ───────────────────────────────
#[derive(Debug)]
struct Marker;

// ── 5. Truyền struct bằng &mut để sửa ────────────────────────────────
#[derive(Debug)]
struct Person {
    name: String,
    age: u8,
}

fn update_person_age(person: &mut Person, age: u8) {
    person.age = age; // dấu chấm tự deref
    // (*person).age = age;   ← cũng đúng, nhưng không cần
}

fn main() {
    // ── 1. Tạo & truy cập bằng .0 .1 .2 ──────────────────────────────
    let origin = Point(0, 0, 0);
    println!("[1] origin = {origin:?}, origin.0 = {}", origin.0);
    let Point(x, y, z) = Point(1, 2, 3); // destructuring
    println!("[1] destructure: x={x}, y={y}, z={z}");

    // ── 2. Type safety: Point ≠ Size dù cùng (i32, i32, i32) ─────────
    let size = Size(10, 20, 30);
    print_point(Point(1, 2, 3));
    // print_point(size);
    //     ⛔ error[E0308]: mismatched types — expected `Point`, found `Size`
    print_tuple((size.0, size.1, size.2)); // tuple thường: tuple nào cùng dạng cũng nhận
    print_tuple((7, 8, 9));

    // ── 3. Newtype: không truyền nhầm mA vào chỗ cần mV ───────────────
    let vref = Millivolts(3300);
    let load = Milliamps(120);
    set_dac_output(vref);
    // set_dac_output(load);
    //     ⛔ error[E0308]: mismatched types — expected `Millivolts`, found `Milliamps`
    println!(
        "[3] load = {} mA · size_of Millivolts = {} = size_of u32 = {} → zero-cost",
        load.0,
        size_of::<Millivolts>(),
        size_of::<u32>()
    );

    // ── 4. Unit struct: kích thước 0 ─────────────────────────────────
    let m = Marker;
    println!("[4] {m:?}, size_of::<Marker>() = {}", size_of::<Marker>());

    // ── 5. &mut struct ───────────────────────────────────────────────
    let mut p = Person {
        name: String::from("Kiran"),
        age: 36,
    };
    update_person_age(&mut p, 40);
    println!("[5] {} → age = {}", p.name, p.age);
}
```

**Output:**
```
[1] origin = Point(0, 0, 0), origin.0 = 0
[1] destructure: x=1, y=2, z=3
[2] print_point: (1, 2, 3)
[2] print_tuple: (10, 20, 30)
[2] print_tuple: (7, 8, 9)
[3] DAC ← 3300 mV
[3] load = 120 mA · size_of Millivolts = 4 = size_of u32 = 4 → zero-cost
[4] Marker, size_of::<Marker>() = 0
[5] Kiran → age = 40
```

### 🏋️ Bài tập
**Bài 1:** tạo newtype `Celsius(f32)`, `Fahrenheit(f32)` và hàm `fn to_f(c: Celsius) -> Fahrenheit`.
- **Lời giải:**
  ```rust
  struct Celsius(f32);
  struct Fahrenheit(f32);
  fn to_f(c: Celsius) -> Fahrenheit { Fahrenheit(c.0 * 9.0 / 5.0 + 32.0) }
  to_f(Celsius(100.0)).0   // 212
  ```
  Truyền nhầm `to_f(Fahrenheit(..))` sẽ lỗi compile.

**Bài 2:** `struct Rgb(u8, u8, u8)` và `struct Hsv(u8, u8, u8)`: hàm nhận `Rgb` có nhận `Hsv` không?
- **Lời giải:** không: `E0308 mismatched types`. Hai tuple struct cùng dạng vẫn là hai kiểu khác nhau.

### ❓ Quiz
**Câu 1.** Truy cập field thứ 2 của `Point(1, 2, 3)`?
A. `p[1]`  B. `p.1`  C. `p.y`

**Câu 2.** `size_of::<Marker>()` với `struct Marker;`?
A. 0  B. 1  C. 8

**Câu 3.** C `typedef uint32_t mv_t;` có ngăn truyền `ma_t` vào hàm nhận `mv_t` không?
A. Có  B. Không

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Truy cập theo vị trí bằng `.0 .1 .2` |
| 2 | **A** | Unit struct có kích thước 0 |
| 3 | **B** | `typedef` chỉ là bí danh. Newtype của Rust mới là kiểu thật |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Tuple struct | `struct P(i32, i32);` · `p.0` · `let P(a, b) = p;` |
| Type safety | Cùng dạng nhưng khác tên = khác kiểu |
| Newtype | `struct Millivolts(u32);`: chống nhầm đơn vị, zero-cost |
| Unit struct | `struct Marker;` · 0 byte · marker / typestate |
| `&mut` struct | `fn f(p: &mut T) { p.field = ..; }` · `.` tự deref (không có `->`) |

---

## Bài 65: Writing Struct methods

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Gắn **hành vi** vào struct bằng `impl`
- Phân biệt **method** (có `self`) và **associated function** (không có `self`)
- Dùng đúng 3 loại `self`: `&self`, `&mut self`, `self`
- Hiểu method chỉ là "cú pháp ngọt" của hàm nhận con trỏ trong C

### 1. Rust không có class: struct + `impl`
```rust
struct Point { x: f32, y: f32 }   // DỮ LIỆU

impl Point {                      // HÀNH VI
    fn distance_from_origin(&self) -> f32 { ... }
}
```
| | Method | Associated function |
|---|---|---|
| Tham số đầu | `self` / `&self` / `&mut self` | Không có `self` |
| Gọi | `instance.method()` | `Type::function()` |
| Ví dụ | `p.distance_from_origin()` | `String::new()`, `Point::new()` (Bài 66) |

### 2. Từ hàm tự do thành method
**Bước 1:** hàm tự do:
```rust
fn distance_from_origin(point: &Point) -> f32 {
    (point.x.powi(2) + point.y.powi(2)).sqrt()      // (3, 4) → 5
}
```
**Bước 2:** chuyển vào `impl` nhưng **giữ nguyên tham số**, rồi gọi `p.distance_from_origin()`:
```
error[E0599]: no method named `distance_from_origin` found for struct `Point` in the current scope
  = note: found the following associated functions; to be used as methods, functions must have a `self` parameter
help: use associated function syntax instead
```
Không có `self` thì đó là **associated function**, phải gọi `Point::distance_from_origin(&p)`.

**Bước 3:** đổi tham số thành `self: &Point` → gọi `p.distance_from_origin()` được. Viết gọn: **`&self`**.
```
&self  ≡  self: &Self  ≡  self: &Point          (Self = kiểu của impl)
```

### 3. ⭐ Ba loại `self`
| Chữ ký | Nghĩa | Gọi được khi | C tương đương |
|---|---|---|---|
| `fn f(&self)` | Mượn **đọc** | instance bất kỳ | `f(const Point *p)` |
| `fn f(&mut self)` | Mượn **sửa** | instance là `let mut` | `f(Point *p)` |
| `fn f(self)` | **Lấy quyền sở hữu**, tiêu thụ instance | sau đó instance hết dùng được (trừ khi Copy) | `f(Point p)` + "đừng dùng p nữa" |

**`&mut self`**:
```rust
fn translate(&mut self, dx: f32, dy: f32) { self.x += dx; self.y += dy; }

let p = Point { x: 3.0, y: 4.0 };
p.translate(1.0, 1.0);
// ⛔ error[E0596]: cannot borrow `p` as mutable, as it is not declared as mutable
```
→ Phải `let mut p`.

**`self`** (tiêu thụ):
```rust
fn into_tuple(self) -> (f32, f32) { (self.x, self.y) }

let t = p.into_tuple();
println!("{:?}", p);
// ⛔ error[E0382]: borrow of moved value: `p`
//    `p` moved due to this method call
//    note: `Point::into_tuple` takes ownership of the receiver `self`, which moves `p`
```
- Nếu struct `#[derive(Clone, Copy)]` thì `self` chỉ là **bản sao**, instance gốc vẫn dùng được (đã chạy thử với `PointCopy`).
- Quy ước đặt tên: method tiêu thụ `self` để biến đổi thành kiểu khác thường bắt đầu bằng **`into_`** (`into_tuple`, `into_bytes`...).

### 4. Method chỉ là cú pháp ngọt (auto-reference)
```rust
p.translate(1.0, 1.0);              // compiler tự thêm &mut
Point::translate(&mut p, 1.0, 1.0); // viết đầy đủ (UFCS): y hệt
```
🆚 **So với C/C++:**
- **C:** `point_translate(&p, 1, 1)`: "method" chính là hàm có tham số đầu là con trỏ struct. Rust viết `p.translate(1, 1)` và tự điền `&mut p`.
- **C++:** `this` là con trỏ **ngầm**, method `const` ≈ `&self`. Rust bắt ghi `self` **rõ ràng**, và có thêm loại `self` (tiêu thụ) mà C++ không có.

### 5. 💡 Embedded: driver là struct + method
```rust
struct Led { pin: u8, on: bool }
impl Led {
    fn on(&mut self)      { self.on = true; }      // thật: ghi thanh ghi BSRR
    fn toggle(&mut self)  { self.on = !self.on; }
    fn is_on(&self) -> bool { self.on }
    fn release(self) -> u8 { self.pin }            // trả lại tài nguyên, driver bị tiêu thụ
}
```
- `&self` cho hàm **đọc trạng thái**, `&mut self` cho hàm **thay đổi phần cứng**.
- Mẫu **`release(self)` / `free(self)`** của embedded-hal: trả lại chân/ngoại vi và **tiêu thụ** driver, nên không thể vô tình dùng driver sau khi đã giải phóng. Đây là "use after free" bị chặn ngay lúc compile.
- Lưu ý: `powi`, `sqrt` của `f32` cần `std`. Trên `#![no_std]` dùng crate `libm`.

### 6. 💻 Code đầy đủ
📄 [projects/s12_65_struct_methods/src/main.rs](../projects/s12_65_struct_methods/src/main.rs) · chạy: `cargo run -q -p s12_65_struct_methods`

```rust
//! Section 12 - Bài 65: Writing Struct methods
//! Chạy: cargo run -q -p s12_65_struct_methods
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug)]
struct Point {
    x: f32,
    y: f32,
}

// ── 1. Hàm tự do (chưa phải method) ──────────────────────────────────
fn distance_from_origin(point: &Point) -> f32 {
    (point.x.powi(2) + point.y.powi(2)).sqrt()
}

// ── 2. impl block: gắn hành vi vào struct ────────────────────────────
impl Point {
    // (1) &self — mượn để ĐỌC   (&self = self: &Self = self: &Point)
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
    // Nếu viết `fn distance_from_origin(point: &Point)` (không có self) thì đây là
    // associated function, gọi p.distance_from_origin() →
    //     ⛔ error[E0599]: no method named `distance_from_origin` found for struct `Point`
    //        help: use associated function syntax instead

    // (2) &mut self — mượn để SỬA
    fn translate(&mut self, dx: f32, dy: f32) {
        self.x += dx;
        self.y += dy;
    }

    // (3) self — LẤY quyền sở hữu (tiêu thụ instance)
    fn into_tuple(self) -> (f32, f32) {
        (self.x, self.y)
    }
}

// ── 3. Bản Copy: `self` chỉ là bản sao, instance gốc vẫn dùng được ──
#[derive(Debug, Clone, Copy)]
struct PointCopy {
    x: f32,
    y: f32,
}

impl PointCopy {
    fn into_tuple(self) -> (f32, f32) {
        (self.x, self.y)
    }
}

// ── 4. Embedded: driver LED ──────────────────────────────────────────
struct Led {
    pin: u8,
    on: bool,
}

impl Led {
    fn on(&mut self) {
        self.on = true; // thật: ghi thanh ghi GPIO BSRR
    }
    fn toggle(&mut self) {
        self.on = !self.on;
    }
    fn is_on(&self) -> bool {
        self.on
    }
    /// "Giải phóng" driver, trả lại số chân — mẫu release()/free() của embedded-hal
    fn release(self) -> u8 {
        self.pin
    }
}

fn main() {
    // ── 1. Hàm tự do ─────────────────────────────────────────────────
    let p = Point { x: 3.0, y: 4.0 };
    println!(
        "[1] distance_from_origin(&p) = {}",
        distance_from_origin(&p)
    );

    // ── 2. Method &self ──────────────────────────────────────────────
    println!(
        "[2] p.distance_from_origin() = {}",
        p.distance_from_origin()
    );
    // gọi kiểu đầy đủ (UFCS): y hệt dòng trên
    println!(
        "[2] Point::distance_from_origin(&p) = {}",
        Point::distance_from_origin(&p)
    );

    // ── 3. Method &mut self: instance phải `mut` ─────────────────────
    let mut p = p;
    p.translate(1.0, 1.0); // = Point::translate(&mut p, 1.0, 1.0)
    // (p không mut) p.translate(1.0, 1.0);
    //     ⛔ error[E0596]: cannot borrow `p` as mutable, as it is not declared as mutable
    println!("[3] sau translate(1, 1): {p:?}");

    // ── 4. Method self: tiêu thụ instance ────────────────────────────
    let t = p.into_tuple();
    println!("[4] into_tuple() = {t:?}");
    // println!("{:?}", p);
    //     ⛔ error[E0382]: borrow of moved value: `p`
    //        note: `Point::into_tuple` takes ownership of the receiver `self`, which moves `p`

    let pc = PointCopy { x: 1.5, y: 2.5 };
    let t2 = pc.into_tuple(); // PointCopy là Copy → self là BẢN SAO
    println!("[4] PointCopy: {t2:?}, pc vẫn dùng được: {pc:?}");

    // ── 5. Embedded ──────────────────────────────────────────────────
    let mut led = Led { pin: 13, on: false };
    led.on();
    println!("[5] LED on? {}", led.is_on());
    led.toggle();
    println!("[5] sau toggle: {}", led.is_on());
    let pin = led.release(); // led bị tiêu thụ, không dùng tiếp được
    println!("[5] release() trả lại chân {pin}");
}
```

**Output:**
```
[1] distance_from_origin(&p) = 5
[2] p.distance_from_origin() = 5
[2] Point::distance_from_origin(&p) = 5
[3] sau translate(1, 1): Point { x: 4.0, y: 5.0 }
[4] into_tuple() = (4.0, 5.0)
[4] PointCopy: (1.5, 2.5), pc vẫn dùng được: PointCopy { x: 1.5, y: 2.5 }
[5] LED on? true
[5] sau toggle: false
[5] release() trả lại chân 13
```

### 🏋️ Bài tập
**Bài 1:** `struct Counter { n: u32 }` với `increment(&mut self)`, `get(&self) -> u32`, `reset(&mut self)`.
- **Lời giải:**
  ```rust
  impl Counter {
      fn increment(&mut self) { self.n += 1; }
      fn get(&self) -> u32 { self.n }
      fn reset(&mut self) { self.n = 0; }
  }
  // increment 2 lần → get() = 2 · reset → 0
  ```

**Bài 2 (embedded):** `struct Pwm { duty: u8 }` với `set_duty(&mut self, pct: u8)` **kẹp** giá trị tối đa 100.
- **Lời giải:** `fn set_duty(&mut self, pct: u8) { self.duty = pct.min(100); }`. `set_duty(150)` → `duty = 100`.

### ❓ Quiz
**Câu 1.** `impl P { fn f(x: &P) {} }` rồi `p.f()`?
A. OK  B. Lỗi `E0599`: đây là associated function → `P::f(&p)`

**Câu 2.** Method sửa field dùng chữ ký nào?
A. `&self`  B. `&mut self`  C. `self`

**Câu 3.** Sau `let t = p.into_tuple();` (`into_tuple(self)`, `P` không Copy), dùng `p`?
A. Được  B. Lỗi `E0382`

**Câu 4.** `p.translate(1.0, 1.0)` tương đương?
A. `Point::translate(p, ..)`  B. `Point::translate(&mut p, ..)`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Không có `self` thì không phải method |
| 2 | **B** | Mượn sửa |
| 3 | **B** | `self` tiêu thụ instance |
| 4 | **B** | Compiler tự thêm `&mut` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `impl T { }` | Gắn method / associated fn vào struct |
| `&self` | Đọc ≈ `const T*` |
| `&mut self` | Sửa ≈ `T*` · instance phải `let mut` |
| `self` | Tiêu thụ · `into_*` · Copy thì chỉ là bản sao |
| Gọi | `x.m()` ≡ `T::m(&x)` (auto-ref) |

---

## Bài 66: Associated function as Constructor of a Struct

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Viết associated function, gọi bằng `Type::f()`
- Viết **constructor** theo quy ước `new`, dùng `Self`
- Phân biệt `self` (instance) và `Self` (kiểu)
- Biết constructor có thể kiểm tra đầu vào, và `const fn new` cho biến `static`

### 1. Associated function
```rust
impl Point {
    fn from_tuple(t: &(f32, f32)) -> Point {    // không có self
        Point { x: t.0, y: t.1 }
    }
}
let p = Point::from_tuple(&tup);                // :: trên KIỂU
```
`String::new()`, `String::from("..")` mà ta dùng từ đầu khóa học chính là associated function.

### 2. Constructor: quy ước tên `new`
Rust **không có constructor dựng sẵn** trong ngôn ngữ (khác C++). "Constructor" chỉ là **associated function trả về instance**. Đặt tên `new` là **quy ước**, không bắt buộc.
```rust
#[derive(Debug, Default)]
struct Rectangle { width: u32, height: u32 }

impl Rectangle {
    fn new(width: u32, height: u32) -> Self {    // trước refactor: (w: u32, h: u32) -> Rectangle
        Self { width, height }                   // { width: w, height: h }
    }
    fn new_with_default() -> Self {              // constructor thứ hai: TÊN KHÁC
        Self::default()
    }
    // fn new() -> Self { .. }
    // ⛔ error[E0592]: duplicate definitions with name `new`  (không có overloading)
}
let r2 = Rectangle::new(10, 20);
```

### 3. `self` vs `Self`
| | `self` (chữ thường) | `Self` (chữ hoa) |
|---|---|---|
| Là gì | **Instance** đang gọi method | **Kiểu** của `impl` (bí danh) |
| Dùng ở | Tham số method, `self.field` | Kiểu trả về, struct literal: `Self { .. }`, `Self::default()` |
| Ví dụ | `fn area(&self)` | `fn new(..) -> Self` |

Lợi ích của `Self`: đổi tên struct thì không phải sửa trong từng hàm.

### 4. Method `area` và bẫy ép kiểu
```rust
fn area(&self) -> f32 { self.width * self.height }
// ⛔ error[E0308]: mismatched types — expected `f32`, found `u32`
//    help: you can cast a `u32` to an `f32` ...
```
Giảng viên sửa: `(self.width * self.height) as f32`. Code mẫu ép **từng cạnh trước** (bổ sung):
```rust
self.width as f32 * self.height as f32
```
Vì `70_000 * 70_000` **tràn `u32`** (đã kiểm tra: `checked_mul` → `None`). Nhân xong mới ép thì panic ở bản debug. Ép trước thì ra `4900000000` đúng.

### 5. Constructor có kiểm tra (bổ sung, xem trước Option)
```rust
fn try_new(width: u32, height: u32) -> Option<Self> {
    if width == 0 || height == 0 { None } else { Some(Self { width, height }) }
}
// try_new(4, 5) → Some(..) · try_new(0, 5) → None
```
Constructor là nơi đảm bảo **mọi instance đều hợp lệ**.

### 6. 🆚 So với C và 💡 Embedded
| C | Rust |
|---|---|
| `rect_init(&r, 10, 20);`: khởi tạo vào biến có sẵn (có thể quên gọi) | `let r = Rectangle::new(10, 20);`: biến **sinh ra** đã hợp lệ |
| `Rect *rect_create(...)`: `malloc` | `Rectangle::new(...)`: trên stack, không cần heap |
| `HAL_UART_Init(&huart1);` | `let uart = Uart::new(peripheral, config);`: trả về driver sở hữu ngoại vi |

**`const fn new`**: gọi được **lúc compile**, nên dùng để khởi tạo biến `static`:
```rust
impl Uart { const fn new(instance: u8, baud: u32) -> Self { Self { instance, baud } } }
static DEBUG_UART: Uart = Uart::new(1, 115_200);   // tính sẵn lúc compile, nằm trong flash/.data
```

> 🔧 **Clippy `new_without_default`** (đã chạy thử): `pub fn new() -> Self` **không tham số** mà struct không có `Default` → "you should consider adding a `Default` implementation". Quy ước: `new()` không tham số thì nên đi kèm `impl Default`.

### 7. 💻 Code đầy đủ
📄 [projects/s12_66_constructor/src/main.rs](../projects/s12_66_constructor/src/main.rs) · chạy: `cargo run -q -p s12_66_constructor`

```rust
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
```

**Output:**
```
[1] Point::from_tuple(&(3.0, 4.0)) = Point { x: 3.0, y: 4.0 }
[1] String::from("hi").len() = 2
[2] trực tiếp = Rectangle { width: 10, height: 20 }
[2] new(10, 20) = Rectangle { width: 10, height: 20 }, area = 200
[2] new_with_default() = Rectangle { width: 0, height: 0 }
[3] try_new(4, 5) = Some(Rectangle { width: 4, height: 5 })
[3] try_new(0, 5) = None
[4] area() = 4900000000 · (w*h) dạng u32: checked_mul = None (tràn!)
[5] static DEBUG_UART = Uart { instance: 1, baud: 115200 }
[5] gps = UART2 @ 9600 baud
```

### 🏋️ Bài tập
**Bài 1:** thêm constructor `Rect::square(size)` tạo hình vuông.
- **Lời giải:** `fn square(size: u32) -> Self { Self { w: size, h: size } }`. `Rect::square(7)` → `Rect { w: 7, h: 7 }`.

**Bài 2 (embedded):** cảm biến nhiệt trả giá trị thô, mỗi đơn vị = 0.0625 °C. Viết `Temp::from_raw(raw: u16) -> Self`.
- **Lời giải:** `fn from_raw(raw: u16) -> Self { Self { celsius: raw as f32 * 0.0625 } }`. `from_raw(400).celsius` = `25`.

### ❓ Quiz
**Câu 1.** Gọi associated function `new` của `Rectangle`?
A. `Rectangle.new()`  B. `Rectangle::new()`

**Câu 2.** Hai hàm `new` khác tham số trong cùng `impl`?
A. OK (overload)  B. Lỗi `E0592 duplicate definitions`

**Câu 3.** `Self` trong `impl Rectangle` là gì?
A. Instance hiện tại  B. Kiểu `Rectangle`

**Câu 4.** Muốn khởi tạo `static UART: Uart = Uart::new(..)`, `new` phải là gì?
A. `fn`  B. `const fn`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `::` dùng trên kiểu |
| 2 | **B** | Không có overloading (Bài 20) |
| 3 | **B** | `self` mới là instance |
| 4 | **B** | `static` cần giá trị tính được lúc compile |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Associated fn | Không `self` · gọi `T::f()` |
| Constructor | Quy ước `new` · trả `Self` · có thể trả `Option<Self>` để kiểm tra |
| `self` / `Self` | Instance / kiểu |
| Không overload | Tên khác: `new`, `new_with_default`, `square`... |
| `const fn new` | Khởi tạo `static` lúc compile (embedded) |

---

## Bài 67: Pattern matching with Struct

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Viết pattern cho struct: giá trị cụ thể, biến, `..`, guard
- Tránh các lỗi cú pháp hay gặp (tên field, `..`, `@`)
- Match struct có field `String` vs `&str`
- Match struct lồng nhau, dùng `if let` / `let` để destructuring

### 1. Pattern trên struct
```rust
match p {
    Point { x: x1, .. } if x1 == 20 => ...,   // x1 = biến mới nhận giá trị field x
    Point { x: 0, y: 0 } => ...,              // giá trị cụ thể
    Point { y, .. } if y < 0 => ...,          // shorthand: y = y: y
    Point { .. } => ...,                       // catch-all (hoặc _)
}
```
- Tên **bên trái dấu `:`** phải là **tên field**. Bên phải là pattern (giá trị hoặc biến mới).
- `..` = "bỏ qua các field còn lại".

Lỗi hay gặp (đã chạy thử):
| Code | Lỗi |
|---|---|
| `Point { x1, .. }` | ⛔ `error[E0026]: struct 'Point' does not have a field named 'x1'` |
| Thiếu catch-all | ⛔ `error[E0004]: non-exhaustive patterns: 'Point { x: i32::MIN..=19_i32, .. }' and 'Point { x: 21_i32..=i32::MAX, .. }' not covered` |
| `Point { x @ 20, .. }` (giảng viên thử) | ⛔ `error: unexpected '@' in struct pattern` · `help: consider replacing 'new_name @ field_name' with 'field_name: new_name'` |
| `Point { x: 20, .., }` | ⛔ `error: expected '}', found ','`: `..` phải ở **cuối** và không có dấu phẩy |
| `Point { x: 20, _ }` | ⛔ `error: expected field pattern, found '_'` · `help: to omit remaining fields, use '..'` |

✅ **Bổ sung:** muốn **vừa so giá trị vừa gắn tên** thì viết `field: tên @ pattern`:
```rust
Point { x: 0, y: y_val @ 1..=100 } => println!("trên trục y, y = {y_val}"),
```

### 2. Kiểm tra hình vuông
```rust
match r {
    Rectangle { width: w, height: h } if w == h => "square",   // trước
    Rectangle { width, height } if width == height => "square", // shorthand
    _ => "rectangle",
}
```

### 3. Field `String` vs `&str`
```rust
struct Person { name: String, age: u8 }
match p {
    Person { age: 30, .. } => ...,
    Person { name, age: 35 } if name == "Ram" => ...,   // String so được với &str (PartialEq)
    Person { name: _, age } => ...,                       // `name: _` = bỏ qua field name
}
// Person { name: "Ram", age: 35 }
// ⛔ error[E0308]: mismatched types — expected `String`, found `&str`
//    help: consider converting the `String` to a `&str` using `.as_str()`
```
Pattern chỉ so được **literal** với field cùng kiểu literal. `"Ram"` là `&str`, không phải `String`, nên phải dùng **guard** `if name == "Ram"`.

Nếu field là `&str` (struct cần **lifetime** `'a`, học sau) thì literal dùng được:
```rust
struct PersonRef<'a> { name: &'a str, age: u8 }
match p { PersonRef { name: "Ram", age: 35 } => ..., _ => ... }   // ✅
```

### 4. Struct lồng nhau
```rust
struct Rect { top_left: Point, bottom_right: Point }
match r {
    Rect { top_left: Point { x: 0, .. }, .. } => "góc trên-trái nằm trên trục y",
    _ => "...",
}
```
> 📝 Bài giảng nói "trên trục z". Chính xác là `x == 0` nghĩa là điểm nằm trên **trục y** (mặt phẳng 2D không có trục z).

### 5. `if let` và `let` destructuring
```rust
if let Point { x: 0, y } = p { println!("x = 0, y = {y}"); }   // chỉ quan tâm 1 pattern
let Point { x, y } = p;                                         // tách struct thành biến (pattern luôn khớp)
```

### 6. 💡 Embedded: giải mã thanh ghi trạng thái
```rust
struct Status { ready: bool, error: bool, fifo_level: u8 }
match s {
    Status { error: true, .. } => "LỖI phần cứng",                                  // ưu tiên lỗi trước
    Status { ready: true, fifo_level: n @ 1.., .. } => format!("FIFO có {n} byte"),
    Status { ready: true, .. } => "sẵn sàng, FIFO rỗng",
    Status { ready: false, .. } => "đang bận",
}
```
🆚 Trong C phải viết `if (s.error) ... else if (s.ready && s.fifo_level > 0) ...`, rất dễ sót trường hợp. `match` buộc **phủ đủ mọi trường hợp** (exhaustive).

### 7. 💻 Code đầy đủ
📄 [projects/s12_67_struct_patterns/src/main.rs](../projects/s12_67_struct_patterns/src/main.rs) · chạy: `cargo run -q -p s12_67_struct_patterns`

```rust
//! Section 12 - Bài 67: Pattern matching with Struct
//! Chạy: cargo run -q -p s12_67_struct_patterns
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

struct Rectangle {
    width: u32,
    height: u32,
}

struct Person {
    name: String,
    age: u8,
}

/// Struct chứa &str cần lifetime 'a (học sau) — nhờ vậy pattern dùng literal được
struct PersonRef<'a> {
    name: &'a str,
    age: u8,
}

struct Rect {
    top_left: Point,
    bottom_right: Point,
}

/// Embedded: thanh ghi trạng thái đã giải mã
struct Status {
    ready: bool,
    error: bool,
    fifo_level: u8,
}

fn describe_point(p: Point) -> String {
    match p {
        // tên trong { } là TÊN FIELD; x1 là biến mới nhận giá trị của x
        Point { x: x1, .. } if x1 == 20 => format!("x = 20 (x1 = {x1})"),
        // giá trị cụ thể trong pattern
        Point { x: 0, y: 0 } => "gốc tọa độ".to_string(),
        // bổ sung: vừa so giá trị vừa gắn tên
        Point {
            x: 0,
            y: y_val @ 1..=100,
        } => format!("trên trục y, y = {y_val}"),
        // shorthand: `y` = `y: y`
        Point { y, .. } if y < 0 => format!("dưới trục x (y = {y})"),
        // catch-all
        Point { .. } => "điểm khác".to_string(),
    }
    // Point { x1, .. }
    //     ⛔ error[E0026]: struct `Point` does not have a field named `x1`
    // Point { x @ 20, .. }
    //     ⛔ error: unexpected `@` in struct pattern
    //        help: consider replacing `new_name @ field_name` with `field_name: new_name`
    // (bỏ arm `Point { .. }`)
    //     ⛔ error[E0004]: non-exhaustive patterns: `Point { x: i32::MIN..=19_i32, .. }` ... not covered
}

fn shape(r: &Rectangle) -> &'static str {
    match r {
        Rectangle { width, height } if width == height => "square",
        _ => "rectangle",
    }
}

fn find(p: &Person) -> String {
    match p {
        Person { age: 30, .. } => "30 tuổi".to_string(),
        // name: &String; String so được với &str
        Person { name, age: 35 } if name == "Ram" => "Ram, 35 tuổi".to_string(),
        // Person { name: "Ram", age: 35 }
        //     ⛔ error[E0308]: mismatched types — expected `String`, found `&str`
        // Person { age: 35, .., }
        //     ⛔ error: expected `}`, found `,`    (`..` phải ở cuối, không có dấu phẩy)
        // Person { age: 35, _ }
        //     ⛔ error: expected field pattern, found `_`  — help: use `..`
        Person { name: _, age } => format!("ai đó {age} tuổi"),
    }
}

fn find_ref(p: &PersonRef) -> &'static str {
    match p {
        PersonRef {
            name: "Ram",
            age: 35,
        } => "PersonRef: đúng Ram 35", // literal OK với &str
        _ => "PersonRef: không khớp",
    }
}

fn corner(r: &Rect) -> &'static str {
    match r {
        // struct lồng nhau: x == 0 → góc trên-trái nằm trên TRỤC Y
        Rect {
            top_left: Point { x: 0, .. },
            ..
        } => "góc trên-trái nằm trên trục y",
        _ => "góc trên-trái ở chỗ khác",
    }
}

fn check_status(s: &Status) -> String {
    match s {
        Status { error: true, .. } => "LỖI phần cứng".to_string(),
        Status {
            ready: true,
            fifo_level: n @ 1..,
            ..
        } => format!("sẵn sàng, FIFO có {n} byte"),
        Status { ready: true, .. } => "sẵn sàng, FIFO rỗng".to_string(),
        Status { ready: false, .. } => "đang bận".to_string(),
    }
}

fn main() {
    // ── 1. Point ─────────────────────────────────────────────────────
    for p in [
        Point { x: 20, y: 30 },
        Point { x: 0, y: 0 },
        Point { x: 0, y: 7 },
        Point { x: 5, y: -3 },
        Point { x: 5, y: 5 },
    ] {
        println!("[1] {p:?} → {}", describe_point(p));
    }

    // ── 2. Rectangle: hình vuông? ────────────────────────────────────
    let sq = Rectangle {
        width: 4,
        height: 4,
    };
    let rc = Rectangle {
        width: 4,
        height: 2,
    };
    println!("[2] 4x4 → {}, 4x2 → {}", shape(&sq), shape(&rc));

    // ── 3. Person: field String ──────────────────────────────────────
    for (name, age) in [("Ram", 30), ("Ram", 35), ("Shyam", 35)] {
        let p = Person {
            name: name.to_string(),
            age,
        };
        println!("[3] {name} {age} → {}", find(&p));
    }
    let pr = PersonRef {
        name: "Ram",
        age: 35,
    };
    println!("[3] {} ({})", find_ref(&pr), pr.name);

    // ── 4. Struct lồng nhau ──────────────────────────────────────────
    let r = Rect {
        top_left: Point { x: 0, y: 10 },
        bottom_right: Point { x: 8, y: 0 },
    };
    println!("[4] {} (bottom_right = {:?})", corner(&r), r.bottom_right);

    // ── 5. if let / let destructuring ────────────────────────────────
    let p = Point { x: 0, y: 42 };
    if let Point { x: 0, y } = p {
        println!("[5] if let: x = 0, y = {y}");
    }
    let Point { x, y } = p; // tách struct thành 2 biến
    println!("[5] let Point {{ x, y }} = p → x = {x}, y = {y}");

    // ── 6. Embedded: thanh ghi trạng thái ────────────────────────────
    for s in [
        Status {
            ready: true,
            error: false,
            fifo_level: 3,
        },
        Status {
            ready: true,
            error: false,
            fifo_level: 0,
        },
        Status {
            ready: false,
            error: true,
            fifo_level: 0,
        },
    ] {
        println!(
            "[6] ready={} error={} fifo={} → {}",
            s.ready,
            s.error,
            s.fifo_level,
            check_status(&s)
        );
    }
}
```

**Output:**
```
[1] Point { x: 20, y: 30 } → x = 20 (x1 = 20)
[1] Point { x: 0, y: 0 } → gốc tọa độ
[1] Point { x: 0, y: 7 } → trên trục y, y = 7
[1] Point { x: 5, y: -3 } → dưới trục x (y = -3)
[1] Point { x: 5, y: 5 } → điểm khác
[2] 4x4 → square, 4x2 → rectangle
[3] Ram 30 → 30 tuổi
[3] Ram 35 → Ram, 35 tuổi
[3] Shyam 35 → ai đó 35 tuổi
[3] PersonRef: đúng Ram 35 (Ram)
[4] góc trên-trái nằm trên trục y (bottom_right = Point { x: 8, y: 0 })
[5] if let: x = 0, y = 42
[5] let Point { x, y } = p → x = 0, y = 42
[6] ready=true error=false fifo=3 → sẵn sàng, FIFO có 3 byte
[6] ready=true error=false fifo=0 → sẵn sàng, FIFO rỗng
[6] ready=false error=true fifo=0 → LỖI phần cứng
```

### 🏋️ Bài tập
**Bài 1:** viết `fn quadrant(p: P) -> &'static str` trả `"I"`, `"II"`, `"III"`, `"IV"`, hoặc `"trên trục"` nếu `x == 0` hay `y == 0`.
- **Lời giải:**
  ```rust
  fn quadrant(p: P) -> &'static str {
      match p {
          P { x: 0, .. } | P { y: 0, .. } => "trên trục",
          P { x, y } if x > 0 && y > 0 => "I",
          P { x, y } if x < 0 && y > 0 => "II",
          P { x, y } if x < 0 && y < 0 => "III",
          _ => "IV",
      }
  }
  // (1,2) (-1,2) (-1,-2) (1,-2) (0,5) → I II III IV trên trục
  ```

**Bài 2:** vì sao `Person { name: "Ram", .. }` lỗi khi `name: String`? Sửa 2 cách.
- **Lời giải:** `"Ram"` là `&str`, field là `String`. Cách 1: guard `Person { name, .. } if name == "Ram"`. Cách 2: đổi field thành `&'a str` (struct có lifetime).

### ❓ Quiz
**Câu 1.** `Point { x1, .. }` khi struct có field `x`, `y`?
A. Gắn x1 = x  B. Lỗi `E0026`

**Câu 2.** Viết đúng "x bằng 20, gắn vào biến v"?
A. `Point { v @ 20, .. }`  B. `Point { x: v @ 20, .. }`

**Câu 3.** `Point { x: 1, .., }`?
A. OK  B. Lỗi: `..` phải ở cuối, không có dấu phẩy

**Câu 4.** Bỏ qua các field còn lại dùng gì?
A. `_`  B. `..`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Bên trái phải là tên field |
| 2 | **B** | Dạng `field: tên @ pattern` |
| 3 | **B** | `expected '}', found ','` |
| 4 | **B** | `_` chỉ thay **một** pattern, ví dụ `name: _` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Cú pháp | `T { field: pattern, field2, .. }` · `..` ở cuối, không phẩy |
| Shorthand | `T { x, .. }` = `T { x: x, .. }` |
| Guard | `T { w, h } if w == h` |
| `@` | `field: tên @ 1..=100` (không phải `tên @ field`) |
| `String` | Không dùng literal trong pattern → guard `if name == "..."` |
| Lồng nhau | `Rect { top_left: Point { x: 0, .. }, .. }` |
| `if let` / `let` | Một pattern / destructuring |

---

## Bài 68: ref and @ usage in pattern matching with Struct

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu vì sao match field `String` làm struct bị **partially moved**
- Dùng `ref` / `ref mut` để gắn **tham chiếu** trong pattern
- Dùng `@` để gắn tên cho giá trị vừa khớp, kể cả với range và cả struct
- Biết cách hiện đại: match trên `&p` / `&mut p`

### 1. Vấn đề: pattern binding MOVE field
```rust
match p {
    Person { name, age: 35 } => println!("{name}"),   // name: String bị MOVE ra khỏi p
    _ => {}
}
println!("{:?}", p);
// ⛔ error[E0382]: borrow of partially moved value: `p`
//    help: borrow this binding in the pattern to avoid moving the value
```

### 2. `ref`: gắn tham chiếu thay vì move
```rust
match p {
    Person { ref name, age: 35 } => ...,   // name: &String → p KHÔNG bị move
    _ => {}
}
println!("{:?}", p);                      // ✅
```
`ref name` = `name: ref name`. `ref mut` thì cho phép **sửa** qua pattern:
```rust
match p { Person { ref mut name, age: 35 } => name.push_str(" Kumar"), _ => {} }
// Person { name: "Ram Kumar", age: 35 }
```
🆚 `&` trong pattern và `ref` **ngược nhau**: `&x` trong pattern **khớp** một tham chiếu và lấy giá trị ra. `ref x` **tạo** tham chiếu tới giá trị đang match.

### 3. `@`: gắn tên cho giá trị vừa khớp
```rust
match p {
    Person { name: ref n, age: p_age @ 35 } => println!("{n}, p_age = {p_age}"),
    _ => {}
}
```
Kết hợp với range (bổ sung):
```rust
match p.age {
    a @ 0..=17  => "trẻ em",
    a @ 18..=60 => "người lớn",
    a           => "cao tuổi",
}
```

### 4. Cách hiện đại: match trên `&p` / `&mut p` (bổ sung)
Từ Rust 2018, **match ergonomics**: match một **tham chiếu** thì các binding tự động thành tham chiếu, không cần viết `ref`:
```rust
match &p     { Person { name, age: 35 } => ..., _ => {} }   // name: &String
match &mut p { Person { age, .. } => *age += 1 }            // age: &mut u8
```
Code hiện đại thường dùng cách này. `ref` vẫn gặp trong code cũ, và cần thiết khi buộc phải match **giá trị** (không phải tham chiếu).

### 5. Gắn tên cho **cả** struct: `whole @ Pattern`
```rust
#[derive(Debug, Clone, Copy)]
struct Reading { sensor_id: u8, value: u16 }
match r {
    whole @ Reading { value: v @ 800.., .. } => println!("QUÁ NGƯỠNG: {whole:?} (v = {v})"),
    Reading { sensor_id, .. } => ...,
}
```
| Trường hợp | Kết quả (đã chạy thử) |
|---|---|
| Struct **Copy**, gắn cả `whole` lẫn field | ✅ |
| `Person` (có `String`): `whole @ Person { age: 35, .. }` | ✅ (field `age` là Copy, không gắn field String) |
| `whole @ Person { ref name, age: 35 }` | ⛔ `error: borrow of moved value`: `whole` lấy `p` trong khi `name` lại mượn `p` |

### 6. 💡 Embedded
- **Xem gói tin lớn mà không move:** `match &frame { Frame { cmd: 0x10, ref payload, .. } => handle(payload), .. }`. Buffer không bị copy hay move.
- **Phân loại theo ngưỡng:** `Reading { value: v @ 800.., .. } => alarm(v)`: gắn giá trị để log hoặc gửi đi.

### 7. 💻 Code đầy đủ
📄 [projects/s12_68_struct_ref_at/src/main.rs](../projects/s12_68_struct_ref_at/src/main.rs) · chạy: `cargo run -q -p s12_68_struct_ref_at`

```rust
//! Section 12 - Bài 68: ref and @ usage in pattern matching with Struct
//! Chạy: cargo run -q -p s12_68_struct_ref_at
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// Bài giảng cố ý dùng `match` để dạy pattern. Clippy sẽ khuyên:
//   single_match         → match chỉ 1 arm có ý nghĩa: dùng `if let`
//   match_single_binding → match chỉ 1 arm luôn khớp: dùng `let`
#![allow(clippy::single_match, clippy::match_single_binding)]

#[derive(Debug)]
struct Person {
    name: String,
    age: u8,
}

#[derive(Debug, Clone, Copy)]
struct Reading {
    sensor_id: u8,
    value: u16,
}

fn main() {
    let mut p = Person {
        name: String::from("Ram"),
        age: 35,
    };

    // ── 1. Vấn đề: pattern `name` MOVE String ra khỏi p ──────────────
    // match p {
    //     Person { name, age: 35 } => println!("{name}"),
    //     _ => {}
    // }
    // println!("{:?}", p);
    //     ⛔ error[E0382]: borrow of partially moved value: `p`
    //        help: borrow this binding in the pattern to avoid moving the value

    // ── 2. ref: gắn THAM CHIẾU thay vì move ──────────────────────────
    match p {
        Person { ref name, age: 35 } => println!("[2] ref name = {name} (name: &String)"),
        _ => println!("[2] không khớp"),
    }
    println!("[2] p vẫn dùng được: {p:?}");

    // ── 3. @: gắn tên cho giá trị VỪA KHỚP ───────────────────────────
    match p {
        Person {
            name: ref n,
            age: p_age @ 35,
        } => println!("[3] {n} khớp tuổi, p_age = {p_age}"),
        _ => {}
    }
    match p.age {
        a @ 0..=17 => println!("[3] {a}: trẻ em"),
        a @ 18..=60 => println!("[3] {a}: người lớn (@ với range)"),
        a => println!("[3] {a}: cao tuổi"),
    }

    // ── 4. ref mut: sửa field ngay trong pattern ─────────────────────
    match p {
        Person {
            ref mut name,
            age: 35,
        } => name.push_str(" Kumar"),
        _ => {}
    }
    println!("[4] sau ref mut: {p:?}");

    // ── 5. Cách hiện đại: match trên &p / &mut p (match ergonomics) ──
    match &p {
        Person { name, age: 35 } => println!("[5] match &p: name = {name} (tự là &String)"),
        _ => {}
    }
    match &mut p {
        Person { age, .. } => *age += 1, // age: &mut u8
    }
    println!("[5] match &mut p: age = {}", p.age);

    // ── 6. Gắn tên cho CẢ struct: whole @ Pattern ────────────────────
    let r = Reading {
        sensor_id: 2,
        value: 812,
    };
    match r {
        // Reading là Copy → vừa gắn whole vừa gắn value được
        whole @ Reading {
            value: v @ 800.., ..
        } => println!("[6] QUÁ NGƯỠNG: {whole:?} (v = {v})"),
        Reading { sensor_id, .. } => println!("[6] sensor {sensor_id} bình thường"),
    }
    // Với Person (có String): whole @ Person { ref name, age: 35 }
    //     ⛔ error: borrow of moved value — whole lấy p, name lại mượn p cùng lúc
    let q = Person {
        name: String::from("Sita"),
        age: 35,
    };
    match q {
        whole @ Person { age: 35, .. } => {
            println!("[6] whole @ (không gắn field String): {whole:?}")
        }
        _ => {}
    }
}
```

**Output:**
```
[2] ref name = Ram (name: &String)
[2] p vẫn dùng được: Person { name: "Ram", age: 35 }
[3] Ram khớp tuổi, p_age = 35
[3] 35: người lớn (@ với range)
[4] sau ref mut: Person { name: "Ram Kumar", age: 35 }
[5] match &p: name = Ram Kumar (tự là &String)
[5] match &mut p: age = 36
[6] QUÁ NGƯỠNG: Reading { sensor_id: 2, value: 812 } (v = 812)
[6] whole @ (không gắn field String): Person { name: "Sita", age: 35 }
```
> 🔧 Code bài giảng dùng `match` với một arm để dạy pattern. Clippy gợi ý `single_match` (dùng `if let`) và `match_single_binding` (dùng `let`), nên file có `#![allow(...)]` kèm giải thích.

### 🏋️ Bài tập
**Bài 1:** `struct Packet { kind: u8, payload: String }`. Match: nếu `kind` trong `1..=3` thì in `kind` và `payload`, và **sau đó vẫn in được cả packet**.
- **Lời giải:**
  ```rust
  match pk {
      Packet { kind: k @ 1..=3, ref payload } => println!("kind {k}, payload {payload}"),
      _ => {}
  }
  println!("{pk:?}");   // ✅ nhờ `ref payload`
  // kind 2, payload TEMP=25
  // Packet { kind: 2, payload: "TEMP=25" }
  ```

**Bài 2:** viết lại Bài 1 không dùng `ref`.
- **Lời giải:** match trên tham chiếu: `match &pk { Packet { kind: k @ 1..=3, payload } => ..., _ => {} }`. `payload` tự là `&String`, `k` là `&u8`.

### ❓ Quiz
**Câu 1.** `match p { Person { name, .. } => .. }` rồi dùng `p`?
A. OK  B. Lỗi `E0382 partially moved`

**Câu 2.** `ref name` cho `name` kiểu gì (field `String`)?
A. `String`  B. `&String`

**Câu 3.** Gắn tuổi vừa khớp vào biến `a` khi tuổi trong 18..=60?
A. `age: a @ 18..=60`  B. `age @ a 18..=60`

**Câu 4.** `match &p { Person { name, .. } => .. }`: `name` kiểu gì?
A. `String`  B. `&String`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Binding mặc định là move |
| 2 | **B** | `ref` tạo tham chiếu |
| 3 | **A** | `field: tên @ pattern` |
| 4 | **B** | Match ergonomics |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Vấn đề | Binding field không-Copy trong pattern = **move** → partially moved |
| `ref` / `ref mut` | Gắn `&T` / `&mut T` thay vì move |
| `@` | `tên @ pattern`: gắn giá trị vừa khớp (giá trị, range, cả struct) |
| Hiện đại | `match &x` / `match &mut x` → binding tự là tham chiếu |
| `whole @ T { .. }` | OK nếu không xung đột move/borrow |

---

## 🏁 Tổng kết Section 12: Structs

| Chủ đề | Nhớ gì |
|---|---|
| 3 loại struct | Named `struct P { x: i32 }` · Tuple `struct P(i32);` · Unit `struct M;` (0 byte) |
| Định nghĩa | Kiểu field bắt buộc · không `;` sau `}` · `UpperCamelCase` / `snake_case` |
| Khởi tạo | Đủ mọi field, bằng tên · shorthand `P { x, y }` · `..Default::default()` · `..other` (move field không-Copy!) |
| Mutability | Theo cả instance (`let mut`) · không có `mut` từng field |
| In | `#[derive(Debug)]` + `{:?}` / `{:#?}` |
| Move / Copy | Mặc định **move** · `#[derive(Clone, Copy)]` khi mọi field Copy · Clone = `.clone()` tường minh |
| Default | `#[derive(Default)]` hoặc `impl Default` (mặc định có ý nghĩa: 115200 8N1) |
| Newtype | `struct Millivolts(u32);`: kiểu riêng, zero-cost, chống nhầm đơn vị (khác `typedef` của C) |
| `impl` | Method `&self` / `&mut self` / `self` · associated fn `T::f()` · constructor `new` → `Self` · `const fn` cho `static` |
| Pattern | `T { field: pat, .. }` · guard · `field: v @ range` · `ref` / `ref mut` · match `&x` |
| Bố cục | Rust tự sắp field · `#[repr(C)]` cho FFI / thanh ghi / gói tin |
| Embedded | Driver = struct + method · `release(self)` chặn dùng sau khi giải phóng · config struct + `Default` · typestate bằng unit struct |

> 🔑 **Ý quan trọng nhất của Section 12:** struct + `impl` thay cho class. Ownership vẫn áp dụng trên từng field: gán, update syntax và pattern đều có thể **move**. Còn `&self` / `&mut self` / `self` cho biết **chính xác** mỗi method làm gì với dữ liệu.

# Section 3: Variables and Data types

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 13 | Variables, mutability and data types explanation | [Bài 13](#bài-13-variables-mutability-and-data-types) | [s03_13_variables_datatypes](../projects/s03_13_variables_datatypes/src/main.rs) |
| 14 | 'as' keyword and storing ASCII values | [Bài 14](#bài-14-as-keyword-and-storing-ascii-values) | [s03_14_as_ascii](../projects/s03_14_as_ascii/src/main.rs) |
| 15 | char data type | [Bài 15](#bài-15-char-data-type) | [s03_15_char_bool](../projects/s03_15_char_bool/src/main.rs) |
| 16 | Exercise-diy-4 | [Bài 16](#bài-16-exercise-diy-4) (⏳ chưa có đề) | |
| 17 | Array and array iteration | [Bài 17](#bài-17-array-and-array-iteration) | [s03_17_arrays](../projects/s03_17_arrays/src/main.rs) |
| 18 | Exercise-diy-5 | [Bài 18](#bài-18-exercise-diy-5-đổi-số-giây-sang-giờ-hhmmss) | [s03_18_diy5_time](../exercises/s03_18_diy5_time/src/main.rs) |
| 19 | Arithmetic operators and short hand notations | [Bài 19](#bài-19-arithmetic-operators-and-short-hand-notations) | [s03_19_arithmetic](../projects/s03_19_arithmetic/src/main.rs) |
| 20 | Writing a Function in Rust | [Bài 20](#bài-20-writing-a-function-in-rust) | [s03_20_functions](../projects/s03_20_functions/src/main.rs) |

➡️ [Tổng kết Section 3](#-tổng-kết-section-3-variables-and-data-types)

---

## Bài 13: Variables, mutability and data types

Nội dung: kiểu dữ liệu nguyên thủy · khai báo biến · **type inference** · **mutable / immutable** · quy tắc đặt tên biến.

### 1. Kiểu dữ liệu nguyên thủy (primitive types)
**Primitive** = có sẵn trong ngôn ngữ, **không cần thêm thư viện** nào. Đây là nền móng cho các kiểu phức tạp hơn (struct, enum, Vec, String, HashMap: học sau).

| Nhóm | Kiểu Rust | Tương đương C/C++ |
|---|---|---|
| Số nguyên có dấu | `i8` `i16` `i32` `i64` `i128` `isize` | `int8_t` ... `int64_t`, `intptr_t` / `ptrdiff_t` |
| Số nguyên không dấu | `u8` `u16` `u32` `u64` `u128` `usize` | `uint8_t` ... `uint64_t`, `size_t` / `uintptr_t` |
| Số thực | `f32` `f64` | `float` `double` |
| Logic | `bool` | `bool` (`<stdbool.h>`) |
| Ký tự | `char` | ⚠️ **khác C**: `char` của Rust là **4 byte (Unicode)**, không phải 1 byte (học ở Bài 15) |
| Mảng | `[T; N]` (vd `[i32; 5]`) | `int arr[5]` |
| Slice | `&[T]` | con trỏ + độ dài (fat pointer, đã gặp ở Section 1) |
| Tuple | `(T1, T2, T3, ...)` | gần giống `struct` không tên / `std::tuple` |

### 2. Kiểu số: kích thước và phạm vi

| Kiểu | Byte | Phạm vi | C |
|---|---|---|---|
| `i8` | 1 | -128 .. 127 | `int8_t` |
| `i16` | 2 | -32 768 .. 32 767 | `int16_t` |
| `i32` | 4 | -2 147 483 648 .. 2 147 483 647 | `int32_t` |
| `i64` | 8 | ≈ -9.2·10¹⁸ .. 9.2·10¹⁸ | `int64_t` |
| `i128` | 16 | ≈ ±1.7·10³⁸ | `__int128` (gcc, không chuẩn) |
| `isize` | 4 hoặc 8 | phụ thuộc nền tảng | `intptr_t` |
| `u8` | 1 | 0 .. 255 | `uint8_t` |
| `u16` | 2 | 0 .. 65 535 | `uint16_t` |
| `u32` | 4 | 0 .. 4 294 967 295 | `uint32_t` |
| `u64` | 8 | 0 .. ≈ 1.8·10¹⁹ | `uint64_t` |
| `u128` | 16 | 0 .. ≈ 3.4·10³⁸ | `unsigned __int128` |
| `usize` | 4 hoặc 8 | phụ thuộc nền tảng | `size_t` |
| `f32` | 4 | ≈ ±3.4·10³⁸ | `float` |
| `f64` | 8 | ≈ ±1.8·10³⁰⁸ | `double` |

- Tên kiểu tự nói lên kích thước: `i` = integer có dấu, `u` = unsigned, số = **số bit**.
- `i128` / `u128` có từ Rust 1.26.
- **`isize` / `usize`**: 4 byte trên máy 32-bit, 8 byte trên máy 64-bit. Kích thước được **chốt lúc compile** theo kiến trúc đích, **không đổi lúc chạy**. Dùng cho **địa chỉ bộ nhớ** và **index** của mảng/collection.
- Xem nhanh giới hạn: `i32::MIN`, `i32::MAX`, `u8::MAX`...

> 💡 **Embedded:** trên MCU 32-bit (Cortex-M, ESP32) thì `usize` = 4 byte.
> Rust **không có kiểu `int` "mơ hồ"** như C: `int` của C là 2 byte trên AVR nhưng 4 byte trên ARM, rất dễ gây bug khi port code. Rust luôn ghi rõ số bit.

### 3. Khai báo biến với `let` và type inference
```rust
let value = 10;          // không ghi kiểu → compiler TỰ SUY RA: i32
let sum = 10 + value;    // i32 + i32 → sum: i32
println!("{}", sum);
```
- **Type inference** (suy luận kiểu): compiler phân tích **cách biến được dùng** để tự tìm ra kiểu. Mọi thứ diễn ra **lúc compile**, không tốn gì lúc chạy, và **không phải** kiểu động như Python.
- Số nguyên không ghi kiểu thì mặc định là **`i32`**, số thực mặc định là **`f64`**.

**Ghi kiểu tường minh (type annotation):** `let tên: kiểu = giá_trị;`
```rust
let value: u16 = 10;     // quy ước: KHÔNG có dấu cách trước ":", CÓ 1 dấu cách sau ":"
let sum = 10 + value;    // 10 được hiểu là u16 → sum: u16
```
> Quy ước: luôn có **1 dấu cách quanh toán tử** (`=`, `+`, `*`...). `cargo fmt` tự lo việc này.

### 4. Biến phải được khởi tạo trước khi dùng
```rust
let value: u16;
let sum = 10 + value;    // ⛔ error[E0381]: used binding `value` isn't initialized
```
- C: biến cục bộ chưa khởi tạo **vẫn chạy**, mang **giá trị rác** (xem lại lỗi 8 ở Section 1).
- Rust: **không tự gán 0**, cũng **không cho chạy**: bắt buộc phải gán giá trị.
- Khởi tạo muộn (`let value: u16;` rồi sau đó mới `value = 0;`) vẫn hợp lệ nhưng **không khuyến khích**. Nên khởi tạo ngay khi khai báo.

### 5. Kiểu được suy ra từ ngữ cảnh
Ngữ cảnh có thể là phép gán, phép tính, lời gọi hàm... Compiler nhìn **cả đoạn code**, không chỉ dòng khai báo:
```rust
let num1 = 5;              // chưa chốt kiểu...
let num2 = 10;             // chưa chốt kiểu...
let sum: u8 = num1 + num2; // ...dòng này cần kết quả u8 → num1, num2 PHẢI là u8
```
```
[4] sum = 15  (num1: u8, num2: u8, sum: u8)      ← in ra bằng hàm type_of(): KHÔNG phải i32!
```
⚠️ Type inference **không phải lúc nào cũng làm được**. Khi có chỗ mơ hồ, compiler báo lỗi và bạn phải tự ghi kiểu.

### 6. Không tự động đổi kiểu, kể cả khi giá trị "vừa"
```rust
let num1: i32 = 5;
let num2: i32 = 10;
let sum: u8 = num1 + num2;           // ⛔ error[E0308]: mismatched types: expected `u8`, found `i32`
let sum: u8 = (num1 + num2) as u8;   // ✅ ép kiểu TƯỜNG MINH bằng `as`
```
15 vừa với `u8`, nhưng Rust **vẫn không cho** gán `i32` vào `u8` một cách ngầm định, vì việc đó dễ sinh bug (mất dữ liệu khi giá trị lớn). Muốn đổi kiểu thì phải **viết ra** bằng `as`, tức là "tôi biết mình đang làm gì".

> 🆚 **C:** `uint8_t sum = a + b;` với `a`, `b` là `int32_t` → compile bình thường, **cắt bớt bit âm thầm** (gcc chỉ cảnh báo khi bật `-Wconversion`).

### 7. Mặc định là IMMUTABLE: muốn thay đổi phải ghi `mut`
```rust
let num = 10;
num = 20;              // ⛔ error[E0384]: cannot assign twice to immutable variable `num`

let mut counter = 10;  // ✅ `mut` = mutable: được phép thay đổi
counter = 20;
```

| | C | Rust |
|---|---|---|
| Không đổi được | `const int num = 10;` (phải **tự ghi** `const`) | `let num = 10;` (**mặc định**) |
| Đổi được | `int num = 10;` (**mặc định**) | `let mut num = 10;` (phải **tự ghi** `mut`) |

**Rust làm ngược với C:** an toàn là mặc định, còn muốn "nguy hiểm hơn" thì phải nói rõ ra. Khi đọc code, thấy `mut` là biết ngay **biến này sẽ bị thay đổi** ở đâu đó.

### 8. Kiểm tra kiểu nghiêm ngặt và khái niệm Trait
```rust
let num1 = 20;
let num2 = 4.5;
let mul = num1 * num2;              // ⛔ error[E0277]: cannot multiply `{integer}` by `{float}`
let mul = num1 * (num2 as i32);     // ✅ 20 * 4   = 80   (4.5 as i32 = 4, CẮT phần thập phân)
let mul = num1 as f64 * num2;       // ✅ 20.0 * 4.5 = 90
```
> 🆚 **C:** `20 * 4.5` hợp lệ: `int` được **tự động nâng (promote)** lên `double`. Rust **không có** chuyển đổi ngầm này.

**Vì sao thông báo lỗi lại nhắc tới "trait `Mul`"?**
Trong Rust, toán tử `*` **thực chất là gọi hàm** `mul()` của **trait `Mul`**:
```
num1 * num2    ⟹    Mul::mul(num1, num2)
```
Compiler tìm xem kiểu `i32` có **cài đặt (implement)** `Mul` với vế phải là `f64` không. Không có thì báo lỗi.

**Trait là gì?**
- **Trait** = tập hợp các **chữ ký hàm** (method signature) mà một kiểu có thể cài đặt. Nó giống một **"hợp đồng"**: kiểu nào ký hợp đồng thì phải cung cấp đủ các hàm đó.
- Kiểu nào cài đặt cùng một trait thì có thể dùng **thay thế cho nhau**. Đây là tính **đa hình (polymorphism)**.

| Ngôn ngữ | Khái niệm tương đương trait |
|---|---|
| Java / C# | `interface` |
| C++ | class chỉ có hàm thuần ảo (`virtual ... = 0`); `operator*` overload |
| **C (embedded)** | `struct` chứa **con trỏ hàm** của driver (ops table), ví dụ `struct uart_ops { int (*write)(...); int (*read)(...); };`. Mỗi loại UART tự điền các hàm của mình |

Trang tài liệu [`i32`](https://doc.rust-lang.org/std/primitive.i32.html), mục *Trait Implementations*, cho thấy `i32` cài đặt `Mul` cho các trường hợp:

| Phép nhân | Hợp lệ? |
|---|---|
| `i32 * i32` | ✅ |
| `i32 * &i32` (nhân với reference) | ✅ → `num1 * &num1 = 400` |
| `i32 * f64` | ❌ không có implementation |

`String` **hoàn toàn không** cài đặt `Mul`:
```rust
let msg = "Hello".to_string();
let m = msg * 4;      // ⛔ error[E0369]: cannot multiply `String` by `{integer}`
let m = msg * msg2;   // ⛔ error[E0369]: cannot multiply `String` by `String`
msg.repeat(3)         // ✅ muốn lặp chuỗi thì dùng hàm có sẵn → "HelloHelloHello"
```
> Kiểu do bạn tự định nghĩa có thể tự cài đặt `Mul` (giống operator overloading của C++). Phần này sẽ học ở các section sau.

### 9. Giá trị vượt phạm vi của kiểu
```rust
println!("{} .. {}", i32::MIN, i32::MAX);   // -2147483648 .. 2147483647

let big: i32 = 2147483648;   // ⛔ error: literal out of range for `i32`
```
- Lỗi này đến từ **lint `overflowing_literals`**, mức mặc định là **deny**. Đây là kiểm tra tĩnh đã học ở Bài 8.
- Cố ý tắt lint để quan sát:
  ```rust
  #[allow(overflowing_literals)]
  let big: i32 = 2147483648;   // → -2147483648: bị "quay vòng" (wrap around) sang số âm
  ```
  Dữ liệu bị **hiểu sai** ngay trong source code. Vì thế Rust chặn mặc định.

> 🆚 **C:** `int32_t x = 2147483648;` → gcc chỉ **cảnh báo** (`-Woverflow`), vẫn compile.

### 10. Quy tắc và quy ước đặt tên biến
*(Slide có liệt kê mục này. Phần dưới đây được bổ sung và đã kiểm tra bằng compiler.)*

**Quy tắc (bắt buộc), sai là lỗi compile:**
| Quy tắc | Ví dụ sai | Lỗi |
|---|---|---|
| Chỉ gồm chữ cái, chữ số, `_` | `let my-var` | |
| **Không** bắt đầu bằng chữ số | `let 1abc = 1;` | `expected identifier, found '1abc'` |
| **Không** trùng từ khóa | `let fn = 1;` | `expected identifier, found keyword 'fn'` |
| Phân biệt hoa/thường | `count` ≠ `Count` | |

**Quy ước (nên theo), sai chỉ bị cảnh báo:**
| Dùng cho | Kiểu viết | Ví dụ |
|---|---|---|
| Biến, hàm | `snake_case` | `user_age`, `calculate_emi()` |
| Kiểu (struct, enum, trait) | `UpperCamelCase` | `UartConfig`, `Mul` |
| Hằng số (`const`, `static`) | `SCREAMING_SNAKE_CASE` | `MAX_BUFFER_SIZE` |

```rust
let myVar = 1;   // ⚠️ warning: variable `myVar` should have a snake case name
```
- Tên bắt đầu bằng `_` (`_unused`) = biến **cố ý không dùng** (Bài 8).

### 11. Code đầy đủ
📄 [projects/s03_13_variables_datatypes/src/main.rs](../projects/s03_13_variables_datatypes/src/main.rs) · chạy: `cargo run -q -p s03_13_variables_datatypes`

```rust
//! Section 3 - Bài 13: Variables, mutability and data types explanation
//! Chạy: cargo run -q -p s03_13_variables_datatypes
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

/// Trả về TÊN KIỂU của một biến (chỉ dùng để học / debug).
/// `<T>` là generic, `&T` là reference — sẽ học sau, giờ chỉ cần dùng.
fn type_of<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}

fn main() {
    // ── 1. Khai báo biến + type inference ───────────────────────────
    let value = 10; // không ghi kiểu → compiler tự suy ra: i32
    let sum = 10 + value; // i32 + i32 → i32
    println!(
        "[1] sum = {sum}  (value: {}, sum: {})",
        type_of(&value),
        type_of(&sum)
    );

    // ── 2. Ghi kiểu tường minh: `tên: kiểu` ─────────────────────────
    let value: u16 = 10;
    let sum = 10 + value; // 10 được hiểu là u16 cho khớp → sum: u16
    println!("[2] sum = {sum}  (sum: {})", type_of(&sum));

    // ── 3. Biến phải được khởi tạo trước khi dùng ───────────────────
    // let value: u16;
    // let sum = 10 + value;
    //     ⛔ error[E0381]: used binding `value` isn't initialized

    // ── 4. Kiểu được suy ra từ NGỮ CẢNH sử dụng ─────────────────────
    let num1 = 5; // chưa biết kiểu...
    let num2 = 10; // chưa biết kiểu...
    let sum: u8 = num1 + num2; // ...tới đây compiler hiểu: num1, num2 phải là u8
    println!(
        "[4] sum = {sum}  (num1: {}, num2: {}, sum: {})",
        type_of(&num1),
        type_of(&num2),
        type_of(&sum)
    );

    // ── 5. Không tự động đổi kiểu, kể cả khi giá trị "vừa" ──────────
    let num1: i32 = 5;
    let num2: i32 = 10;
    // let sum: u8 = num1 + num2;
    //     ⛔ error[E0308]: mismatched types — expected `u8`, found `i32`
    let sum: u8 = (num1 + num2) as u8; // ✅ ép kiểu TƯỜNG MINH bằng `as`
    println!("[5] sum = {sum}  (sum: {})", type_of(&sum));

    // ── 6. Mặc định là IMMUTABLE (không đổi được) ───────────────────
    let num = 10;
    // num = 20;
    //     ⛔ error[E0384]: cannot assign twice to immutable variable `num`
    println!("[6] num = {num}");

    let mut counter = 10; // `mut` → được phép thay đổi
    println!("[6] counter = {counter}");
    counter = 20;
    println!("[6] counter = {counter} (sau khi đổi)");

    // ── 7. Kiểm tra kiểu nghiêm ngặt: không trộn int với float ──────
    let num1 = 20;
    let num2 = 4.5;
    // let mul = num1 * num2;
    //     ⛔ error[E0277]: cannot multiply `{integer}` by `{float}`
    let mul = num1 * (num2 as i32); // 4.5 as i32 = 4 (cắt phần thập phân) → 80
    println!("[7] {num1} * ({num2} as i32) = {mul}");
    let mul_f = num1 as f64 * num2; // hoặc đổi num1 sang f64 → 90
    println!("[7] ({num1} as f64) * {num2} = {mul_f}");

    // i32 * &i32 vẫn được: vì i32 CÓ cài đặt trait Mul<&i32>
    let num3 = &num1; // num3: &i32 (reference — học sau)
    println!(
        "[7] num1 * num3 = {}  (num3: {})",
        num1 * num3,
        type_of(&num3)
    );

    // ── 8. String không có trait Mul → không nhân được ──────────────
    let msg = "Hello".to_string();
    // let m = msg * 4;
    //     ⛔ error[E0369]: cannot multiply `String` by `{integer}`
    println!("[8] msg = {msg}, msg.repeat(3) = {}", msg.repeat(3)); // muốn lặp chuỗi thì dùng .repeat()

    // ── 9. Giá trị vượt phạm vi của kiểu ────────────────────────────
    println!("[9] i32 nằm trong khoảng {} .. {}", i32::MIN, i32::MAX);
    // let big: i32 = 2147483648;
    //     ⛔ error: literal out of range for `i32`  (lint overflowing_literals mặc định là deny)
    #[allow(overflowing_literals)] // cố ý tắt lint chỉ để quan sát
    let big: i32 = 2147483648; // = i32::MAX + 1 → bị "quay vòng" thành số âm
    println!("[9] 2147483648 lưu vào i32 thành: {big}");
}
```

**Output:**
```
[1] sum = 20  (value: i32, sum: i32)
[2] sum = 20  (sum: u16)
[4] sum = 15  (num1: u8, num2: u8, sum: u8)
[5] sum = 15  (sum: u8)
[6] num = 10
[6] counter = 10
[6] counter = 20 (sau khi đổi)
[7] 20 * (4.5 as i32) = 80
[7] (20 as f64) * 4.5 = 90
[7] num1 * num3 = 400  (num3: &i32)
[8] msg = Hello, msg.repeat(3) = HelloHelloHello
[9] i32 nằm trong khoảng -2147483648 .. 2147483647
[9] 2147483648 lưu vào i32 thành: -2147483648
```

---

## Bài 14: 'as' keyword and storing ASCII values

Nội dung: ép kiểu bằng **`as`** · **suffix** ghi kiểu cho con số · **underscore literal** · **byte literal `b'..'`** để lưu mã ASCII · **`u8` vs `char`**.

### 1. Từ khóa `as`: ép kiểu TƯỜNG MINH
- `as` dùng để **chuyển một giá trị kiểu nguyên thủy này sang kiểu nguyên thủy khác**.
- Rust **không bao giờ tự ép kiểu** (đã thấy lỗi `E0308` ở Bài 13). Viết `as` tức là bạn nói với compiler: *"tôi biết mình đang đổi kiểu, và tôi chấp nhận có thể **mất dữ liệu**"*.
- `as` còn dùng để **đổi tên khi import** (`use std::io::Result as IoResult;`). Phần này học sau.

```rust
let a: i32 = 300;
let b = a as u8;      // 44  ← mất dữ liệu, nhưng bạn đã "ký tên" bằng chữ `as`
```

🆚 **So với C:**

| | C | Rust |
|---|---|---|
| Ép kiểu ngầm | `uint8_t b = a;` ✅ compile được, **im lặng cắt bit** (chỉ cảnh báo nếu bật `-Wconversion`) | `let b: u8 = a;` ⛔ **lỗi E0308** |
| Ép kiểu tường minh | `(uint8_t)a` | `a as u8` |

> 💡 Nói cách khác: trong C, ép kiểu **ngầm** là mặc định, viết `(type)` là tùy bạn. Trong Rust thì **bắt buộc phải viết `as`**, nên khi đọc code, mọi chỗ có thể mất dữ liệu đều **nhìn thấy được**.

### 2. Suffix: ghi kiểu ngay trên con số
Gắn tên kiểu **ngay sau con số**:

```rust
let num1 = 100u8;        // = let num1: u8 = 100;
let num1 = 100_u8;       // giống hệt, thêm _ cho dễ đọc
let num2 = 0xffff_u32;
let num3 = 0.5_f32;
```

- Số nguyên: `u8 i8 u16 i16 u32 i32 u64 i64 u128 i128 isize usize`
- Số thực: `f32 f64`
- **Chỉ dùng được với kiểu SỐ nguyên thủy**: `5_string` ⛔ `error: invalid suffix 'string' for number literal`

🆚 **So với C:** C cũng có suffix nhưng ít và mơ hồ: `100U`, `100L`, `100UL`, `0.5f`. Độ rộng của `L` lại **tùy platform** (`long` là 4 byte trên ARM 32-bit, 8 byte trên Linux 64-bit). Rust ghi rõ **số bit** luôn: `100_u32`, `100_i64`.

### 3. Underscore literal: dấu `_` để dễ đọc số
Compiler **bỏ qua hoàn toàn** dấu `_`, nó chỉ để mắt người đọc dễ hơn:

```rust
let x = 1_000_000;            // = 1000000
let y = 0xff_ff_ff_ff_u32;    // = 0xffffffff  (kết hợp được với suffix)
let z = 3_.1423_56_f32;       // = 3.142356
let reg = 0b1010_0000_u8;     // ⭐ embedded: tách từng nibble khi viết giá trị thanh ghi
```

> 🔧 **Clippy:** ví dụ `3_.1423_56_f32` trên slide bị clippy cảnh báo `inconsistent_digit_grouping` (nhóm không đều) và gợi ý `3.142_356_f32`. Code vẫn đúng, chỉ là khó đọc.

🆚 **So với C/C++:** C **không có** cái này. C++14 có nhưng dùng dấu nháy: `1'000'000`, `0b1010'0000`.

### 4. Lưu mã ASCII: byte literal `b'..'`
Mã ASCII nằm trong khoảng 0..127, vừa với **`u8`** (0..255). Muốn lưu **mã ASCII của một ký tự**, gắn tiền tố **`b`** trước ký tự:

```rust
let ascii_code_of_plus = b'+';   // kiểu u8, giá trị 43
```

- `b'+'` gọi là **byte literal**: biến ký tự ASCII thành con số `u8` của nó.
- Có cả **byte string** `b".."` cho nhiều byte: `b"\r\n"` có kiểu `&[u8; 2]` = `[13, 10]`.

Những cách viết **sai**:

| Code | Lỗi | Lý do |
|---|---|---|
| `b100` | `error[E0425]: cannot find value 'b100'` | `b` chỉ đi với `'..'`. Compiler hiểu `b100` là tên biến. Muốn 100 kiểu u8 thì viết `100_u8` |
| `'+'_u8` | `error: suffixes on char literals are invalid` | Suffix chỉ dành cho **số**, không dành cho ký tự |
| `b'é'` | `error: non-ASCII character in byte literal` | Byte literal **chỉ chứa ký tự ASCII** (1 byte) |

🆚 **So với C:** trong C, `'+'` **vốn đã là con số** (kiểu `int`, giá trị 43), nên `uint8_t c = '+';` chạy luôn. Rust tách bạch: `'+'` là **ký tự** (`char`), còn `b'+'` mới là **con số** (`u8`).

> 💡 **Embedded:** `b'..'` / `b".."` rất hay dùng khi làm việc với **UART, AT command, protocol dạng text**:
> ```rust
> uart.write(b"AT+RST\r\n");          // C: uart_write("AT+RST\r\n", 8);
> if rx_byte == b'\n' { /* hết dòng */ }
> ```

### 5. Từ mã ASCII ngược lại ký tự: `as char`
```rust
let code = 43;                 // không ghi kiểu → i32
// code as char                ⛔ error[E0604]: only `u8` can be cast as `char`, not `i32`
code as u8 as char             // ✅ cách 1: i32 → u8 → char = '+'
let code: u8 = 43;             // ✅ cách 2: cho nó là u8 ngay từ đầu (hoặc 43_u8)
code as char                   // '+'
```

**Vì sao chỉ cho `u8 → char`?** Vì mọi giá trị `u8` (0..255) đều là ký tự Unicode hợp lệ (U+0000..U+00FF). Còn `i32` có thể là số âm hoặc rơi vào vùng **không phải ký tự hợp lệ** (vd `0xD800`), nên Rust không cho ép thẳng bằng `as`. Cách an toàn cho số lớn là `char::from_u32(x)`, trả về `Option<char>` (học sau).

Mẹo quen thuộc từ C vẫn dùng được: `(b'a' - 32) as char` → `'A'`.

> 🔧 **Clippy:** viết `'A' as u8` sẽ bị cảnh báo `char_lit_as_u8` (*"char is four bytes wide, but u8 is a single byte"*), gợi ý dùng **`b'A'`**. Hai cách cho cùng kết quả 65, nhưng `b'A'` rõ ý hơn.

### 6. ⭐ `b'+'` (u8) vs `'+'` (char)
Chỉ khác một chữ `b`, nhưng **ý nghĩa hoàn toàn khác**:

```
let x = b'+';                         let y = '+';
┌──────┐                              ┌──────┬──────┬──────┬──────┐
│  2B  │  x: u8   (1 byte)            │  2B  │  00  │  00  │  00  │  y: char (4 byte)
└──────┘                              └──────┴──────┴──────┴──────┘
mã ASCII = 43                         Unicode Scalar Value U+002B = 43
b'+' là BYTE literal                  '+' là CHARACTER literal
```

| | `let x = b'+';` | `let y = '+';` |
|---|---|---|
| Kiểu | `u8` | `char` |
| Kích thước | **1 byte** | **4 byte** |
| Lưu cái gì | Mã **ASCII** (43) | **Unicode Scalar Value** (USV) U+002B (43) |
| Chứa được | Chỉ ASCII | Mọi ký tự Unicode: `'é'`, `'❤'` (U+2764), `'😀'`... |
| Literal | byte literal | character literal |
| Tương đương C | `uint8_t x = '+';` | `char32_t y = U'+';` (C11/C++11) |

Với ký tự ASCII thì giá trị **trùng nhau** (43), vì 128 mã đầu của Unicode chính là bảng ASCII. Khác nhau ở **kiểu** và **kích thước**.

> ⚠️ **Người viết C chú ý:** `char` của C (1 byte) ≈ **`u8`** của Rust, **không phải** `char` của Rust. Buffer byte trong Rust là `[u8; N]`, không phải `[char; N]` (sẽ tốn gấp 4 lần RAM). Chi tiết về `char` ở Bài 15.

### 7. ⚠️ `as` có thể làm mất dữ liệu: quy tắc cụ thể

| Phép ép | Kết quả | Quy tắc |
|---|---|---|
| `300_i32 as u8` | `44` | int → int nhỏ hơn: **giữ bit thấp**, bỏ bit cao (300 = 0x12C → 0x2C = 44) |
| `-1_i32 as u8` | `255` | Có dấu → không dấu: giữ nguyên bit (0xFF...FF → 0xFF) |
| `3.99 as i32` | `3` | float → int: **cắt** phần thập phân, **không** làm tròn |
| `300.0 as u8` | `255` | float → int vượt phạm vi: **kẹp** về MAX |
| `-5.0 as u8` | `0` | Kẹp về MIN |
| `f64::NAN as i32` | `0` | NaN → 0 |

🆚 **So với C:** int → int thì giống C. Nhưng **float → int vượt phạm vi là UNDEFINED BEHAVIOR trong C** (`(uint8_t)300.0f` ra gì cũng được, khác nhau giữa các compiler/chip). Rust thì **luôn kẹp** và cho kết quả xác định.

> 💡 Muốn **an toàn** hơn `as` (báo lỗi khi không vừa thay vì im lặng cắt), Rust có `u8::try_from(x)`. Học sau, khi tới phần xử lý lỗi.

### 8. Code đầy đủ
📄 [projects/s03_14_as_ascii/src/main.rs](../projects/s03_14_as_ascii/src/main.rs) · chạy: `cargo run -q -p s03_14_as_ascii`

```rust
//! Section 3 - Bài 14: 'as' keyword and storing ASCII values
//! Chạy: cargo run -q -p s03_14_as_ascii
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

/// Trả về TÊN KIỂU của một biến (chỉ dùng để học / debug).
fn type_of<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}

fn main() {
    // ── 1. Suffix: ghi kiểu ngay trên con số ────────────────────────
    let num1 = 100u8; // giống: let num1: u8 = 100;
    let num2 = 0xffff_u32;
    let num3 = 0.5_f32;
    println!(
        "[1] num1 = {num1} ({}), num2 = {num2} ({}), num3 = {num3} ({})",
        type_of(&num1),
        type_of(&num2),
        type_of(&num3)
    );
    // let s = 5_string;
    //     ⛔ error: invalid suffix `string` for number literal  (chỉ dùng kiểu SỐ nguyên thủy)

    // ── 2. Underscore literal: dấu _ chỉ để dễ đọc ──────────────────
    let x = 1_000_000; // = 1000000
    let y = 0xff_ff_ff_ff_u32; // = 0xffffffff
    #[allow(clippy::inconsistent_digit_grouping)]
    // ví dụ y hệt slide; clippy khuyên nhóm đều: 3.142_356_f32
    let z = 3_.1423_56_f32; // = 3.142356
    let reg = 0b1010_0000_u8; // embedded: tách nibble cho dễ đọc thanh ghi
    println!("[2] x = {x}, y = {y:#x}, z = {z}, reg = {reg:#010b}");

    // ── 3. Byte literal b'..': lưu MÃ ASCII vào u8 ──────────────────
    let ascii_code_of_plus = b'+'; // u8 = 43
    println!(
        "[3] b'+' = {ascii_code_of_plus}  ({})",
        type_of(&ascii_code_of_plus)
    );
    let crlf = b"\r\n"; // byte STRING b"..": nhiều byte ASCII → &[u8; 2] (embedded: gửi qua UART)
    println!("[3] b\"\\r\\n\" = {crlf:?}  ({})", type_of(&crlf));
    // let c = b100;
    //     ⛔ error[E0425]: cannot find value `b100` in this scope  (b chỉ đi với '..')
    // let c = b'é';
    //     ⛔ error: non-ASCII character in byte literal
    // let c = '+'_u8;
    //     ⛔ error: suffixes on char literals are invalid

    // ── 4. Từ mã ASCII → ký tự: `as char` (chỉ từ u8) ───────────────
    let code = 43; // không ghi kiểu → i32
    // println!("{}", code as char);
    //     ⛔ error[E0604]: only `u8` can be cast as `char`, not `i32`
    println!("[4] {code} as u8 as char = '{}'", code as u8 as char); // ✅ cách 1
    let code_u8: u8 = 43; // ✅ cách 2: cho nó là u8 ngay từ đầu
    println!("[4] {code_u8} as char = '{}'", code_u8 as char);
    println!("[4] b'A' = {}, b'a' = {}", b'A', b'a'); // clippy: dùng b'A' thay vì 'A' as u8
    println!("[4] (b'a' - 32) as char = '{}'", (b'a' - 32) as char); // a → A

    // ── 5. b'+' (u8) vs '+' (char) ──────────────────────────────────
    let bx = b'+'; // u8   — 1 byte, mã ASCII
    let cy = '+'; // char — 4 byte, Unicode Scalar Value
    println!(
        "[5] bx = {bx} ({}, {} byte) | cy = '{cy}' ({}, {} byte, U+{:04X})",
        type_of(&bx),
        size_of_val(&bx),
        type_of(&cy),
        size_of_val(&cy),
        cy as u32
    );
    let heart = '❤'; // char chứa được cả Unicode, u8 thì không
    println!("[5] heart = '{heart}' = U+{:04X}", heart as u32);

    // ── 6. `as` có thể làm MẤT dữ liệu — bạn phải tự chịu ──────────
    let big: i32 = 300;
    println!("[6] 300 as u8       = {}", big as u8); // 300 - 256 = 44 (cắt bit cao)
    let neg: i32 = -1;
    println!("[6] -1 as u8        = {}", neg as u8); // 0xFFFFFFFF → giữ 0xFF = 255
    println!("[6] 3.99 as i32     = {}", 3.99_f64 as i32); // cắt phần thập phân, không làm tròn
    println!("[6] 300.0 as u8     = {}", 300.0_f64 as u8); // float → int: kẹp về MAX = 255
    println!("[6] -5.0 as u8      = {}", -5.0_f64 as u8); // kẹp về MIN = 0
    #[allow(clippy::cast_nan_to_int)] // cố ý cast NaN chỉ để quan sát
    let nan_cast = f64::NAN as i32; // NaN → 0
    println!("[6] f64::NAN as i32 = {nan_cast}");
}
```

**Output:**
```
[1] num1 = 100 (u8), num2 = 65535 (u32), num3 = 0.5 (f32)
[2] x = 1000000, y = 0xffffffff, z = 3.142356, reg = 0b10100000
[3] b'+' = 43  (u8)
[3] b"\r\n" = [13, 10]  (&[u8; 2])
[4] 43 as u8 as char = '+'
[4] 43 as char = '+'
[4] b'A' = 65, b'a' = 97
[4] (b'a' - 32) as char = 'A'
[5] bx = 43 (u8, 1 byte) | cy = '+' (char, 4 byte, U+002B)
[5] heart = '❤' = U+2764
[6] 300 as u8       = 44
[6] -1 as u8        = 255
[6] 3.99 as i32     = 3
[6] 300.0 as u8     = 255
[6] -5.0 as u8      = 0
[6] f64::NAN as i32 = 0
```

---

## Bài 15: char data type

Nội dung: **Unicode** và **Unicode Scalar Value (USV)** · cú pháp **`'\u{...}'`** · **`u32 → char`** bằng `char::from_u32` · kiểu **`bool`**.

### 1. Unicode và USV là gì?
- **Unicode** là một bảng mã chuẩn, gán **một con số duy nhất** cho **mọi ký tự của mọi hệ chữ viết** trên thế giới: chữ Latin, tiếng Việt, Hindi, Trung, Ả Rập, ký hiệu toán, emoji...
- Con số đó gọi là **code point**, viết dạng `U+XXXX` (hex). Phạm vi: `0` .. `0x10FFFF`, nên **vừa trong `u32`**.
- **Unicode Scalar Value (USV)** = mọi code point **trừ vùng surrogate** `0xD800..=0xDFFF` (vùng này dành riêng cho kỹ thuật mã hóa UTF-16, không phải ký tự thật).

```
 0x0000            0xD7FF  0xD800    0xDFFF  0xE000          0x10FFFF
   ├──── USV hợp lệ ───┤ ├─ surrogate ─┤ ├──── USV hợp lệ ────┤
   │ 0x00..0x7F = ASCII│ │  ⛔ KHÔNG   │ │                     │
                         │  phải char  │
```

| Ký tự | USV (hex) | USV (thập phân) |
|---|---|---|
| `A` | U+0041 | 65 |
| `a` | U+0061 | 97 |
| `đ` | U+0111 | 273 |
| `®` | U+00AE | 174 |
| `∞` | U+221E | 8734 |

> 💡 **128 code point đầu tiên của Unicode chính là bảng ASCII.** Vì vậy `'A' as u32` cũng bằng 65, giống mã ASCII.
>
> 📖 Tra cứu: [List of Unicode characters (Wikipedia)](https://en.wikipedia.org/wiki/List_of_Unicode_characters)

### 2. `char` trong Rust
- `char` lưu **đúng 1 USV**, luôn chiếm **4 byte** (đủ chứa tới `0x10FFFF`).
- Viết trong **dấu nháy đơn** `'..'`, không có tiền tố `b` → character literal → kiểu `char`.
- Chỉ chứa **1 ký tự**: `'ab'` ⛔ `error: character literal may only contain one codepoint`.

Ví dụ `'∞'` (U+221E) nằm trong bộ nhớ:
```
┌──────┬──────┬──────┬──────┐
│ 0x00 │ 0x00 │ 0x22 │ 0x1E │   4 byte, chỉ dùng 2 byte thấp
└──────┴──────┴──────┴──────┘
```
(Trên máy little-endian như x86/ARM, thứ tự byte thật trong RAM là `1E 22 00 00`. Slide vẽ theo giá trị số cho dễ nhìn.)

### 3. Tạo `char` từ USV: cú pháp `'\u{...}'`
Biết số USV thì viết **`'\u{HEX}'`**: hex, **không có `0x`**, **không có `U+`**:

```rust
let infinity_symbol = '\u{221E}';          // ∞
println!("symbol = {}, usv = {}", infinity_symbol, infinity_symbol as u32);
// symbol = ∞, usv = 8734

let tm  = '®';           // cách 1: dán thẳng ký tự vào
let tm2 = '\u{00AE}';    // cách 2: dùng USV  → tm == tm2
println!("{:X}", tm as i32);   // AE   (char → số thì dùng `as` thoải mái)

let ka_in_kannada = '\u{C95}';    // ಕ
let ka_in_hindi   = '\u{915}';    // क
let ka_in_chinese = '\u{5f00}';   // 开
```

> 📝 Trong bài giảng gọi `®` là "trademark", nhưng chính xác `®` (U+00AE) là **Registered sign**. Ký hiệu trademark là `™` (U+2122).

Compiler kiểm tra ngay lúc compile:
- `'\u{D800}'` ⛔ `error: invalid unicode character escape` (surrogate)
- `'\u{110000}'` ⛔ `error: invalid unicode character escape` (vượt `0x10FFFF`)

> ⚠️ **Windows:** nếu terminal hiện `?` hoặc ô vuông thay vì `ಕ` / `क`, đó là do **font của terminal** không có ký tự đó, không phải lỗi code. Thử Windows Terminal với font hỗ trợ Unicode tốt hơn.

### 4. `u32 → char`: KHÔNG dùng `as` được
```rust
let usv_of_inf = 0x221e_u32;
println!("{}", usv_of_inf as char);
// ⛔ error[E0604]: only `u8` can be cast as `char`, not `u32`
```

**Vì sao?** Không phải số `u32` nào cũng là `char` hợp lệ (vd `0xD800`, `0x110000`). Còn `as` thì **không bao giờ báo lỗi lúc chạy**, nên Rust **cấm luôn**. (Chỉ `u8 → char` được phép vì 0..255 luôn hợp lệ, xem Bài 14.)

Cách đúng là dùng **`char::from_u32()`**, trả về **`Option<char>`**:
- `Some(c)` nếu số hợp lệ
- `None` nếu không hợp lệ

```rust
if let Some(inf_symbol) = char::from_u32(usv_of_inf) {
    println!("symbol = {}", inf_symbol);           // symbol = ∞
} else {
    println!("Not a valid Unicode scalar value");  // ví dụ với 0xD800
}
```

🆚 **So với C:** giống một hàm C kiểu `bool u32_to_char(uint32_t v, char32_t *out)` trả về `false` khi không hợp lệ. Khác ở chỗ: trong C bạn **có thể quên kiểm tra** giá trị trả về rồi dùng `out` rác. Còn với `Option`, Rust **bắt buộc** bạn phải xử lý trường hợp `None` thì mới lấy được `char` ra. (`Option` và `if let` sẽ học kỹ sau.)

### 5. ⭐ `char` của Rust vs `char` của C

| | C `char` | Rust `char` |
|---|---|---|
| Kích thước | **1 byte** | **4 byte** |
| Chứa được | 1 byte (ASCII hoặc **một mảnh** của UTF-8) | **1 ký tự Unicode trọn vẹn** |
| Bản chất | Thực chất là **số nguyên** nhỏ (`'a' + 1` hợp lệ) | **Kiểu riêng**, không phải số. Muốn số phải `as u32` |
| Có dấu? | Tùy compiler/chip (ARM thường `unsigned`, x86 thường `signed`) 😱 | Không có khái niệm này |
| Tương đương Rust | **`u8`** | C11 `char32_t` |

**Chuỗi thì sao?** `String` / `&str` của Rust **không phải mảng `char`**. Chúng lưu dạng **UTF-8**, mỗi ký tự chiếm **1 đến 4 byte**:

| Ký tự | `len_utf8()` |
|---|---|
| `A` | 1 byte |
| `đ` | 2 byte |
| `∞` | 3 byte |
| `😀` | 4 byte |

Chỉ khi lấy **từng ký tự** ra (vd `s.chars()`) thì mới thành `char` 4 byte. Nhờ vậy chuỗi tiếng Anh vẫn tiết kiệm như C. (Học kỹ ở phần String.)

> 💡 **Embedded:** dữ liệu nhận từ UART / gửi lên LCD 1602 là **byte** → dùng `u8` và `[u8; N]`. Dùng `char` khi cần xử lý ký tự Unicode thật sự (hiển thị tiếng Việt trên màn hình đồ họa chẳng hạn).

### 6. `bool`
Kiểu logic, chỉ có 2 giá trị **`true`** / **`false`**, chiếm **1 byte**.

```rust
let is_raining = true;
if is_raining {
    println!("Bring an umbrella!");
} else {
    println!("Enjoy the sunshine!");
}
let is_hot = temp > 30 && !is_raining;  // so sánh (== != < > <= >=) và && || ! đều cho ra bool
```

🆚 **So với C:** C coi **mọi số khác 0 là true**. Rust **không**: điều kiện bắt buộc phải là `bool`.

| Code | C | Rust |
|---|---|---|
| `if (x)` với `int x = 1` | ✅ chạy | ⛔ `error[E0308]: mismatched types` (expected `bool`) → viết `if x != 0` |
| `if (x = 5)` (gõ nhầm `==`) | ✅ compile, **bug kinh điển** | ⛔ lỗi: `x = 5` không phải `bool` |
| `(bool)1` / `1 as bool` | ✅ | ⛔ `error[E0054]: cannot cast 'i32' as 'bool'` |
| `true as int` / `true as i32` | ✅ 1 | ✅ 1 (chiều bool → số thì được) |

> 💡 **Embedded:** trong C hay viết `if (reg & MASK)`. Sang Rust phải viết rõ `if reg & MASK != 0`. Dài hơn một chút, nhưng đọc là hiểu ngay đang kiểm tra cái gì.
>
> ⚠️ Cùng một dòng `reg & MASK != 0` nhưng **nghĩa khác nhau**:
> - **C:** `!=` ưu tiên cao hơn `&` → thành `reg & (MASK != 0)` = `reg & 1` → **bug kinh điển**, phải viết `(reg & MASK) != 0`.
> - **Rust:** `&` ưu tiên cao hơn `!=` → đúng ý `(reg & MASK) != 0` (đã chạy thử).

### 7. Code đầy đủ
📄 [projects/s03_15_char_bool/src/main.rs](../projects/s03_15_char_bool/src/main.rs) · chạy: `cargo run -q -p s03_15_char_bool`

```rust
//! Section 3 - Bài 15: char data type (+ bool)
//! Chạy: cargo run -q -p s03_15_char_bool
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. char = Unicode Scalar Value (USV), luôn 4 byte ───────────
    let a_upper = 'A';
    let a_lower = 'a';
    let inf = '∞';
    println!(
        "[1] '{a_upper}' = {}, '{a_lower}' = {}, '{inf}' = {} (size_of::<char>() = {} byte)",
        a_upper as u32,
        a_lower as u32,
        inf as u32,
        size_of::<char>()
    );
    // let c = 'ab';
    //     ⛔ error: character literal may only contain one codepoint

    // ── 2. Tạo char từ USV bằng '\u{...}' (hex, KHÔNG có 0x) ─────────
    let infinity_symbol = '\u{221E}';
    println!(
        "[2] symbol = {infinity_symbol}, usv = {} = {:#X}",
        infinity_symbol as u32, infinity_symbol as u32
    );

    // Ví dụ trên Wikipedia: ® (U+00AE)
    let tm = '®'; // dán thẳng ký tự
    let tm2 = '\u{00AE}'; // hoặc dùng USV
    println!(
        "[2] tm = {tm} (USV {:X}), tm2 = {tm2}, bằng nhau? {}",
        tm as i32,
        tm == tm2
    );

    // Chữ "ka" ở 3 ngôn ngữ
    let ka_in_kannada = '\u{C95}'; // ಕ
    let ka_in_hindi = '\u{915}'; // क
    let ka_in_chinese = '\u{5f00}'; // 开
    println!("[2] {ka_in_kannada}\n    {ka_in_hindi}\n    {ka_in_chinese}");

    // Tiếng Việt cũng là Unicode
    let d = 'đ';
    println!("[2] '{d}' = U+{:04X}", d as u32);

    // ── 3. Không phải số nào cũng là char hợp lệ ────────────────────
    // let c = '\u{D800}';    ⛔ error: invalid unicode character escape (surrogate)
    // let c = '\u{110000}';  ⛔ error: invalid unicode character escape (> 10FFFF)

    // ── 4. u32 → char: KHÔNG dùng `as`, phải dùng char::from_u32 ────
    let usv_of_inf = 0x221e_u32;
    // println!("{}", usv_of_inf as char);
    //     ⛔ error[E0604]: only `u8` can be cast as `char`, not `u32`
    if let Some(inf_symbol) = char::from_u32(usv_of_inf) {
        println!("[4] symbol = {inf_symbol}");
    } else {
        println!("[4] Not a valid Unicode scalar value");
    }

    let bad = 0xD800_u32; // nằm trong vùng surrogate → không phải char
    match char::from_u32(bad) {
        Some(c) => println!("[4] {bad:#X} → {c}"),
        None => println!("[4] {bad:#X} → None (Not a valid Unicode scalar value)"),
    }

    // ── 5. Một vài method hữu ích của char ──────────────────────────
    let ch = 'x';
    println!(
        "[5] '{ch}'.is_alphabetic() = {}, '7'.is_ascii_digit() = {}, '{ch}'.to_ascii_uppercase() = '{}'",
        ch.is_alphabetic(),
        '7'.is_ascii_digit(),
        ch.to_ascii_uppercase()
    );
    println!(
        "[5] Số byte khi mã hóa UTF-8: 'A' = {}, 'đ' = {}, '∞' = {}, '😀' = {}",
        'A'.len_utf8(),
        'đ'.len_utf8(),
        '∞'.len_utf8(),
        '😀'.len_utf8()
    );

    // ── 6. bool ─────────────────────────────────────────────────────
    let is_raining = true;
    if is_raining {
        println!("[6] Bring an umbrella!");
    } else {
        println!("[6] Enjoy the sunshine!");
    }

    let temp = 32;
    let is_hot = temp > 30 && !is_raining; // so sánh + && || ! đều trả về bool
    println!(
        "[6] is_hot = {is_hot}, size_of::<bool>() = {} byte, true as i32 = {}",
        size_of::<bool>(),
        true as i32
    );
    // let x = 1; if x { }
    //     ⛔ error[E0308]: mismatched types — expected `bool`, found integer
    // let b = 1 as bool;
    //     ⛔ error[E0054]: cannot cast `i32` as `bool`
    let flag = 1;
    println!("[6] flag != 0 = {}", flag != 0); // ✅ muốn "số khác 0 là true" thì phải viết rõ
}
```

**Output:**
```
[1] 'A' = 65, 'a' = 97, '∞' = 8734 (size_of::<char>() = 4 byte)
[2] symbol = ∞, usv = 8734 = 0x221E
[2] tm = ® (USV AE), tm2 = ®, bằng nhau? true
[2] ಕ
    क
    开
[2] 'đ' = U+0111
[4] symbol = ∞
[4] 0xD800 → None (Not a valid Unicode scalar value)
[5] 'x'.is_alphabetic() = true, '7'.is_ascii_digit() = true, 'x'.to_ascii_uppercase() = 'X'
[5] Số byte khi mã hóa UTF-8: 'A' = 1, 'đ' = 2, '∞' = 3, '😀' = 4
[6] Bring an umbrella!
[6] is_hot = false, size_of::<bool>() = 1 byte, true as i32 = 1
[6] flag != 0 = true
```

---

## Bài 16: Exercise-diy-4

> ⏳ **Chưa có đề.** Repo khóa học (`niekiran-Rust/solutions`) không có `exercise-diy-4`, PDF slide cũng không có. Đề nằm trên trang Udemy "16. Exercise-diy-4": dán nội dung vào là sẽ bổ sung lời giải ở đây.

---

## Bài 17: Array and array iteration

Nội dung: khai báo mảng · kiểu `[T; N]` · in mảng bằng `{:?}` (Debug trait) · repeat expression · truy cập phần tử · duyệt mảng bằng `for ... in`.

### 1. Array là gì?
- Một cấu trúc dữ liệu chứa **số lượng phần tử CỐ ĐỊNH**, **cùng một kiểu dữ liệu**.
- Kích thước phải **biết lúc compile**, và **không đổi được** lúc chương trình chạy.

**Cú pháp:**
```
let  variable_name : [ type ; size ] = [value1, value2, value3, ...];
     └─ tên mảng ─┘    └kiểu┘  └số phần tử┘  └── giá trị khởi tạo, cách nhau dấu phẩy ──┘
```
- Phần `: [type; size]` là **tùy chọn**. Nhưng đã ghi kiểu thì **phải ghi cả size**, ngăn cách bằng **`;`**, đặt trong `[ ]`.
- Thường **không cần ghi**, compiler tự suy ra từ các giá trị khởi tạo.

```rust
//Array of 3 elements of type i32
let my_array: [i32; 3] = [1, 2, 3];      // kiểu của my_array là [i32; 3]
```

### 2. Kiểu của mảng là `[T; N]`: suy ra từ giá trị
Các ví dụ trong bài giảng (đã in kiểu thật ra để kiểm chứng):

| Code | Kiểu suy ra | Vì sao |
|---|---|---|
| `[2.5, 4.0, 3.8]` | `[f64; 3]` | Số thực mặc định là `f64`, có 3 phần tử |
| `['+', '-']` | `[char; 2]` | `'+'` là character literal (Bài 15) |
| `[1, 2, 3_u8, 67, 89]` | `[u8; 5]` | **Một** phần tử có suffix `u8` → mảng phải cùng kiểu → **cả mảng** là `u8` |
| `[1, 2, 3]` | `[i32; 3]` | Số nguyên mặc định là `i32` |

⭐ **Số phần tử là MỘT PHẦN CỦA KIỂU**: `[f64; 3]` và `[f64; 4]` là **hai kiểu khác nhau**:
```rust
let my_array: [f64; 4] = [2.5, 4.0, 3.8];
// ⛔ error[E0308]: mismatched types
//    expected an array with a size of 4, found one with a size of 3
```

🆚 **So với C:**

| | C | Rust |
|---|---|---|
| Khai báo | `double a[3] = {2.5, 4.0, 3.8};` | `let a = [2.5, 4.0, 3.8];` |
| Khởi tạo thiếu phần tử | `double a[4] = {2.5, 4.0, 3.8};` → phần tử cuối = 0 (**âm thầm**) | ⛔ lỗi compile |
| Kích thước còn giữ khi truyền vào hàm? | **Không**: mảng "decay" thành con trỏ, mất size | **Có**: `a.len()` dùng được ở mọi nơi |
| Bộ nhớ | Liên tiếp, trên stack | Giống hệt: `[i32; 3]` = 12 byte liên tiếp |

### 3. Kích thước phải là hằng số lúc compile → muốn động thì dùng Vector
```rust
let n = 4;
let buf = [0_u8; n];        // ⛔ error[E0435]: attempt to use a non-constant value in a constant

const BUF_SIZE: usize = 4;
let buf = [0_u8; BUF_SIZE]; // ✅ const thì được
```
- Mảng **không đổi kích thước được lúc chạy**, nên Rust có **Vector** (`Vec`) để thay thế.
- `Vec` = **vỏ bọc quanh một mảng cấp phát động** (trên heap), có sẵn `push`, `pop`... (học sau).
```rust
let mut v = vec![1, 2, 3];
v.push(4);                  // [1, 2, 3, 4]
```
🆚 `Vec` ≈ `std::vector` của C++ ≈ trong C tự `malloc` + `realloc`.

> 💡 **Embedded:** firmware thường **tránh heap**, nên mảng cố định `[u8; N]` là lựa chọn chính, giống `uint8_t buf[N]` trong C. Kích thước biết lúc compile → biết trước tốn bao nhiêu RAM.

### 4. In mảng: phải dùng `{:?}` hoặc `{:#?}`
```rust
let my_array = [1, 2, 3];
println!("{}", my_array);     // ⛔ error[E0277]: `[{integer}; 3]` doesn't implement `std::fmt::Display`
println!("{:?}", my_array);   // ✅ [1, 2, 3]
println!("{:#?}", my_array);  // ✅ "pretty print": mỗi phần tử một dòng
```

**Vì sao?** Mỗi placeholder sẽ **gọi phần cài đặt trait** tương ứng của kiểu dữ liệu đó (trait: xem Bài 13):

| Placeholder | Gọi trait | Dành cho | `i32` có? | Array có? |
|---|---|---|---|---|
| `{}` | `Display` | Người dùng cuối đọc | ✅ | ❌ |
| `{:?}` / `{:#?}` | `Debug` | Lập trình viên debug | ✅ | ✅ |

Mỗi trait này có một hàm `fmt()` lo việc format giá trị. Kiểu nào **cài đặt** trait thì in được bằng placeholder tương ứng.

**Cách tự kiểm tra** (giảng viên làm trong bài): mở [doc.rust-lang.org/std](https://doc.rust-lang.org/std/), tìm `i32` hoặc `array` → kéo xuống mục **Trait Implementations**:
- `i32` có cả `impl Display for i32` và `impl Debug for i32`
- `array` chỉ có `impl Debug for [T; N]`, **không có** `Display`

🆚 **So với C:** C **không in được mảng** bằng một lệnh `printf`, phải tự viết vòng `for`. Trong Rust chỉ cần `{:?}`.

> 💡 Hình dung theo kiểu C: mỗi kiểu dữ liệu có một "bảng hàm" chứa con trỏ `display_fmt` và `debug_fmt`. Array chỉ điền `debug_fmt`, còn `display_fmt` là `NULL`. Điểm khác là Rust phát hiện điều này **lúc compile**, không phải crash lúc chạy.

### 5. Repeat expression: `[V; N]`
Tạo mảng có **N phần tử cùng giá trị V**: **V** = value, **N** = repeat expression (số lần lặp).
```rust
let array2: [i32; 10] = [0; 10];  // 10 số 0 (phần ": [i32; 10]" là tùy chọn)
let array3 = [5_u8; 4];           // [5, 5, 5, 5]
let floats = [4.5; 10];           // 10 phần tử 4.5
let buffer = [0_u8; 1024];        // ⭐ buffer 1 KB, tất cả = 0. Không cần gõ tay 1024 số 0!
println!("{:?}", buffer);
```

> ⚠️ **Nhớ suffix `_u8`:** `[0; 1024]` không có suffix → mỗi phần tử là `i32` → **4096 byte**, không phải 1 KB (đã đo bằng `size_of_val`).

🆚 **So với C:**

| Rust | C |
|---|---|
| `[0_u8; 1024]` | `uint8_t buffer[1024] = {0};` |
| `[0xFF_u8; 16]` | `uint8_t buf[16]; memset(buf, 0xFF, sizeof buf);` |
| `[4.5; 10]` | Không có cú pháp ngắn: phải viết vòng `for` |

> 💡 **Embedded:** đây chính là cách khai báo **buffer UART / DMA / SPI** quen thuộc: `let mut rx_buf = [0_u8; 256];`. Rust **bắt buộc khởi tạo** (Bài 13), nên không có chuyện buffer chứa rác như `uint8_t buf[256];` (biến local) trong C.

### 6. Truy cập phần tử: index bắt đầu từ 0
```rust
let array1 = [5, 4, 3, 2, 1];
//  index:    0  1  2  3  4
let element = array1[3];     // 2 (phần tử thứ 4)

array1[3] = 10;
// ⛔ error[E0594]: cannot assign to `array1[_]`, as `array1` is not declared as mutable

let mut array2 = [5_u8; 5];  // muốn sửa → phải `mut` (immutable mặc định, Bài 13)
array2[4] = 10;              // ✅ [5, 5, 5, 5, 10]
```

🆚 C: `const int a[] = {...};` mới không sửa được. Rust thì ngược lại: **mặc định không sửa được**.

⭐ **Truy cập ngoài phạm vi: điểm khác biệt lớn nhất với C** (bổ sung, bài giảng chưa nói)

| Tình huống | C | Rust |
|---|---|---|
| `array1[5]`, chỉ số là hằng số | Compile OK, chạy → **đọc rác / ghi đè bộ nhớ** (undefined behavior) | ⛔ **lỗi compile**: `this operation will panic at runtime` |
| `array1[i]`, `i` tính lúc chạy | Như trên: **buffer overflow**, lỗ hổng bảo mật | **Panic** ngay: `index out of bounds: the len is 3 but the index is 5`, chương trình dừng an toàn |
| Muốn tự xử lý | Tự viết `if (i < len)` | `array1.get(i)` → `Some(x)` / `None`, không panic |

> 💡 Đây chính là **memory safety** ở Section 1: Rust **kiểm tra biên** (bounds checking) mỗi lần truy cập. Khi compiler chứng minh được chỉ số luôn hợp lệ (vd trong `for e in arr`), nó **bỏ phép kiểm tra** đi nên gần như không tốn thêm chi phí.

### 7. Duyệt mảng bằng `for ... in`
Bài toán: **cộng tất cả phần tử của mảng** rồi in kết quả.
```rust
let my_array = [10, -67, 88, -5, -2, 99, 132, 42];  // không sửa mảng → không cần mut
let mut sum = 0;                                    // sẽ cộng dồn → phải mut
for e in my_array {      // "với mỗi phần tử e trong my_array"
    sum += e;            // viết tắt của sum = sum + e;
}
println!("{}", sum);     // 297
```

Chạy từng bước:
```
lần lặp:   1    2    3    4    5    6    7    8
e      =  10  -67   88   -5   -2   99  132   42
sum    =  10  -57   31   26   24  123  255  297
```

- **`e` là loop variable**: mỗi vòng lặp nó **nhận giá trị** (copy) của một phần tử. Đặt tên gì cũng được: `e`, `i`, `n`, `x`...
- **Kiểu của `e` = kiểu phần tử của mảng.** Ở đây mảng là `[i32; 8]` → `e: i32` → `sum: i32`.
- ⭐ **Cả chương trình không ghi một kiểu dữ liệu nào**, nhưng mọi thứ đều có kiểu rõ ràng nhờ **type inference** (Bài 13).
- Vòng lặp sẽ học kỹ ở phần sau (`loop`, `while`, `for`).

🆚 **So với C:**
```c
int my_array[] = {10, -67, 88, -5, -2, 99, 132, 42};
int sum = 0;
for (size_t i = 0; i < sizeof(my_array) / sizeof(my_array[0]); i++) {  // tự tính số phần tử, dễ sai
    sum += my_array[i];                                                 // viết nhầm <= là tràn mảng
}
```
`for e in my_array` **không có chỉ số để mà viết sai**, nên không bao giờ tràn mảng. Giống range-based `for (int e : my_array)` của C++11.

**Các cách duyệt khác** (bổ sung):
```rust
// Cần cả chỉ số lẫn giá trị
for (index, value) in my_array.iter().enumerate() { ... }

// Kiểu C: duyệt bằng chỉ số. Viết được, nhưng clippy nhắc `needless_range_loop` (Bài 8)
for i in 0..my_array.len() { ... my_array[i] ... }

// Gọn nhất: dùng method có sẵn
my_array.iter().sum::<i32>()   // tổng
my_array.iter().max()          // Some(89): trả Option vì mảng rỗng thì không có max
my_array.contains(&89)         // true
```

### 8. Mảng 2 chiều (bổ sung)
```rust
let matrix: [[u8; 3]; 2] = [[1, 2, 3], [4, 5, 6]];   // C: uint8_t matrix[2][3]
matrix[1][2]   // 6
```
Đọc kiểu `[[u8; 3]; 2]` **từ ngoài vào trong**: mảng 2 phần tử, mỗi phần tử là `[u8; 3]`.

### 9. Code đầy đủ
📄 [projects/s03_17_arrays/src/main.rs](../projects/s03_17_arrays/src/main.rs) · chạy: `cargo run -q -p s03_17_arrays`

```rust
//! Section 3 - Bài 17: Array and array iteration
//! Chạy: cargo run -q -p s03_17_arrays
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Tạo mảng: kiểu [T; N] tự suy ra hoặc ghi rõ ──────────────
    let my_array = [2.5, 4.0, 3.8]; // không ghi kiểu → [f64; 3]
    let my_array2: [f64; 3] = [2.5, 4.0, 3.8]; // ghi rõ → giống hệt
    let ops = ['+', '-']; // mảng char → [char; 2]
    let mixed = [1, 2, 3_u8, 67, 89]; // 1 phần tử là u8 → CẢ MẢNG là [u8; 5]
    println!("[1] my_array  = {my_array:?}  : {}", type_name(&my_array));
    println!("[1] my_array2 = {my_array2:?}  : {}", type_name(&my_array2));
    println!("[1] ops       = {ops:?}       : {}", type_name(&ops));
    println!("[1] mixed     = {mixed:?} : {}", type_name(&mixed));
    // let wrong: [f64; 4] = [2.5, 4.0, 3.8];
    //     ⛔ error[E0308]: mismatched types — expected an array with a size of 4, found one with a size of 3

    // ── 2. Kích thước phải là HẰNG SỐ lúc compile ───────────────────
    // let n = 4;
    // let buf = [0_u8; n];
    //     ⛔ error[E0435]: attempt to use a non-constant value in a constant
    const BUF_SIZE: usize = 4; // const → OK
    let small_buf = [0_u8; BUF_SIZE];
    println!("[2] small_buf = {small_buf:?}");
    // Muốn đổi kích thước lúc chạy → Vec (học sau)
    let mut v = vec![1, 2, 3];
    v.push(4);
    println!("[2] Vec có thể push: {v:?}");

    // ── 3. In mảng: {:?} / {:#?} (Debug trait), không dùng được {} ───
    let my_array = [1, 2, 3];
    // println!("{}", my_array);
    //     ⛔ error[E0277]: `[{integer}; 3]` doesn't implement `std::fmt::Display`
    println!("[3] {{:?}}  → {my_array:?}");
    println!("[3] {{:#?}} → {my_array:#?}");

    // ── 4. Repeat expression: [V; N] = giá trị V lặp lại N lần ──────
    let array2: [i32; 10] = [0; 10]; // 10 số 0
    let array3 = [5_u8; 4]; // [5, 5, 5, 5]
    let floats = [4.5; 10]; // 10 phần tử 4.5
    let buffer = [0_u8; 1024]; // buffer 1 KB, tất cả = 0 (không cần gõ 1024 số 0!)
    println!("[4] array2 = {array2:?}");
    println!("[4] array3 = {array3:?}");
    println!("[4] floats = {floats:?}");
    println!(
        "[4] buffer: {} phần tử, {} byte, 8 phần tử đầu = {:?}",
        buffer.len(),
        size_of_val(&buffer),
        &buffer[..8] // slice: lấy 8 phần tử đầu (học sau)
    );
    // Không có [0; 1024] với `_u8` → mặc định i32 → 4096 byte!
    let buffer_i32 = [0; 1024];
    println!(
        "[4] [0; 1024] không suffix: {} byte",
        size_of_val(&buffer_i32)
    );

    // ── 5. Truy cập phần tử: index bắt đầu từ 0 ─────────────────────
    let array1 = [5, 4, 3, 2, 1];
    let element = array1[3]; // phần tử thứ 4
    println!("[5] array1[3] = {element}");
    // array1[3] = 10;
    //     ⛔ error[E0594]: cannot assign to `array1[_]`, as `array1` is not declared as mutable

    let mut array2 = [5_u8; 5]; // `mut` → được sửa
    array2[4] = 10;
    println!("[5] array2 = {array2:?}"); // [5, 5, 5, 5, 10]

    // Truy cập ngoài phạm vi
    // println!("{}", array1[5]);
    //     ⛔ error: this operation will panic at runtime — index out of bounds: the len is 5 but the index is 5
    let idx = array1.len(); // giá trị tính lúc chạy
    match array1.get(idx) {
        Some(x) => println!("[5] array1.get({idx}) = {x}"),
        None => println!("[5] array1.get({idx}) = None (ngoài phạm vi, không crash)"),
    }

    // ── 6. Duyệt mảng bằng for ... in ───────────────────────────────
    // Ví dụ trong bài giảng (Rust Playground → 297)
    let my_array = [10, -67, 88, -5, -2, 99, 132, 42]; // [i32; 8]
    let mut sum = 0; // `mut` vì sẽ cộng dồn
    for e in my_array {
        // e = loop variable, lần lượt = 10, -67, 88... (kiểu i32)
        sum += e; // = sum = sum + e;
    }
    println!("[6] sum = {sum}");

    // Ví dụ trên slide
    let my_array = [56, 78, -67, 56, 89, 45];
    let mut sum = 0;
    #[allow(clippy::assign_op_pattern)] // giữ y hệt slide; clippy khuyên viết `sum += i`
    for i in my_array {
        sum = sum + i;
    }
    println!("[6] Sum is {sum}");

    // Cần cả chỉ số lẫn giá trị → .iter().enumerate()
    print!("[6] ");
    for (index, value) in my_array.iter().enumerate() {
        print!("[{index}]={value} ");
    }
    println!();

    // Gọn nhất: method có sẵn
    println!(
        "[6] sum() = {}, max() = {:?}, min() = {:?}, contains(&89) = {}",
        my_array.iter().sum::<i32>(),
        my_array.iter().max(),
        my_array.iter().min(),
        my_array.contains(&89)
    );

    // ── 7. Mảng 2 chiều ──────────────────────────────────────────────
    let matrix: [[u8; 3]; 2] = [[1, 2, 3], [4, 5, 6]];
    println!("[7] matrix = {matrix:?}, matrix[1][2] = {}", matrix[1][2]);
}

/// Tên kiểu của biến (chỉ để học)
fn type_name<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}
```

**Output:**
```
[1] my_array  = [2.5, 4.0, 3.8]  : [f64; 3]
[1] my_array2 = [2.5, 4.0, 3.8]  : [f64; 3]
[1] ops       = ['+', '-']       : [char; 2]
[1] mixed     = [1, 2, 3, 67, 89] : [u8; 5]
[2] small_buf = [0, 0, 0, 0]
[2] Vec có thể push: [1, 2, 3, 4]
[3] {:?}  → [1, 2, 3]
[3] {:#?} → [
    1,
    2,
    3,
]
[4] array2 = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
[4] array3 = [5, 5, 5, 5]
[4] floats = [4.5, 4.5, 4.5, 4.5, 4.5, 4.5, 4.5, 4.5, 4.5, 4.5]
[4] buffer: 1024 phần tử, 1024 byte, 8 phần tử đầu = [0, 0, 0, 0, 0, 0, 0, 0]
[4] [0; 1024] không suffix: 4096 byte
[5] array1[3] = 2
[5] array2 = [5, 5, 5, 5, 10]
[5] array1.get(5) = None (ngoài phạm vi, không crash)
[6] sum = 297
[6] Sum is 257
[6] [0]=56 [1]=78 [2]=-67 [3]=56 [4]=89 [5]=45 
[6] sum() = 257, max() = Some(89), min() = Some(-67), contains(&89) = true
[7] matrix = [[1, 2, 3], [4, 5, 6]], matrix[1][2] = 6
```

---

## Bài 18: Exercise-diy-5: Đổi số giây sang giờ HH:MM:SS

> 📝 Code: [exercises/s03_18_diy5_time/src/main.rs](../exercises/s03_18_diy5_time/src/main.rs) · chạy: `cargo run -q -p s03_18_diy5_time`
> Lời giải của khóa: `niekiran-Rust/solutions/exercise-diy-5` (bản có unit test: `exercise-diy-5-with-test`, học ở phần testing)

### 1. Đề bài
Người dùng nhập **số giây tính từ 0h** trong ngày (**0 đến 86 399**). In ra giờ dạng **24h** `HH:MM:SS`, mỗi phần **luôn 2 chữ số**.

| Input | Output |
|---|---|
| `0` | `00:00:00` |
| `3661` | `01:01:01` |
| `45296` | `12:34:56` |
| `86399` | `23:59:59` |

(86 399 = 24 × 3600 − 1 là giây cuối cùng của ngày.)

### 2. Ý tưởng: chia lấy nguyên `/` và chia lấy dư `%`
```
total = 45296 giây
hours   = 45296 / 3600 = 12        (chia nguyên, bỏ phần dư)
còn lại = 45296 % 3600 = 2096      (số giây còn lại sau khi đã lấy 12 giờ)
minutes = 2096 / 60    = 34
seconds = 2096 % 60    = 56        → 12:34:56
```
🆚 Y hệt C: với số nguyên, `/` **cắt bỏ phần thập phân** và `%` lấy phần dư.

### 3. Các điểm cần chú ý
| Điểm | Giải thích |
|---|---|
| Chọn kiểu `u32` | Không âm. `u16` không đủ vì max 65 535 < 86 399. `u32` đủ dư |
| Nhập số âm `-5` | `parse::<u32>()` lỗi → `expect` dừng chương trình (u32 không có số âm) |
| Nhập chữ `abc` | `parse` lỗi → panic: `Input number only without any sign!: ParseIntError { kind: InvalidDigit }` |
| Nhập `86400` trở lên | Tự kiểm tra rồi gọi `panic!("...")` để dừng chương trình |
| Luôn 2 chữ số | `{:02}`: rộng 2, đệm `0` bên trái (Bài 9). C: `printf("%02u", h)` |

> 💡 `panic!` ≈ `assert()` / `abort()` của C: dừng chương trình và in thông báo kèm **file:dòng**. Dùng cho lỗi "không thể tiếp tục được". Cách xử lý lỗi đẹp hơn (`Result`) sẽ học sau.

> 💡 **Embedded:** đây đúng là bài toán đổi **tick của RTC / uptime (giây)** ra giờ để hiển thị lên LCD.

### 4. Lời giải
```rust
//! Section 3 - Bài 18: Exercise-diy-5 — Đổi số giây trong ngày sang HH:MM:SS
//!
//! Đề: Người dùng nhập số giây trong ngày (0 .. 86_399).
//!     In ra giờ dạng 24h: HH:MM:SS (luôn 2 chữ số).
//!     Ví dụ: 3661 → 01:01:01, 86399 → 23:59:59
//!
//! Chạy: cargo run -q -p s03_18_diy5_time
//! Chạy không cần gõ tay:
//!     "45296" | cargo run -q -p s03_18_diy5_time        (PowerShell)
//!     echo 45296 | cargo run -q -p s03_18_diy5_time     (bash)

use std::io;

fn main() {
    let mut input = String::new();

    println!("Enter the time of the day in seconds(0 to 86,399):");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    // u32: không âm, đủ chứa 86_399 (u16 thì không: max 65_535)
    let total_seconds: u32 = input
        .trim()
        .parse()
        .expect("Input number only without any sign!");

    if total_seconds > 86_399 {
        panic!("Your input should be between 0 to 86,399");
    }

    let hours = total_seconds / 3600; // chia nguyên: bỏ phần dư
    let remaining_seconds = total_seconds % 3600; // phần giây còn lại sau khi lấy giờ
    let minutes = remaining_seconds / 60;
    let seconds = remaining_seconds % 60;

    // {:02} = rộng 2 ký tự, thiếu thì đệm 0 bên trái (Bài 9)
    println!("Time in 24hr format is: {hours:02}:{minutes:02}:{seconds:02}");
}
```

**Output** (chạy 4 lần với `0`, `3661`, `45296`, `86399`):
```
Enter the time of the day in seconds(0 to 86,399):
Time in 24hr format is: 00:00:00
Enter the time of the day in seconds(0 to 86,399):
Time in 24hr format is: 01:01:01
Enter the time of the day in seconds(0 to 86,399):
Time in 24hr format is: 12:34:56
Enter the time of the day in seconds(0 to 86,399):
Time in 24hr format is: 23:59:59
```

Nhập sai:
```
> echo 86400 | cargo run -q -p s03_18_diy5_time
thread 'main' panicked at exercises\s03_18_diy5_time\src\main.rs:28:9:
Your input should be between 0 to 86,399

> echo abc | cargo run -q -p s03_18_diy5_time
thread 'main' panicked at exercises\s03_18_diy5_time\src\main.rs:25:10:
Input number only without any sign!: ParseIntError { kind: InvalidDigit }
```

---

## Bài 19: Arithmetic operators and short hand notations

Nội dung: 5 toán tử số học · toán hạng **phải cùng kiểu** · toán tử **`%`** và ứng dụng "quay vòng" · **shorthand** `+=` `-=` `*=` `/=` `%=`.

### 1. Các toán tử số học
Giống hệt C, C++, Java:

| Toán tử | Ký hiệu | Mô tả | Ví dụ (`17`, `5`) |
|---|---|---|---|
| Cộng | `+` | Cộng hai số | `22` |
| Trừ | `-` | Lấy số thứ nhất trừ số thứ hai | `12` |
| Nhân | `*` | Nhân hai số | `85` |
| Chia | `/` | Chia số thứ nhất cho số thứ hai. Với số nguyên: **cắt về phía 0** | `3` |
| Chia lấy dư | `%` | Phần dư khi chia số thứ nhất cho số thứ hai | `2` |

**"Cắt về phía 0"** (truncating towards zero) nghĩa là bỏ phần thập phân, **không làm tròn**:
- `7 / 2 = 3` (không phải 3.5)
- `-7 / 2 = -3` (không phải -4)
- Muốn có kết quả thập phân thì dùng số thực: `7.0 / 2.0 = 3.5`

### 2. ⭐ Hai toán hạng PHẢI CÙNG KIỂU
Đây là chỗ khác C. Rust **không tự ép kiểu** và **không "thăng hạng" kiểu** (type promotion):

```rust
let arg1: u8 = 5;
let arg2: i32 = 30;
let r = arg1 / arg2;
// ⛔ error[E0308]: mismatched types — expected `u8`, found `i32`
// ⛔ error[E0277]: cannot divide `u8` by `i32`
//    help: the trait `Div<i32>` is not implemented for `u8`

let r = arg1 as i32 / arg2;   // ✅ tự ép cho cùng kiểu → 0
```

Áp dụng cho **mọi** toán tử số học: `+ - * / %`.

**Vì sao lỗi?** Giống Bài 13: phép `/` thực chất là gọi hàm của **trait `Div`**. `u8` chỉ cài đặt `Div<u8>` (chia cho u8), **không có** `Div<i32>`, nên compiler báo *"no implementation"*. Giảng viên nói sẽ giải thích kỹ ở các bài sau.

🆚 **So với C: integer promotion**
```c
uint8_t arg1 = 5;
int32_t arg2 = 30;
int r = arg1 / arg2;   // ✅ C tự "thăng" arg1 lên int rồi mới chia → 0
```
C có quy tắc **integer promotion / usual arithmetic conversions**: tự đổi các kiểu nhỏ lên `int`, có dấu sang không dấu... Rất tiện, nhưng là nguồn của nhiều bug khó thấy:
```c
uint32_t a = 1;
int32_t  b = -1;
if (b < a) { ... }     // ❌ FALSE! b bị đổi sang unsigned → 0xFFFFFFFF > 1
```
Rust bắt **viết rõ `as`**, nên không có bất ngờ kiểu này.

### 3. Toán tử `%` (modulus)
`%` trả về **phần dư** của phép chia:

| Phép tính | Thương | Dư → kết quả `%` |
|---|---|---|
| `5 % 30` | 0 (5 không chia được cho 30 lần nào) | **5** |
| `30 % 30` | 1 | **0** |
| `31 % 30` | 1 | **1** |

> 🔧 Trong bài giảng, giảng viên phải **bỏ phần ghi kiểu** `u8` / `i32` đi thì `5 % 30` mới compile được (lý do ở mục 2).

⚠️ **Số âm** (bổ sung): dấu của kết quả **theo số bị chia**, giống C99:
- `-7 % 3 = -1`
- Muốn luôn ra số dương thì dùng `(-7i32).rem_euclid(3) = 2`

### 4. ⭐ Ứng dụng `%`: quay vòng về đầu mảng
`%` hay dùng để **quay về đầu** khi chạy tới cuối một dãy (wrap around). Ví dụ trong bài giảng: **nháy LED theo pattern**, `1` = sáng, `0` = tắt.

```rust
let patterns = [1, 0, 1, 1, 0, 0, 1, 0];   // 8 phần tử
let mut i = 0;
loop {                                     // vòng lặp vô hạn (học sau)
    control_light(patterns[i]);            // gửi 1 hoặc 0 cho LED
    // delay 1 giây...
    i += 1;
    i %= patterns.len();                   // = i = i % 8
}
```

Chạy từng bước:
```
i trước % :  1  2  3  4  5  6  7  8  →  9 ...
i sau   % :  1  2  3  4  5  6  7  0  →  1 ...
                                  ↑
                         8 % 8 = 0: quay về đầu mảng, không bao giờ vượt quá index 7
```

Nếu **quên `%`**: `i` lên tới 8 → `patterns[8]` → **panic: index out of bounds** (Bài 17). Trong C thì sẽ âm thầm đọc rác ngoài mảng.

> 💡 **Embedded:** đây đúng là cách làm **ring buffer / circular buffer** (UART RX, FIFO), chạy hiệu ứng LED, lấy mẫu ADC xoay vòng...
> ```c
> head = (head + 1) % BUF_SIZE;           // C
> ```
> ```rust
> head = (head + 1) % BUF_SIZE;           // Rust: y hệt
> ```
> Mẹo tối ưu: khi `BUF_SIZE` là lũy thừa của 2, compiler tự biến `% 8` thành `& 7` (nhanh hơn phép chia trên MCU không có bộ chia phần cứng).

### 5. Shorthand: toán tử gán kết hợp
Dùng khi **tính toán trên một biến rồi gán kết quả lại vào chính biến đó**:

| Shorthand | Tương đương | Ví dụ (`a = 5`) |
|---|---|---|
| `a += 3` | `a = a + 3` | 8 |
| `a -= 2` | `a = a - 2` | 6 (từ 8) |
| `a *= 5` | `a = a * 5` | 30 (từ 6) |
| `a /= 4` | `a = a / 4` | 7 (từ 30, chia nguyên) |
| `a %= 4` | `a = a % 4` | 3 (từ 7) |

`+=` gọi là **addition assignment operator**: cộng toán hạng phải vào toán hạng trái, rồi gán kết quả vào toán hạng trái.

- Biến phải là **`mut`**, nếu không sẽ báo `error[E0384]: cannot assign twice to immutable variable` (Bài 13).
- **Clippy** nhắc dùng shorthand khi bạn viết `sum = sum + i` (lint `assign_op_pattern`, đã gặp ở Bài 17).

🆚 **So với C: KHÔNG có `++` và `--`**
```rust
i++;     // ⛔ error: Rust has no postfix increment operator
i += 1;  // ✅
```
Rust cố ý bỏ `++`/`--` để tránh những dòng khó hiểu (và undefined behavior trong C) như `a[i] = i++;` hay `x = x++ + ++x;`.

### 6. ⚠️ Tràn số và chia cho 0 (bổ sung, bài giảng chưa nói)
| Tình huống | C | Rust |
|---|---|---|
| `uint8_t` 250 + 10 | Âm thầm quay vòng → 4 | Giá trị biết lúc compile → ⛔ `error: this arithmetic operation will overflow` |
| Như trên, tính lúc chạy | Như trên | **Debug:** panic `attempt to add with overflow` · **Release:** quay vòng → 4 |
| Số **có dấu** bị tràn | ❌ **Undefined behavior** | Giống dòng trên, luôn xác định |
| `5 / 0` | ❌ **Undefined behavior** (thường crash / HardFault trên ARM) | Lúc compile → ⛔ lỗi · lúc chạy → panic `attempt to divide by zero` |
| `5.0 / 0.0` | `inf` | `inf` (chuẩn IEEE 754, giống C) |

Muốn **chọn rõ hành vi** khi tràn thì dùng method:

| Method | `250u8 + 10` | Dùng khi |
|---|---|---|
| `wrapping_add(10)` | `4` | Cố ý quay vòng (vd bộ đếm tick, checksum) |
| `checked_add(10)` | `None` (còn `+5` → `Some(255)`) | Muốn biết có tràn không để xử lý |
| `saturating_add(10)` | `255` | Kẹp ở giới hạn (vd độ sáng PWM, âm lượng) |
| `overflowing_add(10)` | `(4, true)` | Cần cả kết quả lẫn cờ tràn (giống cờ Carry của CPU) |

> 💡 **Embedded:** bộ đếm `tick` của SysTick/FreeRTOS **cố ý** quay vòng, nên trong Rust phải viết `tick.wrapping_add(1)` / `now.wrapping_sub(start)` cho rõ ý. Còn tính độ sáng PWM thì `saturating_add` để không bị nhảy từ 255 về 4.

### 7. Code đầy đủ
📄 [projects/s03_19_arithmetic/src/main.rs](../projects/s03_19_arithmetic/src/main.rs) · chạy: `cargo run -q -p s03_19_arithmetic`

```rust
//! Section 3 - Bài 19: Arithmetic operators and short hand notations
//! Chạy: cargo run -q -p s03_19_arithmetic
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. 5 toán tử số học: + - * / % ──────────────────────────────
    let a = 17;
    let b = 5;
    println!(
        "[1] {a} + {b} = {}, {a} - {b} = {}, {a} * {b} = {}, {a} / {b} = {}, {a} % {b} = {}",
        a + b,
        a - b,
        a * b,
        a / b,
        a % b
    );

    // ── 2. Hai toán hạng phải CÙNG KIỂU (không tự ép / không promote) ─
    let arg1: u8 = 5;
    let arg2: i32 = 30;
    // let r = arg1 / arg2;
    //     ⛔ error[E0308]: mismatched types — expected `u8`, found `i32`
    //     ⛔ error[E0277]: cannot divide `u8` by `i32`
    //        help: the trait `Div<i32>` is not implemented for `u8`
    let r = arg1 as i32 / arg2; // ✅ tự ép cho cùng kiểu
    println!("[2] (arg1 as i32) / arg2 = {r}  (giống C: 5/30 = 0)");

    // ── 3. Chia số nguyên: CẮT về phía 0 ────────────────────────────
    println!("[3] 7 / 2 = {}, -7 / 2 = {}", 7 / 2, -7 / 2); // 3, -3 (không phải -4)
    println!("[3] 7.0 / 2.0 = {}", 7.0 / 2.0); // số thực thì chia bình thường

    // ── 4. Modulus % = phần dư ──────────────────────────────────────
    let arg1 = 5;
    let arg2 = 30;
    let rem = arg1 % arg2; // 5 chia 30 được 0 lần, dư 5
    println!("[4] 5 % 30 = {rem}");
    println!("[4] 30 % 30 = {}, 31 % 30 = {}", 30 % 30, 31 % 30); // 0, 1
    println!(
        "[4] -7 % 3 = {}, (-7i32).rem_euclid(3) = {}",
        -7 % 3,
        (-7i32).rem_euclid(3)
    ); // dấu theo số bị chia (giống C) / luôn dương

    // ── 5. % để "quay vòng" chỉ số: điều khiển LED theo pattern ─────
    let patterns = [1, 0, 1, 1, 0, 0, 1, 0]; // 1 = đèn sáng, 0 = đèn tắt
    let mut i = 0;
    print!("[5] LED: ");
    // Bài giảng dùng `loop { }` chạy vô hạn + delay 1 giây.
    // Ở đây chỉ lặp 20 lần, không delay, để chương trình kết thúc.
    for _ in 0..20 {
        control_light(patterns[i]);
        i += 1;
        i %= patterns.len(); // i = 8 → 8 % 8 = 0 → quay về đầu mảng
    }
    println!();

    // ── 6. Shorthand: += -= *= /= %= ────────────────────────────────
    let mut a = 5; // phải `mut` vì sẽ gán lại
    a += 3; // a = a + 3 → 8
    println!("[6] a += 3 → {a}");
    a -= 2; // 6
    println!("[6] a -= 2 → {a}");
    a *= 5; // 30
    println!("[6] a *= 5 → {a}");
    a /= 4; // 7 (chia nguyên)
    println!("[6] a /= 4 → {a}");
    a %= 4; // 3
    println!("[6] a %= 4 → {a}");
    // a++;
    //     ⛔ error: Rust has no postfix increment operator  → dùng a += 1

    // ── 7. Tràn số (overflow) ───────────────────────────────────────
    let x: u8 = 250;
    // let y = x + 10;   (giá trị biết lúc compile)
    //     ⛔ error: this arithmetic operation will overflow
    // Lúc chạy (bản debug): panic 'attempt to add with overflow'
    // Muốn chọn hành vi rõ ràng → dùng method:
    println!(
        "[7] 250u8 + 10: wrapping = {}, checked = {:?}, saturating = {}, overflowing = {:?}",
        x.wrapping_add(10),
        x.checked_add(10),
        x.saturating_add(10),
        x.overflowing_add(10)
    );
    println!("[7] 250u8 + 5: checked = {:?}", x.checked_add(5));

    // ── 8. Chia cho 0 ───────────────────────────────────────────────
    // println!("{}", 5 / 0);
    //     ⛔ error: this operation will panic at runtime — attempt to divide `5_i32` by zero
    println!(
        "[8] 5.checked_div(0) = {:?}, 5.0 / 0.0 = {}",
        5_i32.checked_div(0),
        5.0_f64 / 0.0
    );
}

/// Giả lập bật/tắt LED (thật trên MCU sẽ là ghi GPIO)
fn control_light(state: u8) {
    print!("{}", if state == 1 { '●' } else { '○' });
}
```

**Output:**
```
[1] 17 + 5 = 22, 17 - 5 = 12, 17 * 5 = 85, 17 / 5 = 3, 17 % 5 = 2
[2] (arg1 as i32) / arg2 = 0  (giống C: 5/30 = 0)
[3] 7 / 2 = 3, -7 / 2 = -3
[3] 7.0 / 2.0 = 3.5
[4] 5 % 30 = 5
[4] 30 % 30 = 0, 31 % 30 = 1
[4] -7 % 3 = -1, (-7i32).rem_euclid(3) = 2
[5] LED: ●○●●○○●○●○●●○○●○●○●●
[6] a += 3 → 8
[6] a -= 2 → 6
[6] a *= 5 → 30
[6] a /= 4 → 7
[6] a %= 4 → 3
[7] 250u8 + 10: wrapping = 4, checked = None, saturating = 255, overflowing = (4, true)
[7] 250u8 + 5: checked = Some(255)
[8] 5.checked_div(0) = None, 5.0 / 0.0 = inf
```

---

## Bài 20: Writing a Function in Rust

Nội dung: định nghĩa và gọi hàm · **không cần prototype** · tham số **bắt buộc ghi kiểu** · **không có overloading** · giá trị trả về · ⭐ **statement vs expression** · quy tắc đặt tên hàm.

### 1. Cú pháp
```
fn  tên_hàm ( tham_số1: kiểu, tham_số2: kiểu ) -> kiểu_trả_về {
    // thân hàm
}
```
- Từ khóa **`fn`** + tên hàm + danh sách tham số trong `( )` + thân hàm trong `{ }`.
- Hàm giúp chia chương trình lớn thành **các module nhỏ**. `main()` chính là một hàm: **điểm bắt đầu** của chương trình.
- Tên hàm theo **`snake_case`**: các từ cách nhau bằng `_` (vd `kg_to_grams`). Viết `kgToGrams` sẽ bị cảnh báo `function 'kgToGrams' should have a snake case name`.

Hàm **không tham số, không trả về**, không cần `void` như C:
```rust
fn say_todo() {            // C: void say_todo(void) { ... }
    println!("TODO");
}

fn main() {
    say_todo();            // gọi hàm: tên + () + ;
}
```

### 2. Không cần prototype (khai báo trước)
```rust
fn main() {
    say_todo();            // ✅ gọi TRƯỚC khi định nghĩa: vẫn OK, không warning
}
fn say_todo() { ... }      // định nghĩa ở dưới
```

🆚 **So với C:**
```c
void say_todo(void);       // ← C cần prototype (thường để trong file .h)
int main(void) { say_todo(); }
void say_todo(void) { ... }
```
Thiếu prototype thì C báo `implicit declaration of function` (C99 trở lên là lỗi/warning). Còn Rust compiler **đọc hết cả module** trước, nên hàm định nghĩa ở đâu trong cùng module cũng gọi được. **Không cần file `.h`.**

### 3. Tham số: BẮT BUỘC ghi kiểu
```rust
fn print_kg(in_kg: f64) {      // tên: kiểu
    println!("{in_kg}");
}
fn print_kg(in_kg) { }         // ⛔ error: expected one of `:`, `@`, or `|`, found `)`
```
- Biến `let` thì được **suy ra kiểu**. Còn **tham số hàm thì không**: phải ghi rõ từng cái.
- Nhiều tham số thì cách nhau bằng `,`. Thói quen tốt: **luôn có một khoảng trắng sau dấu phẩy** (mảng, tham số, mọi danh sách).

**Kiểu đối số khi gọi phải KHỚP CHÍNH XÁC kiểu tham số:**
```rust
print_kg(4);              // ⛔ error[E0308]: mismatched types — expected `f64`, found integer
print_kg(4.0);            // ✅
print_kg(kg as f64);      // ✅ kg là i32 → ép bằng `as`
```
🆚 C: `void print_kg(double kg); print_kg(4);` thì **tự đổi** `4` thành `4.0`. Rust thì **không bao giờ** tự đổi (Bài 13, 19).

> 💡 Vì sao Rust bắt ghi kiểu tham số? Chữ ký hàm (signature) là **"hợp đồng"** giữa người viết hàm và người gọi. Ghi rõ thì đọc chữ ký là biết cách dùng, không cần đọc thân hàm. Đồng thời compiler kiểm tra được từng hàm độc lập.

### 4. Không có function overloading
```rust
fn kg_to_grams(in_kg: f64) { ... }
fn kg_to_grams(in_kg: i32) { ... }
// ⛔ error[E0428]: the name `kg_to_grams` is defined multiple times
```
C++ cho phép (phân biệt bằng kiểu tham số), Rust thì **không**. Giống C: mỗi tên hàm chỉ có một.

**Nhưng** được trùng tên nếu nằm ở **module khác nhau** (`mod`: học kỹ sau):
```rust
mod module_1 {
    pub fn kg_to_grams(in_kg: f64) { ... }   // thiếu `pub` → error[E0603]: function `kg_to_grams` is private
}
mod module_2 {
    pub fn kg_to_grams(in_kg: i32) { ... }
}

module_1::kg_to_grams(1.0);   // gọi bằng đường dẫn  module::hàm  (:: = scope resolution)
module_2::kg_to_grams(1);
```
🆚 Giống `namespace` của C++. Trong C thì phải tự thêm tiền tố vào tên: `uart_init()`, `spi_init()`...

**Cũng không có tham số mặc định** (default parameter):
```rust
fn greet(name: &str, greeting: &str) { ... }
greet("Charlie");   // ⛔ error[E0061]: this function takes 2 arguments but 1 argument was supplied
```

### 5. Trả về giá trị: `-> kiểu`
Ghi kiểu trả về sau `)`, dùng mũi tên **`->`**. Có 3 cách viết, từ dài tới gọn:

```rust
// Cách 1: biến tạm + return (dài dòng)
fn kg_to_grams(in_kg: f64) -> f64 {
    let grams = in_kg * 1000.0;
    return grams;
}

// Cách 2: return thẳng biểu thức
fn kg_to_grams(in_kg: f64) -> f64 {
    return in_kg * 1000.0;
}

// Cách 3 ⭐ chuẩn Rust: biểu thức cuối, KHÔNG `return`, KHÔNG `;`
fn kg_to_grams(in_kg: f64) -> f64 {
    in_kg * 1000.0
}
```

Những lỗi gặp trong bài giảng:

| Code | Kết quả | Lý do |
|---|---|---|
| `in_kg * 1000` | ⛔ `error[E0277]: cannot multiply 'f64' by '{integer}'` | Không trộn số thực với số nguyên (Bài 13). Sửa: `1000.0` hoặc `1000 as f64` |
| `return (in_kg * 1000.0);` | ⚠️ `warning: unnecessary parentheses around 'return' value` | Ngoặc thừa. Nhìn có vẻ gọn nhưng compiler không thích |
| `in_kg * 1000.0;` (cách 3 mà thêm `;`) | ⛔ `error[E0308]: mismatched types` · `help: remove this semicolon to return this value` | Thêm `;` biến **expression** thành **statement** → hàm không còn trả về gì |

> 🔧 **Clippy:** cách 1 và 2 bị cảnh báo `needless_return` (nên bỏ `return` ở dòng cuối). Trong code tôi giữ lại bằng `#[allow]` để so sánh. Viết code thật thì dùng cách 3.
>
> `return` **vẫn cần** khi muốn **thoát hàm sớm**, ở giữa hàm: `if x < 0 { return 0; }`.

### 6. ⭐ Statement vs Expression: chìa khóa để hiểu cách 3

| | Statement (câu lệnh) | Expression (biểu thức) |
|---|---|---|
| Là gì | **Làm** một việc | **Tính ra** một giá trị |
| Dấu hiệu | **Kết thúc bằng `;`** | **Không có `;`** ở cuối |
| Ví dụ | `let x = 3;` · `return x;` · `x + 1;` | `x + 1` · `5` · `{ ... }` · `if ... { } else { }` |
| Có giá trị? | ❌ (thực ra là `()`) | ✅ |

**Quy tắc:** một khối `{ }` (kể cả thân hàm) có giá trị = **expression cuối cùng** (không có `;`) trong khối:

```rust
let y = {
    let x = 3;     // statement
    x + 1          // expression → giá trị của cả khối
};                 // y = 4
```

Nên:
```rust
fn kg_to_grams(in_kg: f64) -> f64 {
    in_kg * 1000.0      // expression cuối → giá trị của thân hàm → được trả về
}
```

**Hàm không trả gì** thực ra trả về **`()`** (đọc là "unit"), ≈ `void` của C. Thêm `;` vào dòng cuối → dòng đó thành statement → thân hàm có giá trị `()` → không khớp với `-> f64` → lỗi `E0308`.

🆚 **So với C:** trong C, `if` là **statement**, phải dùng toán tử 3 ngôi `a > b ? a : b` để lấy giá trị. Trong Rust, `if` là **expression**: `let max = if a > b { a } else { b };`. Không cần toán tử 3 ngôi (và Rust cũng không có).

### 7. Nhiều tham số và chuỗi
**Ví dụ trên slide:**
```rust
fn greet(name: &str) {                 // &str = string slice (chuỗi dạng tham chiếu, học sau)
    println!("Hello, {}!", name);
}

fn greet(name: &str) -> String {       // phiên bản trả về String
    format!("Hello, {}!", name)        // format! trả về String (Bài 5), không `;`
}
let greeting = greet("Ram");           // "Hello, Ram!"
```

**Nối 2 chuỗi:**
```rust
fn concatenate_strings(first: &str, second: &str) -> String {
    first.to_string() + second         // &str → String, rồi + &str
}
concatenate_strings("Hello, ", "Rust!")   // "Hello, Rust!"
```

**Trả về `&str` từ 2 tham số `&str`: gặp lỗi lifetime**
```rust
fn find_biggest_string(first: &str, second: &str) -> &str {
    if first.len() > second.len() {
        first           // không `;`: giá trị của nhánh if
    } else {
        second
    }
}
// ⛔ error[E0106]: missing lifetime specifier
```
**Vì sao?** Hàm trả về một **tham chiếu** (giống con trỏ), nhưng compiler không biết nó trỏ vào `first` hay `second`, nên **không kiểm tra được** tham chiếu đó còn hợp lệ bao lâu (chống dangling pointer, Section 1). Cách sửa là dùng **lifetime** `<'a>`, sẽ học sau. Code mẫu đã có sẵn bản sửa để chạy được:
```rust
fn find_biggest_string<'a>(first: &'a str, second: &'a str) -> &'a str { ... }
```

### 8. Tham số `mut` (từ slide)
```rust
fn add_ten(mut x: i32) -> i32 {
    x += 10;        // sửa được vì có `mut`
    x
}
let n = 5;
add_ten(n);         // 15, nhưng n vẫn = 5
```
Hàm nhận **bản copy** của `n` (giống truyền tham trị trong C), nên sửa `x` không ảnh hưởng `n`. Muốn sửa biến gốc thì phải truyền `&mut` (giống truyền con trỏ trong C), học ở phần borrowing.

### 9. Tên hàm hợp lệ / không hợp lệ
Tên hàm chỉ gồm **chữ, số, `_`**, và phải **bắt đầu bằng chữ hoặc `_`** (giống quy tắc tên biến, Bài 13).

| Tên | Hợp lệ? | Lý do |
|---|---|---|
| `kg_to_grams` | ✅ | snake_case chuẩn |
| `_helper` | ✅ | Bắt đầu bằng `_` được |
| `1function` | ❌ | Bắt đầu bằng số |
| `add-two-numbers` | ❌ | Có dấu `-` → `error: expected one of '->', '<', 'where', or '{', found '-'` |
| `fn` | ❌ | Từ khóa (keyword) |
| `my function` | ❌ | Có khoảng trắng |
| `print_hello_world!` | ❌ | Ký tự đặc biệt `!` (dấu `!` dành cho **macro**, vd `println!`) |
| `kgToGrams` | ⚠️ | Compile được nhưng **warning**: should have a snake case name |

### 10. Tổng kết: hàm Rust vs C

| | C | Rust |
|---|---|---|
| Từ khóa | (không có) | `fn` |
| Không tham số | `void f(void)` | `fn f()` |
| Không trả về | `void` | bỏ trống (thực ra là `()`) |
| Kiểu trả về | Đứng **trước** tên: `double f()` | Đứng **sau**: `fn f() -> f64` |
| Prototype / header | Cần | **Không cần** |
| Tự đổi kiểu đối số | Có | **Không** |
| Overloading | Không (C++ có) | **Không** (dùng module) |
| Tham số mặc định | Không (C++ có) | **Không** |
| Trả về | Bắt buộc `return x;` | Expression cuối (không `;`), hoặc `return` |

### 11. Code đầy đủ
📄 [projects/s03_20_functions/src/main.rs](../projects/s03_20_functions/src/main.rs) · chạy: `cargo run -q -p s03_20_functions`

```rust
//! Section 3 - Bài 20: Writing a Function in Rust
//! Chạy: cargo run -q -p s03_20_functions
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Hàm không tham số, không trả về ──────────────────────────
    say_todo(); // gọi hàm: tên + () + ;
    // ✅ say_todo() được định nghĩa ở DƯỚI main nhưng vẫn gọi được: không cần prototype

    // ── 2. Tham số: BẮT BUỘC ghi kiểu ───────────────────────────────
    print_kg(4.0);
    // print_kg(4);
    //     ⛔ error[E0308]: mismatched types — expected `f64`, found integer
    let kg = 4; // i32
    print_kg(kg as f64); // ✅ ép kiểu cho khớp

    // ── 3. Trả về giá trị ───────────────────────────────────────────
    println!(
        "[3] kg_to_grams_verbose(2.5) = {}",
        kg_to_grams_verbose(2.5)
    );
    println!("[3] kg_to_grams_return(2.5)  = {}", kg_to_grams_return(2.5));
    println!("[3] kg_to_grams(2.5)         = {}", kg_to_grams(2.5));

    // ── 4. Statement vs Expression ──────────────────────────────────
    let y = {
        let x = 3; // statement (có ;) → không có giá trị
        x + 1 // expression (không ;) → giá trị của cả khối { }
    };
    println!("[4] y = {y}");
    #[allow(clippy::let_unit_value)] // cố ý gán () vào biến chỉ để in ra xem
    let unit = say_nothing(); // hàm không trả gì → trả về () (unit)
    println!("[4] say_nothing() trả về {unit:?}");

    // ── 5. Không có overloading — nhưng được trùng tên ở module khác ─
    module_1::kg_to_grams(1.0);
    module_2::kg_to_grams(1);

    // ── 6. Nhiều tham số ────────────────────────────────────────────
    let s = concatenate_strings("Hello, ", "Rust!");
    println!("[6] concatenate_strings = {s}");

    // Ví dụ trên slide
    greet("Ram");
    let greeting = greet_string("Ram");
    println!("[6] greet_string = {greeting}");

    // Không có tham số mặc định
    // greet("Ram", "Hi");     → nếu greet có 1 tham số
    // ⛔ error[E0061]: this function takes 1 argument but 2 arguments were supplied

    // ── 7. Trả về &str từ 2 tham số &str → cần lifetime (học sau) ───
    println!(
        "[7] find_biggest_string = {}",
        find_biggest_string("apple", "watermelon")
    );

    // ── 8. Tham số `mut` ────────────────────────────────────────────
    let n = 5;
    println!("[8] add_ten({n}) = {}, n vẫn = {n}", add_ten(n));
}

// ════════════════════════════════════════════════════════════════════

/// Không tham số, không trả về: không cần `void` như C
fn say_todo() {
    println!("[1] TODO");
}

/// Mỗi tham số phải ghi `tên: kiểu`
fn print_kg(in_kg: f64) {
    println!("[2] in_kg = {in_kg}");
}
// fn print_kg(in_kg) { }
//     ⛔ error: expected one of `:`, `@`, or `|`, found `)`

/// Cách 1: dài dòng — biến tạm + return
#[allow(clippy::needless_return)] // giữ như bài giảng; clippy khuyên bỏ `return` ở dòng cuối
fn kg_to_grams_verbose(in_kg: f64) -> f64 {
    let grams = in_kg * 1000.0;
    return grams;
}

/// Cách 2: return thẳng biểu thức (có `return` → phải có `;`)
#[allow(clippy::needless_return)]
fn kg_to_grams_return(in_kg: f64) -> f64 {
    return in_kg * 1000.0;
    // return (in_kg * 1000.0);
    //     ⚠️ warning: unnecessary parentheses around `return` value
    // in_kg * 1000
    //     ⛔ error[E0277]: cannot multiply `f64` by `{integer}`
}

/// Cách 3 (chuẩn Rust): biểu thức cuối KHÔNG có `;` → tự động là giá trị trả về
fn kg_to_grams(in_kg: f64) -> f64 {
    in_kg * 1000.0
    // in_kg * 1000.0;   ← thêm ; là thành statement
    //     ⛔ error[E0308]: mismatched types — expected `f64`, found `()`
    //        help: remove this semicolon to return this value
}

fn say_nothing() {}

// fn kg_to_grams(in_kg: i32) -> i32 { in_kg * 1000 }
//     ⛔ error[E0428]: the name `kg_to_grams` is defined multiple times

mod module_1 {
    pub fn kg_to_grams(in_kg: f64) {
        // thiếu `pub` → error[E0603]: function `kg_to_grams` is private
        println!("[5] module_1::kg_to_grams({in_kg}) = {}", in_kg * 1000.0);
    }
}

mod module_2 {
    pub fn kg_to_grams(in_kg: i32) {
        println!("[5] module_2::kg_to_grams({in_kg}) = {}", in_kg * 1000);
    }
}

/// &str + &str → String
fn concatenate_strings(first: &str, second: &str) -> String {
    first.to_string() + second // không `return`, không `;`
}

fn greet(name: &str) {
    println!("[6] Hello, {}!", name);
}

fn greet_string(name: &str) -> String {
    format!("Hello, {}!", name)
}

// Không có <'a> → ⛔ error[E0106]: missing lifetime specifier
// fn find_biggest_string(first: &str, second: &str) -> &str { ... }
/// Bản đã sửa bằng lifetime `'a` (sẽ học ở phần Lifetime)
fn find_biggest_string<'a>(first: &'a str, second: &'a str) -> &'a str {
    if first.len() > second.len() {
        first // không `;` → giá trị của nhánh if
    } else {
        second
    }
}

/// `mut` ở tham số: hàm được sửa bản COPY của nó, biến bên ngoài không đổi
fn add_ten(mut x: i32) -> i32 {
    x += 10;
    x
}
```

**Output:**
```
[1] TODO
[2] in_kg = 4
[2] in_kg = 4
[3] kg_to_grams_verbose(2.5) = 2500
[3] kg_to_grams_return(2.5)  = 2500
[3] kg_to_grams(2.5)         = 2500
[4] y = 4
[4] say_nothing() trả về ()
[5] module_1::kg_to_grams(1) = 1000
[5] module_2::kg_to_grams(1) = 1000
[6] concatenate_strings = Hello, Rust!
[6] Hello, Ram!
[6] greet_string = Hello, Ram!
[7] find_biggest_string = watermelon
[8] add_ten(5) = 15, n vẫn = 5
```

> 📝 Để ý dòng `[2] in_kg = 4`: `4.0_f64` in bằng `{}` ra `4` (không có `.0`). Muốn thấy `.0` thì dùng `{:?}` → `4.0`, hoặc `{:.1}`.

---

## 🏁 Tổng kết Section 3: Variables and Data types

| Chủ đề | Nhớ gì |
|---|---|
| Biến | `let` = **immutable** mặc định, muốn sửa phải `let mut` · phải khởi tạo trước khi dùng |
| Kiểu số | `i8..i128`, `u8..u128`, `isize/usize`, `f32/f64` · mặc định `i32` / `f64` · type inference theo ngữ cảnh |
| Ép kiểu | **Không bao giờ tự ép** → `as` · `as` có thể mất dữ liệu (cắt bit, kẹp float) |
| Literal | Suffix `100_u8` · underscore `1_000_000` · byte `b'A'` (u8) · byte string `b"AT\r\n"` |
| `char` | **4 byte**, Unicode Scalar Value · `'\u{221E}'` · `u32 → char` dùng `char::from_u32` (trả `Option`) · `char` của C ≈ **`u8`** |
| `bool` | `true`/`false`, 1 byte · `if` chỉ nhận `bool`, không nhận số |
| Array | `[T; N]`, N là hằng số và là một phần của kiểu · in bằng `{:?}` · `[0_u8; 1024]` · kiểm tra biên (panic thay vì UB) · `for e in arr` |
| Toán tử | Hai vế **cùng kiểu** · `/` cắt về 0 · `%` để quay vòng · `+= -= *= /= %=` · **không có `++`** · overflow: panic (debug) / `wrapping_` / `checked_` / `saturating_` |
| Hàm | `fn name(x: T) -> R` · tham số **bắt buộc ghi kiểu** · không prototype, không overloading, không default param · expression cuối (không `;`) = giá trị trả về |
| Trait | Phép toán, `{}` / `{:?}` đều là gọi hàm của trait (`Mul`, `Div`, `Display`, `Debug`) · thiếu impl → lỗi compile |
| Khác C | Rust biến **undefined behavior** của C (tràn số có dấu, chia 0, tràn mảng, đọc biến chưa khởi tạo, ép kiểu ngầm) thành **lỗi compile** hoặc **panic có thông báo** |

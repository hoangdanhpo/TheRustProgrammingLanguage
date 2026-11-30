# Section 15: Error handling

> Tên section tạm đặt theo slide `rust-part-2-...pdf` (phần "Error Handling", trang 86–94). Nếu tên trên Udemy khác, chỉ cần sửa tiêu đề.
>
> Kiến thức nền về `Result` (định nghĩa enum, `Ok`/`Err`) đã có ở **Bài 88**, trong [Section 13: Enums](section13-enums.md). Section này đi sâu vào **cách xử lý lỗi**.

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 89 | Error handling (Result, panic) | [Bài 89](#bài-89-error-handling-result-và-panic) | [s15_89_result_error_handling](../projects/s15_89_result_error_handling/src/main.rs) |
| 90 | Exercise on Result<T, E> | [Bài 90](#bài-90-exercise-on-resultt-e) | [s15_90_result_exercise](../exercises/s15_90_result_exercise/src/main.rs) |
| 91 | Error propagation operator ( ? ) | [Bài 91](#bài-91-error-propagation-operator---) | [s15_91_question_mark](../projects/s15_91_question_mark/src/main.rs) |
| 92 | Converting Option<T> to Result<T, E> type | [Bài 92](#bài-92-converting-optiont-to-resultt-e-type) | [s15_92_option_to_result](../projects/s15_92_option_to_result/src/main.rs) |
| 93 | unwrap() and expect() methods | [Bài 93](#bài-93-unwrap-and-expect-methods) | [s15_93_unwrap_expect](../projects/s15_93_unwrap_expect/src/main.rs) |
| 94 | unwrap_err() | [Bài 94](#bài-94-unwrap_err-và-họ-unwrap_or) | [s15_94_unwrap_err_or](../projects/s15_94_unwrap_err_or/src/main.rs) |
| 95 | Std. Library error types | [Bài 95](#bài-95-std-library-error-types) | [s15_95_std_error_types](../projects/s15_95_std_error_types/src/main.rs) |
| 96 | Handling std::io::Error | [Bài 96](#bài-96-handling-stdioerror) | [s15_96_io_error](../projects/s15_96_io_error/src/main.rs) |
| 97 | Numeric Errors : Exercise | [Bài 97](#bài-97-numeric-errors-exercise) | [s15_97_parse_int_error](../exercises/s15_97_parse_int_error/src/main.rs) |
| 98 | Numeric Errors : Exercise contd | [Bài 98](#bài-98-numeric-errors-exercise-contd-lời-giải) | (cùng crate với 97) |
| 99 | Exercise on error conversion | [Bài 99](#bài-99-exercise-on-error-conversion) | [s15_99_error_conversion](../exercises/s15_99_error_conversion/src/main.rs) |
| 100 | Exercise on error conversion contd. | [Bài 100](#bài-100-exercise-on-error-conversion-contd-lời-giải) | (cùng crate với 99) |
| 101 | map_err() usage | [Bài 101](#bài-101-map_err-usage) | [s15_101_map_err](../projects/s15_101_map_err/src/main.rs) |
| 102 | Auto conversion of errors | [Bài 102](#bài-102-auto-conversion-of-errors) | [s15_102_error_from](../projects/s15_102_error_from/src/main.rs) |
| 103 | Exercise-diy-12 (số bài tạm đánh) | [Bài 103](#bài-103-exercise-diy-12-inventory-panic--result) | [s15_103_diy12_inventory](../exercises/s15_103_diy12_inventory/src/main.rs) |

➡️ [Tổng kết Section 15](#-tổng-kết-section-15-error-handling)

---

## Bài 89: Error handling: Result và panic!

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết 5 cơ chế xử lý lỗi của Rust và section này sẽ học gì
- Phân biệt lỗi **phục hồi được** (`Result`) và **không phục hồi được** (`panic!`)
- Viết hàm trả `Result<T, E>` và xử lý bằng `match`
- So sánh với cách C báo lỗi (mã trả về, `errno`)

### 1. Năm cơ chế xử lý lỗi (slide 87)
| Cơ chế | Dùng khi | Bài |
|---|---|---|
| `Result<T, E>` | Thao tác **có thể thất bại**, người gọi xử lý được | 88, 89 |
| `Option<T>` | Có thể **không có giá trị** (không cần lý do) | 76, 92 |
| `panic!` | Lỗi **không phục hồi được** | 89 |
| `unwrap()` / `expect()` | "Chắc chắn thành công, nếu không thì panic" | 93 |
| Toán tử `?` | **Đẩy lỗi lên** hàm gọi | 91 |

### 2. `Result<T, E>`: lỗi phục hồi được
```rust
enum Result<T, E> {   // "Result generic theo T và E"
    Ok(T),            // thành công, chứa giá trị kiểu T
    Err(E),           // thất bại, chứa lỗi kiểu E
}
```
Ví dụ điển hình: **đọc file**. File có thể không tồn tại, và người gọi có thể **xử lý có ý nghĩa** (tạo file mới, hỏi lại đường dẫn...).

Ví dụ trên slide 93:
```rust
fn add_strings(s1: &str, s2: &str) -> Result<String, String> {
    if s1.is_empty() || s2.is_empty() {
        return Err(String::from("Empty string detected!"));
    }
    let result = format!("{} {}", s1, s2);
    Ok(result)
}

match add_strings(s1, s2) {
    Ok(concatenated) => println!("{}", concatenated),
    Err(error) => eprintln!("{}", error),        // lỗi in ra stderr
}
```
Chạy thử: `("hello", "world")` → `hello world` (có dấu cách, vì `format!("{} {}")`). `("", "")` → `Empty string detected!`.

Đã chạy thử thêm:
- `println!("{}", add_strings(..))` → ⛔ `error[E0277]: 'Result<String, String>' doesn't implement 'std::fmt::Display'`, phải `{:?}` hoặc `match`.
- Gọi `add_strings("a", "b");` rồi bỏ qua kết quả → ⚠️ `warning: unused 'Result' that must be used`. `Result` được đánh dấu **`#[must_use]`**.

### 3. `panic!`: lỗi KHÔNG phục hồi được
`panic!` báo lỗi nghiêm trọng, chương trình **phải dừng**. Chỉ dùng **tiết kiệm**:
- Thiếu tài nguyên **thiết yếu** (file cấu hình bắt buộc...)
- **Vi phạm điều kiện tiên quyết** của hàm, trạng thái **không hợp lệ**
- Hết bộ nhớ, lỗi **ngoài dự kiến**
- **Debug và test**: `assert!` được xây trên `panic!`

| Câu hỏi | Chọn |
|---|---|
| Người gọi có thể làm gì hợp lý khi lỗi? (thử lại, dùng mặc định, báo người dùng) | **`Result`** |
| Lỗi do **dữ liệu ngoài** (file, mạng, input người dùng, cảm biến)? | **`Result`** |
| Lỗi chỉ xảy ra nếu **code sai** (bug), "không thể xảy ra"? | **`panic!`** |
| Tiếp tục chạy sẽ **nguy hiểm** hoặc làm hỏng dữ liệu? | **`panic!`** |

### 4. 🆚 So với C
```c
int add_strings(const char *s1, const char *s2, char *out, size_t n) {
    if (!*s1 || !*s2) return -1;            // mã lỗi
    snprintf(out, n, "%s %s", s1, s2);       // kết quả qua tham số ra (out param)
    return 0;
}
if (add_strings(a, b, buf, sizeof buf) != 0) { ... }   // QUÊN kiểm tra → vẫn compile
```
| | C | Rust |
|---|---|---|
| Báo lỗi | Mã trả về (`-1`, `NULL`) + `errno` | `Err(E)` |
| Giá trị thành công | Qua con trỏ out param | Trong `Ok(T)` |
| Quên kiểm tra | Im lặng, bug | ⚠️ `#[must_use]`, và **không lấy được** giá trị `T` nếu chưa xử lý `Err` |
| Kiểu lỗi | `int` chung chung | Kiểu bất kỳ: `String`, enum, struct |

> 💡 **Embedded:** driver trả `Result<u8, I2cError>`, với `enum I2cError { Nack, Timeout }` (code mẫu mục 2): NACK thì thử địa chỉ khác, TIMEOUT thì reset bus. Còn `panic!` trên MCU thì nhảy vào `#[panic_handler]` (Bài 21), thường là log lỗi rồi reset chip, nên chỉ dùng cho tình huống thật sự không cứu được.

### 5. 💻 Code đầy đủ
📄 [projects/s15_89_result_error_handling/src/main.rs](../projects/s15_89_result_error_handling/src/main.rs) · chạy: `cargo run -q -p s15_89_result_error_handling`

```rust
//! Section 15 - Bài 89: Error handling — Result<T, E> và panic!
//! Chạy: cargo run -q -p s15_89_result_error_handling
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

/// Slide 93: Result<String, String> — lỗi là một chuỗi mô tả
fn add_strings(s1: &str, s2: &str) -> Result<String, String> {
    if s1.is_empty() || s2.is_empty() {
        return Err(String::from("Empty string detected!"));
    }
    let result = format!("{} {}", s1, s2);
    Ok(result)
}

// ── Embedded: lỗi của driver I2C là một enum ─────────────────────────
#[derive(Debug, PartialEq)]
enum I2cError {
    Nack,
    Timeout,
}

/// Giả lập đọc 1 thanh ghi: địa chỉ 0x68 có thiết bị, 0x50 không trả ACK, 0x00 treo bus
fn i2c_read_reg(addr: u8, reg: u8) -> Result<u8, I2cError> {
    match addr {
        0x68 => Ok(reg.wrapping_mul(3)), // dữ liệu giả
        0x00 => Err(I2cError::Timeout),
        _ => Err(I2cError::Nack),
    }
}

fn main() {
    // ── 1. match trên Result: xử lý CẢ HAI trường hợp ────────────────
    for (s1, s2) in [("hello", "world"), ("", "")] {
        match add_strings(s1, s2) {
            Ok(concatenated) => println!("[1] Ok  → {concatenated}"),
            Err(error) => println!("[1] Err → {error}"), // slide dùng eprintln! (stderr)
        }
    }

    // println!("{}", add_strings("a", "b"));
    //     ⛔ error[E0277]: `Result<String, String>` doesn't implement `std::fmt::Display`
    println!("[1] {{:?}} của Result: {:?}", add_strings("a", "b"));

    // add_strings("a", "b");   // bỏ qua kết quả
    //     ⚠️ warning: unused `Result` that must be used   (Result là #[must_use])

    // ── 2. Embedded: lỗi có kiểu cụ thể ──────────────────────────────
    for addr in [0x68_u8, 0x50, 0x00] {
        match i2c_read_reg(addr, 0x75) {
            Ok(v) => println!("[2] I2C 0x{addr:02X}: đọc được 0x{v:02X}"),
            Err(I2cError::Nack) => {
                println!("[2] I2C 0x{addr:02X}: NACK — không có thiết bị, thử địa chỉ khác")
            }
            Err(I2cError::Timeout) => {
                println!("[2] I2C 0x{addr:02X}: TIMEOUT — reset bus rồi thử lại")
            }
        }
    }

    // ── 3. panic!: lỗi KHÔNG phục hồi được ───────────────────────────
    let calibration_ok = true;
    if !calibration_ok {
        panic!("Calibration data corrupted — cannot continue"); // dừng chương trình
    }
    println!("[3] Hiệu chuẩn OK, không panic");
}
```

**Output:**
```
[1] Ok  → hello world
[1] Err → Empty string detected!
[1] {:?} của Result: Ok("a b")
[2] I2C 0x68: đọc được 0x5F
[2] I2C 0x50: NACK — không có thiết bị, thử địa chỉ khác
[2] I2C 0x00: TIMEOUT — reset bus rồi thử lại
[3] Hiệu chuẩn OK, không panic
```

### 🏋️ Bài tập
**Bài 1 (giảng viên giao, lời giải ở Bài 90):** refactor `add_strings` để trả `Result<String, AddStringError>` với
```rust
enum AddStringError { EmptyString, LengthMismatch }
```
và viết method `description()` cho `AddStringError` trả về mô tả lỗi. Gợi ý:
- Trả `LengthMismatch` khi `s1.len() != s2.len()` (giả định của bài tập).
- `description(&self)`: dùng `match self`.
- Thử gọi `e.description()` **trước khi** viết `impl` để xem compiler báo gì.

**Bài 2:** viết `fn safe_div(a: i32, b: i32) -> Result<i32, String>` trả lỗi khi chia cho 0.
- **Lời giải:** `if b == 0 { Err("division by zero".to_string()) } else { Ok(a / b) }`. Chạy thử: `safe_div(10, 3)` → `Ok(3)`, `safe_div(1, 0)` → `Err("division by zero")`.

### ❓ Quiz
**Câu 1.** Đọc file cấu hình **tùy chọn** (không có thì dùng mặc định): `Result` hay `panic!`?
A. `Result`  B. `panic!`

**Câu 2.** `println!("{}", r)` với `r: Result<_, _>`?
A. In `Ok(..)`  B. Lỗi `E0277`: `Result` không có `Display`

**Câu 3.** Gọi hàm trả `Result` rồi bỏ qua kết quả?
A. Lỗi compile  B. Cảnh báo `unused Result that must be used`  C. Không sao

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Phục hồi được: dùng mặc định |
| 2 | **B** | Dùng `{:?}` hoặc `match` |
| 3 | **B** | `#[must_use]` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `Result<T, E>` | `Ok(T)` / `Err(E)` · lỗi phục hồi được · `#[must_use]` |
| `panic!` | Lỗi không phục hồi được · dùng tiết kiệm · trên MCU = `panic_handler` |
| Xử lý | `match` trên `Ok` / `Err` |
| So với C | Không còn mã lỗi `int` + out param, và không thể "quên kiểm tra" |

---

## Bài 90: Exercise on Result<T, E>

> 📝 Lời giải bài tập giao ở Bài 89. Code: [exercises/s15_90_result_exercise/src/main.rs](../exercises/s15_90_result_exercise/src/main.rs)

### 1. Đề bài (nhắc lại)
Refactor `add_strings` → `Result<String, AddStringError>`, với `enum AddStringError { EmptyString, LengthMismatch }`, và viết method `description()`.

### 2. Kiến thức cần dùng
| Kiến thức | Bài |
|---|---|
| Enum làm kiểu lỗi | 69+, 89 |
| `impl` + method `&self` | 65 |
| `match self` + `Self::Variant` | 33, 66 |
| `&'static str`: chuỗi literal sống suốt chương trình | 39, 47 |

### 3. Lời giải: từng bước như giảng viên
**Bước 1:** hàm trả kiểu lỗi mới:
```rust
fn add_strings(s1: &str, s2: &str) -> Result<String, AddStringError> {
    if s1.is_empty() || s2.is_empty() {
        return Err(AddStringError::EmptyString);
    }
    if s1.len() != s2.len() {
        return Err(AddStringError::LengthMismatch);
    }
    Ok(format!("{s1}{s2}"))
}
```
**Bước 2:** dùng `e.description()` khi **chưa có** method (đã chạy thử):
```
error[E0599]: no method named `description` found for enum `AddStringError` in the current scope
```
**Bước 3:** viết method. Dùng `&self` vì chỉ đọc, `Self::` thay cho tên enum:
```rust
impl AddStringError {
    fn description(&self) -> &'static str {
        match self {
            Self::EmptyString => "Empty string detected",
            Self::LengthMismatch => "Length did not match",
        }
    }
}
```
> 📝 Kiểu trả về có thể viết `-> &str` (lifetime elision: compiler hiểu là mượn từ `self`). Ghi rõ `&'static str` chính xác hơn, vì đây là **chuỗi literal**, sống suốt chương trình (trên MCU nằm trong **flash**).

**Bổ sung: cách idiomatic là `impl Display`.** Khi đó in được bằng `{e}` và dùng được `.to_string()`. Trait `std::error::Error` cũng có method `description()` nhưng đã **deprecated**; gọi nó sẽ bị cảnh báo: `use of deprecated method 'std::error::Error::description': use the Display impl or to_string()`.
```rust
impl fmt::Display for AddStringError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.description())
    }
}
```

**Test (theo Section 5):** thêm `#[derive(Debug, PartialEq)]` để so sánh được `Result` bằng `assert_eq!`:
```rust
assert_eq!(Err(AddStringError::LengthMismatch), add_strings("hi", "World"));
```

Code đầy đủ:
```rust
//! Section 15 - Bài 90: Exercise on Result<T, E>
//!
//! Đề (Bài 89): refactor add_strings để trả Result<String, AddStringError>,
//!   và viết method description() cho AddStringError.
//!
//! Chạy:      cargo run -q -p s15_90_result_exercise
//! Chạy test: cargo test -p s15_90_result_exercise

use std::fmt;

#[derive(Debug, PartialEq)] // Debug + PartialEq để test dùng assert_eq! trên Result
enum AddStringError {
    EmptyString,
    LengthMismatch,
}

impl AddStringError {
    /// &self: chỉ đọc · trả &'static str: chuỗi literal sống suốt chương trình
    fn description(&self) -> &'static str {
        match self {
            Self::EmptyString => "Empty string detected",
            Self::LengthMismatch => "Length did not match",
        }
    }
}

/// Bổ sung (cách idiomatic): cài Display → in bằng {} / .to_string()
impl fmt::Display for AddStringError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.description())
    }
}

fn add_strings(s1: &str, s2: &str) -> Result<String, AddStringError> {
    if s1.is_empty() || s2.is_empty() {
        return Err(AddStringError::EmptyString);
    }
    if s1.len() != s2.len() {
        return Err(AddStringError::LengthMismatch);
    }
    Ok(format!("{s1}{s2}"))
}

fn main() {
    for (s1, s2) in [("", "x"), ("hello", "World"), ("hi", "World")] {
        match add_strings(s1, s2) {
            Ok(s) => println!("({s1:?}, {s2:?}) → {s}"),
            // (chưa có impl) e.description()
            //     ⛔ error[E0599]: no method named `description` found for enum `AddStringError`
            Err(e) => println!("({s1:?}, {s2:?}) → Error reason: {}", e.description()),
        }
    }

    // Nhờ Display: in thẳng bằng {}
    if let Err(e) = add_strings("ab", "c") {
        println!("Display: {e} · Debug: {e:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_when_same_length() {
        assert_eq!(Ok("helloWorld".to_string()), add_strings("hello", "World"));
    }

    #[test]
    fn empty_string_error() {
        assert_eq!(Err(AddStringError::EmptyString), add_strings("", "a"));
        assert_eq!(Err(AddStringError::EmptyString), add_strings("a", ""));
    }

    #[test]
    fn length_mismatch_error() {
        assert_eq!(
            Err(AddStringError::LengthMismatch),
            add_strings("hi", "World")
        );
    }

    #[test]
    fn descriptions_and_display() {
        assert_eq!(
            "Empty string detected",
            AddStringError::EmptyString.description()
        );
        assert_eq!(
            "Length did not match",
            AddStringError::LengthMismatch.to_string()
        );
    }
}
```

**Output:**
```
("", "x") → Error reason: Empty string detected
("hello", "World") → helloWorld
("hi", "World") → Error reason: Length did not match
Display: Length did not match · Debug: LengthMismatch
```
**Test:** `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

### 4. 🆚 So với C
```c
typedef enum { ERR_OK, ERR_EMPTY, ERR_LEN } err_t;
static const char *const ERR_STR[] = { "OK", "Empty string detected", "Length did not match" };
const char *err_str(err_t e) { return ERR_STR[e]; }   // giống strerror(); e sai → đọc ngoài mảng
```
Rust: `match` **buộc phủ hết** các biến thể. Thêm biến thể mới mà quên mô tả → **lỗi compile**, không có chuyện đọc ngoài mảng.

> 💡 **Embedded:** bảng mô tả mã lỗi (fault code → chuỗi log) là `&'static str`, nằm sẵn trong flash, không tốn RAM.

### ❓ Quiz
**Câu 1.** Vì sao `description` nhận `&self`?
A. Để sửa lỗi  B. Chỉ đọc, không cần sở hữu hay sửa

**Câu 2.** Muốn `assert_eq!(Err(E::A), f())`, enum lỗi cần derive gì?
A. `Clone`  B. `Debug, PartialEq`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | |
| 2 | **B** | `PartialEq` để so sánh, `Debug` để in khi fail |

---

## Bài 91: Error propagation operator ( ? )

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu `?` là viết tắt của `match` + `return Err`
- Dùng `?` trong hàm trả `Result` / `Option`, kể cả `main`
- Biết `?` còn **chuyển đổi kiểu lỗi** qua `From` (xem trước, chi tiết ở Bài 102)
- Viết chuỗi khởi tạo driver gọn gàng bằng `?`

### 1. `?` làm gì?
Đặt `?` sau một biểu thức `Result` (hoặc `Option`):
| Giá trị | `?` làm gì |
|---|---|
| `Ok(v)` / `Some(v)` | **Lấy `v` ra**, chạy tiếp |
| `Err(e)` / `None` | **Return sớm** khỏi hàm đang chứa nó, trả về `Err(e)` / `None` |

**`?` thực chất là** (desugar):
```rust
let s = add_strings(s1, s2)?;
// ≈
let s = match add_strings(s1, s2) {
    Ok(v) => v,
    Err(e) => return Err(From::from(e)),   // From::from: tự chuyển kiểu lỗi (Bài 102)
};
```
Code mẫu có 2 hàm `double_concat_with_match` và `double_concat` cho **cùng kết quả**. Clippy cũng nhận ra bản `match` có thể viết bằng `?` (lint `question_mark`).

### 2. Dùng `?` trong `main`: các bước như bài giảng
**Bước 1:** `main()` không trả gì:
```
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option`
              (or another type that implements `FromResidual`)
help: consider adding return type
```
**Bước 2:** `fn main() -> Result<(), AddStringError>` nhưng enum lỗi chưa có `Debug`:
```
error[E0277]: `AddStringError` doesn't implement `Debug`
help: consider annotating `AddStringError` with `#[derive(Debug)]`
```
Vì khi `main` trả `Err(e)`, runtime in `e` bằng **Debug**.

**Bước 3:** thêm `#[derive(Debug)]`, cuối `main` trả `Ok(())`. Chạy thử khi lỗi:
```
Error: EmptyString            ← in ra stderr, dạng Debug
(exit code = 1)
```
Khi thành công, exit code là 0.

**Quy tắc:** hàm dùng `?` phải trả **cùng loại**: `?` trên `Result` trong hàm trả `Result`, `?` trên `Option` trong hàm trả `Option`.

### 3. `?` trên `Option`
```rust
fn first_char_upper(s: &str) -> Option<char> {
    let c = s.chars().next()?;   // None → return None
    Some(c.to_ascii_uppercase())
}
// "rust" → Some('R') · "" → None
```
Dùng `?` trên `Option` trong hàm trả `Result`:
```
error[E0277]: the `?` operator can only be used on `Result`s, not `Option`s, in a function that returns `Result`
```
→ Đổi Option thành Result bằng `.ok_or(lỗi)?`. Chi tiết ở [Bài 92](#bài-92-converting-optiont-to-resultt-e-type).

### 4. ⭐ Chuỗi nhiều bước có thể lỗi
Không dùng `?`: mỗi bước một `match` lồng nhau. Có `?`:
```rust
fn init(&mut self) -> Result<(), SensorError> {
    self.write_reg(0x6B, 0x01)?;     // CTRL: thoát sleep
    self.write_reg(0x1A, 0x80)?;     // CFG
    let id = self.read_reg(0x75)?;   // WHO_AM_I
    if id != 0x71 { return Err(SensorError::WrongId(id)); }
    Ok(())
}
```
Chạy thử khi không có cảm biến: dừng ngay ở bước đầu tiên, trả `Err(Nack(107))` (107 = 0x6B), không ghi tiếp thanh ghi `0x1A`.

🆚 **So với C:** pattern quen thuộc:
```c
#define CHECK(x) do { int _r = (x); if (_r != 0) return _r; } while (0)
CHECK(write_reg(0x6B, 0x01));
CHECK(write_reg(0x1A, 0x80));
```
`?` chính là `CHECK(...)`, nhưng **có kiểm tra kiểu** và tự chuyển đổi lỗi.

### 5. Xem trước: `?` tự chuyển kiểu lỗi
```rust
impl From<ParseIntError> for ConfigError { fn from(e) -> Self { ConfigError::BadNumber(e) } }
fn parse_baud(s: &str) -> Result<u32, ConfigError> {
    let baud: u32 = s.trim().parse()?;   // ParseIntError → ConfigError tự động
    ...
}
```
Chi tiết ở Bài 102.

### 6. 💻 Code đầy đủ
📄 [projects/s15_91_question_mark/src/main.rs](../projects/s15_91_question_mark/src/main.rs)

```rust
//! Section 15 - Bài 91: Error propagation operator ( ? )
//!
//! Chạy (thành công):        cargo run -q -p s15_91_question_mark
//! Chạy (lỗi ở bước cuối):   cargo run -q -p s15_91_question_mark -- fail
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// Dữ liệu trong biến thể lỗi (vd Nack(u8)) chỉ được đọc qua {:?} → rustc báo
// "field `0` is never read" (bỏ qua derive(Debug)). Tắt cho file demo này.
#![allow(dead_code)]

use std::num::ParseIntError;

#[derive(Debug)] // main trả Result<(), AddStringError> → E phải có Debug
enum AddStringError {
    EmptyString,
    LengthMismatch,
}

fn add_strings(s1: &str, s2: &str) -> Result<String, AddStringError> {
    if s1.is_empty() || s2.is_empty() {
        return Err(AddStringError::EmptyString);
    }
    if s1.len() != s2.len() {
        return Err(AddStringError::LengthMismatch);
    }
    Ok(format!("{s1}{s2}"))
}

// ── 1. ? = viết tắt của match ... return Err ─────────────────────────
#[allow(clippy::question_mark)] // cố ý viết dài bằng match để so với `?`
fn double_concat_with_match(s1: &str, s2: &str) -> Result<String, AddStringError> {
    let s = match add_strings(s1, s2) {
        Ok(v) => v,
        Err(e) => return Err(e), // ? còn gọi From::from(e) — xem mục 4
    };
    Ok(s.repeat(2))
}

fn double_concat(s1: &str, s2: &str) -> Result<String, AddStringError> {
    let s = add_strings(s1, s2)?; // y hệt hàm trên
    Ok(s.repeat(2))
}

// ── 2. ? trên Option trong hàm trả Option ────────────────────────────
fn first_char_upper(s: &str) -> Option<char> {
    let c = s.chars().next()?; // None → return None ngay
    Some(c.to_ascii_uppercase())
}
// fn g(s: &str) -> Result<char, AddStringError> { let c = s.chars().next()?; Ok(c) }
//     ⛔ error[E0277]: the `?` operator can only be used on `Result`s, not `Option`s,
//                     in a function that returns `Result`
//     → dùng .ok_or(...)?   (Bài 92)

// ── 3. Embedded: chuỗi khởi tạo driver ───────────────────────────────
#[derive(Debug)]
enum SensorError {
    Nack(u8), // địa chỉ thanh ghi bị NACK
    WrongId(u8),
}

struct Sensor {
    present: bool,
}

impl Sensor {
    fn write_reg(&mut self, reg: u8, val: u8) -> Result<(), SensorError> {
        if !self.present {
            return Err(SensorError::Nack(reg));
        }
        println!("      write_reg(0x{reg:02X}, 0x{val:02X}) OK");
        Ok(())
    }
    fn read_reg(&self, reg: u8) -> Result<u8, SensorError> {
        if !self.present {
            return Err(SensorError::Nack(reg));
        }
        Ok(0x71) // WHO_AM_I giả lập
    }
    /// Mỗi bước có thể lỗi → ? dừng NGAY ở bước đầu tiên lỗi
    fn init(&mut self) -> Result<(), SensorError> {
        self.write_reg(0x6B, 0x01)?; // CTRL: thoát sleep
        self.write_reg(0x1A, 0x80)?; // CFG
        let id = self.read_reg(0x75)?; // WHO_AM_I
        if id != 0x71 {
            return Err(SensorError::WrongId(id));
        }
        Ok(())
    }
}

// ── 4. (xem trước) ? tự chuyển kiểu lỗi qua From ─────────────────────
#[derive(Debug)]
enum ConfigError {
    BadNumber(ParseIntError),
    OutOfRange(u32),
}

impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        ConfigError::BadNumber(e)
    }
}

fn parse_baud(s: &str) -> Result<u32, ConfigError> {
    let baud: u32 = s.trim().parse()?; // ParseIntError → ConfigError nhờ From
    if !(1200..=921_600).contains(&baud) {
        return Err(ConfigError::OutOfRange(baud));
    }
    Ok(baud)
}

// ── 5. main trả Result → dùng ? được trong main ──────────────────────
// fn main() { let s = add_strings("hello", "world")?; }
//     ⛔ error[E0277]: the `?` operator can only be used in a function that returns
//                     `Result` or `Option` (or another type that implements `FromResidual`)
// (thiếu #[derive(Debug)]) fn main() -> Result<(), AddStringError>
//     ⛔ error[E0277]: `AddStringError` doesn't implement `Debug`
fn main() -> Result<(), AddStringError> {
    println!("[1] match: {:?}", double_concat_with_match("ab", "cd"));
    println!("[1] ?    : {:?}", double_concat("ab", "cd"));
    println!("[1] ?    : {:?}", double_concat("ab", "c"));

    println!(
        "[2] first_char_upper(\"rust\") = {:?}",
        first_char_upper("rust")
    );
    println!(
        "[2] first_char_upper(\"\")     = {:?}",
        first_char_upper("")
    );

    println!("[3] init() khi có cảm biến:");
    println!("[3] → {:?}", Sensor { present: true }.init());
    println!("[3] init() khi không có cảm biến:");
    println!("[3] → {:?}", Sensor { present: false }.init());

    for s in ["115200", "abc", "50"] {
        println!("[4] parse_baud({s:?}) = {:?}", parse_baud(s));
    }

    let fail = std::env::args().nth(1).as_deref() == Some("fail");
    let s1 = if fail { "" } else { "hello" };
    let s = add_strings(s1, "world")?; // Err → main trả Err → in "Error: ..." + exit code 1
    println!("[5] {s}");
    Ok(())
}
```

**Output** `cargo run -q -p s15_91_question_mark`:
```
[1] match: Ok("abcdabcd")
[1] ?    : Ok("abcdabcd")
[1] ?    : Err(LengthMismatch)
[2] first_char_upper("rust") = Some('R')
[2] first_char_upper("")     = None
[3] init() khi có cảm biến:
      write_reg(0x6B, 0x01) OK
      write_reg(0x1A, 0x80) OK
[3] → Ok(())
[3] init() khi không có cảm biến:
[3] → Err(Nack(107))
[4] parse_baud("115200") = Ok(115200)
[4] parse_baud("abc") = Err(BadNumber(ParseIntError { kind: InvalidDigit }))
[4] parse_baud("50") = Err(OutOfRange(50))
[5] helloworld
(exit code = 0)
```
**Output** `cargo run -q -p s15_91_question_mark -- fail` (3 dòng cuối):
```
[4] parse_baud("50") = Err(OutOfRange(50))
Error: EmptyString
(exit code = 1)
```

### 🏋️ Bài tập
**Bài 1:** viết `fn sum_strs(a: &str, b: &str) -> Result<i32, ParseIntError>` cộng 2 số dạng chuỗi, dùng `?`.
- **Lời giải:** `Ok(a.parse::<i32>()? + b.parse::<i32>()?)`. Chạy thử: `("2", "40")` → `Ok(42)`, `("2", "x")` → `Err(ParseIntError { kind: InvalidDigit })`.

### ❓ Quiz
**Câu 1.** `let x = f()?;` khi `f()` trả `Err(e)`?
A. Panic  B. Hàm hiện tại return `Err(e)` ngay

**Câu 2.** Dùng `?` trong `fn main()` (không có kiểu trả về)?
A. OK  B. Lỗi `E0277`

**Câu 3.** `main` trả `Err(E::A)` thì in gì, exit code bao nhiêu?
A. Không in gì, 0  B. `Error: A` (Debug) ra stderr, exit code 1

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Return sớm |
| 2 | **B** | Phải trả `Result` / `Option` |
| 3 | **B** | Đã chạy thử |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `?` | `Ok(v)` → `v` · `Err(e)` → `return Err(From::from(e))` |
| Điều kiện | Hàm phải trả `Result` (hoặc `Option` nếu `?` trên Option) |
| `main` | `fn main() -> Result<(), E>`, E cần `Debug` · lỗi → `Error: ..` + exit code 1 |
| So với C | Như macro `CHECK()` nhưng có kiểm tra kiểu |

---

## Bài 92: Converting Option<T> to Result<T, E> type

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng `ok_or` / `ok_or_else` để đổi `Option` thành `Result`
- Hiểu khác biệt **eager** và **lazy**
- Đổi chiều ngược lại: `Result::ok()` / `.err()`

### 1. `ok_or(err)`
```
Option<T>                    Result<T, E>
Some(v)   ── ok_or(err) ──►  Ok(v)
None      ── ok_or(err) ──►  Err(err)     ← None không có dữ liệu → BẠN đưa giá trị lỗi vào
```
`ok_or` **lấy quyền sở hữu** Option (`self`).

**Ví dụ bài giảng:** `add_strings` trả `Option<String>`, còn `main` trả `Result<(), String>`:
```rust
let result = add_strings(&s1, &s2)?;
// ⛔ error[E0277]: the `?` operator can only be used on `Result`s, not `Option`s,
//                 in a function that returns `Result`

let result = add_strings(&s1, &s2).ok_or("Strings cannot be empty".to_string())?;   // ✅
```
Chạy thử với `s1` rỗng:
```
Error: "Strings cannot be empty"      ← Debug của String có dấu ngoặc kép
(exit code = 1)
```

### 2. Eager `ok_or` vs lazy `ok_or_else`
Đã chạy thử với hàm `make_error()` có in ra khi được gọi:
| Code | Giá trị | `make_error()` có chạy? |
|---|---|---|
| `Some(..).ok_or(make_error())` | Some | ✅ **Có**: đối số được tính **trước** khi gọi hàm |
| `Some(..).ok_or_else(make_error)` | Some | ❌ Không |
| `None.ok_or_else(make_error)` | None | ✅ Có (chỉ khi cần) |

Giống `or_insert` và `or_insert_with` của HashMap (Bài 86). Tạo lỗi tốn công (cấp phát `String`, `format!`) thì dùng **`_else`**.

### 3. Chiều ngược lại và bảng chuyển đổi
| Từ | Sang | Method | Ghi chú |
|---|---|---|---|
| `Option<T>` | `Result<T, E>` | `.ok_or(e)` / `.ok_or_else(|| e)` | |
| `Result<T, E>` | `Option<T>` | `.ok()` | **Bỏ** lỗi |
| `Result<T, E>` | `Option<E>` | `.err()` | Lấy lỗi, bỏ giá trị |
| `Option<Result<T,E>>` | `Result<Option<T>,E>` | `.transpose()` | (biết để đó) |

### 4. 💡 Embedded: parser frame
```rust
fn checksum_byte(frame: &[u8], i: usize) -> Result<u8, FrameError> {
    let first = frame.first().ok_or(FrameError::Empty)?;
    let b = frame.get(i).ok_or(FrameError::OutOfRange(i))?;
    Ok(first ^ b)
}
```
`get(i)` trả `Option` (không panic như `frame[i]`). `ok_or` gắn **lý do lỗi cụ thể**, rồi `?` đẩy lên trên. Tương tự với `fifo.pop().ok_or(Error::Empty)?`.

### 5. 💻 Code đầy đủ
📄 [projects/s15_92_option_to_result/src/main.rs](../projects/s15_92_option_to_result/src/main.rs)

```rust
//! Section 15 - Bài 92: Converting Option<T> to Result<T, E> type
//!
//! Chạy (lỗi như bài giảng): cargo run -q -p s15_92_option_to_result
//! Chạy (thành công):        cargo run -q -p s15_92_option_to_result -- ok
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// Dữ liệu trong biến thể lỗi (vd Nack(u8)) chỉ được đọc qua {:?} → rustc báo
// "field `0` is never read" (bỏ qua derive(Debug)). Tắt cho file demo này.
#![allow(dead_code)]

fn add_strings(s1: &str, s2: &str) -> Option<String> {
    if s1.is_empty() || s2.is_empty() {
        return None;
    }
    Some(format!("{s1}{s2}"))
}

fn make_error() -> String {
    println!("      (make_error() được gọi)");
    "Strings cannot be empty".to_string()
}

// ── Embedded: parser frame dùng ok_or ────────────────────────────────
#[derive(Debug)]
enum FrameError {
    Empty,
    OutOfRange(usize),
}

fn checksum_byte(frame: &[u8], i: usize) -> Result<u8, FrameError> {
    let first = frame.first().ok_or(FrameError::Empty)?; // Option<&u8> → Result
    let b = frame.get(i).ok_or(FrameError::OutOfRange(i))?;
    Ok(first ^ b)
}

fn main() -> Result<(), String> {
    // ── 1. ok_or: Some(v) → Ok(v), None → Err(lỗi bạn đưa vào) ───────
    println!("[1] Some(5).ok_or(\"x\") = {:?}", Some(5).ok_or("x"));
    println!("[1] None.ok_or(\"x\")    = {:?}", None::<i32>.ok_or("x"));

    // ── 2. ok_or (eager) vs ok_or_else (lazy) ───────────────────────
    println!("[2] Some + ok_or(make_error()):");
    let _ = Some("hi".to_string()).ok_or(make_error()); // make_error chạy DÙ là Some
    println!("[2] Some + ok_or_else(make_error):");
    let _ = Some("hi".to_string()).ok_or_else(make_error); // KHÔNG chạy vì là Some
    println!("[2] None + ok_or_else(make_error):");
    let _ = None::<String>.ok_or_else(make_error); // chạy vì là None

    // ── 3. Chiều ngược lại: Result → Option ──────────────────────────
    let good: Result<u8, String> = Ok(7);
    let bad: Result<u8, String> = Err("boom".into());
    println!(
        "[3] Ok(7).ok() = {:?}, Err.ok() = {:?}",
        good.clone().ok(),
        bad.clone().ok()
    );
    println!(
        "[3] Ok(7).err() = {:?}, Err.err() = {:?}",
        good.err(),
        bad.err()
    );

    // ── 4. Embedded: get(i).ok_or(...)? ──────────────────────────────
    let frame = [0xAA, 0x01, 0x02];
    println!(
        "[4] checksum_byte(frame, 2) = {:?}",
        checksum_byte(&frame, 2)
    );
    println!(
        "[4] checksum_byte(frame, 9) = {:?}",
        checksum_byte(&frame, 9)
    );
    println!("[4] checksum_byte([], 0)    = {:?}", checksum_byte(&[], 0));

    // ── 5. Bài giảng: ? trên Option trong main trả Result ────────────
    let ok_mode = std::env::args().nth(1).as_deref() == Some("ok");
    let s1 = if ok_mode {
        String::from("Good ")
    } else {
        String::new()
    };
    let s2 = String::from("Morning");
    // let result = add_strings(&s1, &s2)?;
    //     ⛔ error[E0277]: the `?` operator can only be used on `Result`s, not `Option`s,
    //                     in a function that returns `Result`
    let result = add_strings(&s1, &s2).ok_or("Strings cannot be empty".to_string())?;
    println!("[5] {result}");
    Ok(())
}
```

**Output** `cargo run -q -p s15_92_option_to_result` (như bài giảng: `s1` rỗng):
```
[1] Some(5).ok_or("x") = Ok(5)
[1] None.ok_or("x")    = Err("x")
[2] Some + ok_or(make_error()):
      (make_error() được gọi)
[2] Some + ok_or_else(make_error):
[2] None + ok_or_else(make_error):
      (make_error() được gọi)
[3] Ok(7).ok() = Some(7), Err.ok() = None
[3] Ok(7).err() = None, Err.err() = Some("boom")
[4] checksum_byte(frame, 2) = Ok(168)
[4] checksum_byte(frame, 9) = Err(OutOfRange(9))
[4] checksum_byte([], 0)    = Err(Empty)
Error: "Strings cannot be empty"
(exit code = 1)
```
**Output** `cargo run -q -p s15_92_option_to_result -- ok` (2 dòng cuối):
```
[5] Good Morning
(exit code = 0)
```

### 🏋️ Bài tập
**Bài 1:** `fn find_user(id: u32) -> Option<&'static str>` (id 1 → `"admin"`). Viết `fn user_name(id) -> Result<&'static str, String>` dùng `ok_or` và `?`, lỗi là `"user {id} not found"`.
- **Lời giải:** `let n = find_user(id).ok_or(format!("user {id} not found"))?; Ok(n)`. Chạy thử: `user_name(1)` → `Ok("admin")`, `user_name(7)` → `Err("user 7 not found")`. (Chỗ này nên dùng `ok_or_else(|| format!(..))` để không `format!` khi tìm thấy.)

### ❓ Quiz
**Câu 1.** `None::<i32>.ok_or("x")` = ?
A. `None`  B. `Err("x")`

**Câu 2.** `Some(1).ok_or(expensive())`: `expensive()` có chạy không?
A. Có  B. Không

**Câu 3.** Đổi `Result<T, E>` thành `Option<T>`?
A. `.ok()`  B. `.ok_or()`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | |
| 2 | **A** | Eager: đối số tính trước. Dùng `ok_or_else` |
| 3 | **A** | |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `ok_or(e)` | `Some(v)` → `Ok(v)`, `None` → `Err(e)` · thường đi kèm `?` |
| `ok_or_else(f)` | Lazy, chỉ tạo lỗi khi `None` |
| Ngược lại | `.ok()` · `.err()` |

---

## Bài 93: unwrap() and expect() methods

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng `unwrap()` / `expect()` trên `Option` và `Result`, và biết chúng panic thế nào
- Viết thông báo `expect` đúng cách
- Biết khi nào **được** và **không nên** dùng

### 1. Hai method
| | Some/Ok | None/Err |
|---|---|---|
| `unwrap()` | Trả giá trị bên trong | **panic** với thông báo chuẩn |
| `expect("msg")` | Trả giá trị bên trong | **panic** với **thông báo của bạn** |

### 2. Output panic thật (exit code 101)
| Case | Thông báo panic |
|---|---|
| `Option::unwrap()` trên `None` | `called 'Option::unwrap()' on a 'None' value` |
| `Option::expect("Strings cannot be empty")` | `Strings cannot be empty` |
| `Result::unwrap()` trên `Err` | `called 'Result::unwrap()' on an 'Err' value: "Strings cannot be empty"` |
| `Result::expect("add_strings should ...")` | `add_strings should get two non-empty strings: "Strings cannot be empty"` |

Với `Result`, thông báo panic **kèm thêm Debug của lỗi** sau dấu `:`. Còn `Option` không có thông tin lỗi để kèm.

### 3. Khi nào dùng?
Chỉ khi **chắc chắn** là `Some`/`Ok`. Ngoài ra nên dùng `match`, `if let`, hoặc `?`.
| Chấp nhận được | Không nên |
|---|---|
| Test, prototype, ví dụ | Dữ liệu từ người dùng, file, mạng, cảm biến |
| Điều kiện **đã chứng minh**: vừa kiểm tra `is_some()` (Bài 73), parse một hằng số trong code | Thư viện (để người gọi tự quyết định) |
| Khởi tạo lúc boot với `expect` rõ ràng | Vòng lặp chính của firmware |

**Viết thông báo `expect`:** mô tả **điều bạn kỳ vọng**, kiểu "should ..." (`expect("config file should exist")`), hoặc **vì sao không thể lỗi** (`expect("both strings are non-empty literals")`). Đừng chỉ viết "error".

> 🔧 Clippy:
> - `unnecessary_unwrap`: "called `unwrap` on `v` after checking its variant with `is_some`", khuyên dùng `if let Some(x) = v` (code mẫu cố ý `#[allow]`).
> - Có lint **tùy chọn** `clippy::unwrap_used` / `clippy::expect_used` (nhóm restriction, mặc định tắt) để **cấm hẳn** unwrap trong code production.

**Các lựa chọn KHÔNG panic** (chi tiết ở Bài 94): `unwrap_or(v)`, `unwrap_or_else(|e| ..)`, `unwrap_or_default()`.

> 💡 **Embedded:** panic trên MCU = vào `panic_handler`, thường là **reset**. Một `unwrap()` trên kết quả I2C đọc trong vòng lặp chính có thể khiến thiết bị reset liên tục khi cảm biến lỏng dây. Lúc khởi tạo thì `expect("IMU must respond at boot")` có thể chấp nhận được vì báo lỗi rõ ràng.

### 4. 💻 Code đầy đủ
📄 [projects/s15_93_unwrap_expect/src/main.rs](../projects/s15_93_unwrap_expect/src/main.rs)

```rust
//! Section 15 - Bài 93: unwrap() and expect() methods
//!
//! Chạy (không panic):     cargo run -q -p s15_93_unwrap_expect
//! Chạy từng case panic:   cargo run -q -p s15_93_unwrap_expect -- <case>
//!   case: opt-unwrap | opt-expect | res-unwrap | res-expect

fn add_strings_opt(s1: &str, s2: &str) -> Option<String> {
    if s1.is_empty() || s2.is_empty() {
        return None;
    }
    Some(format!("{s1}{s2}"))
}

fn add_strings_res(s1: &str, s2: &str) -> Result<String, String> {
    if s1.is_empty() || s2.is_empty() {
        return Err("Strings cannot be empty".to_string());
    }
    Ok(format!("{s1}{s2}"))
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        // ── Các case PANIC (exit code 101) ───────────────────────────
        Some("opt-unwrap") => {
            add_strings_opt("", "b").unwrap();
        }
        Some("opt-expect") => {
            add_strings_opt("", "b").expect("Strings cannot be empty");
        }
        Some("res-unwrap") => {
            add_strings_res("", "b").unwrap();
        }
        Some("res-expect") => {
            add_strings_res("", "b").expect("add_strings should get two non-empty strings");
        }
        _ => demo(),
    }
}

// clippy::unnecessary_unwrap: đã kiểm tra is_some() rồi unwrap() → clippy khuyên `if let Some(x)`.
// Giữ để minh họa "unwrap an toàn sau khi kiểm tra".
#[allow(clippy::unnecessary_unwrap)]
fn demo() {
    // ── 1. unwrap / expect khi CHẮC CHẮN là Some/Ok ──────────────────
    let res = add_strings_opt("a", "b").unwrap();
    println!("[1] Option unwrap  = {res}");
    let res = add_strings_res("a", "b").expect("both strings are non-empty literals");
    println!("[1] Result expect  = {res}");

    // ── 2. Thay thế KHÔNG panic (chi tiết ở Bài 94) ───────────────────
    println!(
        "[2] unwrap_or         = {}",
        add_strings_opt("", "b").unwrap_or("<default>".to_string())
    );
    println!(
        "[2] unwrap_or_default = {:?}",
        add_strings_opt("", "b").unwrap_or_default()
    );
    println!(
        "[2] unwrap_or_else    = {}",
        add_strings_res("", "b").unwrap_or_else(|e| format!("<lỗi: {e}>"))
    );

    // ── 3. unwrap "an toàn" sau khi đã kiểm tra ───────────────────────
    let v = add_strings_opt("x", "y");
    if v.is_some() {
        println!("[3] đã kiểm tra is_some() → unwrap an toàn: {}", v.unwrap());
    }
}
```

**Output** `cargo run -q -p s15_93_unwrap_expect`:
```
[1] Option unwrap  = ab
[1] Result expect  = ab
[2] unwrap_or         = <default>
[2] unwrap_or_default = ""
[2] unwrap_or_else    = <lỗi: Strings cannot be empty>
[3] đã kiểm tra is_some() → unwrap an toàn: xy
```
**Output 4 case panic:**
```
$ cargo run -q -p s15_93_unwrap_expect -- opt-unwrap
thread 'main' (18372) panicked at projects\s15_93_unwrap_expect\src\main.rs:25:38:
called `Option::unwrap()` on a `None` value
(exit code = 101)
$ cargo run -q -p s15_93_unwrap_expect -- opt-expect
thread 'main' (26136) panicked at projects\s15_93_unwrap_expect\src\main.rs:28:38:
Strings cannot be empty
(exit code = 101)
$ cargo run -q -p s15_93_unwrap_expect -- res-unwrap
thread 'main' (22552) panicked at projects\s15_93_unwrap_expect\src\main.rs:31:38:
called `Result::unwrap()` on an `Err` value: "Strings cannot be empty"
(exit code = 101)
$ cargo run -q -p s15_93_unwrap_expect -- res-expect
thread 'main' (7880) panicked at projects\s15_93_unwrap_expect\src\main.rs:34:38:
add_strings should get two non-empty strings: "Strings cannot be empty"
(exit code = 101)
```

### ❓ Quiz
**Câu 1.** `Err("x").expect("msg")` (kiểu `Result<i32, &str>`) panic với thông báo gì?
A. `msg`  B. `msg: "x"`

**Câu 2.** Đọc nhiệt độ từ cảm biến trong vòng lặp chính: nên `unwrap()` không?
A. Có  B. Không: xử lý lỗi (bỏ mẫu đó, dùng giá trị cũ, báo lỗi)

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Result kèm Debug của lỗi |
| 2 | **B** | Panic trên MCU = reset |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `unwrap()` | Lấy giá trị, sai thì panic với thông báo chuẩn |
| `expect(msg)` | Như unwrap nhưng thông báo của bạn (Result kèm `: Debug(lỗi)`) |
| Dùng khi | Chắc chắn đúng: test, hằng số, đã kiểm tra |
| Thay thế | `match` · `?` · `unwrap_or*` |

---

## Bài 94: unwrap_err() và họ unwrap_or

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng `unwrap_err()` / `expect_err()` (chỉ có trên `Result`)
- Dùng `unwrap_or`, `unwrap_or_else`, `unwrap_or_default`, và nắm quy tắc **cùng kiểu T**
- Có bảng tổng hợp mọi method họ unwrap

### 1. `unwrap_err()`: ngược với `unwrap()`
| | Ok | Err |
|---|---|---|
| `unwrap()` | trả giá trị | panic |
| `unwrap_err()` | **panic** | **trả lỗi** |

```rust
let error = add_strings("", "b").unwrap_err();   // "Strings cannot be empty"
add_strings("a", "b").unwrap_err();
// panic: called `Result::unwrap_err()` on an `Ok` value: "ab"
```
- **Chỉ có trên `Result`**: `None::<u8>.unwrap_err()` → ⛔ `error[E0599]: no method named 'unwrap_err' found for enum 'Option<T>'`.
- Dùng nhiều nhất **trong test**, để kiểm tra **đúng lỗi**:
  ```rust
  assert_eq!("Strings cannot be empty", add_strings("", "x").unwrap_err());
  ```

| Cách test đường lỗi | Kiểm tra được |
|---|---|
| `assert_eq!(expected, f().unwrap_err())` | **Giá trị lỗi cụ thể** |
| `assert!(f().is_err())` / `matches!(f(), Err(_))` | Chỉ biết là có lỗi (clippy khuyên `is_err()` thay `matches!`) |
| `#[should_panic(expected = "...")]` | Hàm **panic** (không phải trả `Err`) |
| `f().expect_err("msg")` | Như `unwrap_err` nhưng thông báo riêng khi lại là `Ok` |

### 2. `unwrap_or(default)`
```rust
let s = add_strings("", "b").unwrap_or("Something went wrong".to_string());
```
Giá trị dự phòng phải **cùng kiểu `T`** (kiểu bên trong `Ok`/`Some`):
```rust
add_strings("a", "b").unwrap_or(10);
// ⛔ error[E0308]: mismatched types    (T là String, không phải số)
```
**Kiểu lỗi `E` không liên quan.** Giảng viên đổi `Err` thành `i32` (`Err(10)`) thì `unwrap_or(String)` vẫn chạy (code mẫu `add_strings_code`).

### 3. Eager vs lazy, và `unwrap_or_default`
Đã chạy thử:
- `Ok(..).unwrap_or(expensive_default())`: `expensive_default()` **vẫn chạy** (eager).
- `Ok(..).unwrap_or_else(|_| expensive_default())`: **không chạy**.
- `unwrap_or_else(|e| ...)` còn **nhận được giá trị lỗi**: tiện để **log rồi dùng mặc định**.
- `unwrap_or_default()`: dùng `Default` của `T` (`""` với String, `0` với số).

### 4. ⭐ Bảng tổng hợp họ unwrap
| Method | Option | Result | Panic? | Ghi chú |
|---|---|---|---|---|
| `unwrap()` | ✅ | ✅ | None/Err | |
| `expect(msg)` | ✅ | ✅ | None/Err | thông báo riêng |
| `unwrap_err()` | ❌ | ✅ | **Ok** | lấy lỗi |
| `expect_err(msg)` | ❌ | ✅ | **Ok** | |
| `unwrap_or(v)` | ✅ | ✅ | Không | **eager** |
| `unwrap_or_else(f)` | ✅ `|| ..` | ✅ `|e| ..` | Không | **lazy**, Result nhận được lỗi |
| `unwrap_or_default()` | ✅ | ✅ | Không | cần `T: Default` |

> 💡 **Embedded:** đọc hiệu chuẩn từ EEPROM, lỗi CRC thì dùng mặc định an toàn: `read_calib().unwrap_or(DEFAULT_CALIB)`. Chạy thử: EEPROM lỗi → `offset=0, gain=1000`. Thiết bị vẫn chạy được thay vì panic.

### 5. 💻 Code đầy đủ
📄 [projects/s15_94_unwrap_err_or/src/main.rs](../projects/s15_94_unwrap_err_or/src/main.rs)

```rust
//! Section 15 - Bài 94: unwrap_err() (+ unwrap_or, unwrap_or_else, unwrap_or_default)
//!
//! Chạy:                        cargo run -q -p s15_94_unwrap_err_or
//! Case panic unwrap_err:       cargo run -q -p s15_94_unwrap_err_or -- panic
//! Test:                        cargo test -p s15_94_unwrap_err_or
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn add_strings(s1: &str, s2: &str) -> Result<String, String> {
    if s1.is_empty() || s2.is_empty() {
        return Err("Strings cannot be empty".to_string());
    }
    Ok(format!("{s1}{s2}"))
}

/// Biến thể bài giảng: kiểu lỗi đổi thành i32 — unwrap_or KHÔNG quan tâm kiểu lỗi
fn add_strings_code(s1: &str, s2: &str) -> Result<String, i32> {
    if s1.is_empty() || s2.is_empty() {
        return Err(10);
    }
    Ok(format!("{s1}{s2}"))
}

// ── Embedded: đọc hiệu chuẩn từ EEPROM, lỗi thì dùng mặc định ────────
#[derive(Debug, Clone, Copy)]
struct Calib {
    offset: i16,
    gain: u16,
}

const DEFAULT_CALIB: Calib = Calib {
    offset: 0,
    gain: 1000,
};

fn read_calib(eeprom_ok: bool) -> Result<Calib, &'static str> {
    if eeprom_ok {
        Ok(Calib {
            offset: -12,
            gain: 1023,
        })
    } else {
        Err("EEPROM CRC mismatch")
    }
}

fn expensive_default() -> String {
    println!("      (expensive_default() được gọi)");
    "fallback".to_string()
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("panic") {
        let _ = add_strings("a", "b").unwrap_err(); // Ok → PANIC
    }

    // ── 1. unwrap_err: lấy giá trị Err ───────────────────────────────
    let error = add_strings("", "b").unwrap_err();
    println!("[1] unwrap_err() = {error}");
    // let o: Option<u8> = None; o.unwrap_err();
    //     ⛔ error[E0599]: no method named `unwrap_err` found for enum `Option<T>`

    // ── 2. unwrap_or: giá trị dự phòng CÙNG KIỂU T ───────────────────
    let s = add_strings("", "b").unwrap_or("Something went wrong".to_string());
    println!("[2] unwrap_or = {s}");
    // add_strings("a", "b").unwrap_or(10);
    //     ⛔ error[E0308]: mismatched types (fallback phải là String, không phải số)
    let s = add_strings_code("", "b").unwrap_or("Err là i32 cũng được".to_string());
    println!("[2] unwrap_or (Err: i32) = {s}");

    // ── 3. eager vs lazy ─────────────────────────────────────────────
    println!("[3] Ok + unwrap_or(expensive_default()):");
    let _ = add_strings("a", "b").unwrap_or(expensive_default()); // vẫn gọi!
    println!("[3] Ok + unwrap_or_else(|_| expensive_default()):");
    let _ = add_strings("a", "b").unwrap_or_else(|_| expensive_default()); // không gọi
    let logged = add_strings("", "b").unwrap_or_else(|e| {
        println!("      log lỗi: {e}"); // closure NHẬN giá trị lỗi
        String::new()
    });
    println!("[3] unwrap_or_else dùng lỗi → {logged:?}");
    println!(
        "[3] unwrap_or_default = {:?}",
        add_strings("", "b").unwrap_or_default()
    );

    // ── 4. Embedded: fallback hiệu chuẩn mặc định ────────────────────
    for ok in [true, false] {
        let c = read_calib(ok).unwrap_or(DEFAULT_CALIB);
        println!("[4] EEPROM ok={ok} → offset={}, gain={}", c.offset, c.gain);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unwrap_err_checks_exact_error() {
        assert_eq!("Strings cannot be empty", add_strings("", "x").unwrap_err());
    }

    #[test]
    #[allow(clippy::redundant_pattern_matching)] // clippy khuyên .is_err(); giữ để minh họa matches!
    fn matches_macro_checks_variant_only() {
        assert!(matches!(add_strings("", "x"), Err(_)));
    }

    #[test]
    #[should_panic(expected = "called `Result::unwrap_err()` on an `Ok` value")]
    fn unwrap_err_on_ok_panics() {
        add_strings("a", "b").unwrap_err();
    }

    #[test]
    fn expect_err_with_message() {
        let e = add_strings("", "").expect_err("empty input must fail");
        assert!(e.contains("empty"));
    }
}
```

**Output** `cargo run -q -p s15_94_unwrap_err_or`:
```
[1] unwrap_err() = Strings cannot be empty
[2] unwrap_or = Something went wrong
[2] unwrap_or (Err: i32) = Err là i32 cũng được
[3] Ok + unwrap_or(expensive_default()):
      (expensive_default() được gọi)
[3] Ok + unwrap_or_else(|_| expensive_default()):
      log lỗi: Strings cannot be empty
[3] unwrap_or_else dùng lỗi → ""
[3] unwrap_or_default = ""
[4] EEPROM ok=true → offset=-12, gain=1023
[4] EEPROM ok=false → offset=0, gain=1000
```
**Output** `-- panic`:
```
thread 'main' (17840) panicked at projects\s15_94_unwrap_err_or\src\main.rs:54:39:
called `Result::unwrap_err()` on an `Ok` value: "ab"
```
**Output** `cargo test -p s15_94_unwrap_err_or`:
```
running 4 tests
test tests::expect_err_with_message ... ok
test tests::matches_macro_checks_variant_only ... ok
test tests::unwrap_err_checks_exact_error ... ok
test tests::unwrap_err_on_ok_panics - should panic ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### 🏋️ Bài tập
**Bài 1:** `let v = [1, 2, 3];`. Lấy phần tử thứ 10, không có thì trả 0, **không panic**.
- **Lời giải:** `v.get(10).copied().unwrap_or(0)` → `0`. (`get` trả `Option<&i32>`, `copied()` đổi thành `Option<i32>`.)

### ❓ Quiz
**Câu 1.** `Ok::<i32, String>(5).unwrap_err()`?
A. `""`  B. Panic

**Câu 2.** `r.unwrap_or(10)` với `r: Result<String, i32>`?
A. OK vì `E` là i32  B. Lỗi `E0308`: fallback phải là `String`

**Câu 3.** Muốn log lỗi rồi dùng mặc định?
A. `unwrap_or`  B. `unwrap_or_else(|e| { log(e); default })`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `unwrap_err` panic khi là Ok |
| 2 | **B** | Chỉ `T` quan trọng |
| 3 | **B** | Closure nhận được lỗi |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `unwrap_err` | Chỉ Result · lấy lỗi · Ok thì panic · dùng trong test |
| `unwrap_or(v)` | `v` cùng kiểu `T` · eager |
| `unwrap_or_else` | Lazy · Result nhận được lỗi |
| `unwrap_or_default` | `T::default()` |

---

## Bài 95: Std. Library error types

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết các kiểu lỗi chuẩn hay gặp và chúng nằm ở module nào
- Đọc lỗi bằng `{e}` (Display) / `{e:?}` (Debug) / `e.kind()`
- Phân biệt chuyển đổi **có thể lỗi** (`TryFrom`, `parse`) với `as` (không bao giờ lỗi)

### 1. Bản đồ các kiểu lỗi chuẩn (đã chạy thử từng dòng)
| Thao tác | Kiểu lỗi | Module | Ví dụ thật |
|---|---|---|---|
| Chuỗi → số nguyên | `ParseIntError` | `std::num` | `"abc".parse::<u8>()` → kind `InvalidDigit` · `"300"` → `PosOverflow` · `""` → `Empty` · `"-1"` (u8) → `InvalidDigit` |
| Chuỗi → số thực | `ParseFloatError` | `std::num` | `"3.x".parse::<f64>()` → `ParseFloatError { kind: Invalid }`, "invalid float literal" |
| Số → số (thu hẹp) | `TryFromIntError` | `std::num` | `u8::try_from(300)` → `TryFromIntError(PosOverflow)` |
| Chuỗi → địa chỉ IP | `AddrParseError` | `std::net` | `"192.168.1.300".parse::<Ipv4Addr>()` → "invalid IPv4 address syntax" |
| Mở / đọc / ghi file | `io::Error` + `io::ErrorKind` | `std::io` | `File::open("no_such_file.txt")` → kind `NotFound` |
| Định dạng | `fmt::Error` | `std::fmt` | (trả từ `write!` trong `impl Display`) |

Lỗi I/O trên **Windows** (đã chạy thử):
```
kind    = NotFound
Display = "The system cannot find the file specified. (os error 2)"
Debug   = Os { code: 2, kind: NotFound, message: "The system cannot find the file specified." }
```
(Trên Linux thì câu Display là "No such file or directory (os error 2)". **`kind()` là phần không đổi** giữa các hệ điều hành.)

### 2. `as` không báo lỗi, `TryFrom` thì có
```rust
300_i32 as u8      // 44: cắt bit, im lặng (Bài 14)
1e10_f64 as i32    // 2147483647: kẹp
u8::try_from(300)  // Err(TryFromIntError(PosOverflow))
u8::try_from(200)  // Ok(200)
```
Muốn **biết** khi giá trị không vừa kiểu thì dùng `try_from`, không dùng `as`.

### 3. Không phải lúc nào cũng có kiểu lỗi
`char::from_u32(0xD800)` trả **`Option`** (`None`), không có lý do lỗi kèm theo. Thư viện chuẩn chọn `Option` khi chỉ có **một** nguyên nhân thất bại hiển nhiên.

### 4. Mọi kiểu lỗi chuẩn đều có chung "giao diện"
Tất cả implement **`std::error::Error` + `Display` + `Debug`**, nên gom chung được vào `Box<dyn Error>` (code mẫu mục 6, chi tiết ở Bài 102).

> 💡 **Embedded:** `#![no_std]` **không có** `std::io`, `std::net`, `std::fs`. Nhưng `core` vẫn có `ParseIntError`, `TryFromIntError`, `fmt::Error`, nên parse số và `try_from` vẫn dùng như cũ. Lỗi bus (I2C/SPI) thì `embedded-hal` định nghĩa riêng trait `Error` với `ErrorKind` (NoAcknowledge, ArbitrationLoss...), cùng ý tưởng với `io::ErrorKind`.

### 5. 💻 Code đầy đủ
📄 [projects/s15_95_std_error_types/src/main.rs](../projects/s15_95_std_error_types/src/main.rs) · chạy: `cargo run -q -p s15_95_std_error_types`

```rust
//! Section 15 - Bài 95: Std. Library error types
//! Chạy: cargo run -q -p s15_95_std_error_types

use std::fs::File;
use std::net::Ipv4Addr;

fn main() {
    // ── 1. Lỗi chuyển đổi chuỗi → số: ParseIntError / ParseFloatError ─
    for s in ["abc", "300", "", "-1"] {
        match s.parse::<u8>() {
            Ok(v) => println!("[1] {s:?}.parse::<u8>() = Ok({v})"),
            Err(e) => println!(
                "[1] {s:?}.parse::<u8>() → kind = {:?}, Display = \"{e}\"",
                e.kind()
            ),
        }
    }
    if let Err(e) = "3.x".parse::<f64>() {
        println!("[1] \"3.x\".parse::<f64>() → Debug = {e:?}, Display = \"{e}\"");
    }

    // ── 2. Lỗi chuyển kiểu số: TryFromIntError ────────────────────────
    match u8::try_from(300_i32) {
        Ok(v) => println!("[2] {v}"),
        Err(e) => println!("[2] u8::try_from(300) → {e:?} / \"{e}\""),
    }
    println!("[2] u8::try_from(200) = {:?}", u8::try_from(200_i32));
    println!(
        "[2] so với `as`: 300 as u8 = {} (cắt bit, KHÔNG báo lỗi), 1e10 as i32 = {} (kẹp)",
        300_i32 as u8, 1e10_f64 as i32
    );

    // ── 3. Lỗi mạng: AddrParseError ───────────────────────────────────
    for ip in ["192.168.1.30", "192.168.1.300"] {
        match ip.parse::<Ipv4Addr>() {
            Ok(a) => println!("[3] {ip} → Ok({a}), is_private = {}", a.is_private()),
            Err(e) => println!("[3] {ip} → {e:?} / \"{e}\""),
        }
    }

    // ── 4. Lỗi I/O: io::Error + io::ErrorKind ─────────────────────────
    match File::open("no_such_file.txt") {
        Ok(_) => println!("[4] mở được file?!"),
        Err(e) => {
            println!("[4] File::open → kind = {:?}", e.kind());
            println!("[4]   Display = \"{e}\"");
            println!("[4]   Debug   = {e:?}");
        }
    }

    // ── 5. Không phải lúc nào cũng là "Error": có hàm trả Option ─────
    println!(
        "[5] char::from_u32(0xD800) = {:?} (Option, không có lý do lỗi)",
        char::from_u32(0xD800)
    );

    // ── 6. Mọi kiểu lỗi chuẩn đều implement std::error::Error ─────────
    let errors: Vec<Box<dyn std::error::Error>> = vec![
        Box::new("x".parse::<i32>().unwrap_err()),
        Box::new(u8::try_from(-1_i8).unwrap_err()),
        Box::new("1.2.3".parse::<Ipv4Addr>().unwrap_err()),
    ];
    for e in &errors {
        println!("[6] dyn Error: {e}");
    }
}
```

**Output:**
```
[1] "abc".parse::<u8>() → kind = InvalidDigit, Display = "invalid digit found in string"
[1] "300".parse::<u8>() → kind = PosOverflow, Display = "number too large to fit in target type"
[1] "".parse::<u8>() → kind = Empty, Display = "cannot parse integer from empty string"
[1] "-1".parse::<u8>() → kind = InvalidDigit, Display = "invalid digit found in string"
[1] "3.x".parse::<f64>() → Debug = ParseFloatError { kind: Invalid }, Display = "invalid float literal"
[2] u8::try_from(300) → TryFromIntError(PosOverflow) / "number too large to fit in target type"
[2] u8::try_from(200) = Ok(200)
[2] so với `as`: 300 as u8 = 44 (cắt bit, KHÔNG báo lỗi), 1e10 as i32 = 2147483647 (kẹp)
[3] 192.168.1.30 → Ok(192.168.1.30), is_private = true
[3] 192.168.1.300 → AddrParseError(Ipv4) / "invalid IPv4 address syntax"
[4] File::open → kind = NotFound
[4]   Display = "The system cannot find the file specified. (os error 2)"
[4]   Debug   = Os { code: 2, kind: NotFound, message: "The system cannot find the file specified." }
[5] char::from_u32(0xD800) = None (Option, không có lý do lỗi)
[6] dyn Error: invalid digit found in string
[6] dyn Error: number too small to fit in target type
[6] dyn Error: invalid IPv4 address syntax
```

### 🏋️ Bài tập
**Bài 1:** `"256".parse::<u8>()` cho `kind()` gì? Còn `u16::try_from(70_000_u32)`?
- **Lời giải (đã chạy):** `PosOverflow` và `Err(TryFromIntError(PosOverflow))`.

### ❓ Quiz
**Câu 1.** `"-1".parse::<u8>()` cho kind gì?
A. `NegOverflow`  B. `InvalidDigit`

**Câu 2.** Thông tin nào của `io::Error` giống nhau trên mọi hệ điều hành?
A. Câu Display  B. `e.kind()`

**Câu 3.** Muốn biết `300` không vừa `u8`?
A. `300 as u8`  B. `u8::try_from(300)`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `u8` không nhận dấu `-` (đã chạy thử) |
| 2 | **B** | Câu chữ phụ thuộc hệ điều hành |
| 3 | **B** | `as` cắt bit im lặng |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Parse số | `ParseIntError` / `ParseFloatError` (`std::num`) · `.kind()` |
| Thu hẹp số | `TryFrom` → `TryFromIntError` · `as` không bao giờ lỗi |
| I/O | `io::Error` + `ErrorKind` · dựa vào `kind()`, không dựa vào câu chữ |
| Mạng | `AddrParseError` |
| Chung | Đều implement `Error + Display + Debug` |

---

## Bài 96: Handling std::io::Error

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Viết hàm trả `io::Result<()>` và dùng `?` với `fs::rename`
- Hiểu **type alias** `io::Result<T>`
- Đọc `kind()`, `Display`, `Debug`, `raw_os_error()` của `io::Error`, và phục hồi theo `ErrorKind`
- Tự tạo `io::Error`

### 1. `fs::rename` và `io::Result`
Trong module `std::fs`, các **hàm cấp module** (không phải method) như `fs::rename(from, to)` trả **`io::Result<()>`**.

`std::io` định nghĩa một **type alias**:
```rust
type Result<T> = std::result::Result<T, io::Error>;
```
→ `io::Result<()>` **đúng y hệt** `Result<(), io::Error>`, chỉ viết ngắn hơn.

### 2. Từng bước như bài giảng
**Bản dài:**
```rust
fn rename_file(from: &str, to: &str) -> Result<(), io::Error> {
    match fs::rename(from, to) {
        Ok(_) => Ok(()),
        Err(e) => Err(e),
    }
}
```
Thiếu `use std::fs;` (đã chạy thử trên rustc 1.100):
```
error[E0433]: cannot find module or crate `fs` in this scope
```
**Bản gọn:**
```rust
fn rename_file(from: &str, to: &str) -> io::Result<()> {
    fs::rename(from, to)?;
    Ok(())
}
```

**`main` của bài giảng:**
```rust
let res = rename_file("log.txt", "output.txt");
if res.is_err() {
    println!("Rename failed");
    let error = res.unwrap_err();
    println!("Error Kind: {:?}", error.kind());
    println!("Error details: {error}");
} else {
    println!("Rename successful");
}
```
Chạy thử trên Windows, khi file chưa tồn tại:
```
Rename failed
Error Kind: NotFound
Error details: The system cannot find the file specified. (os error 2)
```
(Linux in "No such file or directory (os error 2)".) Tạo `log.txt` rồi chạy lại thì in `Rename successful`. Code mẫu làm cả hai bước trong **thư mục temp** của hệ điều hành rồi xóa sạch, không để lại file trong repo.

> 🔧 Clippy `unnecessary_unwrap`: kiểm tra `is_err()` rồi `unwrap_err()` → nên viết `if let Err(error) = res { ... }`. Code mẫu giữ cách của bài giảng bằng `#[allow]`.

### 3. Các phần của `io::Error`
| Thông tin | Cách lấy | Ví dụ |
|---|---|---|
| Loại lỗi (portable) | `e.kind()` | `NotFound` |
| Thông báo cho người dùng | `{e}` | "The system cannot find the file specified. (os error 2)" |
| Debug | `{e:?}` | `Os { code: 2, kind: NotFound, message: "..." }` |
| Mã lỗi hệ điều hành | `e.raw_os_error()` | `Some(2)` |

### 4. Phục hồi theo `ErrorKind`
```rust
match fs::rename(from, to) {
    Ok(()) => Ok("đổi tên ngay"),
    Err(e) if e.kind() == ErrorKind::NotFound => {   // thiếu file nguồn → tạo rồi thử lại
        fs::write(from, b"")?;
        fs::rename(from, to)?;
        Ok("tạo file mới rồi đổi tên")
    }
    Err(e) => Err(e),                                // lỗi khác (PermissionDenied...) → đẩy lên
}
```

### 5. Tự tạo `io::Error`
```rust
io::Error::new(ErrorKind::InvalidData, "checksum mismatch")   // kind = InvalidData
io::Error::other("custom failure")                            // kind = Other (Rust 1.74+)
```
(Dùng lại ở Bài 99/100.)

### 6. 🆚 So với C
```c
if (rename("log.txt", "output.txt") != 0) {     // trả -1, nguyên nhân nằm trong errno
    if (errno == ENOENT) { ... }                 // ≈ ErrorKind::NotFound
    else if (errno == EACCES) { ... }            // ≈ ErrorKind::PermissionDenied
    perror("rename");                            // ≈ println!("{e}")
}
```
`ErrorKind` ≈ các nhóm `errno`, nhưng **portable** (Windows và Linux dùng mã OS khác nhau). Và lỗi đi **kèm theo** giá trị trả về, không qua biến toàn cục `errno`.

> 💡 **Embedded:** bare-metal **không có** `std::fs`. Trên ESP32 dùng `esp-idf` (có `std`), `fs` gắn với SPIFFS/FAT/LittleFS, và `io::Error` dùng **y hệt**. Trên `no_std` thì crate `embedded-io` cung cấp các trait `Read`/`Write` với kiểu lỗi tương tự.

### 7. 💻 Code đầy đủ
📄 [projects/s15_96_io_error/src/main.rs](../projects/s15_96_io_error/src/main.rs) · chạy: `cargo run -q -p s15_96_io_error`

```rust
//! Section 15 - Bài 96: Handling std::io::Error
//! Chạy: cargo run -q -p s15_96_io_error
//!
//! Demo tạo file tạm trong thư mục temp của hệ điều hành rồi dọn sạch — không để lại file trong repo.
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::fs; // thiếu dòng này: fs::rename → ⛔ error[E0433]: cannot find module or crate `fs` in this scope
use std::io;
use std::io::ErrorKind;
use std::path::Path;

/// Bản dài: match rồi trả lại
#[allow(clippy::question_mark, clippy::needless_question_mark)] // cố ý viết dài để so sánh
fn rename_file_verbose(from: &str, to: &str) -> Result<(), io::Error> {
    match fs::rename(from, to) {
        Ok(_) => Ok(()),
        Err(e) => Err(e),
    }
}

/// Bản gọn: ? + kiểu alias io::Result<()> (= Result<(), io::Error>)
fn rename_file(from: &str, to: &str) -> io::Result<()> {
    fs::rename(from, to)?;
    Ok(())
}

/// Phục hồi theo ErrorKind: thiếu file nguồn thì tạo file rỗng rồi thử lại
fn rename_or_create(from: &str, to: &str) -> io::Result<&'static str> {
    match fs::rename(from, to) {
        Ok(()) => Ok("đổi tên ngay"),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            fs::write(from, b"")?; // tạo file
            fs::rename(from, to)?;
            Ok("tạo file mới rồi đổi tên")
        }
        Err(e) => Err(e), // lỗi khác: đẩy lên trên
    }
}

// clippy::unnecessary_unwrap: bài giảng kiểm tra is_err() rồi unwrap_err() → clippy khuyên `if let Err(e)`.
#[allow(clippy::unnecessary_unwrap)]
fn main() -> io::Result<()> {
    let dir = std::env::temp_dir().join(format!("rust_s15_96_{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let p = |name: &str| dir.join(name).to_string_lossy().into_owned();
    let (log, output) = (p("log.txt"), p("output.txt"));

    // ── 1. Đổi tên khi file KHÔNG tồn tại (như bài giảng) ────────────
    let res = rename_file(&log, &output);
    if res.is_err() {
        println!("[1] Rename failed");
        let error = res.unwrap_err();
        println!("[1] Error Kind: {:?}", error.kind());
        println!("[1] Error details: {error}"); // Display — câu chữ phụ thuộc HĐH
        println!("[1] Debug: {error:?}");
        println!("[1] raw_os_error() = {:?}", error.raw_os_error());
    } else {
        println!("[1] Rename successful");
    }

    // ── 2. Tạo log.txt rồi đổi tên → thành công ───────────────────────
    fs::write(&log, "hello log")?;
    match rename_file_verbose(&log, &output) {
        Ok(()) => println!(
            "[2] Rename successful → output.txt tồn tại: {}",
            Path::new(&output).exists()
        ),
        Err(e) => println!("[2] Rename failed: {e}"),
    }

    // ── 3. Phục hồi theo ErrorKind ───────────────────────────────────
    let msg = rename_or_create(&p("missing.txt"), &p("renamed.txt"))?;
    println!("[3] rename_or_create: {msg}");

    // ── 4. Tự tạo io::Error ──────────────────────────────────────────
    let e1 = io::Error::new(ErrorKind::InvalidData, "checksum mismatch");
    let e2 = io::Error::other("custom failure");
    println!("[4] new(InvalidData): kind = {:?}, \"{e1}\"", e1.kind());
    println!("[4] other(..):        kind = {:?}, \"{e2}\"", e2.kind());

    // ── 5. Dọn dẹp ───────────────────────────────────────────────────
    fs::remove_dir_all(&dir)?;
    println!("[5] Đã xóa thư mục tạm: {}", !dir.exists());
    Ok(())
}
```

**Output (Windows):**
```
[1] Rename failed
[1] Error Kind: NotFound
[1] Error details: The system cannot find the file specified. (os error 2)
[1] Debug: Os { code: 2, kind: NotFound, message: "The system cannot find the file specified." }
[1] raw_os_error() = Some(2)
[2] Rename successful → output.txt tồn tại: true
[3] rename_or_create: tạo file mới rồi đổi tên
[4] new(InvalidData): kind = InvalidData, "checksum mismatch"
[4] other(..):        kind = Other, "custom failure"
[5] Đã xóa thư mục tạm: true
(exit code = 0)
```

### 🏋️ Bài tập
**Bài 1:** viết `fn read_or_default(path: &str) -> io::Result<String>` trả nội dung file. Nếu `NotFound` thì trả `"default config"`, các lỗi khác thì đẩy lên.
- **Lời giải:**
  ```rust
  match fs::read_to_string(path) {
      Ok(s) => Ok(s),
      Err(e) if e.kind() == io::ErrorKind::NotFound => Ok("default config".to_string()),
      Err(e) => Err(e),
  }
  ```
  Cùng mẫu với `rename_or_create` (mục 4), đã chạy thử trong code mẫu.

### ❓ Quiz
**Câu 1.** `io::Result<()>` là gì?
A. Kiểu mới  B. Alias của `Result<(), io::Error>`

**Câu 2.** Kiểm tra "file không tồn tại" portable thế nào?
A. So sánh câu Display  B. `e.kind() == ErrorKind::NotFound`

**Câu 3.** `fs::rename` là gì?
A. Method của `File`  B. Hàm cấp module `std::fs`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Type alias |
| 2 | **B** | Câu Display khác nhau giữa các hệ điều hành |
| 3 | **B** | Gọi `fs::rename(..)` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `io::Result<T>` | Alias `Result<T, io::Error>` |
| `?` | `fs::rename(a, b)?;` |
| Đọc lỗi | `kind()` (portable) · `{e}` · `{e:?}` · `raw_os_error()` |
| Phục hồi | `Err(e) if e.kind() == NotFound => ...` |
| Tạo lỗi | `io::Error::new(kind, msg)` · `io::Error::other(msg)` |

---

## Bài 97: Numeric Errors: Exercise

### 1. Đề bài
Viết `fn parse_integer_from_string(s: &str) -> Result<i32, String>`:
- Parse `s` thành `i32` bằng **`i32::from_str(s)`** (từ trait `FromStr`).
- Thành công → `Ok(n)`.
- Thất bại: `from_str` trả `std::num::ParseIntError`. Dùng **`e.kind()`** (trả `&IntErrorKind`) và `match` để đổi từng loại lỗi thành một thông báo `String`: `Empty`, `InvalidDigit`, `PosOverflow`, `NegOverflow`, `Zero`. Trả `Err(thông_báo)`.

### 2. Gợi ý
- `use std::str::FromStr;` và `use std::num::IntErrorKind;`.
- `e.kind()` trả **tham chiếu** `&IntErrorKind`. Match ergonomics (Bài 68) giúp viết pattern `IntErrorKind::Empty` mà không cần `&`.

### 3. ❓ Câu hỏi bẫy (tự thử trước khi xem Bài 98)
1. Bỏ dòng `use std::str::FromStr;` thì `i32::from_str(s)` báo lỗi gì? Vì sao?
2. Đã `match` đủ 5 biến thể của `IntErrorKind`, compiler có bắt thêm `_` không?
3. `" 42"` (có dấu cách) parse ra gì?
4. Biến thể `Zero` có bao giờ xảy ra với `i32` không?

---

## Bài 98: Numeric Errors: Exercise contd (lời giải)

> 📝 Code dùng chung với Bài 97: [exercises/s15_97_parse_int_error/src/main.rs](../exercises/s15_97_parse_int_error/src/main.rs) · chạy: `cargo run -q -p s15_97_parse_int_error` · test: `cargo test -p s15_97_parse_int_error`

### 1. Gọi method của trait: trait phải nằm trong scope
`i32` implement `FromStr`, nên gọi được `i32::from_str(s)` (cú pháp associated function). Nhưng nếu **chưa `use std::str::FromStr;`** (đã chạy thử):
```
error[E0599]: no associated function or constant named `from_str` found for type `i32` in the current scope
  = help: items from traits can only be used if the trait is in scope
help: trait `FromStr` which provides `from_str` is implemented but not in scope; perhaps you want to import it
```
**Vì sao Rust bắt phải `use` trait?** Nhiều trait có thể cùng có method tên `from_str`. Phải `use` trait nào thì compiler mới biết bạn muốn gọi cái nào, tránh mơ hồ. (`s.parse::<i32>()` không cần `use`, vì `parse` là method của `str` và bên trong nó gọi `FromStr`.)

### 2. Lời giải của giảng viên
```rust
use std::num::IntErrorKind;   // không có trong prelude
use std::str::FromStr;

fn parse_integer_from_string(s: &str) -> Result<i32, String> {
    match i32::from_str(s) {
        Ok(num) => Ok(num),
        Err(e) => match e.kind() {
            IntErrorKind::Empty => Err("String was empty".to_string()),
            IntErrorKind::InvalidDigit => Err("Invalid digit found".to_string()),
            IntErrorKind::PosOverflow => Err("Positive overflow".to_string()),
            IntErrorKind::NegOverflow => Err("Negative overflow".to_string()),
            _ => Err("Unknown error".to_string()),
        },
    }
}
```

### 3. ⭐ `#[non_exhaustive]`: vì sao bắt buộc có `_`
Match đủ cả 5 biến thể (kể cả `Zero`) mà không có `_` (đã chạy thử):
```
error[E0004]: non-exhaustive patterns: `&_` not covered
   = note: the matched value is of type `&IntErrorKind`
   = note: `IntErrorKind` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
```
`#[non_exhaustive]` nghĩa là std **có thể thêm biến thể mới** trong các phiên bản sau mà **không làm hỏng** code của người dùng. Vì vậy code bên ngoài crate **luôn phải** có `_`. Attribute này cũng dùng được cho struct.

### 4. Biến thể `Zero`
`i32::from_str("0")` trả `Ok(0)`: **không bao giờ** ra `Zero`, nên giảng viên bỏ arm đó. `Zero` chỉ dành cho các kiểu **`NonZero*`**:
```
"0".parse::<NonZeroI32>() → kind = Zero, "number would be zero for non-zero type"
```

### 5. Kết quả chạy
```
[1] "999"          → Ok(999)
[1] "0"            → Ok(0)
[1] "-17"          → Ok(-17)
[1] "+5"           → Ok(5)
[1] ""             → Err("String was empty")
[1] "12a"          → Err("Invalid digit found")
[1] " 42"          → Err("Invalid digit found")
[1] "2147483648"   → Err("Positive overflow")
[1] "-2147483649"  → Err("Negative overflow")
[2] bản gọn (Display của std):
[2] ""             → Err("cannot parse integer from empty string")
[2] "12a"          → Err("invalid digit found in string")
[2] "2147483648"   → Err("number too large to fit in target type")
[3] "0".parse::<NonZeroI32>() → kind = Zero, "number would be zero for non-zero type"
[4] "LED ON".parse::<LedCommand>() = Ok(On)
[4] "LED BLINK 250".parse::<LedCommand>() = Ok(Blink(250))
[4] "LED BLINK fast".parse::<LedCommand>() = Err("bad period 'fast': invalid digit found in string")
[4] "MOTOR ON".parse::<LedCommand>() = Err("unknown command: \"MOTOR ON\"")
```
- `" 42"` → `Invalid digit found`: **`parse` / `from_str` không tự trim**. Dữ liệu đọc từ stdin/UART phải `.trim()` trước.
- `"+5"` → `Ok(5)`: dấu `+` được chấp nhận.

### 6. Bản gọn (bổ sung)
```rust
fn parse_integer_short(s: &str) -> Result<i32, String> {
    s.parse::<i32>().map_err(|e| format!("{e}"))   // dùng thông báo Display chuẩn của std
}
```
`map_err` sẽ học kỹ ở Bài 101.

### 7. Xem trước: tự cài `FromStr` (embedded)
Parse lệnh nhận qua UART thành enum:
```rust
impl FromStr for LedCommand {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split_whitespace().collect();
        match parts.as_slice() {
            ["LED", "ON"] => Ok(LedCommand::On),
            ["LED", "OFF"] => Ok(LedCommand::Off),
            ["LED", "BLINK", ms] => ms.parse::<u16>().map(LedCommand::Blink)
                                      .map_err(|e| format!("bad period '{ms}': {e}")),
            _ => Err(format!("unknown command: {s:?}")),
        }
    }
}
"LED BLINK 250".parse::<LedCommand>()   // Ok(Blink(250))
```

### 8. 🆚 So với C
| C | Vấn đề | Rust |
|---|---|---|
| `atoi("12a")` | Trả **12**, không báo lỗi. `atoi("abc")` = 0, không phân biệt được với `"0"` | `Err(InvalidDigit)` |
| `strtol(s, &end, 10)` | Phải tự kiểm tra `end`, `errno == ERANGE`, và chuỗi rỗng | `e.kind()` cho biết chính xác lỗi gì |

> 💡 **Embedded:** đối số của lệnh AT (`AT+BAUD=115200`) hay chuỗi cấu hình nhận qua UART: parse bằng `str::parse` / `FromStr`, kiểu đích chọn đúng `u8`/`u16` để **tự kiểm tra phạm vi** (`"300".parse::<u8>()` → `PosOverflow`).

### 9. Code đầy đủ và test
```rust
//! Section 15 - Bài 97 (đề) + Bài 98 (lời giải): Numeric Errors — ParseIntError
//!
//! Chạy:      cargo run -q -p s15_97_parse_int_error
//! Chạy test: cargo test -p s15_97_parse_int_error
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::num::{IntErrorKind, NonZeroI32}; // IntErrorKind KHÔNG có trong prelude
use std::str::FromStr; // thiếu dòng này → i32::from_str ⛔ error[E0599] (trait chưa vào scope)

/// Lời giải bài giảng: from_str + match trên e.kind()
fn parse_integer_from_string(s: &str) -> Result<i32, String> {
    match i32::from_str(s) {
        Ok(num) => Ok(num),
        Err(e) => match e.kind() {
            // e.kind() trả &IntErrorKind
            IntErrorKind::Empty => Err("String was empty".to_string()),
            IntErrorKind::InvalidDigit => Err("Invalid digit found".to_string()),
            IntErrorKind::PosOverflow => Err("Positive overflow".to_string()),
            IntErrorKind::NegOverflow => Err("Negative overflow".to_string()),
            // IntErrorKind::Zero: chỉ xảy ra với kiểu NonZero* — i32 không bao giờ cho ra
            _ => Err("Unknown error".to_string()), // BẮT BUỘC: IntErrorKind là #[non_exhaustive]
                                                   // (bỏ arm `_`) ⛔ error[E0004]: non-exhaustive patterns: `&_` not covered
                                                   //    note: `IntErrorKind` is marked as non-exhaustive, so a wildcard `_` is necessary
        },
    }
}

/// Bản gọn (bổ sung): parse + map_err, giữ thông báo Display chuẩn của std
fn parse_integer_short(s: &str) -> Result<i32, String> {
    s.parse::<i32>().map_err(|e| format!("{e}"))
}

/// Xem trước: tự cài FromStr cho kiểu riêng — parse lệnh nhận qua UART
#[derive(Debug, PartialEq)]
enum LedCommand {
    On,
    Off,
    Blink(u16), // chu kỳ ms
}

impl FromStr for LedCommand {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split_whitespace().collect();
        match parts.as_slice() {
            ["LED", "ON"] => Ok(LedCommand::On),
            ["LED", "OFF"] => Ok(LedCommand::Off),
            ["LED", "BLINK", ms] => ms
                .parse::<u16>()
                .map(LedCommand::Blink)
                .map_err(|e| format!("bad period '{ms}': {e}")),
            _ => Err(format!("unknown command: {s:?}")),
        }
    }
}

fn main() {
    for s in [
        "999",
        "0",
        "-17",
        "+5",
        "",
        "12a",
        " 42",
        "2147483648",
        "-2147483649",
    ] {
        println!(
            "[1] {:<14} → {:?}",
            format!("{s:?}"),
            parse_integer_from_string(s)
        );
    }

    println!("[2] bản gọn (Display của std):");
    for s in ["", "12a", "2147483648"] {
        println!(
            "[2] {:<14} → {:?}",
            format!("{s:?}"),
            parse_integer_short(s)
        );
    }

    // Zero chỉ xuất hiện với NonZero*:
    match "0".parse::<NonZeroI32>() {
        Ok(v) => println!("[3] {v}"),
        Err(e) => println!(
            "[3] \"0\".parse::<NonZeroI32>() → kind = {:?}, \"{e}\"",
            e.kind()
        ),
    }

    for cmd in ["LED ON", "LED BLINK 250", "LED BLINK fast", "MOTOR ON"] {
        println!(
            "[4] {cmd:?}.parse::<LedCommand>() = {:?}",
            cmd.parse::<LedCommand>()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_numbers() {
        assert_eq!(Ok(42), parse_integer_from_string("42"));
        assert_eq!(Ok(-17), parse_integer_from_string("-17"));
        assert_eq!(Ok(5), parse_integer_from_string("+5"));
    }

    #[test]
    fn empty() {
        assert_eq!(
            Err("String was empty".to_string()),
            parse_integer_from_string("")
        );
    }

    #[test]
    fn invalid_digit_including_whitespace() {
        assert_eq!(
            Err("Invalid digit found".to_string()),
            parse_integer_from_string("12a")
        );
        // parse KHÔNG tự trim
        assert_eq!(
            Err("Invalid digit found".to_string()),
            parse_integer_from_string(" 42")
        );
    }

    #[test]
    fn overflows() {
        assert_eq!(
            Err("Positive overflow".to_string()),
            parse_integer_from_string("2147483648")
        );
        assert_eq!(
            Err("Negative overflow".to_string()),
            parse_integer_from_string("-2147483649")
        );
    }

    #[test]
    fn led_command_from_str() {
        assert_eq!(Ok(LedCommand::Blink(250)), "LED BLINK 250".parse());
        assert!("LED".parse::<LedCommand>().is_err());
    }
}
```
**Test:** `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

### ❓ Quiz
**Câu 1.** Vì sao phải `use std::str::FromStr` mới gọi được `i32::from_str`?
A. FromStr không có sẵn  B. Method của trait chỉ dùng được khi trait nằm trong scope

**Câu 2.** Vì sao match `IntErrorKind` bắt buộc có `_`?
A. Lỗi compiler  B. `#[non_exhaustive]`: sau này có thể thêm biến thể

**Câu 3.** `"  7".parse::<i32>()`?
A. `Ok(7)`  B. `Err(InvalidDigit)`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Tránh mơ hồ khi nhiều trait cùng tên method |
| 2 | **B** | |
| 3 | **B** | Không tự trim |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `FromStr` | `T::from_str(s)` cần `use std::str::FromStr` · `s.parse::<T>()` thì không cần |
| `e.kind()` | `&IntErrorKind`: Empty / InvalidDigit / PosOverflow / NegOverflow / Zero |
| `#[non_exhaustive]` | Phải có `_` |
| Bẫy | Không tự trim · `Zero` chỉ với `NonZero*` |

---

## Bài 99: Exercise on error conversion

### 1. Đề bài
Viết hàm **đọc một số từ bàn phím** (dạng chuỗi), parse:
- Thành công → `Ok(số)`.
- Parse lỗi → `Err` với dữ liệu kiểu **`std::io::Error`**, `ErrorKind` là **`InvalidData`**.

### 2. Gợi ý (theo bài giảng)
- Trong `std::io` → mục *Functions* → `stdin()`: tạo **handle** (instance của struct `Stdin`).
- `read_line(&mut buffer)` trên handle **nối** dòng đọc được vào `let mut buffer = String::new();`.
- Lỗi của `parse` là `ParseIntError`, nhưng hàm phải trả `io::Error`: cần **chuyển đổi** (đó là ý chính của bài).

### 3. ❓ Câu hỏi để tự nghĩ
1. `read_line` trả `io::Result<usize>`: lỗi của nó có `?` thẳng được không?
2. `parse::<i32>()?` trong hàm trả `io::Result<i32>` có compile không?
3. Làm sao tạo một `io::Error` với kind `InvalidData`? (gợi ý: Bài 96, mục 5)

---

## Bài 100: Exercise on error conversion contd. (lời giải)

> ⚠️ Transcript bài này **chỉ có phần đầu**: giảng viên sửa code của bài trước, thêm `use std::io;`, bỏ input viết cứng, tạo `let mut user_input = String::new();`. Các bước sau được viết **theo yêu cầu của đề** (Bài 99), giữ tên biến `user_input`.
>
> 📝 Code: [exercises/s15_99_error_conversion/src/main.rs](../exercises/s15_99_error_conversion/src/main.rs)

### 1. Tách I/O khỏi logic (Section 5)
```
stdin ──► read_number() ──(user_input: String)──► parse_number(&str) ──► io::Result<i32>
          (I/O, khó test)                          (logic, test được)
```

### 2. Lời giải
```rust
use std::io;

fn parse_number(user_input: &str) -> io::Result<i32> {
    user_input
        .trim()                                   // bỏ "\r\n" của read_line
        .parse::<i32>()
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))   // ParseIntError → io::Error
}

fn read_number() -> io::Result<i32> {
    let mut user_input = String::new();
    io::stdin().read_line(&mut user_input)?;      // lỗi I/O: đã là io::Error → ? thẳng
    parse_number(&user_input)
}
```

### 3. ⭐ Vì sao phải chuyển đổi? (trả lời câu hỏi 2)
Thử `Ok(user_input.trim().parse::<i32>()?)` (đã chạy thử):
```
error[E0277]: `?` couldn't convert the error to `std::io::Error`
   the trait `From<ParseIntError>` is not implemented for `std::io::Error`
  = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
```
`?` chỉ tự chuyển được khi có `impl From<ParseIntError> for io::Error`, mà std **không có** impl này. Nên phải chuyển **thủ công** bằng `map_err`. (Vì sao ta cũng không tự viết impl đó được? Xem Bài 102: orphan rule.)

### 4. Chạy thử với input từ pipe
```
$ echo "42" | cargo run -q -p s15_99_error_conversion
Enter a number:
Ok(42)
$ echo "abc" | cargo run -q -p s15_99_error_conversion
Enter a number:
Err: kind = InvalidData
     Display = "invalid digit found in string"
     get_ref() → lỗi gốc: ParseIntError { kind: InvalidDigit }
$ echo "" | cargo run -q -p s15_99_error_conversion
Enter a number:
Err: kind = InvalidData
     Display = "cannot parse integer from empty string"
     get_ref() → lỗi gốc: ParseIntError { kind: Empty }
```
- Lỗi gốc (`ParseIntError`) **được giữ bên trong** `io::Error`: Display hiện đúng câu "invalid digit found in string", và `e.get_ref()` lấy lại được lỗi gốc (`into_inner()` để lấy hẳn ra).
- `io::Error::other(e)` cũng tạo được lỗi, nhưng kind là `Other`. Đề yêu cầu `InvalidData` nên dùng `new(InvalidData, e)`.

**Test:**
```
running 3 tests
test tests::inner_message_is_preserved ... ok
test tests::invalid_inputs_are_invalid_data ... ok
test tests::valid_number ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Code đầy đủ:
```rust
//! Section 15 - Bài 99 (đề) + Bài 100 (lời giải): Exercise on error conversion
//!
//! Đề: đọc một số từ bàn phím dạng chuỗi, parse → Ok(số);
//!     parse lỗi → Err(std::io::Error) với ErrorKind::InvalidData.
//!
//! Chạy:      echo 42  | cargo run -q -p s15_99_error_conversion
//!            echo abc | cargo run -q -p s15_99_error_conversion
//! Chạy test: cargo test -p s15_99_error_conversion
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::io;

/// Logic thuần (test được): chuỗi → i32, lỗi parse được CHUYỂN thành io::Error
fn parse_number(user_input: &str) -> io::Result<i32> {
    user_input
        .trim()
        .parse::<i32>()
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    // Viết `Ok(user_input.trim().parse::<i32>()?)` thay vì map_err:
    //     ⛔ error[E0277]: `?` couldn't convert the error to `std::io::Error`
    //        (không có impl From<ParseIntError> for io::Error)
}

/// I/O: đọc 1 dòng từ stdin
fn read_number() -> io::Result<i32> {
    let mut user_input = String::new();
    io::stdin().read_line(&mut user_input)?; // lỗi I/O của read_line: đã là io::Error → ? được
    parse_number(&user_input)
}

fn main() {
    println!("Enter a number:");
    match read_number() {
        Ok(n) => println!("Ok({n})"),
        Err(e) => {
            println!("Err: kind = {:?}", e.kind());
            println!("     Display = \"{e}\""); // thông báo của ParseIntError bên trong được giữ
            if let Some(inner) = e.get_ref() {
                println!("     get_ref() → lỗi gốc: {inner:?}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_number() {
        assert_eq!(42, parse_number("42\n").unwrap());
        assert_eq!(-7, parse_number("  -7 \r\n").unwrap()); // có trim
    }

    #[test]
    fn invalid_inputs_are_invalid_data() {
        for s in ["abc", "", "\n", "4294967296", "3.5"] {
            let e = parse_number(s).unwrap_err();
            assert_eq!(io::ErrorKind::InvalidData, e.kind(), "input = {s:?}");
        }
    }

    #[test]
    fn inner_message_is_preserved() {
        let e = parse_number("abc").unwrap_err();
        assert_eq!("invalid digit found in string", e.to_string());
    }
}
```

> 💡 **Embedded:** đây là mẫu **chuyển lỗi tại ranh giới module**: tầng parser trả lỗi parse, nhưng API của driver chỉ trả **một** kiểu lỗi của driver. Khi đi qua ranh giới thì `map_err` sang kiểu đó.

### ❓ Quiz
**Câu 1.** `io::stdin().read_line(&mut s)?` trong hàm trả `io::Result` có cần `map_err` không?
A. Có  B. Không: lỗi của nó đã là `io::Error`

**Câu 2.** Sau `map_err(|e| io::Error::new(InvalidData, e))`, `{err}` in gì với input "abc"?
A. "InvalidData"  B. "invalid digit found in string"

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Cùng kiểu thì `?` thẳng |
| 2 | **B** | Thông báo lỗi gốc được giữ (đã chạy thử) |

---

## Bài 101: map_err() usage

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu `map_err` chỉ biến đổi phần `Err` (phần `Ok` giữ nguyên)
- Truyền **hàm có tên** (như con trỏ hàm của C) hoặc **closure** vào `map_err`
- Phân biệt `map` / `map_err` / `and_then`
- Dùng **biến thể enum như một hàm**: `.map_err(SensorError::Bus)`

### 1. `map_err` biến đổi lỗi, giữ nguyên `Ok`
```
Result<T, E> ── map_err(f: E → F) ──► Result<T, F>
Ok(v)   ─────────────────────────────► Ok(v)          (f KHÔNG được gọi)
Err(e)  ─────────────────────────────► Err(f(e))
```

### 2. Ba cách, từ dài tới gọn
**Cách 0, `match` (như Bài 100 trước khi rút gọn):**
```rust
match user_input.trim().parse::<i32>() {
    Ok(n) => Ok(n),
    Err(e) => Err(io::Error::new(io::ErrorKind::InvalidData, e)),
}
```
**Cách 1, `map_err` + hàm có tên:**
```rust
fn convert_err(e: ParseIntError) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, e)
}
user_input.trim().parse::<i32>().map_err(convert_err)   // truyền TÊN hàm, không có ()
```
🆚 Giống **con trỏ hàm** trong C:
```c
typedef io_err_t (*conv_fn)(parse_err_t);
result_t map_err(result_t r, conv_fn f) { if (is_err(r)) r.err = f(r.perr); return r; }
```
Chạy thử với một dòng in trong `convert_err`: input `"42"` thì **không** in gì (hàm không được gọi), input `"abc"` thì có.

**Cách 2, `map_err` + closure** (hàm ẩn danh, có section riêng sau):
```rust
.map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
```
Closure còn **"bắt" biến** từ ngữ cảnh, ví dụ đưa input gốc vào thông báo:
```rust
.map_err(|e| io::Error::new(InvalidData, format!("'{}': {e}", user_input.trim())))
// "abc" → Err("'abc': invalid digit found in string")
```

### 3. `map` vs `map_err` vs `and_then`
| Method | Áp lên | Hàm trả về | Dùng khi |
|---|---|---|---|
| `map(f)` | `Ok(v)` | giá trị mới | Biến đổi giá trị thành công |
| `map_err(f)` | `Err(e)` | lỗi mới | Đổi kiểu hay thông báo lỗi |
| `and_then(f)` | `Ok(v)` | **`Result`** | Bước tiếp theo **cũng có thể lỗi** |

```rust
s.parse::<i32>()
    .map_err(|e| e.to_string())                                     // ParseIntError → String
    .and_then(|n| n.checked_mul(2).ok_or("overflow".to_string()))   // bước có thể lỗi
    .map(|n| n + 1)                                                 // biến đổi Ok
// "20" → Ok(41) · "x" → Err("invalid digit...") · "2000000000" → Err("overflow")
```
`Option` cũng có `map`: `Some(3).map(|x| x * 10)` → `Some(30)`.

Kết hợp với `?` trên một dòng: `let n = s.parse::<i32>().map_err(MyErr::Parse)?;`.

### 4. 💡 Embedded: biến thể enum dùng như hàm
```rust
enum SensorError { Bus(BusError) }       // SensorError::Bus có kiểu fn(BusError) -> SensorError

i2c_write(addr).map_err(SensorError::Bus)?;
// 0x68 → Ok(113) · 0x50 → Err(Bus(Nack))
```
Đây là cách gói lỗi của HAL vào lỗi của driver mà không cần viết closure.

### 5. 💻 Code đầy đủ
📄 [projects/s15_101_map_err/src/main.rs](../projects/s15_101_map_err/src/main.rs) · chạy: `cargo run -q -p s15_101_map_err`

```rust
//! Section 15 - Bài 101: map_err() usage
//! Chạy: cargo run -q -p s15_101_map_err

use std::io;
use std::num::ParseIntError;

// ── Cách 0: match dài dòng (như Bài 100 trước khi rút gọn) ───────────
fn parse_with_match(user_input: &str) -> io::Result<i32> {
    match user_input.trim().parse::<i32>() {
        Ok(n) => Ok(n),
        Err(e) => Err(io::Error::new(io::ErrorKind::InvalidData, e)),
    }
}

// ── Cách 1: map_err với HÀM có tên (giống truyền con trỏ hàm trong C) ─
fn convert_err(e: ParseIntError) -> io::Error {
    println!("      (convert_err được gọi)");
    io::Error::new(io::ErrorKind::InvalidData, e)
}

fn parse_with_fn(user_input: &str) -> io::Result<i32> {
    user_input.trim().parse::<i32>().map_err(convert_err)
}

// ── Cách 2: map_err với CLOSURE (hàm ẩn danh) ────────────────────────
fn parse_with_closure(user_input: &str) -> io::Result<i32> {
    user_input
        .trim()
        .parse::<i32>()
        // closure "bắt" (capture) biến user_input từ ngữ cảnh để đưa vào thông báo
        .map_err(|e| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("'{}': {e}", user_input.trim()),
            )
        })
}

// ── map / map_err / and_then ─────────────────────────────────────────
fn parse_then_double(s: &str) -> Result<i32, String> {
    s.parse::<i32>()
        .map_err(|e| e.to_string()) // đổi lỗi: ParseIntError → String
        .and_then(|n| n.checked_mul(2).ok_or("overflow".to_string())) // bước có thể lỗi
        .map(|n| n + 1) // đổi giá trị Ok
}

// ── Embedded: biến thể enum dùng như HÀM ─────────────────────────────
#[derive(Debug)]
enum BusError {
    Nack,
}

#[derive(Debug)]
enum SensorError {
    Bus(BusError), // SensorError::Bus là một hàm: fn(BusError) -> SensorError
}

fn i2c_write(addr: u8) -> Result<(), BusError> {
    if addr == 0x68 {
        Ok(())
    } else {
        Err(BusError::Nack)
    }
}

fn sensor_init(addr: u8) -> Result<u8, SensorError> {
    i2c_write(addr).map_err(SensorError::Bus)?; // map_err + ? trên 1 dòng
    Ok(0x71) // WHO_AM_I giả lập
}

fn main() {
    for s in ["42", "abc"] {
        println!(
            "[0] match    {s:?} → {:?}",
            parse_with_match(s).map_err(|e| e.to_string())
        );
        println!("[1] fn       {s:?}:");
        println!("[1]   → {:?}", parse_with_fn(s).map_err(|e| e.to_string()));
        println!(
            "[2] closure  {s:?} → {:?}",
            parse_with_closure(s).map_err(|e| e.to_string())
        );
    }

    for s in ["20", "x", "2000000000"] {
        println!("[3] parse_then_double({s:?}) = {:?}", parse_then_double(s));
    }

    // Option cũng có map
    println!(
        "[3] Some(3).map(|x| x * 10) = {:?}",
        Some(3).map(|x| x * 10)
    );

    println!("[4] sensor_init(0x68) = {:?}", sensor_init(0x68));
    println!("[4] sensor_init(0x50) = {:?}", sensor_init(0x50));
}
```

**Output:**
```
[0] match    "42" → Ok(42)
[1] fn       "42":
[1]   → Ok(42)
[2] closure  "42" → Ok(42)
[0] match    "abc" → Err("invalid digit found in string")
[1] fn       "abc":
      (convert_err được gọi)
[1]   → Err("invalid digit found in string")
[2] closure  "abc" → Err("'abc': invalid digit found in string")
[3] parse_then_double("20") = Ok(41)
[3] parse_then_double("x") = Err("invalid digit found in string")
[3] parse_then_double("2000000000") = Err("overflow")
[3] Some(3).map(|x| x * 10) = Some(30)
[4] sensor_init(0x68) = Ok(113)
[4] sensor_init(0x50) = Err(Bus(Nack))
```

### 🏋️ Bài tập
**Bài 1:** `#[derive(Debug)] enum AppError { BadInput(ParseIntError) }`. Viết `fn parse_port(s: &str) -> Result<u16, AppError>` bằng `map_err` (không closure).
- **Lời giải:** `s.parse::<u16>().map_err(AppError::BadInput)`. Chạy thử: `"8080"` → `Ok(8080)`, `"99999"` → `Err(BadInput(ParseIntError { kind: PosOverflow }))`.

### ❓ Quiz
**Câu 1.** `Ok::<i32, String>(1).map_err(f)`: `f` có được gọi?
A. Có  B. Không

**Câu 2.** Bước tiếp theo cũng trả `Result`, dùng gì?
A. `map`  B. `and_then`

**Câu 3.** `.map_err(SensorError::Bus)` hợp lệ vì sao?
A. Macro  B. Biến thể tuple của enum là một hàm khởi tạo

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Chỉ áp lên Err |
| 2 | **B** | `map` sẽ cho ra `Result<Result<..>>` |
| 3 | **B** | `Bus: fn(BusError) -> SensorError` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `map_err(f)` | Chỉ đổi Err · Ok đi thẳng qua |
| Truyền | Tên hàm (≈ con trỏ hàm C) · closure `|e| ..` · biến thể enum |
| Họ hàng | `map` (Ok) · `and_then` (bước có thể lỗi) · `ok_or_else` |

---

## Bài 102: Auto conversion of errors

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu `?` gọi **`From::from(e)`** để tự chuyển kiểu lỗi
- Viết enum lỗi riêng với nhiều `impl From`, để một hàm dùng `?` trên nhiều nguồn lỗi
- Hiểu **orphan rule**, và vì sao Bài 100 phải dùng `map_err`
- Biết `Box<dyn Error>` làm kiểu lỗi "gom tất cả"

### 1. Ví dụ bài giảng: `NulError` thành `io::Error`
```rust
fn some_function() -> Result<(), NulError> {
    let _c = CString::new("a\0b")?;   // chuỗi C không được chứa byte 0 ở giữa
    Ok(())
}
fn main() -> Result<(), io::Error> {
    some_function()?;                 // NulError → io::Error TỰ ĐỘNG
    Ok(())
}
```
Compile được vì tài liệu `std::io::Error` → *Trait Implementations* có **`impl From<NulError> for Error`**. Chạy thử:
```
[1] NulError → io::Error: kind = InvalidInput, "data provided contains a nul byte"
Error: Error { kind: InvalidInput, message: "data provided contains a nul byte" }
(exit code = 1)
```

**Đảo ngược** (`some_function` trả `io::Error`, `main` trả `NulError`), đã chạy thử:
```
error[E0277]: `?` couldn't convert the error to `NulError`
  = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
```
Không có `impl From<io::Error> for NulError`, nên `?` không chuyển được.

### 2. ⭐ Cách làm chuẩn: enum lỗi riêng + `From`
```rust
enum ConfigError { Io(io::Error), Parse(ParseIntError), OutOfRange(u32) }

impl From<io::Error> for ConfigError { fn from(e: io::Error) -> Self { ConfigError::Io(e) } }
impl From<ParseIntError> for ConfigError { fn from(e: ParseIntError) -> Self { ConfigError::Parse(e) } }

fn load_baud(path: &Path) -> Result<u32, ConfigError> {
    let text = std::fs::read_to_string(path)?;   // io::Error → ConfigError::Io
    let baud: u32 = text.trim().parse()?;        // ParseIntError → ConfigError::Parse
    if !(1200..=921_600).contains(&baud) { return Err(ConfigError::OutOfRange(baud)); }
    Ok(baud)
}
```
Chạy thử với 4 file:
| File | Kết quả |
|---|---|
| `good.cfg` ("115200") | `Ok(115200)` |
| `bad.cfg` ("fast") | `bad number: invalid digit found in string` |
| `high.cfg` ("5000000") | `baud 5000000 out of range` |
| `missing.cfg` | `I/O error: The system cannot find the file specified. (os error 2)` |

Thêm `impl Display` + `impl std::error::Error` để `ConfigError` thành một kiểu lỗi "đúng chuẩn".

### 3. ⭐ Orphan rule: vì sao Bài 100 phải dùng `map_err`
Thử viết `impl From<ParseIntError> for io::Error` (đã chạy thử):
```
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
  = note: impl doesn't have any local type before any uncovered type parameters
```
**Orphan rule:** chỉ được `impl Trait for Type` nếu **trait hoặc kiểu** là của crate mình. Ở đây `From`, `ParseIntError`, `io::Error` đều thuộc `std`, nên không được phép. Vì vậy:
- Muốn đích là `io::Error` → **`map_err`** (Bài 100, 101).
- Muốn `?` tự chuyển → dùng **kiểu lỗi của mình** làm đích (`ConfigError`) rồi `impl From`.

### 4. `Box<dyn Error>`: gom mọi lỗi
```rust
fn any_error(s: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let _c = CString::new(s)?;   // NulError → Box<dyn Error>
    let n: i32 = s.parse()?;     // ParseIntError → Box<dyn Error>
    Ok(n)
}
// "7" → Ok(7) · "x" → "invalid digit found in string" · "1\0" → "nul byte found in provided data at position: 1"
```
Mọi kiểu implement `Error` đều tự `From` vào `Box<dyn Error>`. Tiện cho `main` và prototype, nhưng người gọi **không `match` theo từng loại lỗi được**.

Trong hệ sinh thái Rust có 2 crate phổ biến (chỉ giới thiệu, không thêm dependency):
- **`thiserror`**: tự sinh `Display` và `From` cho enum lỗi.
- **`anyhow`**: một kiểu `Box<dyn Error>` tiện lợi.

### 5. 💡 Embedded: `From<I2cError> for SensorError`
```rust
impl From<I2cError> for SensorError { fn from(e: I2cError) -> Self { SensorError::Bus(e) } }

fn sensor_init(ok: bool) -> Result<(), SensorError> {
    i2c_write(ok)?;      // không cần .map_err(SensorError::Bus) nữa
    Ok(())
}
```
Driver nhiều tầng (bus → sensor → app): mỗi tầng một enum lỗi, nối với nhau bằng `From`, nên code chính chỉ còn `?`.

### 6. 💻 Code đầy đủ
📄 [projects/s15_102_error_from/src/main.rs](../projects/s15_102_error_from/src/main.rs) · chạy: `cargo run -q -p s15_102_error_from` (tạo file trong thư mục temp rồi xóa)

```rust
//! Section 15 - Bài 102: Auto conversion of errors (? + From)
//!
//! Chạy (thành công, rồi lỗi ở cuối như bài giảng): cargo run -q -p s15_102_error_from
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::ffi::{CString, NulError};
use std::fmt;
use std::io;
use std::num::ParseIntError;

// ── 1. Ví dụ bài giảng: NulError tự thành io::Error nhờ impl From ────
fn some_function() -> Result<(), NulError> {
    let _c = CString::new("a\0b")?; // chuỗi C không được chứa byte 0 ở giữa → NulError
    Ok(())
}
// Ngược lại: some_function trả io::Error, main trả NulError
//     ⛔ error[E0277]: `?` couldn't convert the error to `NulError`
//        note: the question mark operation (`?`) implicitly performs a conversion
//              on the error value using the `From` trait

// ── 2. Lỗi riêng + From cho nhiều nguồn lỗi ──────────────────────────
#[derive(Debug)]
enum ConfigError {
    Io(io::Error),
    Parse(ParseIntError),
    OutOfRange(u32),
}

impl From<io::Error> for ConfigError {
    fn from(e: io::Error) -> Self {
        ConfigError::Io(e)
    }
}

impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        ConfigError::Parse(e)
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Io(e) => write!(f, "I/O error: {e}"),
            ConfigError::Parse(e) => write!(f, "bad number: {e}"),
            ConfigError::OutOfRange(v) => write!(f, "baud {v} out of range"),
        }
    }
}

impl std::error::Error for ConfigError {}

/// Đọc file, parse số: ? chuyển CẢ io::Error LẪN ParseIntError → ConfigError
fn load_baud(path: &std::path::Path) -> Result<u32, ConfigError> {
    let text = std::fs::read_to_string(path)?; // io::Error → ConfigError::Io
    let baud: u32 = text.trim().parse()?; // ParseIntError → ConfigError::Parse
    if !(1200..=921_600).contains(&baud) {
        return Err(ConfigError::OutOfRange(baud));
    }
    Ok(baud)
}

// ── 3. Box<dyn Error>: kiểu lỗi "gom tất cả" ─────────────────────────
fn any_error(s: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let _c = CString::new(s)?; // NulError → Box<dyn Error>
    let n: i32 = s.parse()?; // ParseIntError → Box<dyn Error>
    Ok(n)
}

// ── 4. Embedded: From<I2cError> cho lỗi driver ───────────────────────
#[derive(Debug)]
enum I2cError {
    Nack,
}

#[derive(Debug)]
enum SensorError {
    Bus(I2cError),
}

impl From<I2cError> for SensorError {
    fn from(e: I2cError) -> Self {
        SensorError::Bus(e)
    }
}

fn i2c_write(ok: bool) -> Result<(), I2cError> {
    if ok { Ok(()) } else { Err(I2cError::Nack) }
}

fn sensor_init(ok: bool) -> Result<(), SensorError> {
    i2c_write(ok)?; // không cần map_err nữa
    Ok(())
}

fn main() -> Result<(), io::Error> {
    let dir = std::env::temp_dir().join(format!("rust_s15_102_{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let good = dir.join("good.cfg");
    let bad = dir.join("bad.cfg");
    let high = dir.join("high.cfg");
    std::fs::write(&good, "115200\n")?;
    std::fs::write(&bad, "fast\n")?;
    std::fs::write(&high, "5000000\n")?;
    for p in [&good, &bad, &high, &dir.join("missing.cfg")] {
        let name = p.file_name().unwrap().to_string_lossy();
        match load_baud(p) {
            Ok(b) => println!("[2] {name}: Ok({b})"),
            Err(e) => println!("[2] {name}: Err → {e}"),
        }
    }
    std::fs::remove_dir_all(&dir)?;

    for s in ["7", "x", "1\0"] {
        match any_error(s) {
            Ok(n) => println!("[3] any_error({s:?}) = Ok({n})"),
            Err(e) => println!("[3] any_error({s:?}) = Err(\"{e}\")"),
        }
    }

    println!("[4] sensor_init(true)  = {:?}", sensor_init(true));
    println!("[4] sensor_init(false) = {:?}", sensor_init(false));

    // ── 1. Cuối cùng: như bài giảng — NulError được ? đổi thành io::Error ─
    if let Err(e) = some_function() {
        let as_io: io::Error = e.into(); // From::from(e) — y như ? làm
        println!(
            "[1] NulError → io::Error: kind = {:?}, \"{as_io}\"",
            as_io.kind()
        );
    }
    some_function()?; // main trả io::Error → in "Error: ..." và exit code 1
    Ok(())
}
```

**Output (Windows):**
```
[2] good.cfg: Ok(115200)
[2] bad.cfg: Err → bad number: invalid digit found in string
[2] high.cfg: Err → baud 5000000 out of range
[2] missing.cfg: Err → I/O error: The system cannot find the file specified. (os error 2)
[3] any_error("7") = Ok(7)
[3] any_error("x") = Err("invalid digit found in string")
[3] any_error("1\0") = Err("nul byte found in provided data at position: 1")
[4] sensor_init(true)  = Ok(())
[4] sensor_init(false) = Err(Bus(Nack))
[1] NulError → io::Error: kind = InvalidInput, "data provided contains a nul byte"
Error: Error { kind: InvalidInput, message: "data provided contains a nul byte" }
(exit code = 1)
```

### ❓ Quiz
**Câu 1.** `?` đổi kiểu lỗi bằng cách nào?
A. `as`  B. `From::from(e)`

**Câu 2.** Viết được `impl From<ParseIntError> for io::Error` trong crate của mình không?
A. Được  B. Không: orphan rule (`E0117`)

**Câu 3.** Hàm trả `Box<dyn Error>` có `?` được trên cả `ParseIntError` lẫn `NulError` không?
A. Có  B. Không

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Ghi rõ trong note của lỗi `E0277` |
| 2 | **B** | Cả trait lẫn kiểu đều không phải của mình |
| 3 | **A** | Mọi `Error` đều tự `From` vào `Box<dyn Error>` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `?` + `From` | `?` = `return Err(From::from(e))` |
| Có sẵn | `impl From<NulError> for io::Error`... (xem *Trait Implementations* trong doc) |
| Lỗi riêng | `enum MyError { Io(..), Parse(..) }` + `impl From` cho từng loại |
| Orphan rule | Không `impl` trait ngoài cho kiểu ngoài → dùng `map_err` |
| Gom tất cả | `Box<dyn Error>` (crate ngoài: `anyhow` / `thiserror`) |

---

## Bài 103: Exercise-diy-12: Inventory (panic! → Result)

> 📝 Code: [exercises/s15_103_diy12_inventory/src/main.rs](../exercises/s15_103_diy12_inventory/src/main.rs)
> - Chạy bản Result: `cargo run -q -p s15_103_diy12_inventory`
> - Chạy bản panic (trước khi sửa): `cargo run -q -p s15_103_diy12_inventory -- panic`
> - Chạy test: `cargo test -p s15_103_diy12_inventory`
>
> Lời giải của khóa: `niekiran-Rust/solutions/exercise-diy-12/src/main.rs`.
>
> ⚠️ File đề `inventory.rs` (bản dùng `panic!`) được đính kèm trên Udemy, **không có** trong repo khóa học. Bản panic trong crate được **dựng lại** theo đúng cấu trúc và các trường hợp lỗi của lời giải.

### 1. Đề bài
Đề có sẵn một phần code của ứng dụng **quản lý kho hàng** (inventory). Code hiện dùng **`panic!()`** để xử lý lỗi. Yêu cầu:
- Thay **mọi** `panic!` bằng xử lý lỗi đúng cách: dùng enum **`Result`** và kiểu lỗi riêng **`InventoryError`**.
- **Mọi method** của struct `Inventory` phải trả về `Result`, có thông báo lỗi **có ý nghĩa**, và lỗi được xử lý **nhẹ nhàng** (chương trình không chết).
- Các bước: ① `cargo new inventory`, ② chép nội dung `inventory.rs` vào `main.rs`.

### 2. Kiến thức cần dùng
| Kiến thức | Ở đâu |
|---|---|
| `Result<T, E>`, `Ok` / `Err` | [Bài 88](section13-enums.md#bài-88-enum-resultt-e) |
| Enum có dữ liệu làm kiểu lỗi | [Bài 69](section13-enums.md#bài-69-defining-an-enum-in-rust), 88 |
| `Option` → `Result`: `.ok_or(..)` / `.ok_or_else(..)` | các bài xử lý lỗi trước đó trong section này |
| Toán tử `?`: trả lỗi sớm | các bài xử lý lỗi trước đó trong section này |
| `impl fmt::Display` cho kiểu lỗi, `impl std::error::Error` | các bài xử lý lỗi trước đó trong section này |
| `HashMap` (`get_mut`, `remove`, `values`) | phần Vector/HashMap |
| Unit test, `#[should_panic]` | [Section 5](section05-unit-testing.md) |

### 3. TRƯỚC: bản dùng `panic!`
```rust
pub fn add_item(&mut self, name: String, quantity: u32, price: f64) {
    if self.items.values().any(|item| item.name == name) {
        panic!("Item '{name}' already exists");      // ❌ dừng cả chương trình
    }
    ...
}

pub fn delete_item(&mut self, id: u32) {
    if self.items.remove(&id).is_none() {
        panic!("Item with id {id} not found");       // ❌
    }
}
```
Xóa một id **không tồn tại** (`-- panic`):
```
[panic] added Laptop

thread 'main' (9760) panicked at exercises\s15_103_diy12_inventory\src\main.rs:57:17:
Item with id 42 not found
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
(exit code = 101)
```
Chỉ một thao tác sai (vd người dùng gõ nhầm id) mà **cả chương trình chết**, và toàn bộ dữ liệu đang có trong bộ nhớ mất theo.

### 4. SAU: kiểu lỗi riêng `InventoryError`
**Mỗi chỗ `panic!` cũ trở thành một variant**, mang theo dữ liệu để thông báo lỗi rõ ràng:
```rust
#[derive(Debug, PartialEq)]       // PartialEq để so sánh trong test
enum InventoryError {
    ItemNotFound(u32),            // ← panic "Item with id .. not found"
    ItemNameNotFound(String),     // ← find_item không thấy tên
    DuplicateItem(String),        // ← panic "Item .. already exists"
    InvalidPrice(f64),            // (bổ sung) giá âm / NaN
    InsufficientStock {           // (bổ sung) bán quá số tồn kho
        id: u32,
        requested: u32,
        available: u32,
    },
}
```
So với lời giải của khóa (`ItemNotFound` không có dữ liệu, `DuplicateItem(Item)`): ở đây mọi lỗi **mang theo thông tin**, giúp thông báo cụ thể hơn ("**id 42** not found").

**`Display`: thông báo cho người dùng** (`{}`), còn `Debug` (`{:?}`) dành cho lập trình viên:
```rust
impl fmt::Display for InventoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InventoryError::ItemNotFound(id) => write!(f, "item with id {id} not found"),
            InventoryError::DuplicateItem(name) => write!(f, "item '{name}' already exists"),
            InventoryError::InsufficientStock { id, requested, available } => write!(
                f, "not enough stock for item {id}: requested {requested}, available {available}"
            ),
            ...
        }
    }
}

impl std::error::Error for InventoryError {}   // "đây là một kiểu lỗi chuẩn"
```

### 5. SAU: mọi method trả `Result`
| Method | Trước | Sau |
|---|---|---|
| `add_item` | `()` + panic khi trùng | `Result<u32, InventoryError>`: trả **id mới** |
| `update_item` | panic khi không có id | `Result<(), InventoryError>` |
| `delete_item` | panic khi không có id | `Result<Item, InventoryError>`: trả **món đã xóa** |
| `find_item` | panic khi không có tên | `Result<&Item, InventoryError>` |
| `list_items` | `Vec<&Item>` | `Result<Vec<&Item>, InventoryError>` (đề yêu cầu *mọi* method) |
| `sell` (bổ sung) | (không có) | `Result<u32, InventoryError>`: trả **số còn lại** |

Ba kỹ thuật chính:
```rust
// ① Option → Result: không tìm thấy thì thành lỗi cụ thể
self.items.remove(&id).ok_or(InventoryError::ItemNotFound(id))

// ② ? : lỗi thì trả về NGAY cho người gọi, không lỗi thì lấy giá trị ra
let item = self.items.get_mut(&id).ok_or(InventoryError::ItemNotFound(id))?;

// ③ return Err(..) sớm khi kiểm tra điều kiện
if qty > item.quantity {
    return Err(InventoryError::InsufficientStock { id, requested: qty, available: item.quantity });
}
```
`ok_or_else(|| ...)` (dùng trong `find_item`) chỉ tạo giá trị lỗi **khi thật sự cần**: tạo `String` tốn chi phí (cấp phát heap), nên không nên tạo sẵn khi không lỗi.

> 🔧 `update_item` dùng **let chain** (`if let Some(p) = price && (p.is_nan() || p < 0.0)`), viết được từ edition 2024: gộp `if let` với điều kiện `&&` trên một dòng.

### 6. `main` xử lý lỗi nhẹ nhàng
**Cách 1: `match` / `if let` từng thao tác.**
**Cách 2: gom vào một hàm `run() -> Result<(), InventoryError>` và dùng `?`**:
```rust
fn run(inventory: &mut Inventory) -> Result<(), InventoryError> {
    let laptop = inventory.add_item("Laptop", 10, 999.99)?;
    ...
    inventory.sell(phone, 50)?;      // ❌ lỗi → ? trả Err về ngay
    println!("(không bao giờ in)");
    Ok(())
}

if let Err(e) = run(&mut inventory) {
    println!("run() failed: {e}");   // báo lỗi, chương trình CHẠY TIẾP
}
```
```
           ?                ?               ? (Err)
 add_item ───► update ───► sell(3) ───► sell(50) ──╳──► return Err(InsufficientStock{..})
                                                         │
 main: if let Err(e) = run(..) ◄─────────────────────────┘   → in lỗi, dữ liệu còn nguyên
```

**Output thật** `cargo run -q -p s15_103_diy12_inventory`:
```
[1] Item added! (id 1)
[1] Error: item 'Laptop' already exists
[1] Error: invalid price -1 (must be >= 0)  (Debug: InvalidPrice(-1.0))
[1] Error: item with id 42 not found
[1] Error: item 'Business Laptop' not found
[1] Deleted: Item { id: 1, name: "Laptop", quantity: 10, price: 999.99 }
[run] added Laptop (id 1), Smartphone (id 2)
[run] sold 3 Gaming Laptop → 7 left
[run] Item { id: 1, name: "Gaming Laptop", quantity: 7, price: 1299.99 }
[run] Item { id: 2, name: "Smartphone", quantity: 20, price: 499.99 }
[2] run() failed: not enough stock for item 2: requested 50, available 20
[2] chương trình vẫn chạy tiếp, dữ liệu còn nguyên:
[2]   Item { id: 1, name: "Gaming Laptop", quantity: 7, price: 1299.99 }
[2]   Item { id: 2, name: "Smartphone", quantity: 20, price: 499.99 }
```
Mọi lỗi đều được in ra bằng câu dễ hiểu (nhờ `Display`), và sau lỗi chương trình **vẫn chạy tiếp, dữ liệu còn nguyên**.

### 7. Unit test cho từng đường lỗi
Mỗi variant lỗi có **ít nhất một test**. Test cuối kiểm chứng bản cũ thật sự panic (`#[should_panic]`, Bài 25):
```
running 9 tests
test tests::add_item_should_be_ok ... ok
test tests::sell_too_many_is_error_and_stock_unchanged ... ok
test tests::display_messages_are_meaningful ... ok
test tests::find_unknown_name_is_error ... ok
test tests::negative_price_is_error ... ok
test tests::delete_unknown_id_is_error_and_known_id_returns_item ... ok
test tests::update_unknown_id_is_error ... ok
test tests::add_duplicate_is_error ... ok
test tests::old_panic_version_panics - should panic ... ok
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
Test `sell_too_many_is_error_and_stock_unchanged` còn kiểm tra: khi lỗi thì **tồn kho không bị thay đổi một phần** (vẫn là 10).

### 8. Code đầy đủ
```rust
//! Exercise-diy-12: Inventory — thay panic! bằng Result + InventoryError
//!
//! Chạy bản Result (mặc định):   cargo run -q -p s15_103_diy12_inventory
//! Chạy bản panic (TRƯỚC khi sửa): cargo run -q -p s15_103_diy12_inventory -- panic
//! Chạy test:                      cargo test -p s15_103_diy12_inventory

use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
struct Item {
    id: u32,
    name: String,
    quantity: u32,
    price: f64,
}

// ════════════════════════════════════════════════════════════════════
// TRƯỚC: bản dùng panic! (dựng lại theo cấu trúc lời giải của khóa)
// ════════════════════════════════════════════════════════════════════
mod panic_version {
    use super::Item;
    use std::collections::HashMap;

    pub struct Inventory {
        items: HashMap<u32, Item>,
        next_item_id: u32,
    }

    impl Inventory {
        pub fn new() -> Self {
            Inventory {
                items: HashMap::new(),
                next_item_id: 1,
            }
        }

        pub fn add_item(&mut self, name: String, quantity: u32, price: f64) {
            if self.items.values().any(|item| item.name == name) {
                panic!("Item '{name}' already exists"); // ❌ dừng cả chương trình
            }
            let id = self.next_item_id;
            self.next_item_id += 1;
            self.items.insert(
                id,
                Item {
                    id,
                    name,
                    quantity,
                    price,
                },
            );
        }

        pub fn delete_item(&mut self, id: u32) {
            if self.items.remove(&id).is_none() {
                panic!("Item with id {id} not found"); // ❌
            }
        }
    }
}

// ════════════════════════════════════════════════════════════════════
// SAU: kiểu lỗi riêng + mọi method trả về Result
// ════════════════════════════════════════════════════════════════════

/// Mỗi variant tương ứng một chỗ panic! cũ, mang theo dữ liệu để báo lỗi rõ ràng
#[derive(Debug, PartialEq)]
enum InventoryError {
    ItemNotFound(u32),        // không có id này
    ItemNameNotFound(String), // không có tên này
    DuplicateItem(String),    // tên đã tồn tại
    InvalidPrice(f64),        // giá âm / NaN (bổ sung)
    InsufficientStock {
        // bán nhiều hơn số đang có (bổ sung)
        id: u32,
        requested: u32,
        available: u32,
    },
}

/// Display: thông báo cho NGƯỜI DÙNG đọc ({} thay vì {:?})
impl fmt::Display for InventoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InventoryError::ItemNotFound(id) => write!(f, "item with id {id} not found"),
            InventoryError::ItemNameNotFound(name) => write!(f, "item '{name}' not found"),
            InventoryError::DuplicateItem(name) => write!(f, "item '{name}' already exists"),
            InventoryError::InvalidPrice(p) => write!(f, "invalid price {p} (must be >= 0)"),
            InventoryError::InsufficientStock {
                id,
                requested,
                available,
            } => write!(
                f,
                "not enough stock for item {id}: requested {requested}, available {available}"
            ),
        }
    }
}

/// Đánh dấu đây là một kiểu lỗi chuẩn (dùng được với Box<dyn Error>, ...)
impl std::error::Error for InventoryError {}

struct Inventory {
    items: HashMap<u32, Item>,
    next_item_id: u32,
}

impl Inventory {
    fn new() -> Self {
        Inventory {
            items: HashMap::new(),
            next_item_id: 1,
        }
    }

    /// Thêm hàng → trả về id mới
    fn add_item(&mut self, name: &str, quantity: u32, price: f64) -> Result<u32, InventoryError> {
        if self.items.values().any(|item| item.name == name) {
            return Err(InventoryError::DuplicateItem(name.to_string()));
        }
        if price.is_nan() || price < 0.0 {
            return Err(InventoryError::InvalidPrice(price));
        }
        let id = self.next_item_id;
        self.next_item_id += 1;
        self.items.insert(
            id,
            Item {
                id,
                name: name.to_string(),
                quantity,
                price,
            },
        );
        Ok(id)
    }

    fn update_item(
        &mut self,
        id: u32,
        name: Option<&str>,
        quantity: Option<u32>,
        price: Option<f64>,
    ) -> Result<(), InventoryError> {
        if let Some(p) = price
            && (p.is_nan() || p < 0.0)
        {
            return Err(InventoryError::InvalidPrice(p));
        }
        let item = self
            .items
            .get_mut(&id)
            .ok_or(InventoryError::ItemNotFound(id))?; // Option → Result, rồi ? để trả lỗi sớm
        if let Some(name) = name {
            item.name = name.to_string();
        }
        if let Some(quantity) = quantity {
            item.quantity = quantity;
        }
        if let Some(price) = price {
            item.price = price;
        }
        Ok(())
    }

    /// Xóa → trả về món đã xóa
    fn delete_item(&mut self, id: u32) -> Result<Item, InventoryError> {
        self.items
            .remove(&id)
            .ok_or(InventoryError::ItemNotFound(id))
    }

    /// Bán hàng: trừ tồn kho (bổ sung)
    fn sell(&mut self, id: u32, qty: u32) -> Result<u32, InventoryError> {
        let item = self
            .items
            .get_mut(&id)
            .ok_or(InventoryError::ItemNotFound(id))?;
        if qty > item.quantity {
            return Err(InventoryError::InsufficientStock {
                id,
                requested: qty,
                available: item.quantity,
            });
        }
        item.quantity -= qty;
        Ok(item.quantity) // còn lại bao nhiêu
    }

    /// Liệt kê (sắp theo id để output ổn định — HashMap không có thứ tự)
    fn list_items(&self) -> Result<Vec<&Item>, InventoryError> {
        let mut v: Vec<&Item> = self.items.values().collect();
        v.sort_by_key(|item| item.id);
        Ok(v)
    }

    fn find_item(&self, name: &str) -> Result<&Item, InventoryError> {
        self.items
            .values()
            .find(|item| item.name == name)
            .ok_or_else(|| InventoryError::ItemNameNotFound(name.to_string()))
    }
}

/// Toàn bộ luồng chính — lỗi đầu tiên sẽ được `?` trả về cho main
fn run(inventory: &mut Inventory) -> Result<(), InventoryError> {
    let laptop = inventory.add_item("Laptop", 10, 999.99)?;
    let phone = inventory.add_item("Smartphone", 20, 499.99)?;
    println!("[run] added Laptop (id {laptop}), Smartphone (id {phone})");

    inventory.update_item(laptop, Some("Gaming Laptop"), None, Some(1299.99))?;
    let left = inventory.sell(laptop, 3)?;
    println!("[run] sold 3 Gaming Laptop → {left} left");

    for item in inventory.list_items()? {
        println!("[run] {item:?}");
    }

    inventory.sell(phone, 50)?; // ❌ lỗi ở đây → ? trả Err về ngay, các dòng sau không chạy
    println!("[run] (dòng này không bao giờ được in)");
    Ok(())
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("panic") {
        let mut inv = panic_version::Inventory::new();
        inv.add_item("Laptop".to_string(), 10, 999.99);
        println!("[panic] added Laptop");
        inv.delete_item(42); // id không tồn tại → panic, chương trình CHẾT
        println!("[panic] (dòng này không bao giờ được in)");
        return;
    }

    let mut inventory = Inventory::new();

    // ── 1. Xử lý từng lỗi bằng match / if let ──────────────────────
    match inventory.add_item("Laptop", 10, 999.99) {
        Ok(id) => println!("[1] Item added! (id {id})"),
        Err(e) => println!("[1] Error: {e}"),
    }
    match inventory.add_item("Laptop", 5, 899.99) {
        Ok(id) => println!("[1] Item added! (id {id})"),
        Err(e) => println!("[1] Error: {e}"), // Display
    }
    if let Err(e) = inventory.add_item("Mouse", 5, -1.0) {
        println!("[1] Error: {e}  (Debug: {e:?})");
    }
    if let Err(e) = inventory.delete_item(42) {
        println!("[1] Error: {e}");
    }
    match inventory.find_item("Business Laptop") {
        Ok(item) => println!("[1] Found: {item:?}"),
        Err(e) => println!("[1] Error: {e}"),
    }
    match inventory.delete_item(1) {
        Ok(item) => println!("[1] Deleted: {item:?}"),
        Err(e) => println!("[1] Error: {e}"),
    }

    // ── 2. Dùng ? trong một hàm trả Result ─────────────────────────
    let mut inventory = Inventory::new();
    if let Err(e) = run(&mut inventory) {
        println!("[2] run() failed: {e}");
        println!("[2] chương trình vẫn chạy tiếp, dữ liệu còn nguyên:");
        for item in inventory.list_items().unwrap_or_default() {
            println!("[2]   {item:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Inventory {
        let mut inv = Inventory::new();
        inv.add_item("Laptop", 10, 999.99).unwrap();
        inv
    }

    #[test]
    fn add_item_should_be_ok() {
        let mut inv = Inventory::new();
        assert_eq!(Ok(1), inv.add_item("Test Item", 10, 9.99));
    }

    #[test]
    fn add_duplicate_is_error() {
        let mut inv = sample();
        assert_eq!(
            Err(InventoryError::DuplicateItem("Laptop".to_string())),
            inv.add_item("Laptop", 1, 1.0)
        );
    }

    #[test]
    fn negative_price_is_error() {
        let mut inv = Inventory::new();
        assert_eq!(
            Err(InventoryError::InvalidPrice(-1.0)),
            inv.add_item("X", 1, -1.0)
        );
    }

    #[test]
    fn update_unknown_id_is_error() {
        let mut inv = sample();
        assert_eq!(
            Err(InventoryError::ItemNotFound(9)),
            inv.update_item(9, None, Some(1), None)
        );
    }

    #[test]
    fn delete_unknown_id_is_error_and_known_id_returns_item() {
        let mut inv = sample();
        assert_eq!(Err(InventoryError::ItemNotFound(9)), inv.delete_item(9));
        assert_eq!("Laptop", inv.delete_item(1).unwrap().name);
    }

    #[test]
    fn find_unknown_name_is_error() {
        let inv = sample();
        assert_eq!(
            Err(InventoryError::ItemNameNotFound("Phone".to_string())),
            inv.find_item("Phone")
        );
    }

    #[test]
    fn sell_too_many_is_error_and_stock_unchanged() {
        let mut inv = sample();
        assert_eq!(
            Err(InventoryError::InsufficientStock {
                id: 1,
                requested: 11,
                available: 10
            }),
            inv.sell(1, 11)
        );
        assert_eq!(10, inv.find_item("Laptop").unwrap().quantity);
        assert_eq!(Ok(7), inv.sell(1, 3));
    }

    #[test]
    fn display_messages_are_meaningful() {
        let e = InventoryError::InsufficientStock {
            id: 1,
            requested: 5,
            available: 2,
        };
        assert_eq!(
            "not enough stock for item 1: requested 5, available 2",
            e.to_string()
        );
    }

    #[test]
    #[should_panic(expected = "Item with id 42 not found")]
    fn old_panic_version_panics() {
        let mut inv = panic_version::Inventory::new();
        inv.delete_item(42);
    }
}
```

### 9. 🆚 So với C
```c
typedef enum { INV_OK = 0, INV_NOT_FOUND = -1, INV_DUPLICATE = -2, INV_NO_STOCK = -3 } inv_err_t;

inv_err_t inventory_sell(inventory_t *inv, uint32_t id, uint32_t qty, uint32_t *left_out);

inventory_sell(&inv, 2, 50, &left);          // ❌ bỏ qua mã lỗi → compile im lặng
printf("%u left\n", left);                   // ❌ left là rác vì hàm đã lỗi
```
| | C (mã trả về) | Rust (`Result<T, InventoryError>`) |
|---|---|---|
| Thông tin lỗi | Chỉ một số âm, chi tiết (id nào, còn bao nhiêu) bị mất | Variant mang dữ liệu: `InsufficientStock { id, requested, available }` |
| Quên kiểm tra | Im lặng | ⚠️ `unused Result that must be used` |
| Kết quả khi lỗi | Con trỏ out chứa rác | Không có `Ok(v)` thì không lấy được `v` |
| Lan truyền lỗi | `if (err) return err;` lặp đi lặp lại | `?` |
| Thông báo | Tự viết bảng `strerror` | `impl Display` |

> 💡 **Embedded:** firmware **không được panic** chỉ vì **dữ liệu đầu vào sai** (lệnh gõ nhầm qua UART, gói tin BLE hỏng, id không tồn tại). Panic trên MCU thường nghĩa là **reset / treo**, và thiết bị ngừng hoạt động.
> - Quy tắc: **lỗi do bên ngoài** (input, cảm biến, bus) → trả `Result` và **báo lại** (gửi `ERR: item with id 42 not found\r\n` qua UART, bật LED lỗi). Chỉ **lỗi lập trình** không thể xảy ra (bất biến bị vi phạm) mới `panic!`.
> - `enum` lỗi có dữ liệu ánh xạ tự nhiên sang **mã lỗi trong giao thức** (vd mỗi variant thành một byte mã lỗi trong frame trả lời).

### ❓ Quiz
**Câu 1.** Vì sao không nên dùng `panic!` khi người dùng nhập id không tồn tại?
A. Vì panic chậm  B. Vì đó là lỗi có thể xảy ra bình thường: nên báo lỗi và chạy tiếp, không làm chết chương trình

**Câu 2.** `self.items.remove(&id).ok_or(InventoryError::ItemNotFound(id))` làm gì?
A. Đổi `Option<Item>` thành `Result<Item, InventoryError>`  B. Xóa mọi phần tử

**Câu 3.** Trong `run()`, dòng `inventory.sell(phone, 50)?;` gặp lỗi thì sao?
A. Panic  B. `run()` trả `Err(..)` ngay, các dòng sau không chạy

**Câu 4.** Vì sao cần `impl Display` cho `InventoryError`?
A. Để in `{e}` ra câu dễ đọc cho người dùng  B. Bắt buộc mới compile được `Result`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Panic dành cho lỗi lập trình, không dành cho input sai |
| 2 | **A** | `None` thành `Err(ItemNotFound(id))` |
| 3 | **B** | `?` = "lỗi thì return Err" |
| 4 | **A** | `Result` không đòi `Display`, nhưng thông báo cho người dùng cần nó (`{:?}` chỉ để debug) |

### 📌 Tóm tắt
| Bước refactor | Nhớ gì |
|---|---|
| ① Liệt kê mọi `panic!` | Mỗi cái trở thành **một variant** của `InventoryError` (kèm dữ liệu) |
| ② `impl Display` + `impl Error` | Thông báo dễ đọc (`{e}`), là kiểu lỗi chuẩn |
| ③ Đổi chữ ký method | `-> Result<T, InventoryError>` · trả giá trị có ích trong `Ok` (id mới, món đã xóa, số còn lại) |
| ④ Thân method | `.ok_or(..)` / `.ok_or_else(..)` · `?` · `return Err(..)` sớm |
| ⑤ Người gọi | `match` / `if let Err(e)` · hoặc gom vào `fn run() -> Result<..>` + `?` |
| ⑥ Test | Mỗi đường lỗi một test · kiểm tra dữ liệu không bị hỏng khi lỗi |
| Embedded | Input sai từ bên ngoài → **không panic**, trả `Result` và báo lỗi |

---

## 🏁 Tổng kết Section 15: Error handling

| Chủ đề | Nhớ gì |
|---|---|
| 2 loại lỗi | **Khôi phục được** → trả `Result<T, E>` · **không khôi phục được** (bug, vi phạm điều kiện) → `panic!` |
| `Result` | `Ok(T)` / `Err(E)` · `#[must_use]`: bỏ qua thì bị cảnh báo · xử lý bằng `match`, `if let` |
| Enum lỗi riêng | `enum MyError { A, B(u8), C { .. } }` + `impl Display` (+ `impl std::error::Error`) · `derive(Debug, PartialEq)` để test |
| Toán tử `?` | `Ok`/`Some` → lấy giá trị · `Err`/`None` → `return` sớm · hàm phải trả `Result`/`Option` · `main() -> Result<(), E>` (lỗi in `Error: ...`, exit code 1) |
| `Option` → `Result` | `ok_or(e)` (luôn tính `e`) / `ok_or_else(\|\| e)` (chỉ tính khi `None`) · ngược lại: `.ok()` |
| Lấy giá trị | `unwrap` / `expect("vì sao chắc chắn có")` → panic nếu lỗi · `unwrap_or`, `unwrap_or_else`, `unwrap_or_default` không panic · `unwrap_err` (dùng trong test) |
| Lỗi thư viện chuẩn | `io::Error` + `ErrorKind` (thông báo phụ thuộc hệ điều hành, hãy dựa vào `kind()`) · `ParseIntError` + `IntErrorKind` (`#[non_exhaustive]` → cần nhánh `_`) · `TryFromIntError`, `AddrParseError`, `fmt::Error` |
| Đổi kiểu lỗi | `.map_err(\|e\| ...)` thủ công · `?` **tự đổi** khi có `impl From<E1> for E2` · không tự viết được `From` giữa 2 kiểu ngoài crate (orphan rule) |
| So với C | C: mã lỗi trả về + `errno`, dễ bị lờ đi · Rust: lỗi là **giá trị có kiểu**, compiler bắt phải xử lý |
| Embedded | Firmware **không nên panic** khi nhận dữ liệu sai: trả `Result` · enum lỗi cho driver (`I2cError`) + `From` để `?` tự đổi · panic thì gọi `panic_handler` (thường reset) |

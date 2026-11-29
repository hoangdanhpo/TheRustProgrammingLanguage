# Section 7: Decision making

> ⚠️ Tên section **tạm đặt** theo PDF (`rust-part-1-...pdf` trang 145: "Decision making in Rust"). Nếu tên trên Udemy khác thì sửa lại.
>
> Slide: `rust-part-1-...pdf` trang 145–160.

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 32 | Using if..else as statements and expressions | [Bài 32](#bài-32-using-ifelse-as-statements-and-expressions) | [s07_32_if_else](../projects/s07_32_if_else/src/main.rs) |
| 33 | The 'match' statement | [Bài 33](#bài-33-the-match-statement) | [s07_33_match](../projects/s07_33_match/src/main.rs) |
| 34 | Exercise-diy-6 | [Bài 34](#bài-34-exercise-diy-6-xếp-loại-điểm) | [s07_34_diy6_grades](../exercises/s07_34_diy6_grades/src/main.rs) |
| 35 | Using if..else if..else and if let..else if let..else | [Bài 35](#bài-35-using-ifelse-ifelse-and-if-letelse-if-letelse) | [s07_35_if_let](../projects/s07_35_if_let/src/main.rs) |
| 36 | Comparison and logical operators | [Bài 36](#bài-36-comparison-and-logical-operators) | [s07_36_comparison_logical](../projects/s07_36_comparison_logical/src/main.rs) |
| 37 | Bitwise operators | [Bài 37](#bài-37-bitwise-operators) | [s07_37_bitwise](../projects/s07_37_bitwise/src/main.rs) |
| 38 | Exercise-diy-6.2 | [Bài 38](#bài-38-exercise-diy-62-rgba8888--rgb565) | [s07_38_diy6_2_rgb565](../exercises/s07_38_diy6_2_rgb565/src/main.rs) |

➡️ [Tổng kết Section 7](#-tổng-kết-section-7-decision-making)

**Bức tranh chung** (slide trang 146): Rust có 2 công cụ ra quyết định chính:

| Công cụ | Dùng để |
|---|---|
| **`if`** (`if..else`, `if..else if..else`, `if let`) | Thực thi có điều kiện |
| **`match`** | **So khớp mẫu** (pattern matching). Mạnh hơn nhiều so với một chuỗi `if` |

---

## Bài 32: Using if..else as statements and expressions

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Viết `if..else` đúng cú pháp Rust: điều kiện là `bool`, không ngoặc tròn, bắt buộc `{ }`
- Phân biệt **statement** và **expression**
- Dùng `if..else` như **expression** để gán giá trị (thay toán tử 3 ngôi của C)
- Hiểu **unit type `()`** và vì sao một dấu `;` thừa làm giá trị biến thành `()`

### 1. `if..else` cơ bản
```rust
if expression {
    // chạy nếu expression là true
} else {
    // chạy nếu expression là false
}
```
```rust
let age = 10;
if age < 18 {
    println!("You cannot vote");
} else {
    println!("You can vote");
}
```
Giống C, **nhưng** có 3 điểm khác quan trọng (đã chạy thử):

| | C | Rust |
|---|---|---|
| Điều kiện | Số nguyên: khác 0 là true | **Bắt buộc `bool`**: `if age` → ⛔ `error[E0308]: mismatched types — expected 'bool', found integer` |
| Ngoặc tròn quanh điều kiện | **Bắt buộc**: `if (age < 18)` | **Không dùng**: `if (age < 18)` → ⚠️ `warning: unnecessary parentheses around 'if' condition` |
| `{ }` khi chỉ có 1 lệnh | Có thể bỏ | **Bắt buộc**: `if age < 18 println!(..)` → ⛔ `error: expected '{', found 'println'` |
| `else` | Tùy chọn | Tùy chọn |

> 💡 **Embedded / an toàn:** việc bắt buộc `{ }` loại bỏ cả một nhóm bug kinh điển trong C, như lỗi **"goto fail"** nổi tiếng của Apple (2014): thêm một dòng vào `if` không có ngoặc nhọn → dòng thứ hai **luôn chạy**. MISRA C cũng bắt buộc `{ }` vì lý do này. Rust biến quy tắc đó thành **cú pháp**.

### 2. Statement vs Expression (nhắc lại Bài 20, slide trang 148)
| | Statement | Expression |
|---|---|---|
| Là gì | Câu lệnh, **làm** một việc | Biểu thức, **tính ra một giá trị** |
| Dấu hiệu | Kết thúc bằng `;` | Không có `;` ở cuối |
| Ví dụ | `let age = 10;` · `println!(..);` | `age < 18` (→ `bool`) · `5` · `{ ... }` |

⭐ Trong Rust, **`if` và `match` cũng là expression**: chúng **trả về giá trị** được.

### 3. `if..else` là expression: gán giá trị trực tiếp
```rust
let message = if age < 18 {
    "You cannot vote"     // Note: no ; here
} else {
    "You can vote"        // Note: no ; here
};                        // Note: ; here  (kết thúc câu lệnh let)
println!("{}", message);
```
```
         let message =  if age < 18 { "You cannot vote" } else { "You can vote" } ;
                        └──────────────────── expression ────────────────────────┘
         └───────────────────────────── statement (let ...;) ──────────────────────┘
```
Quy tắc:
1. Giá trị của một nhánh = **expression cuối cùng** trong khối, **không có `;`**.
2. Trong nhánh có thể có **nhiều câu lệnh** trước đó:
   ```rust
   let fee = if age < 18 {
       println!("this is if block");    // statement
       10                               // ← giá trị trả về
   } else {
       println!("this is else block");
       100
   };
   ```
3. Hai nhánh phải trả về **cùng kiểu**:
   ```rust
   let fee = if age < 18 { 10 } else { 4.5 };
   // ⛔ error[E0308]: `if` and `else` have incompatible types
   //    expected integer, found floating-point number
   ```
4. Dùng làm expression thì **phải có `else`** (bổ sung):
   ```rust
   let x = if age < 18 { 5 };
   // ⛔ error[E0317]: `if` may be missing an `else` clause
   //    note: `if` expressions without `else` evaluate to `()`
   ```
   Lý do: nếu điều kiện sai thì `x` nhận giá trị gì? Compiler không cho để trống.

🆚 **So với C:** C có **toán tử 3 ngôi** `?:` để làm việc này. Rust **không có** `?:` vì `if` đã là expression:
```c
const char *message = (age < 18) ? "You cannot vote" : "You can vote";   // C
```
```rust
let message = if age < 18 { "You cannot vote" } else { "You can vote" }; // Rust
```
Ưu điểm của Rust: mỗi nhánh có thể chứa **nhiều câu lệnh**, không chỉ một biểu thức như `?:`.

> 🔧 **Clippy `needless_bool`** (bổ sung): `let fan_on = if temp_c > 70 { true } else { false };` bị nhắc *"you can reduce it to: `temp_c > 70`"*. Phép so sánh **đã là `bool`**, không cần `if`.

### 4. ⚠️ Unit type `()`: khi lỡ thêm `;`
```rust
let message = if age < 18 {
    "You cannot vote";    // ; → thành statement → nhánh trả về ()
} else {
    "You can vote";       // ; → trả về ()
};
println!("{}", message);
// ⛔ error[E0277]: `()` doesn't implement `std::fmt::Display`
//    note: in format strings you may be able to use `{:?}` ...
println!("{:?}", message);   // ()
```
Code **vẫn compile** (khi in bằng `{:?}`), nhưng `message` mang giá trị **`()`**.

**`()` (unit type / unit value)** (slide trang 151):
- Kiểu dữ liệu nguyên thủy, chỉ có **một giá trị duy nhất** là `()`.
- Nghĩa là **"không có giá trị có ý nghĩa"** (absence of value).
- Hàm không trả gì thực ra trả về `()` (Bài 20). Khối mà dòng cuối có `;` cũng có giá trị `()`.
- 🆚 Gần với `void` của C, nhưng `()` là **một giá trị thật**: gán được vào biến, in được bằng `{:?}`.

```
{ "You cannot vote" }     → giá trị: "You cannot vote"   (&str)
{ "You cannot vote"; }    → giá trị: ()                   (unit)
           ▲
           └── một dấu ; thay đổi kiểu của cả khối
```

> 🔑 **Giá trị của một khối = giá trị expression cuối cùng của nó.** Không có expression cuối (dòng cuối có `;`) thì giá trị là `()`.

### 5. 💻 Code đầy đủ
📄 [projects/s07_32_if_else/src/main.rs](../projects/s07_32_if_else/src/main.rs) · chạy: `cargo run -q -p s07_32_if_else`

```rust
//! Section 7 - Bài 32: Using if..else as statements and expressions
//! Chạy: cargo run -q -p s07_32_if_else
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. if..else cơ bản: điều kiện PHẢI là bool ──────────────────
    let age = 10;
    if age < 18 {
        println!("[1] You cannot vote");
    } else {
        println!("[1] You can vote");
    }
    // if age { ... }
    //     ⛔ error[E0308]: mismatched types — expected `bool`, found integer
    // if (age < 18) { ... }
    //     ⚠️ warning: unnecessary parentheses around `if` condition
    // if age < 18 println!("minor");
    //     ⛔ error: expected `{`, found `println`   (bắt buộc có { } dù chỉ 1 lệnh)

    // else là tùy chọn
    if age < 18 {
        println!("[1] (chỉ có if, không có else)");
    }

    // ── 2. if..else là EXPRESSION: trả về giá trị ───────────────────
    let message = if age < 18 {
        "You cannot vote" // không có ; → đây là giá trị của nhánh
    } else {
        "You can vote"
    }; // ; ở đây vì kết thúc câu lệnh `let`
    println!("[2] message = {message}");

    // Trong nhánh có thể có nhiều câu lệnh — giá trị là EXPRESSION CUỐI
    let fee = if age < 18 {
        println!("[2] this is if block");
        10
    } else {
        println!("[2] this is else block");
        100
    };
    println!("[2] fee = {fee}");
    // let fee = if age < 18 { 10 } else { 4.5 };
    //     ⛔ error[E0308]: `if` and `else` have incompatible types
    //        expected integer, found floating-point number

    // ── 3. Lỡ thêm ; → nhánh thành STATEMENT → giá trị là () ────────
    #[allow(clippy::let_unit_value, clippy::unused_unit)] // cố ý để xem giá trị ()
    let oops = if age < 18 {
        #[allow(path_statements, clippy::no_effect)]
        "You cannot vote"; // ; → statement → nhánh trả về ()
    } else {
        #[allow(path_statements, clippy::no_effect)]
        "You can vote";
    };
    // println!("{}", oops);
    //     ⛔ error[E0277]: `()` doesn't implement `std::fmt::Display`
    println!("[3] oops = {oops:?}  ← unit type: \"không có giá trị\"");

    // let x = if age < 18 { 5 };   (thiếu else khi dùng làm expression)
    //     ⛔ error[E0317]: `if` may be missing an `else` clause
    //        note: `if` expressions without `else` evaluate to `()`

    // ── 4. Thay cho toán tử 3 ngôi của C (bổ sung) ──────────────────
    let temp_c = 85;
    // let fan_on = if temp_c > 70 { true } else { false };
    //     🔧 clippy::needless_bool: "you can reduce it to: `temp_c > 70`"
    let fan_on = temp_c > 70; // phép so sánh ĐÃ là bool, không cần if
    let duty = if fan_on { 100 } else { 0 };
    println!("[4] temp = {temp_c}°C → fan_on = {fan_on}, duty = {duty}%");
}
```

**Output:**
```
[1] You cannot vote
[1] (chỉ có if, không có else)
[2] message = You cannot vote
[2] this is if block
[2] fee = 10
[3] oops = ()  ← unit type: "không có giá trị"
[4] temp = 85°C → fan_on = true, duty = 100%
```

### 🏋️ Bài tập
**Bài 1:** chuyển hàm C sau sang Rust:
```c
int max_of(int a, int b) { return (a > b) ? a : b; }
```
- **Lời giải:**
  ```rust
  fn max_of(a: i32, b: i32) -> i32 {
      if a > b { a } else { b }      // if là expression cuối của hàm → giá trị trả về
  }
  ```
  Output: `[32-1] max_of(3, 9) = 9, max_of(-1, -5) = -1`

**Bài 2 (embedded):** viết `fn battery_led(mv: u32) -> &'static str`: `>= 3900` → `"GREEN"`, `>= 3500` → `"YELLOW"`, còn lại → `"RED (blink)"`. Dùng `if` như expression.
- **Lời giải:**
  ```rust
  fn battery_led(mv: u32) -> &'static str {
      if mv >= 3900 {
          "GREEN"
      } else if mv >= 3500 {
          "YELLOW"
      } else {
          "RED (blink)"
      }
  }
  ```
  Output thật:
  ```
  [32-2] 4100 mV → GREEN
  [32-2] 3600 mV → YELLOW
  [32-2] 3300 mV → RED (blink)
  ```
  (`&'static str` = chuỗi cố định nằm sẵn trong binary, học kỹ ở phần lifetime.)

### ❓ Quiz
**Câu 1.** `let n = 3; if n { ... }` có compile không?
A. Có, vì 3 khác 0  B. Không: `expected bool, found integer`

**Câu 2.** `if (n > 0) { ... }` thì sao?
A. Lỗi compile  B. Compile được, nhưng có warning "unnecessary parentheses"

**Câu 3.** `let v = if ok { 1 } else { 2 };` thì `v` có kiểu gì?
A. `bool`  B. `i32`  C. `()`

**Câu 4.** `let v = if ok { 1; } else { 2; };` thì `v` là gì?
A. `1` hoặc `2`  B. `()`  C. Lỗi compile

**Câu 5.** `let v = if ok { 1 } else { "one" };`?
A. Compile được  B. ⛔ `if` and `else` have incompatible types

**Câu 6.** Rust có toán tử 3 ngôi `cond ? a : b` không?
A. Có  B. Không, dùng `if cond { a } else { b }`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Điều kiện phải là `bool` |
| 2 | **B** | Ngoặc tròn thừa chỉ là warning, nên bỏ |
| 3 | **B** | Số nguyên mặc định `i32` |
| 4 | **B** | Dấu `;` biến expression thành statement → khối có giá trị `()` |
| 5 | **B** | Hai nhánh phải cùng kiểu |
| 6 | **B** | `if` đã là expression nên không cần |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Cú pháp | `if cond { } else { }`: `cond` là **`bool`**, **không** ngoặc tròn, **bắt buộc** `{ }` |
| Expression | `if` trả về giá trị: `let x = if c { a } else { b };` (thay `?:` của C) |
| Quy tắc giá trị | Giá trị nhánh = expression cuối, **không `;`** · hai nhánh **cùng kiểu** · dùng làm giá trị thì phải có `else` |
| Unit `()` | "Không có giá trị". Dòng cuối có `;` thì khối trả về `()` · in bằng `{:?}` |

> 🔑 **Ý quan trọng nhất:** một dấu `;` quyết định khối **có giá trị** hay **là `()`**. Nắm được điều này là hiểu cách Rust trả giá trị từ `if`, `match` và hàm.

---

## Bài 33: The 'match' statement

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Viết `match` với nhiều **arm**, **catch-all `_`**, arm dạng block
- Hiểu vì sao `match` phải **exhaustive** (đủ mọi trường hợp) và lợi ích của nó
- Dùng **pattern** với tuple, mảng, **guard** (`if`), **`|`** (gộp pattern), range `a..=b`
- Dùng `match` như **expression**, và thay bằng `matches!` khi chỉ cần `true`/`false`

### 1. Cú pháp
```rust
match value {
    pattern => expression,     // ← một "arm"
    pattern => expression,
    ...
    _ => expression,           // catch-all: khớp MỌI giá trị (≈ default)
}
```
- `value` được so lần lượt **từ trên xuống** với từng pattern.
- Khớp pattern nào thì chạy code bên phải `=>` của arm đó, rồi **thoát khỏi `match`**.
- `_` là **catch-all pattern**: khớp mọi giá trị, dùng làm trường hợp mặc định.
- Dấu `,` cuối mỗi arm là bắt buộc (trừ arm dạng block `{ }`).

```rust
let x = 5;
match x {
    1 => println!("one"),
    2 => println!("two"),
    _ => println!("other"),
}
```

```
   x = 5
     │
     ▼
 ┌──────────┐ không  ┌──────────┐ không  ┌──────────┐
 │ 1 khớp?  │───────►│ 2 khớp?  │───────►│ _ (luôn  │──► println!("other") ──► thoát match
 └────┬─────┘        └────┬─────┘        │   khớp)  │
      │ có                │ có           └──────────┘
      ▼                   ▼
 println!("one")     println!("two")
      └───────► thoát match (KHÔNG rơi xuống arm dưới) ◄──────┘
```

🆚 **So với `switch` của C:** `match` chỉ **hơi giống** `switch` về ý tưởng. Giảng viên nói đây là "phép so sánh rất kém", vì `match` mạnh hơn nhiều:

| | C `switch` | Rust `match` |
|---|---|---|
| Kiểu giá trị | **Chỉ số nguyên** (và enum, char) | **Mọi kiểu**: số, tuple, mảng, chuỗi, enum, struct... |
| Rơi xuống case dưới (fall-through) | **Có** nếu quên `break` → bug kinh điển | **Không bao giờ**: không cần `break` |
| Bỏ sót trường hợp | Compile bình thường (chỉ cảnh báo với `-Wswitch` cho enum, và mất cảnh báo khi có `default`) | ⛔ **Lỗi compile** (exhaustive) |
| Gộp nhiều giá trị | Xếp nhiều `case` liền nhau (dựa vào fall-through) | `1 \| 2 \| 3 =>` |
| Khoảng giá trị | Không có (GCC có extension `case 1 ... 5:`) | `1..=5 =>` |
| Điều kiện phụ | Không có | **Guard**: `x if x < 0 =>` |
| Trả về giá trị | Không (là statement) | **Có** (là expression) |

### 2. ⭐ `match` là exhaustive: phải xử lý MỌI trường hợp
```rust
let x: u8 = 5;
match x {
    1 => println!("one"),
    2 => println!("two"),
}
// ⛔ error[E0004]: non-exhaustive patterns: `0_u8` and `3_u8..=u8::MAX` not covered
```
`u8` có 256 giá trị (0..=255) nên `match` phải phủ **cả 256**. Compiler còn **chỉ ra chính xác** các giá trị bị thiếu: `0` và `3..=255`.

Với `let x = 5;` (kiểu `i32`): `non-exhaustive patterns: 'i32::MIN..=0_i32' and '3_i32..=i32::MAX' not covered`.

Cách sửa: thêm arm **`_ =>`** (catch-all).

> 💡 **Embedded: đây là tính năng "vàng"** cho **state machine**. Khi thêm trạng thái mới vào `enum State` mà quên xử lý trong một `match` nào đó (không có `_`), compiler báo ngay (đã chạy thử):
> ```
> error[E0004]: non-exhaustive patterns: `State::Error` not covered
> ```
> Trong C, `switch (state)` có `default:` thì **không có cảnh báo nào**, và trạng thái mới âm thầm rơi vào `default`. Đây là bug rất khó tìm trong firmware.
>
> **Mẹo:** với enum, **tránh dùng `_`** nếu có thể, để compiler giữ vai trò kiểm tra hộ bạn.

### 3. Arm dạng block: nhiều câu lệnh
```rust
match x {
    1 => {
        println!("one");
        println!("...");     // nhiều câu lệnh, có ; như bình thường
    }                        // không cần dấu , sau block
    _ => {
        println!("Something else");
    }
}
```

### 4. Pattern với tuple + guard
**Đề** (slide trang 154): kiểm tra tuple `point`:
- Phần tử thứ 2 **âm** → in thông báo, làm "action 1"
- **Cả hai bằng 0** → in thông báo, làm "action 2"
- Còn lại → "All fine"

> **Tuple** (xem trước, học kỹ sau): nhóm vài giá trị (có thể khác kiểu) thành một: `let point = (3, -7);`. Giống `struct` của C nhưng **không đặt tên** cho từng phần tử.

```rust
let point = (3, -7);
match point {
    (x, y) if y < 0 => println!("second item is negative ({y}) → action 1"),
    (0, 0) => println!("both items are zero → action 2"),
    _ => println!("All fine"),
}
```
- **`(x, y)`**: pattern **tách** tuple: `x = 3`, `y = -7` (biến tạm, chỉ sống trong arm đó).
- **`if y < 0`**: **match guard**. Pattern khớp **và** guard đúng thì mới chạy arm.
- **`(0, 0)`**: so khớp với **giá trị cụ thể**.

Hai lỗi gặp trong bài (đã chạy thử):
| Code | Kết quả | Sửa |
|---|---|---|
| `(x, y) if y < 0` mà không dùng `x` | ⚠️ `warning: unused variable: 'x'` | Dùng **`_`** (không quan tâm): `(_, y) if y < 0` |
| `0 => ...` | ⛔ `error[E0308]: mismatched types — expected '({integer}, {integer})', found integer` | Pattern phải **cùng kiểu** với giá trị: `(0, 0)` |

### 5. `match` là expression + gộp pattern bằng `|`
**Đề** (slide trang 155): mảng 4 phần tử có số âm không? Gán kết quả vào `invalid_array`.
```rust
let array1 = [1, -2, 3, 4];
let invalid_array = match array1 {
    [n, _, _, _] | [_, n, _, _] | [_, _, n, _] | [_, _, _, n] if n < 0 => true,
    _ => false,
};   // ← ; kết thúc câu lệnh let
```
- **Array pattern** `[n, _, _, _]`: lấy phần tử đầu vào `n`, bỏ qua phần còn lại.
- **`|`** (pipe / vertical bar, slide trang 156): **gộp nhiều pattern** cho cùng một arm, thay vì viết 4 arm giống nhau.
- **Guard `if n < 0`** áp dụng cho **cả nhóm** `|`. Rust thử từng pattern trong nhóm, cái nào khớp mà guard đúng thì arm đó chạy.
- `match` ở đây là **expression**: `true`/`false` là giá trị cuối của arm, không có `;`.

> 🔧 **Clippy `match_like_matches_macro`:** *"match expression looks like `matches!` macro"*. Một `match` chỉ trả `true`/`false` nên viết bằng **`matches!`**:
> ```rust
> let invalid_array = matches!(
>     array1,                                                       // ① expression cần kiểm tra
>     [n, _, _, _] | [_, n, _, _] | [_, _, n, _] | [_, _, _, n] if n < 0   // ② pattern (kèm guard)
> );
> ```
> `matches!(expression, pattern)` trả `true` nếu khớp, `false` nếu không (slide trang 116). Dùng khi **chỉ cần kết quả `bool`**.

### 6. Range pattern + `match` để xử lý byte nhận được (bổ sung, embedded)
```rust
let action = match rx_byte {
    b'1' => "LED ON",
    b'0' => "LED OFF",
    b'?' => "SEND STATUS",
    0x00..=0x1F | 0x7F => "control char → ignore",   // khoảng + gộp
    _ => "unknown command",
};
```
🆚 C:
```c
switch (rx_byte) {
    case '1': led_on(); break;
    case '0': led_off(); break;       // quên break → rơi xuống case dưới!
    default: if (rx_byte < 0x20 || rx_byte == 0x7F) { /* ignore */ } break;
}
```

### 7. 💻 Code đầy đủ
📄 [projects/s07_33_match/src/main.rs](../projects/s07_33_match/src/main.rs) · chạy: `cargo run -q -p s07_33_match`

```rust
//! Section 7 - Bài 33: The 'match' statement
//! Chạy: cargo run -q -p s07_33_match
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Cú pháp cơ bản + catch-all `_` ───────────────────────────
    for x in [1_u8, 2, 5] {
        match x {
            1 => println!("[1] {x} → one"),
            2 => println!("[1] {x} → two"),
            _ => println!("[1] {x} → Something else"), // catch-all (≈ default)
        }
    }
    // Thiếu `_`:
    //     ⛔ error[E0004]: non-exhaustive patterns: `0_u8` and `3_u8..=u8::MAX` not covered

    // ── 2. Arm dạng block: nhiều câu lệnh, không cần dấu , ──────────
    let x = 2;
    match x {
        1 => {
            println!("[2] one");
            println!("[2] (arm 1, câu lệnh thứ 2)");
        }
        2 => {
            println!("[2] two");
            println!("[2] (arm 2, câu lệnh thứ 2)");
        }
        _ => {
            println!("[2] Something else");
        }
    }

    // ── 3. Ví dụ tuple: pattern + guard (if) ────────────────────────
    for point in [(3, -7), (0, 0), (3, 3)] {
        match point {
            (_, y) if y < 0 => {
                // `_` = không quan tâm phần tử đầu
                println!("[3] {point:?}: The second item is negative ({y}) → take action 1");
            }
            (0, 0) => println!("[3] {point:?}: Both items are zero → take action 2"),
            _ => println!("[3] {point:?}: All fine"),
        }
    }
    // (x, y) if y < 0 => ...   (x không dùng tới)
    //     ⚠️ warning: unused variable: `x`  → đổi thành `_` hoặc `_x`
    // 0 => ...                 (pattern phải CÙNG KIỂU với giá trị)
    //     ⛔ error[E0308]: mismatched types — expected `({integer}, {integer})`, found integer

    // ── 4. match là EXPRESSION + gộp arm bằng `|` ───────────────────
    for array1 in [[1, 2, 3, 4], [1, -2, 3, 4]] {
        #[allow(clippy::match_like_matches_macro)] // giữ dạng match như bài giảng
        let invalid_array = match array1 {
            [n, _, _, _] | [_, n, _, _] | [_, _, n, _] | [_, _, _, n] if n < 0 => true,
            _ => false,
        };
        if invalid_array {
            println!("[4] {array1:?}: Array is invalid");
        } else {
            println!("[4] {array1:?}: Array is valid");
        }

        // 🔧 Clippy: "match expression looks like `matches!` macro"
        let invalid_array2 = matches!(
            array1,
            [n, _, _, _] | [_, n, _, _] | [_, _, n, _] | [_, _, _, n] if n < 0
        );
        println!("[4] matches!(...) = {invalid_array2}");
    }

    // ── 5. Bổ sung: range pattern + gán giá trị (embedded) ──────────
    for rx_byte in [b'1', b'0', b'?', 0x7F] {
        let action = match rx_byte {
            b'1' => "LED ON",
            b'0' => "LED OFF",
            b'?' => "SEND STATUS",
            0x00..=0x1F | 0x7F => "control char → ignore",
            _ => "unknown command",
        };
        println!("[5] rx = {rx_byte:#04X} → {action}");
    }

    // ── 6. Bổ sung: state machine với enum — match PHẢI đủ mọi trạng thái ─
    let mut state = State::Idle;
    for _ in 0..4 {
        state = match state {
            State::Idle => State::Measuring,
            State::Measuring => State::Sending,
            State::Sending => State::Idle,
            // Thêm State::Error vào enum mà quên xử lý ở đây
            //     ⛔ error[E0004]: non-exhaustive patterns: `State::Error` not covered
        };
        println!("[6] state → {state:?}");
    }
}

#[derive(Debug)]
enum State {
    Idle,
    Measuring,
    Sending,
}
```

**Output:**
```
[1] 1 → one
[1] 2 → two
[1] 5 → Something else
[2] two
[2] (arm 2, câu lệnh thứ 2)
[3] (3, -7): The second item is negative (-7) → take action 1
[3] (0, 0): Both items are zero → take action 2
[3] (3, 3): All fine
[4] [1, 2, 3, 4]: Array is valid
[4] matches!(...) = false
[4] [1, -2, 3, 4]: Array is invalid
[4] matches!(...) = true
[5] rx = 0x31 → LED ON
[5] rx = 0x30 → LED OFF
[5] rx = 0x3F → SEND STATUS
[5] rx = 0x7F → control char → ignore
[6] state → Measuring
[6] state → Sending
[6] state → Idle
[6] state → Measuring
```

### 🏋️ Bài tập
**Bài 1** (slide trang 170): với mỗi số trong mảng, dùng `match` để in `"negative"` nếu âm, `"even"` nếu chẵn, `"odd"` nếu lẻ.
- **Gợi ý:** dùng guard. **Thứ tự arm quan trọng**: kiểm tra âm **trước**, nếu không thì `-4` sẽ rơi vào "even".
- **Lời giải:**
  ```rust
  fn classify(n: i32) -> &'static str {
      match n {
          n if n < 0 => "negative",
          n if n % 2 == 0 => "even",
          _ => "odd",
      }
  }
  ```
  Output thật:
  ```
  [33-1] 4 → even
  [33-1] 7 → odd
  [33-1] -3 → negative
  [33-1] 0 → even
  ```

**Bài 2 (embedded):** xử lý lệnh 1 byte qua UART: `'R'` hoặc `'r'` → `"reset"`, `'0'..='9'` → `"set level"`, `'?'` → `"status"`, còn lại → `"unknown"`.
- **Lời giải:**
  ```rust
  fn handle_cmd(byte: u8) -> &'static str {
      match byte {
          b'R' | b'r' => "reset",
          b'0'..=b'9' => "set level",
          b'?' => "status",
          _ => "unknown",
      }
  }
  ```
  Output thật:
  ```
  [33-2] 'R' → reset
  [33-2] '5' → set level
  [33-2] '?' → status
  [33-2] 'x' → unknown
  ```

### ❓ Quiz
**Câu 1.** `let x: u8 = 5; match x { 1 => .., 2 => .. }` có compile không?
A. Có  B. Không: `non-exhaustive patterns: '0_u8' and '3_u8..=u8::MAX' not covered`

**Câu 2.** Một arm khớp thì chương trình có chạy tiếp arm bên dưới không?
A. Có, nếu không có `break`  B. Không bao giờ

**Câu 3.** `_` trong `match` nghĩa là gì?
A. Biến tên `_`  B. Catch-all: khớp mọi giá trị (≈ `default`)

**Câu 4.** `(x, y) if y < 0 =>`: phần `if y < 0` gọi là gì?
A. Guard  B. Range  C. Closure

**Câu 5.** `point` là tuple `(3, -7)`. Arm `0 => ...` thì sao?
A. Khớp khi cả hai bằng 0  B. ⛔ mismatched types: pattern phải là tuple

**Câu 6.** `1 | 2 | 3 => ...` nghĩa là gì?
A. Phép OR bit  B. Gộp 3 pattern vào một arm

**Câu 7.** Khi nào nên dùng `matches!`?
A. Khi `match` chỉ để trả về `true`/`false`  B. Khi có nhiều hơn 10 arm

**Câu 8 (embedded).** Vì sao với `enum State` nên hạn chế dùng `_` trong `match`?
A. Chạy chậm hơn  B. Để compiler báo lỗi khi thêm trạng thái mới mà quên xử lý

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `match` phải exhaustive |
| 2 | **B** | Không có fall-through, không cần `break` |
| 3 | **B** | Catch-all pattern |
| 4 | **A** | Match guard: điều kiện phụ |
| 5 | **B** | Kiểu pattern phải khớp kiểu giá trị |
| 6 | **B** | `\|` trong pattern là "hoặc" |
| 7 | **A** | Clippy `match_like_matches_macro` |
| 8 | **B** | `_` "nuốt" trạng thái mới, giống `default` của C |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Cú pháp | `match v { pattern => expr, ..., _ => expr }` · dấu `,` sau mỗi arm (trừ arm dạng block) |
| Không fall-through | Khớp một arm → chạy → **thoát**. Không có `break` |
| Exhaustive | Phải phủ **mọi** giá trị, thiếu là `E0004` · `_` = catch-all |
| Pattern | Giá trị `1` · tuple `(0, 0)` · mảng `[n, _, _, _]` · range `0..=9` · `_` bỏ qua · `\|` gộp |
| Guard | `pattern if điều_kiện =>` |
| Expression | `let r = match v { ... };` · chỉ cần `bool` thì dùng `matches!(v, pattern)` |
| So với `switch` | Mọi kiểu dữ liệu, không fall-through, bắt buộc đủ trường hợp, có guard/range/`\|`, trả về giá trị |

> 🔑 **Ý quan trọng nhất:** `match` + exhaustive = **compiler kiểm tra giúp bạn không quên trường hợp nào**. Với state machine trong firmware, đó là một lớp an toàn mà C `switch` không có.

---

## Bài 34: Exercise-diy-6: Xếp loại điểm

> 📝 Code: [exercises/s07_34_diy6_grades/src/main.rs](../exercises/s07_34_diy6_grades/src/main.rs) · chạy: `echo 85 | cargo run -q -p s07_34_diy6_grades` · test: `cargo test -p s07_34_diy6_grades`
> Lời giải của khóa: `niekiran-Rust/solutions/exercise-diy-6` (thư mục `exercise-diy-6-2` là bài khác: đổi màu RGBA8888 sang RGB565)

### 1. Đề bài
Đọc điểm của học sinh từ bàn phím, xếp loại bằng **2 cách**: ① `if..else if..else`, ② `match`.

| Điểm | Loại |
|---|---|
| 90–100 | A |
| 80–89 | B |
| 70–79 | C |
| 60–69 | D |
| Dưới 60 | F |

**Output mong muốn:**
```
Enter student's test score: 85
The student's grade is: B
```
Khung code có sẵn phần đọc `score: u32` (`input.trim().parse().expect("Invalid input")`) và một chỗ `//TODO`.

### 2. Kiến thức cần dùng
| Kiến thức | Bài |
|---|---|
| Đọc input, `trim`, `parse`, `expect` | 26 |
| `if..else if..else` | 35 |
| `match` + range pattern `a..=b` | 33 |
| Hàm trả về giá trị, `if`/`match` là expression | 20, 32 |
| Unit test, giá trị biên | 24–26 |

### 3. Lời giải
Tách logic thành 2 **hàm thuần** (nhận điểm, trả loại) để **test được** (Section 5). Trả về **`Option<char>`**: `Some('B')` nếu hợp lệ, `None` nếu điểm > 100 (`Option`: Bài 15).

**Cách 1: `if..else if`**: kiểm tra từ **cao xuống thấp**, mỗi nhánh chỉ cần **một** phép so sánh:
```rust
fn grade_if_else(score: u32) -> Option<char> {
    if score > 100 {
        None
    } else if score >= 90 {
        Some('A')          // tới đây chắc chắn score <= 100
    } else if score >= 80 {
        Some('B')          // tới đây chắc chắn score < 90
    } else if score >= 70 {
        Some('C')
    } else if score >= 60 {
        Some('D')
    } else {
        Some('F')
    }
}
```

**Cách 2: `match` + range pattern**:
```rust
fn grade_match(score: u32) -> Option<char> {
    match score {
        90..=100 => Some('A'),
        80..=89 => Some('B'),
        70..=79 => Some('C'),
        60..=69 => Some('D'),
        0..=59 => Some('F'),
        _ => None,              // 101..=u32::MAX
    }
}
```
Thiếu arm `_` thì compiler báo chính xác khoảng còn thiếu (đã chạy thử):
```
error[E0004]: non-exhaustive patterns: `101_u32..=u32::MAX` not covered
```

**So sánh với lời giải của khóa:**
| Lời giải của khóa | Ghi chú |
|---|---|
| `score >= 60 && score <= 69` | Viết đủ 2 vế. Clippy gợi ý `(60..=69).contains(&score)` (lint `manual_range_contains`, Bài 36) |
| `(60..=69).contains(&score)` | Dùng range + method `contains` |
| `match` + `0..=59`, `60..=69`... | Giống cách 2 ở trên |
| Hàm `print_grade` tự in | Khó test. Ở đây trả về giá trị để test được |

### 4. Unit test giá trị biên
```rust
const CASES: [(u32, Option<char>); 12] = [
    (0, Some('F')), (59, Some('F')), (60, Some('D')), (69, Some('D')),
    (70, Some('C')), (79, Some('C')), (80, Some('B')), (89, Some('B')),
    (90, Some('A')), (100, Some('A')), (101, None), (u32::MAX, None),
];
```
- Mỗi ranh giới giữa hai loại có **2 giá trị kề nhau** (`59`/`60`, `69`/`70`...). Lỗi off-by-one luôn nằm ở đây.
- Test thứ 3 kiểm tra **2 cách cho cùng kết quả** với mọi điểm từ 0 đến 200.

### 5. Code đầy đủ và output
```rust
//! Section 7 - Bài 34: Exercise-diy-6 — Xếp loại điểm (A/B/C/D/F)
//!
//! Đề: đọc điểm (u32) từ bàn phím, xếp loại bằng
//!     1) if..else if..else ladder   2) match
//!     90–100: A · 80–89: B · 70–79: C · 60–69: D · dưới 60: F
//!
//! Chạy:      echo 85 | cargo run -q -p s07_34_diy6_grades
//! Chạy test: cargo test -p s07_34_diy6_grades

use std::io;

fn main() {
    let mut input = String::new();

    println!("Enter student's test score(Valid score: 0 to 100):");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let score: u32 = input.trim().parse().expect("Invalid input");

    // Cách 1: if..else if
    match grade_if_else(score) {
        Some(grade) => println!("[if-else] The student's grade is: {grade}"),
        None => println!("[if-else] Score cannot be higher than 100"),
    }
    // Cách 2: match
    match grade_match(score) {
        Some(grade) => println!("[match]   The student's grade is: {grade}"),
        None => println!("[match]   Score cannot be higher than 100"),
    }
}

/// Cách 1: if..else if..else ladder — kiểm tra từ CAO xuống THẤP
/// Trả về None nếu điểm > 100 (không hợp lệ)
fn grade_if_else(score: u32) -> Option<char> {
    if score > 100 {
        None
    } else if score >= 90 {
        Some('A') // tới đây chắc chắn score <= 100
    } else if score >= 80 {
        Some('B') // tới đây chắc chắn score < 90
    } else if score >= 70 {
        Some('C')
    } else if score >= 60 {
        Some('D')
    } else {
        Some('F')
    }
}

/// Cách 2: match + range pattern (a..=b là khoảng ĐÓNG, gồm cả b)
fn grade_match(score: u32) -> Option<char> {
    match score {
        90..=100 => Some('A'),
        80..=89 => Some('B'),
        70..=79 => Some('C'),
        60..=69 => Some('D'),
        0..=59 => Some('F'),
        _ => None, // 101..=u32::MAX
    }
}

#[cfg(test)]
mod tests {
    use super::{grade_if_else, grade_match};

    /// (điểm, kết quả mong đợi) — tập trung vào GIÁ TRỊ BIÊN
    const CASES: [(u32, Option<char>); 12] = [
        (0, Some('F')),
        (59, Some('F')),
        (60, Some('D')),
        (69, Some('D')),
        (70, Some('C')),
        (79, Some('C')),
        (80, Some('B')),
        (89, Some('B')),
        (90, Some('A')),
        (100, Some('A')),
        (101, None),
        (u32::MAX, None),
    ];

    #[test]
    fn if_else_boundaries() {
        for (score, expected) in CASES {
            assert_eq!(expected, grade_if_else(score), "score = {score}");
        }
    }

    #[test]
    fn match_boundaries() {
        for (score, expected) in CASES {
            assert_eq!(expected, grade_match(score), "score = {score}");
        }
    }

    #[test]
    fn both_versions_agree_for_every_score() {
        for score in 0..=200 {
            assert_eq!(grade_if_else(score), grade_match(score), "score = {score}");
        }
    }
}
```

**Output** (chạy 4 lần với input qua pipe):
```
$ echo 85 | cargo run -q -p s07_34_diy6_grades
Enter student's test score(Valid score: 0 to 100):
[if-else] The student's grade is: B
[match]   The student's grade is: B
$ echo 100 | cargo run -q -p s07_34_diy6_grades
Enter student's test score(Valid score: 0 to 100):
[if-else] The student's grade is: A
[match]   The student's grade is: A
$ echo 59 | cargo run -q -p s07_34_diy6_grades
Enter student's test score(Valid score: 0 to 100):
[if-else] The student's grade is: F
[match]   The student's grade is: F
$ echo 101 | cargo run -q -p s07_34_diy6_grades
Enter student's test score(Valid score: 0 to 100):
[if-else] Score cannot be higher than 100
[match]   Score cannot be higher than 100
```

**Output** `cargo test -p s07_34_diy6_grades`:
```
running 3 tests
test tests::both_versions_agree_for_every_score ... ok
test tests::match_boundaries ... ok
test tests::if_else_boundaries ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

### 6. 🆚 So với C
```c
char grade(unsigned score) {
    switch (score) {                  // không dùng được khoảng (chuẩn C)
        case 90 ... 100: return 'A';  // ⚠️ GCC extension, không phải chuẩn C
        ...
    }
    if (score >= 90 && score <= 100) return 'A';   // chuẩn C: phải dùng if
    ...
    return '?';                       // quên dòng này → UB (hàm không trả giá trị)
}
```
| | C | Rust |
|---|---|---|
| Khoảng trong `switch` | Không có (chỉ có extension của GCC) | `90..=100 =>` chuẩn ngôn ngữ |
| Quên một khoảng | Không báo gì | ⛔ `E0004 ... not covered` |
| Quên `return` cuối hàm | UB (chỉ có warning) | ⛔ lỗi compile |
| Giá trị không hợp lệ | Trả ký tự đặc biệt `'?'` (dễ quên kiểm tra) | `Option`: buộc người gọi xử lý `None` |

### ❓ Quiz
**Câu 1.** Trong `match score { 90..=100 => .., ... }`, `90..=100` có gồm 100 không?
A. Có (`..=` là khoảng đóng)  B. Không

**Câu 2.** Vì sao test nên có cả `59` lẫn `60`?
A. Cho đủ số lượng  B. Đó là ranh giới F/D, nơi dễ bị lỗi off-by-one

**Câu 3.** Bỏ arm `_ => None` khỏi `grade_match` thì sao?
A. Chạy bình thường  B. ⛔ `non-exhaustive patterns: '101_u32..=u32::MAX' not covered`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | `a..=b` gồm cả `b`, `a..b` thì không |
| 2 | **B** | Kỹ thuật boundary value (Bài 24) |
| 3 | **B** | `u32` có giá trị tới 4 294 967 295, phải phủ hết |

---

## Bài 35: Using if..else if..else and if let..else if let..else

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Viết `if..else if..else` (ladder) và hiểu thứ tự đánh giá
- Hiểu `if let`: **`match` rút gọn khi chỉ quan tâm một pattern**
- Dùng `_` để bỏ qua và **`@`** để vừa kiểm tra khoảng vừa lấy giá trị
- Nối chuỗi `if let .. else if let .. else`

### 1. `if..else if..else` (ladder)
```rust
if expression1 {
    // expression1 đúng
} else if expression2 {
    // expression1 sai VÀ expression2 đúng
} else {
    // mọi điều kiện đều sai
}
```
- Các điều kiện được kiểm tra **từ trên xuống**. Gặp điều kiện **đúng đầu tiên** thì chạy khối đó và **bỏ qua phần còn lại**.
- `else` cuối là **tùy chọn**, nhưng nên có (kể cả để trống) để chắc chắn đã nghĩ tới trường hợp "còn lại".

```
temp = 72
  │
  ├─ temp >= 90 ? ── sai
  ├─ temp >= 70 ? ── ĐÚNG ──► "HIGH → fan 100%"  ──► bỏ qua các nhánh dưới
  ├─ temp >= 0  ?    (không kiểm tra)
  └─ else            (không kiểm tra)
```
⚠️ **Thứ tự quan trọng**: đặt `temp >= 0` lên đầu thì `95°C` cũng ra "NORMAL".

🆚 Giống hệt C `if / else if / else`, chỉ khác các quy tắc ở Bài 32 (điều kiện `bool`, không ngoặc tròn, bắt buộc `{ }`).

### 2. `if let`: `match` với MỘT pattern
```rust
if let PATTERN = VALUE {
    // VALUE khớp PATTERN
} else {
    // không khớp (else là tùy chọn)
}
```
- Chỉ **một dấu `=`** (không phải `==`): đây là **so khớp pattern**, không phải phép so sánh.
- Là **cách viết gọn** của `match` khi chỉ quan tâm **một** pattern, và **không cần exhaustive**.

```rust
let point = (0, 0);
let msg = if let (0, 0) = point {
    "Point is 0"
} else {
    "Point is not zero"
};
```
Tương đương:
```rust
match point {
    (0, 0) => "Point is 0",
    _ => "Point is not zero",
}
```
| `match` | `if let` |
|---|---|
| Nhiều pattern | **Một** pattern |
| Bắt buộc exhaustive | Không, phần còn lại vào `else` (hoặc bỏ qua) |
| Dùng khi | Cần xử lý **mọi** trường hợp | Chỉ quan tâm **một** trường hợp |

Pattern phải **cùng kiểu** với giá trị:
```rust
if let 0 = point { }
// ⛔ error[E0308]: mismatched types — expected `({integer}, {integer})`, found integer
```

> 🔧 Với pattern là **giá trị cố định** như `(0, 0)`, viết `if point == (0, 0)` cũng được. Clippy (nhóm pedantic, không bật mặc định) có lint `equatable_if_let` gợi ý cách này. `if let` thật sự cần thiết khi pattern **lấy giá trị ra** (`(_, y)`, `Some(x)`...), như các mục dưới.

### 3. `_` và `@`: bỏ qua và bind khi kiểm tra khoảng
Bài toán: phần tử thứ 2 của `point` có nằm trong khoảng 1..=4 không? Nếu có thì in nó ra.
```rust
if let (_, y @ 1..=4) = point {
    println!("y = {y} is within the range 1..=4");
} else {
    println!("y is out of range");
}
```
```
 pattern:  (  _  ,   y  @  1..=4  )
              │      │      │
              │      │      └── kiểm tra: phần tử 2 thuộc 1..=4 ?
              │      └── nếu đúng: gán giá trị đó vào biến y
              └── phần tử 1: không quan tâm
```
- `_`: bỏ qua phần tử đó (không tạo biến).
- **`@` (binding)**: vừa **kiểm tra** giá trị với một pattern (ở đây là khoảng `1..=4`), vừa **gán** nó vào biến `y` để dùng. Không có `@` thì chỉ kiểm tra được mà không lấy được giá trị.

⚠️ **Khoảng mở `1..4` trong pattern** (khác với bài giảng):
- Trong video, giảng viên viết `y @ 1..4` thì gặp lỗi *"exclusive range pattern syntax is experimental"*, nên phải dùng `1..=4`.
- Từ **Rust 1.80** (2024), exclusive range pattern **đã được ổn định**. Với Rust hiện tại (1.100), `y @ 1..4` **compile bình thường** (đã chạy thử).

| Pattern | Gồm | `y = 4`? |
|---|---|---|
| `1..=4` | 1, 2, 3, 4 | ✅ khớp |
| `1..4` | 1, 2, 3 | ❌ không khớp |

### 4. `if let .. else if let .. else`
```rust
if let (0, 0) = point {
    println!("at origin");
} else if let (0, y) = point {
    println!("on the y axis, y = {y}");
} else {
    println!("somewhere else");
}
```
Có thể trộn `if let` với `if` thường: `} else if point.0 > 10 {`.

### 5. 💡 Embedded (bổ sung)
**Lệnh nhận được dạng `(cmd, value)`**, kiểm tra khoảng giá trị hợp lệ:
```rust
if let (b'P', duty @ 0..=100) = (cmd, value) {
    set_pwm(duty);                                // chỉ chạy khi duty hợp lệ
} else if let (b'P', bad) = (cmd, value) {
    log("PWM duty {bad} out of range → ignored");
} else {
    log("cmd not handled");
}
```

**Xem trước: `if let Some(...)`**, cách dùng `if let` phổ biến nhất. Nhiều hàm trả `Option`: lấy byte từ FIFO có thể **không có** (FIFO rỗng):
```rust
if let Some(byte) = rx_fifo.pop() {   // pop() → Option<u8>
    process(byte);                    // chỉ chạy khi có dữ liệu
} else {
    // FIFO rỗng
}
```
🆚 C: `int c = fifo_pop(&fifo); if (c >= 0) { process((uint8_t)c); }`: dùng `-1` để báo "không có dữ liệu", rất dễ quên kiểm tra. Với `Option`, **không thể** dùng `byte` khi chưa kiểm tra.

### 6. 💻 Code đầy đủ
📄 [projects/s07_35_if_let/src/main.rs](../projects/s07_35_if_let/src/main.rs) · chạy: `cargo run -q -p s07_35_if_let`

```rust
//! Section 7 - Bài 35: Using if..else if..else and if let..else if let..else
//! Chạy: cargo run -q -p s07_35_if_let
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. if..else if..else ladder: đúng ĐẦU TIÊN thì chạy, bỏ phần còn lại ─
    for temp_c in [95, 72, 40, -5] {
        let level = if temp_c >= 90 {
            "CRITICAL → shutdown"
        } else if temp_c >= 70 {
            "HIGH → fan 100%"
        } else if temp_c >= 0 {
            "NORMAL"
        } else {
            "BELOW ZERO → heater on" // else cuối: bắt mọi trường hợp còn lại
        };
        println!("[1] {temp_c:>3}°C → {level}");
    }

    // ── 2. if let: match với MỘT pattern ────────────────────────────
    for point in [(0, 0), (3, 0)] {
        #[allow(clippy::equatable_if_let)]
        // giữ dạng `if let` như bài giảng (pedantic sẽ gợi ý `point == (0, 0)`)
        let msg = if let (0, 0) = point {
            "Point is 0"
        } else {
            "Point is not zero"
        };
        println!("[2] {point:?} → {msg}");
    }
    // if let 0 = point { ... }
    //     ⛔ error[E0308]: mismatched types — expected `({integer}, {integer})`, found integer

    // Tương đương với match:
    let point = (0, 0);
    match point {
        (0, 0) => println!("[2] (match) Point is 0"),
        _ => println!("[2] (match) Point is not zero"),
    }

    // ── 3. `@` binding: kiểm tra khoảng VÀ lấy giá trị ra ───────────
    for point in [(5, 3), (5, 4), (5, 9)] {
        if let (_, y @ 1..=4) = point {
            println!("[3] {point:?}: y = {y} is within the range 1..=4");
        } else {
            println!("[3] {point:?}: y is out of range 1..=4");
        }
    }
    // Khoảng MỞ (không gồm 4): bài giảng báo "exclusive range pattern syntax is experimental",
    // nhưng từ Rust 1.80 đã được ổn định → compile bình thường:
    for point in [(5, 3), (5, 4)] {
        if let (_, y @ 1..4) = point {
            println!("[3] {point:?}: y = {y} is within 1..4 (không gồm 4)");
        } else {
            println!("[3] {point:?}: y is out of 1..4");
        }
    }

    // ── 4. if let .. else if let .. else ────────────────────────────
    for point in [(0, 0), (0, 7), (2, 9)] {
        if let (0, 0) = point {
            println!("[4] {point:?}: at origin");
        } else if let (0, y) = point {
            println!("[4] {point:?}: on the y axis, y = {y}");
        } else {
            println!("[4] {point:?}: somewhere else");
        }
    }

    // ── 5. Embedded (bổ sung): lệnh nhận được dạng (cmd, value) ─────
    for (cmd, value) in [(b'P', 75_u8), (b'P', 150), (b'S', 0)] {
        if let (b'P', duty @ 0..=100) = (cmd, value) {
            println!("[5] PWM duty = {duty}%");
        } else if let (b'P', bad) = (cmd, value) {
            println!("[5] PWM duty {bad} out of range → ignored");
        } else {
            println!("[5] cmd {:?} not handled", cmd as char);
        }
    }

    // ── 6. Xem trước: if let Some(...) với Option (FIFO rỗng / có dữ liệu) ─
    let mut rx_fifo = vec![b'O', b'K']; // Vec: học sau
    for _ in 0..3 {
        if let Some(byte) = rx_fifo.pop() {
            println!("[6] got byte {:?}", byte as char);
        } else {
            println!("[6] FIFO empty");
        }
    }
}
```

**Output:**
```
[1]  95°C → CRITICAL → shutdown
[1]  72°C → HIGH → fan 100%
[1]  40°C → NORMAL
[1]  -5°C → BELOW ZERO → heater on
[2] (0, 0) → Point is 0
[2] (3, 0) → Point is not zero
[2] (match) Point is 0
[3] (5, 3): y = 3 is within the range 1..=4
[3] (5, 4): y = 4 is within the range 1..=4
[3] (5, 9): y is out of range 1..=4
[3] (5, 3): y = 3 is within 1..4 (không gồm 4)
[3] (5, 4): y is out of 1..4
[4] (0, 0): at origin
[4] (0, 7): on the y axis, y = 7
[4] (2, 9): somewhere else
[5] PWM duty = 75%
[5] PWM duty 150 out of range → ignored
[5] cmd 'S' not handled
[6] got byte 'K'
[6] got byte 'O'
[6] FIFO empty
```

### 🏋️ Bài tập
**Bài 1 (embedded):** dữ liệu cảm biến dạng `(sensor_id, value)`: `id = 1` là nhiệt độ (hợp lệ -40..=125), `id = 2` là độ ẩm (hợp lệ 0..=100). Dùng `if let .. else if let` với `@` để trả về thông báo.
- **Lời giải:**
  ```rust
  fn check_reading(reading: (u8, i16)) -> String {
      if let (1, t @ -40..=125) = reading {
          format!("temp sensor OK: {t}°C")
      } else if let (1, t) = reading {
          format!("temp sensor FAULT: {t} out of -40..=125")
      } else if let (2, h @ 0..=100) = reading {
          format!("humidity OK: {h}%")
      } else {
          format!("unknown sensor/value: {reading:?}")
      }
  }
  ```
  Output thật:
  ```
  [35-1] (1, 25) → temp sensor OK: 25°C
  [35-1] (1, 200) → temp sensor FAULT: 200 out of -40..=125
  [35-1] (2, 60) → humidity OK: 60%
  [35-1] (3, 1) → unknown sensor/value: (3, 1)
  ```
  Thứ tự quan trọng: `(1, t @ -40..=125)` phải đứng **trước** `(1, t)`, nếu không mọi giá trị nhiệt độ đều bị coi là FAULT.

**Bài 2:** viết lại Bài 1 bằng `match`. Có cần arm `_` không?
- **Lời giải:** có, vì `match` phải exhaustive. Arm `_ => format!("unknown ...")` thay cho `else` cuối. Các arm còn lại giữ nguyên pattern: `(1, t @ -40..=125) => ...`, `(1, t) => ...`, `(2, h @ 0..=100) => ...`.

### ❓ Quiz
**Câu 1.** Trong ladder `if / else if`, khi hai điều kiện cùng đúng thì nhánh nào chạy?
A. Cả hai  B. Nhánh đứng trước

**Câu 2.** `if let (0, 0) = point` dùng mấy dấu `=`?
A. Một  B. Hai

**Câu 3.** `if let` khác `match` ở điểm nào?
A. `if let` không cần exhaustive, chỉ quan tâm một pattern  B. `if let` nhanh hơn

**Câu 4.** `if let (_, y @ 1..=4) = (9, 4)`: `y` bằng bao nhiêu?
A. Không khớp  B. `y = 4`

**Câu 5.** Với Rust 1.100, `y @ 1..4` thì sao?
A. Lỗi "experimental"  B. Compile được, khoảng không gồm 4

**Câu 6.** `@` làm gì?
A. Lấy địa chỉ  B. Vừa kiểm tra pattern vừa gán giá trị khớp vào biến

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Điều kiện đúng đầu tiên thắng, phần còn lại bị bỏ qua |
| 2 | **A** | Đây là so khớp pattern, không phải `==` |
| 3 | **A** | `if let` = `match` một pattern + `_ => else` |
| 4 | **B** | `..=` gồm 4 |
| 5 | **B** | Đã ổn định từ Rust 1.80 |
| 6 | **B** | Binding: `tên @ pattern` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Ladder | `if / else if / else`: điều kiện **đúng đầu tiên** thắng · thứ tự quan trọng · nên có `else` cuối |
| `if let` | `if let PATTERN = VALUE { } else { }`: một dấu `=` · `match` một pattern, không cần exhaustive |
| `_` | Bỏ qua giá trị |
| `@` | `y @ 1..=4`: kiểm tra **và** gán |
| Range | `1..=4` gồm 4 · `1..4` không gồm 4 (dùng trong pattern được từ Rust 1.80) |
| Nối chuỗi | `if let .. else if let .. else` |
| Phổ biến nhất | `if let Some(x) = ...` với `Option` (sẽ gặp rất nhiều) |

> 🔑 **Ý quan trọng nhất:** `if let` dùng khi bạn chỉ quan tâm **một** hình dạng dữ liệu và cần **lấy giá trị bên trong** ra (`(_, y)`, `Some(byte)`). Cần xử lý mọi trường hợp thì dùng `match`.

---

## Bài 36: Comparison and logical operators

> Slide: `rust-part-1-...pdf` trang 160+.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng 6 toán tử so sánh và biết chúng dựa trên trait `PartialEq` / `PartialOrd`
- Biết so sánh `struct` bằng `#[derive(PartialEq, PartialOrd)]`
- Dùng 3 toán tử logic `!` `&&` `||`, hiểu **short-circuit**
- Phân biệt toán tử **logic** (trên `bool`) và **bitwise** (trên số nguyên): rất quan trọng trong embedded

### 1. Toán tử so sánh
**Binary operator** (2 toán hạng), **luôn trả về `bool`**:

| Toán tử | Tên | Trait |
|---|---|---|
| `==` | bằng | `PartialEq` |
| `!=` | khác | `PartialEq` |
| `>` | lớn hơn | `PartialOrd` |
| `<` | nhỏ hơn | `PartialOrd` |
| `>=` | lớn hơn hoặc bằng | `PartialOrd` |
| `<=` | nhỏ hơn hoặc bằng | `PartialOrd` |

```rust
let a = 10;
let b = 20;
let c = a == b;     // false
let c = b > a;      // true
if c { ... }        // lưu kết quả vào biến bool rồi dùng
```
Thường dùng trong điều kiện của `if`, `else if`, `while`.

**Hai vế phải cùng kiểu** (Bài 19):
```rust
5_u8 == 5_i32
// ⛔ error[E0308]: mismatched types — expected `u8`, found `i32`
5_u8 as i32 == 5_i32   // ✅ true
```

🆚 **So với C:**
| | C | Rust |
|---|---|---|
| Kết quả so sánh | `int` (0 hoặc 1) | **`bool`** |
| `if (x = 5)` (gõ nhầm `=`) | Compile được, **luôn đúng**, bug kinh điển | ⛔ lỗi: `x = 5` có kiểu `()`, không phải `bool` |
| So sánh `int` với `unsigned` | Tự đổi kiểu → `-1 < 1u` là **false** (Bài 19) | ⛔ lỗi kiểu, phải viết rõ `as` |

### 2. So sánh dựa trên trait: so sánh được `struct`
Phép `a == b` thực chất là gọi hàm của trait **`PartialEq`**, còn `a < b` gọi **`PartialOrd`** (giống phép `*` gọi trait `Mul`, Bài 13). Kiểu nguyên thủy đã có sẵn. **Kiểu tự định nghĩa** (struct) thì chưa:
```rust
struct P { x: i32 }
let a = P { x: 1 };
let b = P { x: 1 };
a == b
// ⛔ error[E0369]: binary operation `==` cannot be applied to type `P`
//    help: consider annotating `P` with `#[derive(PartialEq)]`
```
Sửa (xem trước phần struct):
```rust
#[derive(Debug, PartialEq, PartialOrd)]   // compiler tự sinh code so sánh
struct Version { major: u8, minor: u8 }

Version { major: 1, minor: 4 } < Version { major: 1, minor: 10 }   // true
```
`derive(PartialOrd)` so sánh **lần lượt theo thứ tự field**: `major` trước, bằng nhau thì so `minor`.

🆚 C: **không** so sánh được 2 struct bằng `==`. Phải tự viết hàm, hoặc dùng `memcmp` (nguy hiểm vì padding bytes có thể chứa rác).

**Số thực: `PartialEq` chứ không phải "Eq"** (bổ sung):
```
NaN == NaN → false     NaN < 1.0 → false     NaN > 1.0 → false
```
`NaN` không bằng **cả chính nó**, nên `f32`/`f64` chỉ có so sánh "partial" (một phần). Kiểm tra NaN bằng `x.is_nan()`, không dùng `x == f64::NAN`. (Giống IEEE 754 trong C.)

### 3. Toán tử logic: `!` `&&` `||`
| Toán tử | Tên | Loại |
|---|---|---|
| `!` | NOT | Unary (1 toán hạng) |
| `&&` | AND | Binary |
| `\|\|` | OR | Binary |

**Bảng chân trị** (output thật):
```
     A     |   B   | A && B | A || B |  !A
    false  | false | false  | false  | true
    false  | true  | false  | true   | true
    true   | false | false  | true   | false
    true   | true  | true   | true   | false
```

⭐ **Toán hạng PHẢI là `bool`** (khác C):
```rust
let c = a && 10;
// ⛔ error[E0308]: mismatched types — expected `bool`, found integer
if !x { }          // x là số
// ⛔ error[E0308]: mismatched types — expected `bool`, found integer
```
Kết hợp: `!(a && b)`, `!(a && b) || a`...

**Toán tử logic KHÔNG dựa trên trait**: hành vi cố định, **không overload được**. Toán tử so sánh thì định nghĩa được cho kiểu mới (qua `PartialEq`/`PartialOrd`).

### 4. Short-circuit evaluation (bổ sung)
Giống C: **vế phải có thể không được tính**:
- `false && X`: kết quả chắc chắn `false` → **không tính `X`**
- `true || X`: kết quả chắc chắn `true` → **không tính `X`**

Output thật (hàm `check()` in ra khi được gọi):
```
[5] false && check(..):
[5]   → false (check() không được gọi)
[5] true || check(..):
[5]   → true (check() không được gọi)
[5] true && check(..):
[5]   check() được gọi: vế phải của &&
[5]   → true
```
> 💡 Ứng dụng: `if idx < buf.len() && buf[idx] == b'\n'`: vế trái sai thì **không truy cập `buf[idx]`**, nên không panic.

### 5. ⚠️ Logic (`bool`) vs bitwise (số nguyên): quan trọng cho embedded (bổ sung)
| | Logic | Bitwise |
|---|---|---|
| Toán hạng | `bool` | Số nguyên (`u8`, `u32`...) |
| AND / OR | `&&` `\|\|` (có short-circuit) | `&` `\|` (tính từng bit) |
| NOT | `!b` | **`!x`** (đảo mọi bit). Rust **không có `~`** |
| XOR | (dùng `!=` hoặc `^`) | `^` |

```rust
!status        // status = 0b0000_0110 → 0b1111_1001
~status
// ⛔ error: `~` cannot be used as a unary operator — help: use `!` to perform bitwise not
```

**Cờ lỗi (fault flags):**
```rust
const OVER_TEMP: u8 = 1 << 0;
const OVER_CURRENT: u8 = 1 << 1;
const UNDER_VOLT: u8 = 1 << 2;

let status: u8 = OVER_CURRENT | UNDER_VOLT;      // | bitwise: bật 2 cờ
let over_current = status & OVER_CURRENT != 0;   // & bitwise → so sánh → bool
let any_fault = over_current || over_temp || status & UNDER_VOLT != 0;   // || logic trên bool
```
⚠️ **Thứ tự ưu tiên** (nhắc lại Bài 15): trong Rust `&` ưu tiên **cao hơn** `!=`, nên `status & MASK != 0` đúng ý `(status & MASK) != 0`. Trong **C thì ngược lại**: `status & MASK != 0` thành `status & (MASK != 0)`, là bug kinh điển. Khi viết C phải luôn thêm ngoặc.

🆚 C cho phép trộn: `if (status & OVER_CURRENT)` (số nguyên làm điều kiện), `if (a && 10)`. Rust bắt chuyển rõ sang `bool` bằng `!= 0`.

### 6. Kiểm tra khoảng (range check)
```rust
let in_range = adc >= 200 && adc <= 3900;      // 🔧 clippy::manual_range_contains
let in_range = (200..=3900).contains(&adc);    // ✅ clippy gợi ý cách này
```
Cả hai cho cùng kết quả. Cách thứ hai ngắn hơn và tránh nhầm `<` với `<=`.

### 7. 💻 Code đầy đủ
📄 [projects/s07_36_comparison_logical/src/main.rs](../projects/s07_36_comparison_logical/src/main.rs) · chạy: `cargo run -q -p s07_36_comparison_logical`

```rust
//! Section 7 - Bài 36: Comparison and logical operators
//! Chạy: cargo run -q -p s07_36_comparison_logical
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Toán tử so sánh: == != > < >= <= → luôn trả về bool ─────
    let a = 10;
    let b = 20;
    let c = a == b;
    println!("[1] a == b → {c}");
    let c = b > a;
    println!("[1] b > a  → {c}");
    println!(
        "[1] a != b → {}, a <= 10 → {}, a >= 11 → {}",
        a != b,
        a <= 10,
        a >= 11
    );
    if c {
        // lưu kết quả vào biến bool rồi dùng trong if
        println!("[1] c is true");
    }

    // Hai vế phải cùng kiểu:
    // 5_u8 == 5_i32
    //     ⛔ error[E0308]: mismatched types — expected `u8`, found `i32`
    println!("[1] 5_u8 as i32 == 5_i32 → {}", 5_u8 as i32 == 5_i32);

    // ── 2. So sánh struct: cần trait PartialEq / PartialOrd ─────────
    // struct P { x: i32 }  ...  a == b
    //     ⛔ error[E0369]: binary operation `==` cannot be applied to type `P`
    //        help: consider annotating `P` with `#[derive(PartialEq)]`
    let v1 = Version { major: 1, minor: 4 };
    let v2 = Version {
        major: 1,
        minor: 10,
    };
    println!("[2] {v1:?} == {v2:?} → {}, v1 < v2 → {}", v1 == v2, v1 < v2);

    // ── 3. Số thực: NaN không bằng chính nó ─────────────────────────
    let nan = f64::NAN;
    #[allow(clippy::eq_op)] // cố ý so sánh nan với chính nó
    let same = nan == nan;
    println!(
        "[3] NaN == NaN → {same}, NaN < 1.0 → {}, NaN > 1.0 → {}, is_nan() → {}",
        nan < 1.0,
        nan > 1.0,
        nan.is_nan()
    );

    // ── 4. Toán tử logic: ! && || — CHỈ nhận bool ──────────────────
    let t = true;
    let f = false;
    println!("[4] !t = {}, t && f = {}, t || f = {}", !t, t && f, t || f);
    println!(
        "[4] !(t && f) = {}, !(t && f) || t = {}",
        !(t && f),
        !(t && f) || t
    );
    // let c = t && 10;
    //     ⛔ error[E0308]: mismatched types — expected `bool`, found integer
    // if !a { }   (a là số)
    //     ⛔ error[E0308]: mismatched types — expected `bool`, found integer

    println!("[4] Bảng chân trị:");
    println!("     A     |   B   | A && B | A || B |  !A");
    for x in [false, true] {
        for y in [false, true] {
            println!(
                "    {x:5}  | {y:5} | {:6} | {:6} | {:5}",
                x && y,
                x || y,
                !x
            );
        }
    }

    // ── 5. Short-circuit: vế phải có thể KHÔNG được tính ────────────
    println!("[5] false && check(..):");
    let r1 = false && check("vế phải của &&");
    println!("[5]   → {r1} (check() không được gọi)");
    println!("[5] true || check(..):");
    let r2 = true || check("vế phải của ||");
    println!("[5]   → {r2} (check() không được gọi)");
    println!("[5] true && check(..):");
    let r3 = true && check("vế phải của &&");
    println!("[5]   → {r3}");

    // ── 6. Logic (bool) vs bitwise (số nguyên) — embedded ───────────
    const OVER_TEMP: u8 = 1 << 0; // 0b0000_0001
    const OVER_CURRENT: u8 = 1 << 1; // 0b0000_0010
    const UNDER_VOLT: u8 = 1 << 2; // 0b0000_0100
    let status: u8 = OVER_CURRENT | UNDER_VOLT; // | bitwise OR: bật 2 cờ
    println!("[6] status = {status:#010b}");
    println!(
        "[6] !status (bitwise NOT trên u8, KHÔNG phải ~) = {:#010b}",
        !status
    );
    // ~status
    //     ⛔ error: `~` cannot be used as a unary operator — help: use `!` to perform bitwise not

    let over_current = status & OVER_CURRENT != 0; // & ưu tiên hơn != (khác C! xem Bài 15)
    let over_temp = status & OVER_TEMP != 0;
    let any_fault = over_current || over_temp || status & UNDER_VOLT != 0; // || trên bool
    println!("[6] over_current = {over_current}, over_temp = {over_temp}, any_fault = {any_fault}");

    // ── 7. Kiểm tra khoảng (range check) cảm biến ───────────────────
    for adc in [100_u16, 2048, 4000] {
        #[allow(clippy::manual_range_contains)] // giữ dạng && để so sánh
        let in_range = adc >= 200 && adc <= 3900; // clippy gợi ý: (200..=3900).contains(&adc)
        let in_range2 = (200..=3900).contains(&adc);
        println!("[7] adc = {adc:4} → in_range = {in_range} / {in_range2}");
    }
}

/// In ra khi được gọi — để thấy short-circuit
fn check(label: &str) -> bool {
    println!("[5]   check() được gọi: {label}");
    true
}

#[derive(Debug, PartialEq, PartialOrd)] // so sánh lần lượt theo thứ tự field: major rồi minor
struct Version {
    major: u8,
    minor: u8,
}
```

**Output:**
```
[1] a == b → false
[1] b > a  → true
[1] a != b → true, a <= 10 → true, a >= 11 → false
[1] c is true
[1] 5_u8 as i32 == 5_i32 → true
[2] Version { major: 1, minor: 4 } == Version { major: 1, minor: 10 } → false, v1 < v2 → true
[3] NaN == NaN → false, NaN < 1.0 → false, NaN > 1.0 → false, is_nan() → true
[4] !t = false, t && f = false, t || f = true
[4] !(t && f) = true, !(t && f) || t = true
[4] Bảng chân trị:
     A     |   B   | A && B | A || B |  !A
    false  | false | false  | false  | true 
    false  | true  | false  | true   | true 
    true   | false | false  | true   | false
    true   | true  | true   | true   | false
[5] false && check(..):
[5]   → false (check() không được gọi)
[5] true || check(..):
[5]   → true (check() không được gọi)
[5] true && check(..):
[5]   check() được gọi: vế phải của &&
[5]   → true
[6] status = 0b00000110
[6] !status (bitwise NOT trên u8, KHÔNG phải ~) = 0b11111001
[6] over_current = true, over_temp = false, any_fault = true
[7] adc =  100 → in_range = false / false
[7] adc = 2048 → in_range = true / true
[7] adc = 4000 → in_range = false / false
```

### 🏋️ Bài tập
**Bài 1 (embedded):** viết `fn motor_allowed(temp_c: i16, current_ma: u16, estop: bool) -> bool`. Motor chỉ được chạy khi **không** nhấn nút dừng khẩn (E-stop), nhiệt độ trong khoảng `-20..=85`, và dòng điện `< 1500 mA`.
- **Lời giải:**
  ```rust
  fn motor_allowed(temp_c: i16, current_ma: u16, estop: bool) -> bool {
      !estop && (-20..=85).contains(&temp_c) && current_ma < 1500
  }
  ```
  Output thật:
  ```
  [36-1] temp=40, current=800, estop=false → motor_allowed = true
  [36-1] temp=90, current=800, estop=false → motor_allowed = false
  [36-1] temp=40, current=2000, estop=false → motor_allowed = false
  [36-1] temp=40, current=800, estop=true → motor_allowed = false
  ```
  `!estop` đứng đầu: E-stop bật thì short-circuit, các điều kiện sau không cần tính.

**Bài 2:** đoạn C sau có bug gì? Viết lại bằng Rust.
```c
uint8_t status = 0x02;
if (status & 0x02 != 0) { alarm(); }
```
- **Lời giải:** trong C, `!=` ưu tiên cao hơn `&`, nên thành `status & (0x02 != 0)` = `status & 1` = `0`. Kết quả là **alarm không bao giờ kêu** dù bit 1 đã bật. Rust: `if status & 0x02 != 0 { alarm(); }` cho đúng ý, vì `&` ưu tiên cao hơn `!=`. Viết `if (status & 0x02) != 0` cho rõ ở cả hai ngôn ngữ.

### ❓ Quiz
**Câu 1.** `let c = 10 == 20;` thì `c` có kiểu gì?
A. `i32`  B. `bool`

**Câu 2.** `true && 10` có compile không?
A. Có  B. Không: `expected bool, found integer`

**Câu 3.** Toán tử nào **không** overload được (không dựa trên trait)?
A. `==`  B. `<`  C. `&&`

**Câu 4.** `false && f()`: `f()` có được gọi không?
A. Có  B. Không (short-circuit)

**Câu 5.** Đảo mọi bit của `x: u8` trong Rust viết thế nào?
A. `~x`  B. `!x`

**Câu 6.** `f64::NAN == f64::NAN` cho kết quả gì?
A. `true`  B. `false`

**Câu 7.** `struct P { x: i32 }`, `p1 == p2` báo lỗi gì, sửa thế nào?
A. `E0369`, thêm `#[derive(PartialEq)]`  B. Không lỗi

**Câu 8.** Trong Rust, `reg & MASK != 0` được hiểu là?
A. `(reg & MASK) != 0`  B. `reg & (MASK != 0)`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | So sánh luôn trả `bool` |
| 2 | **B** | Toán hạng logic phải là `bool` |
| 3 | **C** | Logic có hành vi cố định. So sánh dựa trên `PartialEq`/`PartialOrd` |
| 4 | **B** | Vế trái `false` thì AND chắc chắn `false` |
| 5 | **B** | `~` báo lỗi và gợi ý dùng `!` |
| 6 | **B** | NaN không bằng chính nó, dùng `is_nan()` |
| 7 | **A** | Đã chạy thử |
| 8 | **A** | Khác C (trong C là B) |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| So sánh | `== != > < >= <=` → `bool` · hai vế **cùng kiểu** · dựa trên `PartialEq` / `PartialOrd` |
| Struct | `#[derive(PartialEq, PartialOrd)]` để so sánh được, so theo thứ tự field |
| Float | `NaN != NaN` → dùng `is_nan()` |
| Logic | `!` `&&` `\|\|`: chỉ nhận **`bool`** · **short-circuit** · không overload được |
| Bitwise | `&` `\|` `^` `!` (NOT bit là `!`, **không có `~`**) · cờ thanh ghi: `reg & MASK != 0` |
| Range check | `(lo..=hi).contains(&x)` thay cho `x >= lo && x <= hi` |
| Khác C | Không có "số khác 0 là true" · `if (x = 5)` không compile · thứ tự `&` / `!=` ngược C |

> 🔑 **Ý quan trọng nhất:** Rust tách bạch **`bool`** (logic) và **số nguyên** (bitwise). Mọi chỗ C "ngầm hiểu" số là điều kiện, Rust bắt viết rõ `!= 0`. Đây chính là nguồn của nhiều bug thanh ghi trong firmware C.

---

## Bài 37: Bitwise operators

> Slide: `rust-part-1-...pdf` trang 164–169.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng được 6 toán tử bit: `!` `&` `|` `^` `<<` `>>`
- Hiểu `!` vừa là **bitwise NOT** (số nguyên) vừa là **logical NOT** (bool). Rust **không có `~`**
- Phân biệt dịch phải **logical** (số không dấu) và **arithmetic** (số có dấu)
- Dùng **mask + shift** để trích một nhóm bit, và set/clear/toggle bit thanh ghi

### 1. Toán tử bit là gì?
Toán tử số học và logic xử lý **cả con số**. Toán tử bit xử lý **từng bit độc lập**.

| Toán tử | Phép toán | Trait tương ứng | C |
|---|---|---|---|
| `!` | Bitwise NOT (đảo bit) | `Not` | `~` |
| `&` | Bitwise AND | `BitAnd` | `&` |
| `\|` | Bitwise OR | `BitOr` | `\|` |
| `^` | Bitwise XOR | `BitXor` | `^` |
| `<<` | Dịch trái | `Shl` | `<<` |
| `>>` | Dịch phải | `Shr` | `>>` |

Mỗi toán tử được "điều khiển" bởi một **trait** (giống `Add`, `Mul` ở Bài 13, 19). Kiểu tự định nghĩa muốn dùng các toán tử này thì cài đặt trait tương ứng (học sau).

### 2. `!`: một ký hiệu, hai nghĩa
```rust
let x: u8 = 0b0000_0101;
!x      // 0b1111_1010: số nguyên → đảo TỪNG BIT
!true   // false:       bool → logical NOT
let y = ~x;
// ⛔ error: `~` cannot be used as a unary operator
//    help: use `!` to perform bitwise not
```
Rust **không có toán tử `~`**. `!` hoạt động theo **kiểu của toán hạng**.

🆚 C có 2 toán tử khác nhau: `~x` (bit) và `!x` (logic: `!5 == 0`). Trong Rust, `!5_u8 == 250`, vì đảo bit chứ không phải "khác 0 thành 0".

> ⚠️ **Bẫy cho người viết C:** `if (!flag)` với `flag` là số nguyên. Sang Rust, `!flag` là **đảo bit**, không phải kiểm tra bằng 0. Phải viết `flag == 0`.

### 3. `&` `|` `^`: AND, OR, XOR từng bit
Số liệu trên slide (đã chạy thử):
```
   a = 0b1111_1111 (0xFF)       a = 0b0001_1010 (0x1A)       a = 0b0001_1010
   b = 0b0000_1111 (0x0F)       b = 0b0000_1111              b = 0b0000_1111
a & b = 0b0000_1111 = 15     a | b = 0b0001_1111 = 31     a ^ b = 0b0001_0101
        (cả 2 bit = 1 → 1)           (1 trong 2 = 1 → 1)          (khác nhau → 1)
```
Toán hạng phải là **số nguyên cùng kiểu** (Bài 19). Trộn `bool` với số bị lỗi:
```rust
let c = true & 1;   // ⛔ error[E0277]: no implementation for `bool & {integer}`
```
(`&` `|` `^` dùng được với **2 bool**: `true & false`, nhưng **không short-circuit** như `&&`.)

### 4. `<<`: dịch trái
Dịch mọi bit sang trái `b` vị trí. **Bên phải điền 0**, bit tràn ra **bên trái bị mất** (không quay vòng).

Slide: `0xC0ABCDEF << 2`:
```
 bit:  31 30 29 ...                                            1  0
       1  1  0  0 0 0 0 0 1 0 1 0 1 0 1 1 1 1 0 0 1 1 0 1 1 1 1 0 1 1 1 1   0xC0ABCDEF
       ↙  ↙  (2 bit cao "11" rơi ra ngoài, MẤT)
       0  0  0  0 0 0 1 0 1 0 1 0 1 1 1 1 0 0 1 1 0 1 1 1 1 0 1 1 1 1 0 0   0x02AF37BC
                                                          (điền 0 bên phải) ↗↗
```
- `1 << n` = 2ⁿ: cách tạo **mask cho bit n**.
- `x << n` ≈ `x * 2ⁿ` (khi không mất bit).

**Số có dấu**: dịch trái có thể **đổi dấu** (đã chạy thử với `-2_i8`):
| Phép | Bit | Giá trị |
|---|---|---|
| `-2_i8` | `1111_1110` | -2 |
| `<< 1` | `1111_1100` | -4 |
| `<< 6` | `1000_0000` | -128 |
| `<< 7` | `0000_0000` | **0** ← bit dấu bị đẩy ra ngoài |

### 5. `>>`: dịch phải: logical vs arithmetic
| Kiểu | Bên trái điền gì | Gọi là |
|---|---|---|
| **Không dấu** (`u8`, `u32`...) | **0** | Logical shift |
| **Có dấu** (`i8`, `i32`...) | **chép bit dấu** (MSB) | Arithmetic shift: **giữ dấu** |

Ví dụ trong bài giảng: cùng bit `1000_0000` nhưng khác kiểu:
```
0x80_u8 = 1000_0000 (128)  >> 2  →  0010_0000 = 32      (điền 0)
0x80 i8 = 1000_0000 (-128) >> 2  →  1110_0000 = -32     (chép bit dấu 1)
                                    ↑↑
```
Dịch phải `n` bit với số có dấu ≈ chia cho 2ⁿ: `-128 / 4 = -32`.

🆚 **So với C:** C **không định nghĩa rõ** `>>` với số âm (implementation-defined, tùy compiler), chỉ C++20 mới quy định là arithmetic. Rust **quy định rõ ràng**: số có dấu luôn dịch arithmetic.

### 6. ⭐ Bài tập trong bài giảng: trích bit 4..=12 của `0x00ABCDEF`
Ý tưởng: **mask** (che các bit không cần bằng AND), rồi **shift** (dịch về bit 0).

```
data       = 0000 0000 1010 1011 1100 1101 1110 1111   (0x00ABCDEF)
                                    ├─── bit 12..4 ───┤
mask       = 0000 0000 0000 0000 0001 1111 1111 0000   (0x1FF << 4: 9 số 1 bắt đầu từ bit 4)
data & mask= 0000 0000 0000 0000 0000 1101 1110 0000   ① AND: giữ bit 4..12, xóa phần còn lại
>> 4       = 0000 0000 0000 0000 0000 0000 1101 1110   ② dịch về bit 0
           = 0xDE ✅ (đáp án trên slide)
```
Cách tính mask: từ bit 4 đến bit 12 là **9 bit** → 9 số 1 = `0b1_1111_1111` = `0x1FF` → dịch lên bit 4: `0x1FF << 4`.

```rust
let data: u32 = 0x00AB_CDEF;
let mask: u32 = 0x1FF << 4;
let result = ((data & mask) >> 4) & 0x1FF;   // & 0x1FF cuối: chắc chắn chỉ còn 9 bit
```

> 💡 **Embedded:** đây chính là cách đọc **bit field trong thanh ghi**. Ví dụ đọc trường `DATA[11:0]` của thanh ghi ADC, `PLLN[14:6]` của RCC (STM32), hay đọc các trường trong một frame CAN/SPI.

### 7. ⭐ Embedded: set / clear / toggle / test bit (bổ sung)
| Việc | C | Rust |
|---|---|---|
| Set bit n | `reg \|= (1 << n);` | `reg \|= 1 << n;` |
| Clear bit n | `reg &= ~(1 << n);` | `reg &= !(1 << n);` ← `!` thay cho `~` |
| Toggle bit n | `reg ^= (1 << n);` | `reg ^= 1 << n;` |
| Test bit n | `if (reg & (1 << n))` | `if reg & (1 << n) != 0` |
| Lấy field | `(reg >> pos) & mask` | `(reg >> pos) & mask` |

Chạy thử với `gpio_odr` (thanh ghi output GPIO giả lập):
```
set    bit 5: 0b00100000
toggle bit 1: 0b00100010
clear  bit 5: 0b00000010
bit 1 đang bật? true
```
> ⚠️ Nhớ Bài 15: ở dòng "test bit", **Rust** hiểu `reg & MASK != 0` là `(reg & MASK) != 0` (đúng ý), còn **C** hiểu thành `reg & (MASK != 0)` (bug). Rust không chấp nhận số nguyên làm điều kiện `if`, nên bắt buộc phải có `!= 0`.

### 8. ⚠️ Nâng cao: dịch quá số bit của kiểu (bổ sung)
| Tình huống | C | Rust |
|---|---|---|
| Bit bị đẩy ra ngoài (`0xFF_u8 << 2`) | Mất bit | Mất bit, **không panic** → `0b1111_1100` |
| Số bit dịch ≥ độ rộng kiểu, biết lúc compile (`1_u8 << 8`) | **Undefined behavior** | ⛔ `error: this arithmetic operation will overflow` |
| Như trên, tính lúc chạy | **UB** | Debug: **panic** `attempt to shift left with overflow` · Release: lấy số bit **modulo** độ rộng (`0xFF << 8` thành `<< 0` = 255) |
| Muốn chọn hành vi rõ ràng | (tự kiểm tra) | `checked_shl(8)` → `None` · `wrapping_shl(8)` → 255 |

Lưu ý: "overflow" của phép dịch trong Rust là **số bit dịch quá lớn**, không phải "bit bị đẩy ra ngoài". Đẩy bit ra ngoài là hành vi bình thường.

### 9. 💻 Code đầy đủ
📄 [projects/s07_37_bitwise/src/main.rs](../projects/s07_37_bitwise/src/main.rs) · chạy: `cargo run -q -p s07_37_bitwise`

```rust
//! Section 7 - Bài 37: Bitwise operators
//! Chạy: cargo run -q -p s07_37_bitwise
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. ! : bitwise NOT (số nguyên) / logical NOT (bool) ─────────
    let x: u8 = 0b0000_0101;
    println!("[1] x  = {x:#010b}");
    println!("[1] !x = {:#010b}  (u8: đảo từng bit)", !x);
    println!("[1] !true = {}       (bool: logical NOT)", !true);
    // let y = ~x;
    //     ⛔ error: `~` cannot be used as a unary operator — help: use `!` to perform bitwise not

    // ── 2. & | ^ : AND, OR, XOR từng bit (số liệu trên slide) ────────
    let a: u32 = 0xFF;
    let b: u32 = 0x0F;
    println!("[2] {a:#010b} & {b:#010b} = {:#010b} = {}", a & b, a & b); // 15
    let a: u32 = 0x1A;
    println!("[2] {a:#010b} | {b:#010b} = {:#010b} = {}", a | b, a | b); // 0x1F
    println!("[2] {a:#010b} ^ {b:#010b} = {:#010b}", a ^ b); // khác nhau → 1
    // let c = true & 1;
    //     ⛔ error[E0277]: no implementation for `bool & {integer}`

    // ── 3. << : dịch trái, bên phải điền 0, bit tràn bên trái MẤT ───
    let v: u32 = 0xC0AB_CDEF;
    println!("[3] {v:#010X} << 2 = {:#010X}", v << 2); // 0x02AF37BC (2 bit "11" đầu bị mất)
    println!("[3] 1 << 3 = {}  (= 1 * 2^3)", 1 << 3);

    // Số có dấu: dịch trái có thể làm ĐỔI DẤU
    let s: i8 = -2; // 0b1111_1110 (bù 2)
    println!("[3] -2_i8 = {:#010b}", s);
    println!("[3] -2_i8 << 1 = {:4} ({:#010b})", s << 1, s << 1); // -4
    println!("[3] -2_i8 << 6 = {:4} ({:#010b})", s << 6, s << 6); // -128
    println!(
        "[3] -2_i8 << 7 = {:4} ({:#010b})  ← bit dấu bị đẩy ra ngoài",
        s << 7,
        s << 7
    );

    // ── 4. >> : dịch phải. u: điền 0 (logical) · i: chép bit dấu (arithmetic) ─
    let u: u8 = 0x80; // 1000_0000 = 128
    println!("[4] 0x80_u8 >> 2 = {:#010b} = {}", u >> 2, u >> 2); // 0010_0000 = 32
    let i = 0x80_u8 as i8; // cùng bit 1000_0000 nhưng là i8 → -128
    println!("[4] 0x80 as i8 = {i}, >> 2 = {:#010b} = {}", i >> 2, i >> 2); // 1110_0000 = -32
    println!("[4] -128 / 4 = {}  (>> n ≈ chia 2^n)", -128 / 4);

    // ── 5. Bài tập trong bài giảng: lấy bit 4..=12 của 0x00ABCDEF ───
    let data: u32 = 0x00AB_CDEF;
    let mask: u32 = 0x1FF << 4; // 9 bit số 1 (0x1FF) dịch lên vị trí bit 4
    let result = ((data & mask) >> 4) & 0x1FF;
    println!("[5] data   = {data:#034b}");
    println!("[5] mask   = {mask:#034b}");
    println!("[5] & mask = {:#034b}", data & mask);
    println!("[5] >> 4   = {result:#034b} = {result:#X}"); // 0xDE

    // ── 6. Embedded: set / clear / toggle / test bit thanh ghi (bổ sung) ─
    const LED_PIN: u32 = 5;
    let mut gpio_odr: u32 = 0b0000_0000;
    gpio_odr |= 1 << LED_PIN; // set bit 5
    println!("[6] set    bit 5: {gpio_odr:#010b}");
    gpio_odr ^= 1 << 1; // toggle bit 1
    println!("[6] toggle bit 1: {gpio_odr:#010b}");
    gpio_odr &= !(1 << LED_PIN); // clear bit 5 — C: &= ~(1 << 5)
    println!("[6] clear  bit 5: {gpio_odr:#010b}");
    let is_set = gpio_odr & (1 << 1) != 0; // Rust: & ưu tiên cao hơn != (Bài 15)
    println!("[6] bit 1 đang bật? {is_set}");

    // ── 7. ⚠️ Dịch quá số bit của kiểu ──────────────────────────────
    // let z: u8 = 1 << 8;
    //     ⛔ error: this arithmetic operation will overflow
    let n = 8; // giả sử tính lúc chạy
    let w: u8 = 0xFF;
    println!(
        "[7] 0xFF_u8 << 2 = {:#010b} (bit mất, KHÔNG panic) · checked_shl(8) = {:?} · wrapping_shl(8) = {}",
        w << 2,
        w.checked_shl(n),
        w.wrapping_shl(n)
    );
}
```

**Output:**
```
[1] x  = 0b00000101
[1] !x = 0b11111010  (u8: đảo từng bit)
[1] !true = false       (bool: logical NOT)
[2] 0b11111111 & 0b00001111 = 0b00001111 = 15
[2] 0b00011010 | 0b00001111 = 0b00011111 = 31
[2] 0b00011010 ^ 0b00001111 = 0b00010101
[3] 0xC0ABCDEF << 2 = 0x02AF37BC
[3] 1 << 3 = 8  (= 1 * 2^3)
[3] -2_i8 = 0b11111110
[3] -2_i8 << 1 =   -4 (0b11111100)
[3] -2_i8 << 6 = -128 (0b10000000)
[3] -2_i8 << 7 =    0 (0b00000000)  ← bit dấu bị đẩy ra ngoài
[4] 0x80_u8 >> 2 = 0b00100000 = 32
[4] 0x80 as i8 = -128, >> 2 = 0b11100000 = -32
[4] -128 / 4 = -32  (>> n ≈ chia 2^n)
[5] data   = 0b00000000101010111100110111101111
[5] mask   = 0b00000000000000000001111111110000
[5] & mask = 0b00000000000000000000110111100000
[5] >> 4   = 0b00000000000000000000000011011110 = 0xDE
[6] set    bit 5: 0b00100000
[6] toggle bit 1: 0b00100010
[6] clear  bit 5: 0b00000010
[6] bit 1 đang bật? true
[7] 0xFF_u8 << 2 = 0b11111100 (bit mất, KHÔNG panic) · checked_shl(8) = None · wrapping_shl(8) = 255
```

### 🏋️ Bài tập
**Bài 1:** cho `status: u8 = 0b1010_0110`. Hãy (a) kiểm tra bit 2 có bật không, (b) xóa bit 7, (c) bật bit 0.
- **Lời giải:**
  ```rust
  let mut status: u8 = 0b1010_0110;
  let bit2 = status & (1 << 2) != 0;   // true
  status &= !(1 << 7);                 // 0b0010_0110
  status |= 1 << 0;                    // 0b0010_0111
  ```

**Bài 2 (embedded):** thanh ghi 16-bit `0xB5C3`: trường `MODE` nằm ở bit 9..=11 (3 bit). Đọc `MODE`, rồi **ghi** `MODE = 0b010` mà không đổi các bit khác (read-modify-write).
- **Lời giải:**
  ```rust
  let mut reg: u16 = 0xB5C3;
  const POS: u16 = 9;
  const MASK: u16 = 0b111 << POS;            // 0x0E00
  let mode = (reg & MASK) >> POS;            // 0xB5C3 = 1011_0101_1100_0011 → bit 11..9 = 010 → 2
  reg = (reg & !MASK) | ((0b010 << POS) & MASK);   // xóa field, rồi ghi giá trị mới
  ```
  Đây đúng là mẫu `REG = (REG & ~MASK) | (val << POS)` của C. Chỉ khác `~` thành `!`.

**Bài 3:** đếm số bit 1 trong `0xF0F0_u16`.
- **Lời giải:** dùng method có sẵn `0xF0F0_u16.count_ones()` → `8`. (Các method hữu ích khác: `leading_zeros()`, `trailing_zeros()`, `rotate_left()`, `swap_bytes()`, `reverse_bits()`.)

### ❓ Quiz
**Câu 1.** `!0b0000_1111_u8` bằng?
A. `0`  B. `false`  C. `0b1111_0000`

**Câu 2.** `let y = ~x;` trong Rust?
A. Bitwise NOT  B. Lỗi compile: dùng `!`

**Câu 3.** `0x80_u8 >> 1` và `(0x80_u8 as i8) >> 1` lần lượt bằng?
A. `64` và `64`  B. `64` và `-64`  C. `-64` và `-64`

**Câu 4.** Muốn **xóa** bit 3 của `reg`, viết gì?
A. `reg &= ~(1 << 3)`  B. `reg &= !(1 << 3)`  C. `reg |= !(1 << 3)`

**Câu 5.** `(0x00ABCDEF >> 4) & 0x1FF` = ?
A. `0xDE`  B. `0xCDE`  C. `0xEF`

**Câu 6.** `0xFF_u8 << 2` trong bản debug?
A. Panic overflow  B. `0b1111_1100`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **C** | Số nguyên → đảo từng bit |
| 2 | **B** | `error: '~' cannot be used as a unary operator` |
| 3 | **B** | `u8` điền 0, `i8` chép bit dấu (`1100_0000` = -64) |
| 4 | **B** | `!` thay cho `~` của C |
| 5 | **A** | Cùng kết quả với mask rồi shift (mục 6) |
| 6 | **B** | Bit bị đẩy ra ngoài thì mất bình thường. Chỉ panic khi **số bit dịch** ≥ 8 |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| 6 toán tử | `!` `&` `\|` `^` `<<` `>>`, ứng với các trait `Not` `BitAnd` `BitOr` `BitXor` `Shl` `Shr` |
| `!` | Số nguyên: đảo bit · bool: NOT logic · **không có `~`** |
| `<<` | Điền 0 bên phải, bit tràn bên trái mất · `1 << n` = mask bit n · số có dấu có thể đổi dấu |
| `>>` | Không dấu: điền 0 · có dấu: chép bit dấu (arithmetic, ≈ chia 2ⁿ) |
| Trích field | `(x & (MASK << POS)) >> POS` hoặc `(x >> POS) & MASK` |
| Thanh ghi | set `\|= 1 << n` · clear `&= !(1 << n)` · toggle `^= 1 << n` · test `& (1 << n) != 0` |
| Dịch quá độ rộng | Lỗi compile / panic (debug) · dùng `checked_shl` / `wrapping_shl` |

> 🔑 **Ý quan trọng nhất:** thao tác bit trong Rust **gần như giống hệt C**. Khác biệt chính: `~` thành `!`; dịch phải số có dấu được **định nghĩa rõ**; dịch quá độ rộng thì **báo lỗi** thay vì undefined behavior.

---

## Bài 38: Exercise-diy-6.2: RGBA8888 → RGB565

> 📝 Code: [exercises/s07_38_diy6_2_rgb565/src/main.rs](../exercises/s07_38_diy6_2_rgb565/src/main.rs) · Lời giải của khóa: `niekiran-Rust/solutions/exercise-diy-6-2`

### 1. Đề bài
Nhận từ người dùng một màu **32-bit RGBA8888** dạng hex, đổi sang **16-bit RGB565**.

```
Enter RGBA8888 data in hex format: 0xABCDEFEE
0xABCDEFEE RGB565 equivalent is 0xAE7D
```

**Gợi ý của đề:**
1. Tách 3 thành phần đỏ (R), xanh lá (G), xanh dương (B) từ số 32-bit.
2. Thu nhỏ cho vừa RGB565: R và B lấy **5 bit cao nhất**, G lấy **6 bit cao nhất**, **bỏ** A (alpha).
3. Bỏ tiền tố `0x`/`0X` bằng `trim_start_matches`.
4. Chuỗi hex → `u32` bằng `u32::from_str_radix(s, 16)`.

### 2. Kiến thức cần dùng
**RGB565 là gì?** Định dạng màu 16-bit, rất phổ biến trên **LCD/TFT của vi điều khiển** (ILI9341, ST7789...). Mắt người nhạy với màu xanh lá nhất, nên G được nhiều hơn 1 bit.
```
RGBA8888 (32 bit):  RRRRRRRR GGGGGGGG BBBBBBBB AAAAAAAA
                    31    24 23    16 15     8 7      0
RGB565   (16 bit):  RRRRR GGGGGG BBBBB
                    15 11 10   5 4   0
```

**Các bước với `0xABCDEFEE`:**
```
R = (rgba >> 24) & 0xFF = 0xAB = 1010_1011 → >> 3 (giữ 5 bit cao) = 10101
G = (rgba >> 16) & 0xFF = 0xCD = 1100_1101 → >> 2 (giữ 6 bit cao) = 110011
B = (rgba >>  8) & 0xFF = 0xEF = 1110_1111 → >> 3 (giữ 5 bit cao) = 11101
A = 0xEE → bỏ

RGB565 = (R5 << 11) | (G6 << 5) | B5
       = 10101 110011 11101
       = 1010 1110 0111 1101 = 0xAE7D ✅
```

| Kiến thức | Bài |
|---|---|
| `>>`, `<<`, `&`, `\|` | 37 |
| `trim_start_matches("0x")` | String (bài sau) |
| `u32::from_str_radix(s, 16)`: parse hex | (mới) |
| `print!` + `flush()` để dấu nhắc hiện trên cùng dòng | 5 |
| `use std::io::Write;`: cần trait `Write` để gọi `.flush()` | (mới) |

### 3. Lời giải
```rust
fn parse_hex_to_u32(hex_str: &str) -> u32 {
    let clean_hex_str = hex_str.trim_start_matches("0x").trim_start_matches("0X");
    u32::from_str_radix(clean_hex_str, 16).expect("Failed to parse hex")
}

fn rgba8888_to_rgb565(rgba: u32) -> u16 {
    let red = (rgba >> 24) & 0xFF;
    let green = (rgba >> 16) & 0xFF;
    let blue = (rgba >> 8) & 0xFF;

    let red_565 = (red >> 3) << 11;
    let green_565 = (green >> 2) << 5;
    let blue_565 = blue >> 3;

    (red_565 | green_565 | blue_565) as u16
}
```
Code đầy đủ (kèm test, theo Section 5):
```rust
//! Section 7 - Bài 38: Exercise-diy-6.2 — RGBA8888 (32-bit) → RGB565 (16-bit)
//!
//! Chạy:      echo 0xABCDEFEE | cargo run -q -p s07_38_diy6_2_rgb565
//! Chạy test: cargo test -p s07_38_diy6_2_rgb565

use std::io;
use std::io::Write; // cần cho io::stdout().flush()

fn read_user_input() -> String {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input.trim().to_string()
}

/// "0xABCDEFEE" / "0XABCDEFEE" / "ABCDEFEE" → 0xABCDEFEE
fn parse_hex_to_u32(hex_str: &str) -> u32 {
    let clean_hex_str = hex_str.trim_start_matches("0x").trim_start_matches("0X");
    u32::from_str_radix(clean_hex_str, 16).expect("Failed to parse hex")
}

/// RRRRRRRR GGGGGGGG BBBBBBBB AAAAAAAA  →  RRRRR GGGGGG BBBBB
fn rgba8888_to_rgb565(rgba: u32) -> u16 {
    // 1) Tách từng kênh 8-bit: dịch về bit 0 rồi giữ 8 bit thấp
    let red = (rgba >> 24) & 0xFF;
    let green = (rgba >> 16) & 0xFF;
    let blue = (rgba >> 8) & 0xFF;
    // (alpha = rgba & 0xFF → bỏ qua)

    // 2) Giữ các bit CAO NHẤT: R 5 bit, G 6 bit, B 5 bit, rồi đặt vào đúng vị trí
    let red_565 = (red >> 3) << 11; // bit 15..11
    let green_565 = (green >> 2) << 5; // bit 10..5
    let blue_565 = blue >> 3; // bit 4..0

    // 3) Ghép bằng OR
    (red_565 | green_565 | blue_565) as u16 // ≤ 0xFFFF nên `as u16` không mất dữ liệu
}

fn main() {
    print!("Enter RGBA8888 data in hex format: ");
    io::stdout().flush().expect("Failed to flush stdout"); // print! không có \n → phải flush (Bài 5)

    let input = read_user_input();
    let rgba8888 = parse_hex_to_u32(&input);
    let rgb565 = rgba8888_to_rgb565(rgba8888);
    println!();
    println!("{rgba8888:#X} RGB565 equivalent is {rgb565:#X}");

    // In từng bước để thấy rõ phép biến đổi
    let (r, g, b) = (
        (rgba8888 >> 24) & 0xFF,
        (rgba8888 >> 16) & 0xFF,
        (rgba8888 >> 8) & 0xFF,
    );
    println!("  R = {r:#010b} → 5 bit cao {:05b}", r >> 3);
    println!("  G = {g:#010b} → 6 bit cao {:06b}", g >> 2);
    println!("  B = {b:#010b} → 5 bit cao {:05b}", b >> 3);
    println!(
        "  RGB565 = {:05b} {:06b} {:05b} = {rgb565:#X}",
        r >> 3,
        g >> 2,
        b >> 3
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_from_exercise() {
        assert_eq!(0xAE7D, rgba8888_to_rgb565(0xABCD_EFEE));
    }

    #[test]
    fn pure_colors() {
        assert_eq!(0xF800, rgba8888_to_rgb565(0xFF00_00FF)); // đỏ
        assert_eq!(0x07E0, rgba8888_to_rgb565(0x00FF_00FF)); // xanh lá
        assert_eq!(0x001F, rgba8888_to_rgb565(0x0000_FFFF)); // xanh dương
        assert_eq!(0xFFFF, rgba8888_to_rgb565(0xFFFF_FF00)); // trắng (alpha không ảnh hưởng)
        assert_eq!(0x0000, rgba8888_to_rgb565(0x0000_00FF)); // đen
    }

    #[test]
    fn parse_with_and_without_prefix() {
        assert_eq!(0xABCD_EFEE, parse_hex_to_u32("0xABCDEFEE"));
        assert_eq!(0xABCD_EFEE, parse_hex_to_u32("0XabcdEFEE"));
        assert_eq!(0xABCD_EFEE, parse_hex_to_u32("ABCDEFEE"));
    }

    #[test]
    #[should_panic(expected = "Failed to parse hex")]
    fn parse_invalid_hex_panics() {
        parse_hex_to_u32("0xGHIJ");
    }
}
```

**Output** `echo 0xABCDEFEE | cargo run -q -p s07_38_diy6_2_rgb565`:
```
Enter RGBA8888 data in hex format: 
0xABCDEFEE RGB565 equivalent is 0xAE7D
  R = 0b10101011 → 5 bit cao 10101
  G = 0b11001101 → 6 bit cao 110011
  B = 0b11101111 → 5 bit cao 11101
  RGB565 = 10101 110011 11101 = 0xAE7D
```

**Output** `cargo test -p s07_38_diy6_2_rgb565`:
```
running 4 tests
test tests::example_from_exercise ... ok
test tests::parse_with_and_without_prefix ... ok
test tests::parse_invalid_hex_panics - should panic ... ok
test tests::pure_colors ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
Test `pure_colors` kiểm tra các màu "chuẩn": đỏ `0xF800`, xanh lá `0x07E0`, xanh dương `0x001F`, trắng `0xFFFF`. Đây chính là các hằng số màu thường thấy trong thư viện LCD C (`#define RED 0xF800`).

### 4. 🆚 So với C
```c
uint16_t rgba8888_to_rgb565(uint32_t rgba) {
    uint8_t r = (rgba >> 24) & 0xFF;
    uint8_t g = (rgba >> 16) & 0xFF;
    uint8_t b = (rgba >> 8)  & 0xFF;
    return ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3);   // C: int promotion ngầm rồi cắt về uint16_t
}
uint32_t v = strtoul("0xABCDEFEE", NULL, 16);   // strtoul tự hiểu tiền tố 0x
```
- Phần bit **giống hệt**.
- Rust phải viết rõ `as u16` khi thu hẹp kiểu. C thì tự cắt ngầm.
- `from_str_radix` **không** tự bỏ `0x` như `strtoul`, nên phải `trim_start_matches` trước. Chuỗi hex sai thì `expect` gây panic có thông báo (test `parse_invalid_hex_panics`), thay vì trả về 0 âm thầm như `strtoul`.

> 💡 **Embedded:** đổi ảnh/icon RGBA (PNG) sang RGB565 để nạp vào flash cho màn hình TFT là việc rất thường gặp. Thường chạy hàm này **trên PC**, trong một tool sinh mảng `const IMAGE: [u16; N]`. Viết bằng Rust thì có test đi kèm.

### ❓ Quiz
**Câu 1.** Trong RGB565, kênh nào có 6 bit?
A. R  B. G  C. B

**Câu 2.** Lấy 5 bit cao của một byte `x` bằng cách nào?
A. `x & 0x1F`  B. `x >> 3`  C. `x << 3`

**Câu 3.** `u32::from_str_radix("0xFF", 16)` cho kết quả gì?
A. `Ok(255)`  B. `Err(...)`, phải bỏ `0x` trước

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Mắt nhạy với xanh lá hơn nên G được thêm 1 bit |
| 2 | **B** | `x & 0x1F` lấy 5 bit **thấp** |
| 3 | **B** | Vì vậy đề bài gợi ý `trim_start_matches` |

---

## 🏁 Tổng kết Section 7: Decision making

| Chủ đề | Nhớ gì |
|---|---|
| `if` / `else` | Điều kiện **bắt buộc là `bool`** · không cần `( )` · **bắt buộc `{ }`** · là **expression**: `let x = if c { a } else { b };` (2 nhánh cùng kiểu, không có `;` ở cuối nhánh) |
| `()` unit | Nhánh kết thúc bằng `;` thì trả về `()`, tức "không có giá trị có ý nghĩa" |
| `match` | Giống `switch` nhưng mạnh hơn nhiều: **bắt buộc xét hết mọi trường hợp** (`_` = default) · **không fall-through, không cần `break`** · pattern: giá trị, range `1..=5`, tuple, mảng, `\|`, guard `if` |
| `matches!` | `matches!(expr, pattern)` → `bool`, thay cho `match` chỉ trả true/false |
| `if let` | `if let PATTERN = VALUE { }`: `match` chỉ có **1** pattern · `@` để vừa bind vừa kiểm tra: `y @ 1..=4` |
| So sánh | `== != < > <= >=` → `bool` · trait `PartialEq` / `PartialOrd` · 2 vế cùng kiểu |
| Logic | `! && \|\|` chỉ nhận `bool` · có short-circuit · **không overload được** |
| Bitwise | `! & \| ^ << >>` · **`!` thay `~`** · `>>` số có dấu là arithmetic · set `\|= 1<<n`, clear `&= !(1<<n)`, toggle `^= 1<<n` |
| Trích bit field | `(x >> POS) & MASK` · ví dụ RGBA8888 → RGB565 |
| Khác C | Không có "số khác 0 là true" · `switch` thiếu case là **lỗi compile** · dịch quá độ rộng / số âm được định nghĩa rõ thay vì UB |

> 🔑 Ý chính của section: trong Rust, **ra quyết định là expression** (`if`, `match` đều trả về giá trị), và compiler **bắt xét đủ mọi trường hợp**, nên không còn chuyện quên một `case` như `switch` của C.

# Section 22: Macros

> ⚠️ Đây là section **mới được giảng viên bổ sung**, không có trong 3 file PDF slide (`rust-part-1/2/3`), nên note soạn từ transcript.
> Khóa học hiện dừng ở Bài 194. Giảng viên ghi "Next videos coming soon" (cập nhật 22/08/2025), phần Procedural macros sẽ ra sau.

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 182 | Introduction | [Bài 182](#bài-182-introduction-macro-và-metaprogramming) | [s22_182_macro_intro](../projects/s22_182_macro_intro/src/main.rs) |
| 183 | Writing declarative macros | [Bài 183](#bài-183-writing-declarative-macros) | [s22_183_declarative_macros](../projects/s22_183_declarative_macros/src/main.rs) |
| 184 | Writing declarative macros contd. | [Bài 184](#bài-184-writing-declarative-macros-contd) | [s22_184_macro_expand](../projects/s22_184_macro_expand/src/main.rs) |
| 185 | Tokens and Token Trees | [Bài 185](#bài-185-tokens-and-token-trees) | [s22_185_token_trees](../projects/s22_185_token_trees/src/main.rs) |
| 186 | Writing a rule of the declarative macro | [Bài 186](#bài-186-writing-a-rule-of-the-declarative-macro) | [s22_186_macro_rule_binding](../projects/s22_186_macro_rule_binding/src/main.rs) |
| 187 | Writing a rule of the declarative macro contd. | [Bài 187](#bài-187-writing-a-rule-of-the-declarative-macro-contd) | [s22_187_two_names](../projects/s22_187_two_names/src/main.rs) |
| 188 | Writing repetition pattern | [Bài 188](#bài-188-writing-repetition-pattern) | [s22_188_repetition](../projects/s22_188_repetition/src/main.rs) |
| 189 | Writing repetition pattern contd. | [Bài 189](#bài-189-writing-repetition-pattern-contd) | [s22_189_repetition_3plus](../projects/s22_189_repetition_3plus/src/main.rs) |
| 190 | About fragment specifiers | [Bài 190](#bài-190-about-fragment-specifiers) | [s22_190_fragment_specifiers](../projects/s22_190_fragment_specifiers/src/main.rs) |
| 191 | Using different fragment specifiers (Exercise) | [Bài 191](#bài-191-using-different-fragment-specifiers-exercise) | [s22_191_macro_example2](../exercises/s22_191_macro_example2/src/main.rs) |
| 192 | Generating boilerplate codes | [Bài 192](#bài-192-generating-boilerplate-codes) | [s22_192_struct_with_new](../projects/s22_192_struct_with_new/src/main.rs) |
| 193 | Generating getters and setters of a structure | [Bài 193](#bài-193-generating-getters-and-setters-of-a-structure) | [s22_193_getters_setters](../projects/s22_193_getters_setters/src/main.rs) |
| 194 | About macro hygiene | [Bài 194](#bài-194-about-macro-hygiene) | [s22_194_macro_hygiene](../projects/s22_194_macro_hygiene/src/main.rs) |

➡️ [Tổng kết Section 22](#-tổng-kết-section-22-macros-tạm-thời--đến-bài-194)

> 🔧 **Xem code sau khi macro mở rộng.** Công cụ chuẩn là `cargo expand` (cài bằng `cargo install cargo-expand`). Máy này **chưa cài** nó.
> Các đoạn "output mở rộng" trong note lấy bằng `rustc -Zunpretty=expanded`. Cờ này vốn chỉ có trên nightly; ở đây bật tạm trên stable bằng `RUSTC_BOOTSTRAP=1`:
> ```sh
> RUSTC_BOOTSTRAP=1 cargo rustc -q -p <crate> --bin <crate> -- -Zunpretty=expanded
> ```
> ⚠️ `RUSTC_BOOTSTRAP=1` chỉ dùng để **học, xem cho biết**. Không đưa nó vào dự án thật.

---

## Bài 182: Introduction (macro và metaprogramming)

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu **metaprogramming** là gì và vì sao macro là một cách làm metaprogramming.
- So sánh được macro của C (preprocessor), template của C++ và macro của Rust.
- Biết Rust có 2 nhóm macro: **declarative** (`macro_rules!`) và **procedural** (derive / attribute-like / function-like).
- Biết các macro mình đã dùng từ đầu khóa (`println!`, `vec!`, `#[derive]`…) và vì sao chúng phải là macro.

### 1. Metaprogramming: code viết ra code
**Metaprogramming** là kỹ thuật viết code để **sinh ra, biến đổi hoặc phân tích code khác**, lúc biên dịch hoặc lúc chạy. Nói ngắn gọn: *code viết code*.

Macro là **một** kỹ thuật để làm metaprogramming. Lợi ích:
- giảm lặp code (boilerplate);
- dễ bảo trì: sửa một chỗ, mọi nơi dùng macro đều đổi theo;
- làm được những thứ hàm thường không làm được: số tham số thay đổi, sinh cả struct/impl/fn, kiểm tra chuỗi format lúc biên dịch.

```
  Bạn viết                 Compiler mở rộng (lúc biên dịch)          Kết quả
┌─────────────────────┐   ┌──────────────────────────────────────┐  ┌──────────┐
│ define_vec!(VecI32, │──▶│ struct VecI32 { data: Vec<i32> }     │─▶│ binary   │
│            i32);    │   │ impl VecI32 { fn push.. fn len.. }   │  │          │
└─────────────────────┘   └──────────────────────────────────────┘  └──────────┘
   1 dòng                     ~10 dòng code thật được sinh ra
```

### 2. Metaprogramming trong C: preprocessor
C có metaprogramming lúc biên dịch qua **preprocessor**: `#define`, `#include`, `#if`/`#endif`. Nó chỉ **thay thế văn bản (text)** ở mức rất cơ bản, chạy **trước** khi compiler thật sự đọc code.

Ví dụ trên slide (dựng lại theo transcript):
```c
#define DEFINE_VEC(T)      \
    struct vec_##T {       \
        T *data;           \
        size_t len;        \
        size_t cap;        \
    };

DEFINE_VEC(int)   // → struct vec_int  { int  *data; size_t len; size_t cap; };
DEFINE_VEC(char)  // → struct vec_char { char *data; size_t len; size_t cap; };
```
- Ở giai đoạn tiền xử lý, `DEFINE_VEC(int)` **biến mất** và đoạn struct xuất hiện thay vào.
- `##` là toán tử **ghép token**: `vec_##T` với `T = int` thành `vec_int`.
- Gọi 2 lần với 2 kiểu khác nhau vẫn hợp lệ vì sinh ra 2 struct khác tên.

**Rust tương đương (bổ sung).** `macro_rules!` trong std **không ghép được định danh** như `##`, nên ta truyền luôn tên struct mới làm tham số:
```rust
macro_rules! define_vec {
    ($name:ident, $t:ty) => {
        #[derive(Debug, Default)]
        struct $name { data: Vec<$t> }
        impl $name { /* push, len */ }
    };
}
define_vec!(VecI32, i32);
define_vec!(VecU8, u8);
```
> Muốn ghép tên kiểu `get_` + `x` thì dùng crate `paste`. Xem [Bài 193](#bài-193-generating-getters-and-setters-of-a-structure).

### 3. ⚠️ Macro C thay text, macro Rust làm việc trên token/AST (bổ sung)
Đây là khác biệt quan trọng nhất:

```c
#define SQUARE(x) x*x
SQUARE(1+2)      // text: 1+2*1+2  = 5  ❌ (mong đợi 9)

#define SQUARE2(x) ((x)*(x))
SQUARE2(a++)     // ((a++)*(a++)) → a tăng 2 lần, thậm chí là UB ❌
```

```rust
macro_rules! square { ($x:expr) => { $x * $x }; }
square!(1 + 2)   // = 9 ✅ — $x là MỘT biểu thức, giống như có ngoặc
```
- `$x:expr` bắt **cả biểu thức** thành một nút trên cây cú pháp (AST), nên không có lỗi ưu tiên toán tử.
- ⚠️ Nhưng macro Rust **vẫn chép** biểu thức. `square!(next(&mut c))` gọi `next()` **2 lần** (xem output `[2]` bên dưới). Nếu biểu thức có tác dụng phụ (side effect), hãy gán nó vào biến trước, hoặc viết hàm thay vì macro.

🆚 **So với C/C++:**
| | C preprocessor | C++ template + constexpr | Rust `macro_rules!` | Rust proc macro | Rust `build.rs` |
|---|---|---|---|---|---|
| Làm việc trên | text / preprocessing token | kiểu + giá trị compile-time | **token tree** (cây token) | token stream (code Rust chạy lúc biên dịch) | file, môi trường build |
| Lúc nào | trước khi compile | lúc compile | lúc compile (trước type check) | lúc compile | **trước** khi compile crate |
| Hiểu cú pháp? | ❌ | ✅ (kiểu) | ✅ (biểu thức, kiểu, ident…) | ✅ (tự parse) | — |
| Hygiene | ❌ | — | ✅ (biến cục bộ) | tùy cách viết | — |
| Ví dụ | `#define MAX(a,b)` | `std::vector<T>` | `vec!`, `println!` | `#[derive(Debug)]`, `#[tokio::main]` | sinh binding, nhúng version |

### 4. Các kỹ thuật metaprogramming khác
- **C++**: chủ yếu là **template + constexpr**, metaprogramming ở mức kiểu rất mạnh. Ngoài ra có build script và công cụ sinh code bên ngoài.
- **Rust `build.rs`**: file Rust chạy **trước** khi biên dịch crate. Dùng để sinh code, dịch thư viện C, đọc file cấu hình… (xem demo `[4]` bên dưới).
- **Reflection** là khả năng chương trình tự **xem và sửa cấu trúc của chính nó lúc chạy**.
  - Java và C# có sẵn.
  - **Rust và C++ không có** reflection lúc chạy. Rust chỉ mô phỏng được bằng crate bên thứ ba.

**Demo `build.rs` (bổ sung):**
```rust
// build.rs
fn main() {
    let profile = std::env::var("PROFILE").unwrap_or_else(|_| "unknown".into());
    let target = std::env::var("TARGET").unwrap_or_else(|_| "unknown".into());
    println!("cargo:rustc-env=BUILD_INFO=profile={profile}, target={target}");
    println!("cargo:rerun-if-changed=build.rs");
}
// main.rs
println!("[4] BUILD_INFO = {}", env!("BUILD_INFO"));
```
- `env!("X")` là macro đọc biến môi trường **lúc biên dịch**. Giá trị được nhúng thẳng vào binary.

> 💡 **Embedded:** `build.rs` rất hay dùng trong firmware Rust:
> - nhúng phiên bản firmware hoặc git hash vào binary;
> - copy `memory.x` (linker script) cho `cortex-m-rt`;
> - dịch thư viện C của hãng (như ESP-IDF) qua `cc`/`bindgen`;
> - sinh code thanh ghi từ file SVD.

### 5. Hai nhóm macro trong Rust
```
                       Macro trong Rust
           ┌──────────────────┴───────────────────┐
   Declarative macro                         Procedural macro
   (macro_rules!)                    (crate riêng, proc-macro = true)
   - khớp mẫu (pattern)        ┌────────────────┼──────────────────┐
   - viết ngay trong crate   derive         attribute-like     function-like
   vd: vec!, println!       #[derive(X)]    #[route(GET,"/")]   sql!(SELECT ..)
                                            #[tokio::main]
```
Section này học **declarative** trước. Phần procedural giảng viên sẽ ra video sau.

### 6. Những macro bạn đã dùng từ đầu khóa
| Macro | Loại | Dùng ở |
|---|---|---|
| `println!`, `print!`, `eprintln!`, `format!`, `write!` | declarative (bên trong gọi `format_args!` built-in) | Section 2 |
| `vec!` | declarative | Section 14 |
| `panic!`, `assert!`, `assert_eq!` | declarative | Section 5, 15 |
| `#[derive(Debug, Clone, …)]` | procedural: derive | Section 12 |
| `#[test]` | attribute built-in | Section 5 |
| `#[tokio::main]` | procedural: attribute-like | Bài 159 |

**Dấu `!`** cho compiler biết đây là **lời gọi macro**, không phải lời gọi hàm.

**Vì sao `println!` phải là macro?**
1. **Số tham số thay đổi.** Rust không có hàm variadic như `printf(const char*, ...)` của C.
2. **Kiểm tra chuỗi format lúc biên dịch.** Thiếu tham số là **lỗi compile**, không phải lỗi lúc chạy như `printf`:
```
error: 2 positional arguments in format string, but there is 1 argument
 --> e1.rs:3:15
  |
3 |     println!("{} {}", name);
  |               ^^ ^^   ----
```
🆚 Trong C, `printf("%d %d\n", x);` vẫn compile (cùng lắm là một warning). Lúc chạy nó đọc rác trên stack, là hành vi không xác định (UB).

> 💡 **Embedded:** macro có mặt khắp nơi trong embedded Rust:
> - `#[entry]` (cortex-m-rt): đánh dấu hàm `main` của firmware;
> - `#[interrupt]`: khai báo hàm xử lý ngắt (ISR);
> - `defmt::info!`: log siêu nhẹ, chuỗi format nằm ở PC chứ không nằm trong flash;
> - code thanh ghi sinh từ file SVD (svd2rust).
>
> So với C: `#define GPIO_OUT (*(volatile uint32_t*)0x50000504)`. C không kiểm tra kiểu và không có hygiene.

### 7. 💻 Code đầy đủ
📄 [projects/s22_182_macro_intro/src/main.rs](../projects/s22_182_macro_intro/src/main.rs) · [build.rs](../projects/s22_182_macro_intro/build.rs) · chạy: `cargo run -q -p s22_182_macro_intro`
```rust
//! Section 22 - Bài 182: Introduction (macro & metaprogramming)
//! Chạy: cargo run -q -p s22_182_macro_intro
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── 1. Macro sinh code: tương đương #define DEFINE_VEC(T) của C ─────
// C dùng `vec_##T` để ghép tên; macro_rules! (std) KHÔNG ghép được định danh,
// nên ta truyền luôn tên struct mới làm tham số.
macro_rules! define_vec {
    ($name:ident, $t:ty) => {
        #[derive(Debug, Default)]
        struct $name {
            data: Vec<$t>,
        }

        impl $name {
            fn push(&mut self, x: $t) {
                self.data.push(x);
            }
            fn len(&self) -> usize {
                self.data.len()
            }
        }
    };
}

define_vec!(VecI32, i32); // sinh ra struct VecI32 { data: Vec<i32> } + impl
define_vec!(VecU8, u8); // sinh ra struct VecU8  { data: Vec<u8> }  + impl

// ── 2. square!: macro làm việc trên TOKEN/AST, không phải text ──────
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

fn next(counter: &mut i32) -> i32 {
    *counter += 1;
    *counter
}

fn main() {
    // [1] Dùng các struct do macro sinh ra
    let mut a = VecI32::default();
    a.push(-5);
    a.push(7);
    let mut b = VecU8::default();
    b.push(0xAB);
    println!("[1] {a:?} (len = {})", a.len());
    println!("[1] {b:?} (len = {})", b.len());

    // [2] square!(1 + 2): $x là MỘT biểu thức → (1 + 2) * (1 + 2) = 9
    //     C: #define SQUARE(x) x*x → SQUARE(1+2) = 1+2*1+2 = 5
    println!("[2] square!(1 + 2) = {}", square!(1 + 2));

    // [2] square!(next(..)) — biểu thức được CHÉP 2 lần → gọi next() 2 lần!
    //     (giống bẫy SQUARE(a++) của C — macro Rust vẫn chép token, chỉ là chép theo cây)
    let mut c = 0;
    let s = square!(next(&mut c));
    println!("[2] square!(next(&mut c)) = {s}, c = {c} (next() bị gọi 2 lần)");

    // [3] Các macro đã dùng trong khóa học
    let v = vec![1, 2, 3]; // vec!
    let msg = format!("{} phần tử", v.len()); // format!
    println!("[3] vec! = {v:?}, format! = {msg}"); // println!
    assert_eq!(v.len(), 3); // assert_eq!
    println!("[3] assert_eq! ok");
    // println!("{} {}", v.len());
    //     ⛔ error: 2 positional arguments in format string, but there is 1 argument

    // [4] Thông tin do build.rs "nướng" vào lúc biên dịch
    println!("[4] BUILD_INFO = {}", env!("BUILD_INFO"));
    println!(
        "[4] Package = {} v{}",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION")
    );
}
```
**Output:**
```
[1] VecI32 { data: [-5, 7] } (len = 2)
[1] VecU8 { data: [171] } (len = 1)
[2] square!(1 + 2) = 9
[2] square!(next(&mut c)) = 2, c = 2 (next() bị gọi 2 lần)
[3] vec! = [1, 2, 3], format! = 3 phần tử
[3] assert_eq! ok
[4] BUILD_INFO = profile=debug, target=x86_64-pc-windows-gnu
[4] Package = s22_182_macro_intro v0.1.0
```
> `[1]` 2 struct do macro sinh ra · `[2]` `square!(1 + 2)` = 9 (C ra 5); `next()` bị gọi 2 lần vì biểu thức bị chép · `[4]` chuỗi do `build.rs` sinh lúc biên dịch.

### 🏋️ Bài tập
**Bài 1 (cơ bản):** Viết macro `define_pair!(Name, T)` sinh `struct Name { a: T, b: T }` kèm `fn sum(&self) -> T` (giả sử `T` cộng được).
- Gợi ý: dùng `$name:ident`, `$t:ty`. Trong `impl` dùng `self.a + self.b`.
- Lời giải:
```rust
macro_rules! define_pair {
    ($name:ident, $t:ty) => {
        struct $name { a: $t, b: $t }
        impl $name { fn sum(&self) -> $t { self.a + self.b } }
    };
}
define_pair!(PairI32, i32);
define_pair!(PairF64, f64);
fn main() {
    println!("{}", PairI32 { a: 2, b: 3 }.sum());     // 5
    println!("{}", PairF64 { a: 0.5, b: 0.25 }.sum()); // 0.75
}
```

**Bài 2 (embedded):** Viết macro `max_of!(a, b)` trả về số lớn hơn mà **không đánh giá biểu thức 2 lần**. Đây là cách sửa bẫy `#define MAX(a,b) ((a)>(b)?(a):(b))` của C.
- Gợi ý: trong transcriber, gán `$a`, `$b` vào biến cục bộ trước, bọc trong `{{ ... }}` để macro trả về một giá trị.
- Lời giải:
```rust
macro_rules! max_of {
    ($a:expr, $b:expr) => {{
        let a = $a; // đánh giá ĐÚNG 1 lần
        let b = $b;
        if a > b { a } else { b }
    }};
}
fn read_adc(counter: &mut u32) -> u32 { *counter += 1; 100 * *counter }
fn main() {
    let mut reads = 0;
    let m = max_of!(read_adc(&mut reads), 150);
    println!("max = {m}, số lần đọc ADC = {reads}"); // max = 150, số lần đọc ADC = 1
}
```
> Với macro C `MAX(read_adc(), 150)`, ADC có thể bị đọc **2 lần**, tức là thêm một lần truy cập phần cứng ngoài ý muốn.

### ❓ Quiz
**Câu 1.** Metaprogramming là gì?
A. Lập trình trên nhiều luồng · B. Code sinh ra hoặc biến đổi code khác · C. Lập trình hướng đối tượng

**Câu 2.** Với `macro_rules! sq { ($x:expr) => { $x * $x }; }`, `sq!(2 + 3)` bằng bao nhiêu?
A. 11 · B. 25 · C. Không compile

**Câu 3.** Rust có reflection lúc chạy (runtime reflection) có sẵn không?
A. Có · B. Không, chỉ mô phỏng bằng crate ngoài

**Câu 4.** `#[derive(Debug)]` thuộc loại macro nào?
A. Declarative · B. Procedural derive · C. Attribute built-in

**Câu 5.** Vì sao `println!("{} {}", x)` báo lỗi lúc **biên dịch**?
A. Vì `println!` là macro, kiểm tra chuỗi format lúc compile · B. Vì Rust cấm `{}` · C. Nó không lỗi

**Câu 6.** `build.rs` chạy khi nào?
A. Lúc chương trình chạy · B. Trước khi biên dịch crate · C. Sau khi link

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | B | "Code viết ra code" |
| 2 | B | `$x` là một biểu thức → `(2+3)*(2+3)` = 25 (macro C không ngoặc ra 11) |
| 3 | B | Rust và C++ không có reflection lúc chạy |
| 4 | B | derive là một loại procedural macro |
| 5 | A | Chuỗi format được kiểm tra khi mở rộng macro |
| 6 | B | Cargo biên dịch và chạy `build.rs` trước |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Metaprogramming | Code sinh hoặc biến đổi code; macro là một cách làm |
| C preprocessor | Thay **text** trước khi compile; `##` ghép token; dễ dính bẫy ưu tiên toán tử và đánh giá 2 lần |
| Macro Rust | Làm việc trên **token tree/AST**, có hygiene; `!` để gọi |
| 2 nhóm | Declarative `macro_rules!` · Procedural (derive / attribute-like / function-like) |
| Khác | `build.rs` (trước khi build), không có reflection lúc chạy |

> 🔑 **Ý quan trọng nhất:** macro Rust sinh code **lúc biên dịch** và hiểu cấu trúc code (không phải text như C). Nhờ đó nó mạnh mà vẫn an toàn hơn `#define`.

---

## Bài 183: Writing declarative macros

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Viết được macro `macro_rules!` đầu tiên và gọi nó đúng cú pháp.
- Hiểu cấu trúc một rule: `(matcher) => { transcriber };`.
- Biết macro được **mở rộng tại chỗ** lúc biên dịch và có **hygiene**.
- Biết macro phải được định nghĩa **trước** chỗ dùng trong file.

### 1. Declarative macro là gì?
- Là macro viết bằng `macro_rules!`. Gọi là "declarative" (khai báo) vì bạn **khai báo một bộ mẫu (pattern)** và **đoạn code thay thế** cho từng mẫu.
- **Mở rộng tại chỗ (in-place expansion) lúc biên dịch**: lời gọi macro được thay bằng code sinh ra. Đây là khác biệt chính so với gọi hàm, vốn là một lần nhảy (call) lúc chạy.
- Khớp mẫu trên **token tree**, sẽ học ở [Bài 185](#bài-185-tokens-and-token-trees).
- **Hygienic** mặc định: tên biến trong code của bạn không đụng tên biến khai báo bên trong macro.
- Viết và dùng **ngay trong crate**, không cần crate riêng như procedural macro.

### 2. Macro đầu tiên
```rust
macro_rules! hello_world {
    () => {
        println!("Hello, world!");
    };
}

fn main() {
    hello_world!();
}
```
Giải phẫu:
```
macro_rules! hello_world {        ← `macro_rules!` là cú pháp của compiler (không phải macro thường)
│            └─ tên macro
│   () => { println!(...); };     ← MỘT rule
│   │      └──────────────┘ └ dấu ; ngăn cách các rule (rule cuối có thể bỏ)
│   │       transcriber: code sẽ được sinh ra
│   └ matcher: mẫu token cần khớp (ở đây: rỗng)
}
```
- **Matcher** là mẫu token tree. Viết trong `()`, `[]` hay `{}` đều được. Quy ước thường dùng `()` cho matcher và `{}` cho transcriber.
- `=>` ngăn cách matcher và transcriber.
- **Transcriber** là code được phát ra khi mẫu khớp.

### 3. Gọi macro: phải có `!`
```rust
hello_world!();   // ✅
hello_world![];   // ✅ cũng được (bổ sung)
hello_world! {}   // ✅ cũng được; ở vị trí câu lệnh/item, dạng {} không cần ; ở cuối
```
Quên `!`, compiler tưởng là gọi hàm:
```
error[E0423]: cannot find function `hello_world` in this scope
 --> e2.rs:2:13
  |
2 | fn main() { hello_world(); }
  |             ^^^^^^^^^^^ not found in this scope
  |
  = note: a macro named `hello_world` exists in another namespace
help: use `!` to invoke the macro
  |
2 | fn main() { hello_world!(); }
  |                        +
```
Truyền token mà không rule nào nhận:
```
error: no rules expected `1`
 --> e3.rs:2:26
  |
1 | macro_rules! hello_world { () => { println!("Hello, world!"); }; }
  | ------------------------ when calling this macro
2 | fn main() { hello_world!(1); }
  |                          ^ no rules expected this token in macro call
  |
  = note: while trying to match end of macro
```

### 4. Nhiều rule: thử từ trên xuống (bổ sung, xem trước)
```rust
macro_rules! greet {
    () => { println!("rule 1: không có token"); };
    (fw) => { println!("rule 2: đúng token `fw`"); };
    (boot now) => { println!("rule 3: đúng 2 token `boot now`"); };
}
```
- `fw` trong matcher là **token cố định**, chỉ khớp khi gọi đúng `greet!(fw)`.
- Muốn nhận "bất kỳ giá trị nào" phải dùng **metavariable** (`$x:expr`…), học ở [Bài 186](#bài-186-writing-a-rule-of-the-declarative-macro).

### 5. Hygiene: biến trong macro không "rò" ra ngoài (bổ sung)
```rust
macro_rules! make_x { () => { let x = 10; println!("trong macro: x = {x}"); }; }
let x = 1;
make_x!();
println!("ngoài macro: x = {x}"); // vẫn là 1
```
Chiều ngược lại, macro cũng **không thấy** biến cục bộ của người gọi nếu không được truyền vào:
```
error[E0425]: cannot find value `y` in this scope
 --> e4.rs:2:45
  |
2 | macro_rules! use_y { () => { println!("{}", y); }; }
  |                                             ^ not found in this scope
...
6 |     use_y!();
  |     -------- in this macro invocation
  |
help: an identifier with the same name exists, but is not accessible due to macro hygiene
```
🆚 Macro C **không có hygiene**: `#define SET_X() int x = 10;` khai báo `x` ngay trong scope của người gọi, dễ đè hoặc trùng tên. Chi tiết ở [Bài 194](#bài-194-about-macro-hygiene).

### 6. ⚠️ Phải định nghĩa trước khi dùng (bổ sung)
`macro_rules!` có **textual scope**: compiler đọc file từ trên xuống, nên macro chỉ dùng được **sau** chỗ định nghĩa.
```
error: cannot find macro `early` in this scope
 --> e5.rs:1:13
  |
1 | fn main() { early!(); }
  |             ^^^^^ consider moving the definition of `early` before this call
  |
note: a macro with the same name exists, but it appears later
```
> Dùng macro ở file hoặc module khác thì cần `#[macro_export]` / `#[macro_use]`. Xem [Bài 191](#bài-191-using-different-fragment-specifiers-exercise).

### 7. Macro vs hàm (bổ sung)
| | Hàm `fn` | Macro `macro_rules!` |
|---|---|---|
| Khi nào xử lý | gọi lúc chạy (call/ret) | **mở rộng lúc biên dịch**, dán code tại chỗ |
| Số tham số | cố định | thay đổi được (`println!`) |
| Sinh struct/impl/fn | ❌ | ✅ |
| Kiểm tra kiểu | ở chữ ký hàm | sau khi mở rộng, trên code sinh ra |
| Kích thước code | một bản trong flash | mỗi lần gọi là **một bản sao** → có thể phình flash |
| Debug | dễ (có stack frame) | khó hơn (lỗi chỉ vào code sinh ra) |

> 💡 **Embedded:** macro như `log_boot!()` dùng ở 50 chỗ thì sinh code ở 50 chỗ. Trên MCU flash nhỏ (vài chục KB), logic dài nên đặt trong **hàm**, còn macro chỉ làm lớp vỏ mỏng gọi hàm đó. `defmt` làm đúng như vậy.

### 8. 💻 Code đầy đủ
📄 [projects/s22_183_declarative_macros/src/main.rs](../projects/s22_183_declarative_macros/src/main.rs) · chạy: `cargo run -q -p s22_183_declarative_macros`
```rust
//! Section 22 - Bài 183: Writing declarative macros
//! Chạy: cargo run -q -p s22_183_declarative_macros
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ⚠️ Macro phải được ĐỊNH NGHĨA TRƯỚC chỗ dùng trong file (textual scope).
// early!();
//     ⛔ error: cannot find macro `early` in this scope

// ── 1. Macro đơn giản nhất: 1 rule, matcher rỗng ───────────────────
macro_rules! hello_world {
    () => {
        println!("Hello, world!");
    };
}

// ── 2. Nhiều rule: thử lần lượt từ trên xuống ───────────────────────
macro_rules! greet {
    () => {
        println!("[2] rule 1: không có token");
    };
    (fw) => {
        println!("[2] rule 2: đúng token `fw`");
    };
    (boot now) => {
        println!("[2] rule 3: đúng 2 token `boot now`");
    };
}

// ── 3. Hygiene: biến bên trong macro không "rò" ra ngoài ────────────
macro_rules! make_x {
    () => {
        let x = 10; // x này thuộc "ngữ cảnh macro"
        println!("[3] trong macro: x = {x}");
    };
}

// ── 4. Embedded: macro log khởi động ────────────────────────────────
macro_rules! log_boot {
    () => {
        println!("[4] [BOOT] clock ok, uart ok, gpio ok");
    };
}

fn main() {
    // [1] Gọi macro: tên + `!` + delimiter
    hello_world!();
    hello_world![];
    hello_world! {}
    // hello_world();
    //     ⛔ error[E0423]: cannot find function `hello_world` in this scope
    //        help: use `!` to invoke the macro
    // hello_world!(1);
    //     ⛔ error: no rules expected `1`

    // [2] Rule nào khớp thì rule đó được dùng
    greet!();
    greet!(fw);
    greet!(boot now);

    // [3] Hygiene
    let x = 1;
    make_x!();
    println!("[3] ngoài macro: x = {x} (không bị macro ghi đè)");

    // [4]
    log_boot!();
}
```
**Output:**
```
Hello, world!
Hello, world!
Hello, world!
[2] rule 1: không có token
[2] rule 2: đúng token `fw`
[2] rule 3: đúng 2 token `boot now`
[3] trong macro: x = 10
[3] ngoài macro: x = 1 (không bị macro ghi đè)
[4] [BOOT] clock ok, uart ok, gpio ok
```

### 🏋️ Bài tập
**Bài 1 (cơ bản):** Viết macro `separator!()` in ra một dòng `----------`. Gọi nó bằng cả 3 kiểu delimiter.
- Lời giải:
```rust
macro_rules! separator { () => { println!("----------"); }; }
fn main() {
    separator!();
    separator![];
    separator! {}
}
```

**Bài 2 (embedded):** Viết macro `led!` có 2 rule: `led!(on)` in `"LED ON (GPIO set)"`, `led!(off)` in `"LED OFF (GPIO clear)"`. Thử gọi `led!(blink)` để xem lỗi.
- Lời giải:
```rust
macro_rules! led {
    (on) => { println!("LED ON (GPIO set)"); };
    (off) => { println!("LED OFF (GPIO clear)"); };
}
fn main() {
    led!(on);
    led!(off);
    // led!(blink); ⛔ error: no rules expected `blink`
}
```

### ❓ Quiz
**Câu 1.** Thành phần nào là **transcriber** trong `() => { println!("hi"); };`?
A. `()` · B. `=>` · C. `{ println!("hi"); }`

**Câu 2.** `hello_world();` (không `!`) cho lỗi gì?
A. E0423 cannot find function · B. no rules expected · C. Compile bình thường

**Câu 3.** Gọi macro trước dòng `macro_rules!` của nó trong cùng file thì sao?
A. Vẫn chạy · B. `cannot find macro` · C. Warning

**Câu 4.** Macro mở rộng lúc nào?
A. Lúc chạy · B. Lúc biên dịch, trước type check · C. Lúc link

**Câu 5.** Có thể gọi `hello_world![]` không?
A. Có · B. Không

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | C | Matcher `()`, ngăn cách `=>`, transcriber `{...}` |
| 2 | A | Có gợi ý `help: use ! to invoke the macro` |
| 3 | B | Textual scope: phải định nghĩa trước |
| 4 | B | Mở rộng xong mới kiểm tra kiểu |
| 5 | A | `()`, `[]`, `{}` đều dùng được |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Cú pháp | `macro_rules! ten { (matcher) => { transcriber }; ... }` |
| Gọi | `ten!(..)` / `ten![..]` / `ten!{..}` — bắt buộc có `!` |
| Rule | Thử lần lượt từ trên xuống; không rule nào khớp → `no rules expected` |
| Hygiene | Biến cục bộ trong macro và ngoài macro không lẫn vào nhau |
| Thứ tự | Định nghĩa trước, dùng sau (textual scope) |

> 🔑 **Ý quan trọng nhất:** một macro là một danh sách các cặp "mẫu → code". Compiler tìm mẫu khớp đầu tiên rồi dán code tương ứng vào chỗ gọi.

---

## Bài 184: Writing declarative macros contd.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết cách **xem code sau khi macro mở rộng** (`cargo expand`).
- Thấy transcriber được **dán nguyên văn** vào chỗ gọi.
- Biết `println!` cũng là `macro_rules!` và `format_args!` là macro built-in.
- Hiểu vì sao rule `(name)` **không** nhận tham số.

### 1. Xem code sau khi mở rộng
Giảng viên dùng **`cargo expand`** (cài bằng `cargo install cargo-expand`). Máy này chưa cài nên note dùng `-Zunpretty=expanded` (xem khung 🔧 đầu note). Kết quả là **code thật** compiler sinh ra:

**Output mở rộng thật** (`RUSTC_BOOTSTRAP=1 cargo rustc -q -p s22_184_macro_expand --bin s22_184_macro_expand -- -Zunpretty=expanded`, trích phần `main`):
```rust
fn main() {
    // [1] Mở rộng tại chỗ (in-place expansion)

    // [2]
    // hello(kiran);
    //     ⛔ error[E0423]: cannot find function `hello` in this scope
    //        (+ E0425: cannot find value `kiran`) — help: use `!` to invoke the macro
    // hello!(kiran);
    //     ⛔ error: no rules expected `kiran`
    //        no rules expected this token in macro call
    { ::std::io::_print(format_args!("[1] ")); };
    { { ::std::io::_print(format_args!("Hello, world!\n")); }; };
    ;
    { ::std::io::_print(format_args!("[2] Hello, world!\n")); };
    ;
    {
        ::std::io::_print(format_args!("[2] rule (name): chỉ khớp khi gọi đúng hello!(name)\n"));
    };
    ;
}
```
Nhận xét:
- `hello_world!()` biến thành `{ { ::std::io::_print(format_args!("Hello, world!\n")); }; };`. Cặp `{ }` thêm trong transcriber xuất hiện **y nguyên**, chứng tỏ transcriber được **dán nguyên văn**.
- Comment trong `main` bị dồn lên trên vì comment không phải token; công cụ in lại code không giữ đúng vị trí của chúng.
- Mở rộng macro diễn ra **trước** bước phân giải tên và kiểm tra kiểu. Pipeline đầy đủ ở [Bài 185](#bài-185-tokens-and-token-trees):
```
source → tokens → token trees → MỞ RỘNG MACRO → AST → resolve tên → type check → borrow check → máy
```

🆚 Trong C, `gcc -E file.c` in ra code sau tiền xử lý, tương đương `cargo expand`.

### 2. `println!` cũng là `macro_rules!`
Định nghĩa thật trong std (rust-src của toolchain đang cài, `library/std/src/macros.rs`):
```rust
macro_rules! println {
    () => {
        $crate::print!("\n")
    };
    ($($arg:tt)*) => {{
        $crate::io::_print($crate::format_args_nl!($($arg)*));
    }};
}
```
- Rule 2 nhận **mọi token** (`$($arg:tt)*`) và chuyển hết cho `format_args_nl!`.
- `format_args!` / `format_args_nl!` là macro **built-in** của compiler. Compiler tự xử lý chúng, nên `cargo expand` dừng ở `format_args!(...)` và không mở rộng sâu hơn.

### 3. Rule `(name)` KHÔNG phải tham số
Giảng viên đổi tên macro thành `hello` và thêm rule thứ 2:
```rust
macro_rules! hello {
    () => { println!("Hello, world!"); };
    (name) => { println!("Hello, {}", name); };   // ý định: nhận một tên
}
hello!(kiran);
```
**Lỗi 1.** Quên `!`, gọi `hello(kiran)`:
```
error[E0425]: cannot find value `kiran` in this scope
error[E0423]: cannot find function `hello` in this scope
help: use `!` to invoke the macro
```
> Giảng viên nhắc tới "expected function, found macro". Compiler 1.100 thực tế báo `E0423: cannot find function` kèm gợi ý dùng `!`.

**Lỗi 2.** Gọi `hello!(kiran)`:
```
error: no rules expected `kiran`
 --> e6.rs:5:20
  |
1 | macro_rules! hello {
  | ------------------ when calling this macro
...
5 | fn main() { hello!(kiran); }
  |                    ^^^^^ no rules expected this token in macro call
```
**Vì sao?** Trong matcher, `name` là **token cố định**: rule chỉ khớp khi gọi đúng `hello!(name)`. Nó **không phải** tham số. Muốn bắt "một giá trị bất kỳ" phải dùng **metavariable** có `$` và fragment specifier:
```rust
($name:literal) => { println!("Hello, {}", $name); };   // xem trước, học ở Bài 186
```

> 💡 **Embedded:** nên xem code mở rộng khi dùng macro của HAL hoặc `defmt`. Một dòng `info!()` có thể sinh khá nhiều code. Khi flash sắp đầy, `cargo expand` (kèm `cargo bloat`) giúp tìm ra phần nào đang chiếm chỗ.

### 4. 💻 Code đầy đủ
📄 [projects/s22_184_macro_expand/src/main.rs](../projects/s22_184_macro_expand/src/main.rs) · chạy: `cargo run -q -p s22_184_macro_expand`
```rust
//! Section 22 - Bài 184: Writing declarative macros contd.
//! Chạy: cargo run -q -p s22_184_macro_expand
//! Xem code sau khi mở rộng (cần cài): cargo expand -p s22_184_macro_expand
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

macro_rules! hello_world {
    () => {
        // Cặp { } dưới đây là của TRANSCRIBER — được dán nguyên vào chỗ gọi
        {
            println!("Hello, world!");
        };
    };
}

macro_rules! hello {
    () => {
        println!("[2] Hello, world!");
    };
    // ⚠️ `name` ở đây là TOKEN cụ thể `name`, không phải tham số!
    (name) => {
        println!("[2] rule (name): chỉ khớp khi gọi đúng hello!(name)");
    };
}

fn main() {
    // [1] Mở rộng tại chỗ (in-place expansion)
    print!("[1] ");
    hello_world!();

    // [2]
    hello!();
    hello!(name);
    // hello(kiran);
    //     ⛔ error[E0423]: cannot find function `hello` in this scope
    //        (+ E0425: cannot find value `kiran`) — help: use `!` to invoke the macro
    // hello!(kiran);
    //     ⛔ error: no rules expected `kiran`
    //        no rules expected this token in macro call
}
```
**Output:**
```
[1] Hello, world!
[2] Hello, world!
[2] rule (name): chỉ khớp khi gọi đúng hello!(name)
```

### 🏋️ Bài tập
**Bài 1:** Viết macro `banner!()` có transcriber gồm **2** câu lệnh `println!`. Đoán xem code mở rộng có bao nhiêu cặp `{ }`, rồi kiểm tra bằng lệnh ở khung 🔧.
- Lời giải:
```rust
macro_rules! banner {
    () => {
        println!("=== FW v1.0 ===");
        println!("build ok");
    };
}
fn main() { banner!(); }
// Mở rộng: { ::std::io::_print(format_args!("=== FW v1.0 ===\n")); };
//          { ::std::io::_print(format_args!("build ok\n")); };
// → mỗi println! tự sinh một cặp { } (do rule ($($arg:tt)*) => {{ ... }} của std)
```

**Bài 2:** Sửa rule `(name)` để `hello!(name)` in ra `"bạn đã gọi đúng token name"`, còn `hello!()` in `"Hello, world!"`. Giải thích vì sao `hello!(kiran)` vẫn lỗi.
- Lời giải: chính là macro `hello` trong crate của bài. `kiran` ≠ token `name`, nên không rule nào khớp.

### ❓ Quiz
**Câu 1.** Công cụ nào in code sau khi macro mở rộng?
A. `cargo check` · B. `cargo expand` · C. `cargo doc`

**Câu 2.** `format_args!` là loại macro nào?
A. `macro_rules!` trong std · B. Built-in của compiler · C. Procedural derive

**Câu 3.** Matcher `(name)` khớp với lời gọi nào?
A. `hello!(kiran)` · B. `hello!(name)` · C. Mọi ident

**Câu 4.** Mở rộng macro xảy ra trước hay sau type check?
A. Trước · B. Sau

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | B | Tương đương `gcc -E` |
| 2 | B | Compiler tự xử lý, không mở rộng được |
| 3 | B | Token cố định, không phải tham số |
| 4 | A | Mở rộng xong mới có AST để kiểm tra kiểu |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `cargo expand` | Xem code sinh ra (như `gcc -E`); transcriber được dán nguyên văn |
| `println!` | `macro_rules!` trong std → `format_args!` built-in |
| Token cố định | Chữ không có `$` trong matcher phải khớp **y hệt** |
| Lỗi thường gặp | Quên `!` (E0423), `no rules expected` |

> 🔑 **Ý quan trọng nhất:** muốn hiểu macro, hãy **xem code nó sinh ra**.

---

## Bài 185: Tokens and Token Trees

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết **token** là gì và các loại token.
- Hiểu **token tree**: một token đơn **hoặc** một nhóm trong `()`/`[]`/`{}`.
- Nắm các giai đoạn compiler xử lý code, và macro mở rộng ở bước nào.
- Tự đếm được số token tree trong một đoạn code.

### 1. Token là gì?
**Token** là đơn vị nhỏ nhất có nghĩa của code. Declarative macro **luôn** nhận đầu vào là token tree, nên phải hiểu token mới viết được mẫu.

Ví dụ `fn main() { hello!("kiran"); }`:
| Token | Loại |
|---|---|
| `fn` | keyword |
| `main` | identifier |
| `(` `)` | delimiter (cặp ngoặc tạo nhóm) |
| `{` | delimiter |
| `hello` | identifier |
| `!` | punctuation |
| `(` `)` | delimiter (nhóm) |
| `"kiran"` | literal (chuỗi); các literal khác: số nguyên `42`, ký tự `'c'`, byte `b'a'` |
| `;` | punctuation |
| `}` | delimiter |

- Khoảng trắng và comment **không** phải token.
- Dấu nhiều ký tự như `=>`, `::`, `..=` là **một** token. Lifetime `'a` cũng là **một** token (bổ sung, đã kiểm chứng ở output `[1]`).

### 2. Token tree
**Token tree (tt)** là MỘT trong hai thứ:
1. **Một token đơn** (không phải ngoặc): identifier, literal, punctuation.
2. **Một nhóm** trong `( )`, `[ ]` hoặc `{ }`, chứa bên trong một dãy token tree khác.

```
hello!("kiran");        → 4 token tree:
 ├─ hello               (ident)
 ├─ !                   (punct)
 ├─ ( ... )             (NHÓM — 1 token tree)
 │   └─ "kiran"         (literal)
 └─ ;                   (punct)

a + 1, [x, y] { z }     → 6 token tree ở cấp ngoài cùng:
 ├─ a  ├─ +  ├─ 1  ├─ ,
 ├─ [ ... ]  ──┬─ x ├─ , └─ y
 └─ { ... }  ──└─ z
```
- Mọi token đơn đều là token tree.
- Mọi nhóm là **một** token tree, dù bên trong có bao nhiêu token.
- Delimiter phải **cân bằng**: mở bao nhiêu thì đóng bấy nhiêu. Không cân bằng thì lỗi ngay ở bước tách token, trước cả khi macro chạy:
```
error: mismatched closing delimiter: `}`
 --> e7.rs:2:17
  |
2 | fn main() { foo!(a, (b); }
  |           -     ^        ^ mismatched closing delimiter
  |           |     |
  |           |     unclosed delimiter
  |           closing delimiter possibly meant for this
```

**Kiểm chứng bằng code (xem trước, bổ sung).** Macro `token_trees!` dùng `$($t:tt)*` ("0 hay nhiều token tree") và `stringify!` để in từng tt. Xem output bên dưới: `(a + 1)` chỉ là **1** tt, còn `a + 1` là **3**.

### 3. Các giai đoạn sau `cargo build`
```
 main.rs (text)
     │ 1. Lexing / tokenization: tách thành TOKEN (bỏ khoảng trắng, comment)
     ▼
 tokens ──▶ 2. Gom thành TOKEN TREE (khớp cặp ( ) [ ] { })
     │
     ▼
 3. MỞ RỘNG MACRO  ◀──────────┐  khớp mẫu → gắn (bind) metavariable → thay thế
     │ code mới có macro?  ───┘  (lặp tới khi hết macro)
     ▼
 4. Parse → AST (cây cú pháp)
     ▼
 5. Biên dịch thật sự: phân giải tên (name resolution) → HIR
     → type check → MIR → borrow check → LLVM IR → mã máy
```
- Bước 3 chỉ chạy khi có macro. Vì nó nằm **trước** type check, macro không biết kiểu của biến. Nó chỉ thấy token.

🆚 **So với C (bổ sung):** preprocessor C cũng làm việc trên "preprocessing token". Nhưng khi tách tham số macro, nó chỉ tôn trọng cặp `( )`, không tôn trọng `{}` hay `[]`:
```c
#define FOO(x) x
FOO({a, b})   // ❌ C hiểu là 2 tham số: "{a" và "b}" → lỗi "passed 2 arguments"
```
Trong Rust, `{a, b}` là **một** token tree nên không có vấn đề này.

> 💡 **Embedded:** các DSL dạng macro trong embedded dựa hoàn toàn vào việc khớp token tree. Ví dụ: bảng gắn ngắt `bind_interrupts!(struct Irqs { UART0 => InterruptHandler; })` của Embassy, hay macro định nghĩa field thanh ghi.

### 4. 💻 Code đầy đủ
📄 [projects/s22_185_token_trees/src/main.rs](../projects/s22_185_token_trees/src/main.rs) · chạy: `cargo run -q -p s22_185_token_trees`
```rust
//! Section 22 - Bài 185: Tokens and Token Trees
//! Chạy: cargo run -q -p s22_185_token_trees
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// (xem trước) `$($t:tt)*` = "0 hay nhiều token tree"; stringify! biến mỗi tt thành chuỗi
macro_rules! token_trees {
    ($($t:tt)*) => {
        [$(stringify!($t)),*]
    };
}

fn show(label: &str, tts: &[&str]) {
    println!("{label:<34} -> {} tt: {tts:?}", tts.len());
}

fn main() {
    // [1] Token đơn: mỗi token là một token tree
    show("[1] a + 1", &token_trees!(a + 1));
    show("[1] -1", &token_trees!(-1));
    // [1] Token nhiều ký tự vẫn là MỘT token
    show(
        "[1] a => b :: c ..= d 'a",
        &token_trees!(a => b :: c ..= d 'a),
    );

    // [2] Nhóm (), [], {} = MỘT token tree (bên trong chứa tt khác)
    show("[2] (a + 1)", &token_trees!((a + 1)));
    show("[2] x [1,2] {y}", &token_trees!(x [1,2] {y}));
    show(
        "[2] a + 1, [x, y] { z }",
        &token_trees!(a + 1, [x, y] { z }),
    );

    // [3] Ví dụ của bài: lời gọi macro và hàm main
    show("[3] hello!(\"kiran\");", &token_trees!(hello!("kiran");));
    show(
        "[3] fn main() { hello!(\"kiran\"); }",
        &token_trees!(
            fn main() {
                hello!("kiran");
            }
        ),
    );
    // token_trees!(a, (b);
    //     ⛔ error: mismatched closing delimiter — delimiter phải cân bằng
}
```
**Output:**
```
[1] a + 1                          -> 3 tt: ["a", "+", "1"]
[1] -1                             -> 2 tt: ["-", "1"]
[1] a => b :: c ..= d 'a           -> 8 tt: ["a", "=>", "b", "::", "c", "..=", "d", "'a"]
[2] (a + 1)                        -> 1 tt: ["(a + 1)"]
[2] x [1,2] {y}                    -> 3 tt: ["x", "[1,2]", "{y}"]
[2] a + 1, [x, y] { z }            -> 6 tt: ["a", "+", "1", ",", "[x, y]", "{ z }"]
[3] hello!("kiran");               -> 4 tt: ["hello", "!", "(\"kiran\")", ";"]
[3] fn main() { hello!("kiran"); } -> 4 tt: ["fn", "main", "()", "{ hello!(\"kiran\"); }"]
```
> Để ý `-1` là **2** token (`-` và `1`), và `fn main() {...}` chỉ là **4** tt ở cấp ngoài: `fn`, `main`, `()`, `{...}`.

### 🏋️ Bài tập
**Bài 1:** Đoán số token tree ở cấp ngoài cùng, rồi kiểm chứng bằng `token_trees!`:
(a) `x = [1, 2, 3];` (b) `if a { b } else { c }` (c) `Vec::<u8>::new()`
- Lời giải (đã chạy):
  - (a) 4: `x`, `=`, `[1, 2, 3]`, `;`
  - (b) 5: `if`, `a`, `{ b }`, `else`, `{ c }`
  - (c) 8: `Vec`, `::`, `<`, `u8`, `>`, `::`, `new`, `()`. Dấu `<` `>` **không** phải delimiter của token tree, chỉ là punctuation.

**Bài 2:** Vì sao `foo!(a, (b);` báo lỗi ngay cả khi macro `foo!` nhận mọi thứ (`$($t:tt)*`)?
- Lời giải: lỗi xảy ra ở **bước 2** (gom token tree), trước khi macro được gọi. Delimiter không cân bằng thì không có token tree hợp lệ để đưa vào macro.

### ❓ Quiz
**Câu 1.** `(a + 1)` có bao nhiêu token tree ở cấp ngoài?
A. 1 · B. 3 · C. 5

**Câu 2.** `=>` là mấy token?
A. 1 · B. 2

**Câu 3.** Ký tự nào **không** tạo nhóm token tree?
A. `[ ]` · B. `{ }` · C. `< >`

**Câu 4.** Macro mở rộng trước hay sau khi parse thành AST?
A. Trước · B. Sau

**Câu 5.** Khoảng trắng có phải token không?
A. Có · B. Không

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | A | Cả nhóm là một tt |
| 2 | A | Dấu nhiều ký tự vẫn là một token |
| 3 | C | `< >` chỉ là punctuation |
| 4 | A | Mở rộng xong mới parse code kết quả thành AST |
| 5 | B | Bị bỏ qua khi tách token |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Token | Keyword, identifier, literal, punctuation, delimiter; bỏ khoảng trắng và comment |
| Token tree | Một token đơn **hoặc** một nhóm `()`/`[]`/`{}` |
| Pipeline | lex → token tree → **mở rộng macro** → AST → resolve → type check → borrow check → LLVM |
| Cân bằng | Delimiter phải khớp cặp, nếu không thì lỗi trước khi macro chạy |

> 🔑 **Ý quan trọng nhất:** macro không thấy "code" hay "kiểu", nó chỉ thấy **cây token**. Viết mẫu macro nghĩa là mô tả hình dạng của cây token đó.

---

## Bài 186: Writing a rule of the declarative macro

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Viết được rule có **metavariable** `$name:literal`.
- Phân biệt **binding** (bắt token trong matcher) và **substitution** (thay vào transcriber).
- Biết **fragment specifier** là gì. Giảng viên gọi nhầm là "format specifier".
- Hiểu vì sao **thứ tự rule** quan trọng.

### 1. Sửa rule để nhận tên
Lời gọi `hello!("kiran")` được so lần lượt với từng rule:
```rust
macro_rules! hello {
    () => { println!("Hello, world!"); };              // rule 1: mẫu rỗng
    ($name:literal) => { println!("Hello, {}", $name); }; // rule 2
}
hello!("kiran");   // → Hello, kiran
```
```
 Lời gọi: hello!( "kiran" )
                  └──┬──┘ token tree đầu vào: 1 literal
 Rule 1:  ( )                 ✗ không khớp (có 1 token, mẫu rỗng)
 Rule 2:  ( $name:literal )   ✓ khớp → BIND  $name = "kiran"
 Transcriber: println!("Hello, {}", $name);
              ── SUBSTITUTE ──▶ println!("Hello, {}", "kiran");
```
Giải phẫu `$name:literal`:
| Phần | Ý nghĩa |
|---|---|
| `$` | báo hệ thống macro: **bắt (bind)** token vào biến này |
| `name` | **metavariable**: tên cục bộ trong định nghĩa macro, không đụng tên trong `main` |
| `:literal` | **fragment specifier**: chỉ nhận token loại *literal* |

> ⚠️ **Sửa thuật ngữ:** giảng viên gọi `literal` là "format specifier". Tên đúng là **fragment specifier**. "Format specifier" là `{}` / `{:?}` trong `println!`.

- Trong transcriber, `$name` được **thay thế (substitution)** bằng token đã bắt.
- Quên `$` trong transcriber, compiler tìm biến thường tên `name` và không thấy:
```
error[E0425]: cannot find value `name` in this scope
 --> f1.rs:3:48
  |
3 |     ($name:literal) => { println!("Hello, {}", name); };
  |                                                ^^^^ not found in this scope
4 | }
5 | fn main() { hello!("kiran"); }
  |             --------------- in this macro invocation
```
- Dấu `;` ở cuối rule cuối cùng là tùy chọn.

### 2. `literal` nhận những gì? (bổ sung)
Đã kiểm chứng: chuỗi `"str"`, ký tự `'c'`, số nguyên `42`, số thực `2.5`, `true`/`false`, byte string `b"ab"`, và cả số âm `-1` (literal có dấu `-` phía trước). Xem output `[3]` bên dưới.

Truyền **identifier** (không có ngoặc kép) vào rule `literal` thì lỗi:
```
error: no rules expected `kiran`
 --> f2.rs:5:20
  |
5 | fn main() { hello!(kiran); }
  |                    ^^^^^ no rules expected this token in macro call
```
Muốn nhận identifier thì dùng `$name:ident`, rồi `stringify!($name)` để biến nó thành chuỗi:
```rust
macro_rules! hello_ident { ($name:ident) => { println!("Hello, {}", stringify!($name)); }; }
hello_ident!(kiran);   // Hello, kiran
```

### 3. Thứ tự rule: cụ thể trước, tổng quát sau (bổ sung)
Rule được thử **từ trên xuống, khớp rule nào dùng rule đó**. Rule bắt mọi thứ (`$x:tt`) đặt đầu tiên sẽ **nuốt** hết các rule sau:
```rust
macro_rules! bad_order  { ($x:tt) => {"catch-all"}; (fw) => {"rule (fw)"}; }
macro_rules! good_order { (fw) => {"rule (fw)"}; ($x:tt) => {"catch-all"}; }
bad_order!(fw)   // "catch-all"   ← rule (fw) không bao giờ được dùng
good_order!(fw)  // "rule (fw)"
```

### 4. Danh sách fragment specifier (xem trước, học kỹ ở Bài 190)
`ident`, `expr`, `ty`, `literal`, `tt`, `block`, `stmt`, `pat`, `pat_param`, `path`, `item`, `meta`, `lifetime`, `vis`. Bảng đầy đủ ở [Bài 190](#bài-190-about-fragment-specifiers).

### 5. Bài tập của giảng viên: 2 tên
Đề: thêm rule để gọi được `hello!("x", "y")`. Trước khi sửa:
```
error: no rules expected `,`
 --> f3.rs:5:23
  |
5 | fn main() { hello!("x", "y"); }
  |                       ^ no rules expected this token in macro call
  |
note: while trying to match meta-variable `$name:literal`
```
**Lời giải:**
```rust
($n1:literal, $n2:literal) => { println!("Hello, {} and {}", $n1, $n2); };
```
- Dấu `,` trong matcher **không** có `$`, nên nó là **token cố định**: lời gọi phải có đúng dấu phẩy ở vị trí đó.
- Gọi `hello!("x" "y")` (thiếu phẩy) hay `hello!("x"; "y")` đều không khớp.

> 💡 **Embedded:** `concat!` + `literal` ghép chuỗi **lúc biên dịch**, không tốn RAM hay thời gian lúc chạy:
> ```rust
> macro_rules! log { ($msg:literal) => { println!(concat!("[FW] ", $msg)) }; }
> log!("boot ok");   // chuỗi "[FW] boot ok" nằm sẵn trong flash
> ```
> 🆚 Trong C: `#define LOG(msg) puts("[FW] " msg)`. C ghép 2 chuỗi literal đặt cạnh nhau.

### 6. 💻 Code đầy đủ
📄 [projects/s22_186_macro_rule_binding/src/main.rs](../projects/s22_186_macro_rule_binding/src/main.rs) · chạy: `cargo run -q -p s22_186_macro_rule_binding`
```rust
//! Section 22 - Bài 186: Writing a rule of the declarative macro
//! Chạy: cargo run -q -p s22_186_macro_rule_binding
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── 1. Rule có metavariable: $name:literal ──────────────────────────
macro_rules! hello {
    () => {
        println!("[1] Hello, world!");
    };
    // $name = metavariable, literal = fragment specifier
    ($name:literal) => {
        println!("[1] Hello, {}", $name); // $name: THAY THẾ (substitution)
    };
    // Bài tập của giảng viên: 2 tên (dấu `,` là token phải khớp y hệt)
    ($n1:literal, $n2:literal) => {
        println!("[1] Hello, {} and {}", $n1, $n2);
    };
}
// Nếu viết `name` (thiếu $) trong transcriber:
//     ⛔ error[E0425]: cannot find value `name` in this scope

// ── 2. ident thay vì literal ───────────────────────────────────────
macro_rules! hello_ident {
    ($name:ident) => {
        println!("[2] Hello, {} (ident → stringify!)", stringify!($name));
    };
}

// ── 3. literal nhận những gì? ──────────────────────────────────────
macro_rules! lit {
    ($x:literal) => {
        println!("[3] {:<10} -> {:?}", stringify!($x), $x);
    };
}

// ── 4. Thứ tự rule: rule tổng quát đặt TRƯỚC sẽ "nuốt" hết ──────────
macro_rules! bad_order {
    ($x:tt) => {
        "catch-all $x:tt"
    };
    (fw) => {
        "rule (fw)"
    };
}
macro_rules! good_order {
    (fw) => {
        "rule (fw)"
    };
    ($x:tt) => {
        "catch-all $x:tt"
    };
}

// ── 5. Embedded: log với tiền tố ghép lúc compile ──────────────────
macro_rules! log {
    ($msg:literal) => {
        println!(concat!("[5] [FW] ", $msg))
    };
}

fn main() {
    hello!();
    hello!("kiran");
    hello!("kiran", "rust");
    // hello!(kiran);
    //     ⛔ error: no rules expected `kiran`

    hello_ident!(kiran);

    lit!("str");
    lit!('c');
    lit!(42);
    lit!(2.5);
    lit!(true);
    lit!(b"ab");
    lit!(-1);

    println!("[4] bad_order!(fw)  = {}", bad_order!(fw));
    println!("[4] good_order!(fw) = {}", good_order!(fw));
    println!("[4] good_order!(x)  = {}", good_order!(x));

    log!("boot ok");
}
```
**Output:**
```
[1] Hello, world!
[1] Hello, kiran
[1] Hello, kiran and rust
[2] Hello, kiran (ident → stringify!)
[3] "str"      -> "str"
[3] 'c'        -> 'c'
[3] 42         -> 42
[3] 2.5        -> 2.5
[3] true       -> true
[3] b"ab"      -> [97, 98]
[3] -1         -> -1
[4] bad_order!(fw)  = catch-all $x:tt
[4] good_order!(fw) = rule (fw)
[4] good_order!(x)  = catch-all $x:tt
[5] [FW] boot ok
```

### 🏋️ Bài tập
**Bài 1 (bài của giảng viên):** Thêm rule cho 2 tên. Lời giải ở mục 5 và trong crate: `hello!("kiran", "rust")` → `Hello, kiran and rust`.

**Bài 2 (embedded):** Viết macro `reg_write!("GPIO", 0x20)` in `"write 0x20 -> GPIO"`. Thêm rule `reg_write!("GPIO")` (không có giá trị) in `"read GPIO"`.
- Lời giải:
```rust
macro_rules! reg_write {
    ($reg:literal, $val:literal) => { println!("write {:#x} -> {}", $val, $reg) };
    ($reg:literal) => { println!("read {}", $reg) };
}
fn main() {
    reg_write!("GPIO", 0x20); // write 0x20 -> GPIO
    reg_write!("GPIO");       // read GPIO
}
```

### ❓ Quiz
**Câu 1.** Trong `$name:literal`, `literal` gọi là gì?
A. Format specifier · B. Fragment specifier · C. Type annotation

**Câu 2.** Transcriber viết `name` thay vì `$name` thì sao?
A. Vẫn chạy · B. E0425 cannot find value `name`

**Câu 3.** `hello!(kiran)` có khớp `($name:literal)` không?
A. Có · B. Không, `kiran` là ident

**Câu 4.** `-1` có khớp `$x:literal` không?
A. Có · B. Không

**Câu 5.** Rule `$x:tt` đặt đầu tiên thì sao?
A. Các rule sau không bao giờ khớp với input 1 token · B. Compiler báo lỗi

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | B | Giảng viên gọi nhầm là "format specifier" |
| 2 | B | Không có `$` thì là biến thường, không tồn tại |
| 3 | B | Cần `ident` hoặc đổi thành `"kiran"` |
| 4 | A | Đã kiểm chứng ở output `[3]` |
| 5 | A | Rule đầu khớp trước; compiler không cảnh báo |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Metavariable | `$ten:specifier`; `$` = bind trong matcher, substitute trong transcriber |
| Fragment specifier | Lọc loại token/cú pháp được nhận (`literal`, `ident`, `expr`…) |
| Token cố định | Chữ và dấu không có `$` (như `,`) phải khớp y hệt |
| Thứ tự rule | Cụ thể trước, tổng quát (`tt`) sau |

> 🔑 **Ý quan trọng nhất:** `$` biến một chỗ trong mẫu thành "ô trống" có kiểu, rồi giá trị bắt được trong ô đó được dán vào transcriber.

---

## Bài 187: Writing a rule of the declarative macro contd.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Xem lời giải bài tập 2 tên và nhận ra cách "mỗi số lượng tham số một rule" không mở rộng được.
- Làm quen trước với **repetition** `$( ... ),*`.

### 1. Lời giải: thêm rule 2 tham số
Lời giải đã có ở [Bài 186, mục 5](#bài-186-writing-a-rule-of-the-declarative-macro):
```rust
($name1:literal, $name2:literal) => { println!("Hello, {} and {}", $name1, $name2) };
```
Crate bài này có đủ 3 rule (0, 1, 2 tham số).

### 2. Vấn đề: không mở rộng được
| Số tham số muốn hỗ trợ | Số rule phải viết |
|---|---|
| 0..2 | 3 |
| 0..5 | 6 |
| 0..n | n + 1 |

Mỗi rule lại lặp gần như y hệt code. Đây chính là thứ macro sinh ra để **tránh**. Gọi với 3 tham số mà chưa có rule thì lỗi `no rules expected ','`.

### 3. Xem trước: repetition
```rust
macro_rules! hello_all {
    ($( $name:literal ),*) => {
        $( println!("Hello, {}", $name); )*
    };
}
hello_all!("a", "b", "c", "d");   // 4 dòng Hello
```
- `$( ... ),*` nghĩa là "lặp lại mẫu trong ngoặc 0 hay nhiều lần, ngăn cách bằng `,`".
- Chi tiết ở [Bài 188](#bài-188-writing-repetition-pattern).

🆚 C99 có `__VA_ARGS__` nhưng không **duyệt** được từng tham số (xem Bài 188).

### 4. 💻 Code đầy đủ
📄 [projects/s22_187_two_names/src/main.rs](../projects/s22_187_two_names/src/main.rs) · chạy: `cargo run -q -p s22_187_two_names`
```rust
//! Section 22 - Bài 187: Writing a rule of the declarative macro contd.
//! Chạy: cargo run -q -p s22_187_two_names

// ── 1. Mỗi số lượng tham số = một rule (không mở rộng được) ─────────
macro_rules! hello {
    () => {
        println!("[1] Hello, world!");
    };
    ($name1:literal) => {
        println!("[1] Hello, {}", $name1);
    };
    ($name1:literal, $name2:literal) => {
        println!("[1] Hello, {} and {}", $name1, $name2);
    };
}

// ── 2. (xem trước) Một rule cho mọi số lượng: repetition ────────────
macro_rules! hello_all {
    ($( $name:literal ),*) => {
        $( println!("[2] Hello, {}", $name); )*
    };
}

fn main() {
    hello!();
    hello!("kiran");
    hello!("kiran", "rust");
    // hello!("a", "b", "c");  ⛔ error: no rules expected `,` — chưa có rule 3 tham số

    hello_all!("a", "b", "c", "d");
}
```
**Output:**
```
[1] Hello, world!
[1] Hello, kiran
[1] Hello, kiran and rust
[2] Hello, a
[2] Hello, b
[2] Hello, c
[2] Hello, d
```

### 🏋️ Bài tập
**Bài 1:** Thêm rule 3 tham số cho `hello!` theo kiểu cũ. Bạn phải viết thêm bao nhiêu dòng?
- Lời giải: `($n1:literal, $n2:literal, $n3:literal) => { println!("Hello, {}, {} and {}", $n1, $n2, $n3); };`. Thêm một rule mới hoàn toàn cho mỗi số lượng tham số, nên số rule tăng tuyến tính theo n.

**Bài 2:** Dùng `hello_all!` gọi với 0 tham số: `hello_all!()`. Có lỗi không?
- Lời giải: không lỗi, không in gì, vì `*` cho phép 0 lần lặp. Muốn bắt buộc ít nhất 1 tham số thì dùng `+` (Bài 188).

### ❓ Quiz
**Câu 1.** Hỗ trợ 0..10 tham số theo kiểu "mỗi số lượng một rule" cần bao nhiêu rule? A. 10 · B. 11
**Câu 2.** Trong `$( $x:literal ),*`, dấu `,` là gì? A. Separator · B. Quantifier
**Câu 3.** `*` nghĩa là? A. 1 hay nhiều · B. 0 hay nhiều
**Câu 4.** `hello_all!()` có compile với `),*` không? A. Có · B. Không

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | B | n + 1 rule |
| 2 | A | Separator đứng giữa `)` và quantifier |
| 3 | B | `+` mới là 1 hay nhiều |
| 4 | A | 0 lần lặp là hợp lệ |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Nhiều rule | Mỗi số lượng tham số một rule → không mở rộng được |
| Repetition | `$( mẫu ),*` trong matcher, `$( code )*` trong transcriber |

> 🔑 **Ý quan trọng nhất:** khi thấy mình chép rule theo số lượng tham số, hãy dùng **repetition**.

---

## Bài 188: Writing repetition pattern

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Viết được repetition `$( ... ) sep quantifier` trong matcher và transcriber.
- Phân biệt quantifier `*`, `+`, `?` và separator / terminator.
- Giải được bài tập "chỉ dùng repetition cho 3+ tham số".
- Biết các lỗi thường gặp: độ sâu lặp, số lần lặp không khớp.

### 1. Cú pháp repetition
```rust
macro_rules! hello {
    ($( $name:literal ),+) => {          // MATCHER
        $( println!("Hello, {}", $name); )+   // TRANSCRIBER
    };
}
hello!("a", "b", "c");
```
```
 $(  $name:literal  )  ,          +
 └┬┘ └─────┬─────┘  └┬┘ └┬┘       └┬┘
  │   mẫu lặp         │  separator  quantifier
  └── mở khối lặp ────┘  (, hoặc ; …)  * = 0..n · + = 1..n · ? = 0..1
```
- Transcriber dùng **cùng khối lặp + quantifier**. Code bên trong được sinh **một lần cho mỗi phần tử** đã bắt:
```
 hello!("a", "b", "c")  ──▶  println!("Hello, {}", "a");
                             println!("Hello, {}", "b");
                             println!("Hello, {}", "c");
```
- `+` bắt buộc ít nhất 1 tham số, nên `hello!()` báo `unexpected end of macro invocation`. Đổi sang `*` thì nhận cả 0 tham số. Giảng viên thử `*` rồi quay lại `+`.

### 2. Quantifier `?` và dấu phẩy cuối (bổ sung)
Gọi với dấu phẩy cuối khi rule không cho phép:
```
error: unexpected end of macro invocation
 --> h1.rs:2:29
  |
2 | fn main() { hello!("a", "b",); }
  |                             ^ missing tokens in macro arguments
  |
note: while trying to match meta-variable `$name:literal`
```
Sửa bằng `$(,)?`, tức "0 hoặc 1 dấu phẩy" ở cuối:
```rust
($( $name:literal ),+ $(,)?) => { ... }
```
`?` **không** đi kèm separator:
```
error: the `?` macro repetition operator does not take a separator
 --> h2.rs:1:36
  |
1 | macro_rules! opt { ($( $x:literal ),?) => {}; }
  |                                    ^
```

### 3. Separator vs terminator (bổ sung)
| Matcher | Lời gọi hợp lệ | Ý nghĩa |
|---|---|---|
| `$( $x:expr );*` | `sep!(1; 2; 3)` | `;` **ngăn cách**, không có `;` cuối |
| `$( $x:expr; )*` | `term!(1; 2; 3;)` | `;` **kết thúc** mỗi phần tử, bắt buộc có `;` cuối |

### 4. ⚠️ Lỗi độ sâu lặp và số lần lặp (bổ sung)
**(a)** Biến bắt trong `$( )` thì **phải** dùng trong `$( )` ở transcriber, cùng độ sâu:
```
error: variable `name` is still repeating at this depth
 --> h3.rs:1:72
  |
1 | macro_rules! hello { ($( $name:literal ),+) => { println!("Hello, {}", $name); }; }
  |                                                                        ^^^^^
```
**(b)** Hai biến lặp **trong cùng một khối** `$( )` phải có cùng số lần:
```
error: meta-variable `a` repeats 3 times, but `b` repeats 2 times
 --> h4.rs:1:62
  |
1 | macro_rules! zip { ($($a:literal),* ; $($b:literal),*) => { $( println!("{} {}", $a, $b); )* }; }
```

### 5. Bài tập của giảng viên: repetition CHỈ cho 3+ tham số
Đề:
- Có các rule 0, 1, 2 tham số và một rule repetition.
- **Chỉ sửa rule repetition**, không thêm rule, sao cho: 0 → rule `()`, 1 → rule 1 tham số, 2 → rule 2 tham số, 3+ → rule repetition.

**Lời giải:** bắt riêng 2 tham số đầu, rồi lặp `+` cho phần còn lại. Tổng cộng cần **≥ 3** tham số:
```rust
($n1:literal, $n2:literal, $( $rest:literal ),+) => {
    println!("(rule 3+) Hello, {}", $n1);
    println!("(rule 3+) Hello, {}", $n2);
    $( println!("(rule 3+) Hello, {}", $rest); )+
};
```
| Lời gọi | Rule khớp | Vì sao |
|---|---|---|
| `greet!()` | rule 0 | mẫu rỗng |
| `greet!("a")` | rule 1 | đúng 1 literal |
| `greet!("a", "b")` | rule 2 | đúng 2 literal; rule 3+ cũng không khớp vì `+` cần thêm ≥1 |
| `greet!("a","b","c","d")` | rule 3+ | 2 tham số đầu + 2 trong phần lặp |

### 6. Macro thực tế (bổ sung)
- `my_vec![1, 2, 3]`: tạo `Vec` rồi `$( v.push($x); )+`. Transcriber dùng `{{ ... }}`: cặp ngoài thuộc cú pháp rule, cặp trong là **block expression** trả về `v`.
- `sum!(1, 2, 3, 4)` → `0 + 1 + 2 + 3 + 4`. Repetition chèn được cả toán tử: `0 $( + $x )*`.
- `vec!` thật trong std (rust-src, `library/alloc/src/macros.rs`):
```rust
macro_rules! vec {
    () => ( $crate::vec::Vec::new() );
    ($elem:expr; $n:expr) => ( $crate::vec::from_elem($elem, $n) );
    ($($x:expr),+ $(,)?) => ( /* tạo Box<[T]> từ [$($x),+] rồi chuyển thành Vec */ );
}
```
Rule cuối cũng dùng `$(,)?` cho dấu phẩy cuối, giống ta.

🆚 **So với C:** C99 có macro variadic `__VA_ARGS__`, nhưng chỉ **chuyển tiếp nguyên cụm**, không duyệt được từng tham số:
```c
#define LOG(fmt, ...) printf(fmt, __VA_ARGS__)   // chuyển tiếp: OK
// Muốn "làm gì đó với TỪNG tham số" phải dùng mẹo FOR_EACH:
// đếm tham số bằng macro phụ, định nghĩa FE_1, FE_2, ... FE_N bằng tay.
```

> 💡 **Embedded:** cấu hình nhiều chân GPIO bằng một lời gọi, `init_outputs!(PA0, PA1, PA5)`. Xem mục `[6]` trong code (dùng struct giả lập để chạy được trên PC). HAL thật dùng repetition để sinh struct `Pin<PA0>`, `Pin<PA1>`… cho hàng chục chân.

### 7. 💻 Code đầy đủ
📄 [projects/s22_188_repetition/src/main.rs](../projects/s22_188_repetition/src/main.rs) · chạy: `cargo run -q -p s22_188_repetition`
```rust
//! Section 22 - Bài 188: Writing repetition pattern
//! Chạy: cargo run -q -p s22_188_repetition
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── 1. Repetition: $( ... ) separator quantifier ────────────────────
macro_rules! hello {
    ($( $name:literal ),+) => {
        $( println!("[1] Hello, {}", $name); )+
    };
}

// ── 2. Lời giải bài tập: repetition CHỈ cho 3+ tham số ──────────────
macro_rules! greet {
    () => {
        println!("[2] (rule 0) Hello, world!");
    };
    ($n1:literal) => {
        println!("[2] (rule 1) Hello, {}", $n1);
    };
    ($n1:literal, $n2:literal) => {
        println!("[2] (rule 2) Hello, {} and {}", $n1, $n2);
    };
    // 2 tham số đầu bắt riêng + ít nhất 1 tham số nữa ⇒ tối thiểu 3
    ($n1:literal, $n2:literal, $( $rest:literal ),+) => {
        println!("[2] (rule 3+) Hello, {}", $n1);
        println!("[2] (rule 3+) Hello, {}", $n2);
        $( println!("[2] (rule 3+) Hello, {}", $rest); )+
    };
}

// ── 3. `?` cho dấu phẩy cuối tùy chọn ───────────────────────────────
macro_rules! hello_trailing {
    ($( $name:literal ),+ $(,)?) => {
        $( println!("[3] Hello, {}", $name); )+
    };
}

// ── 4. Separator vs terminator ──────────────────────────────────────
macro_rules! sep {
    ($( $x:expr );*) => { [$($x),*].len() }; // ; NGĂN CÁCH: a; b; c
}
macro_rules! term {
    ($( $x:expr; )*) => { [$($x),*].len() }; // ; KẾT THÚC mỗi phần tử: a; b; c;
}

// ── 5. Macro thực tế: my_vec! và sum! ──────────────────────────────
macro_rules! my_vec {
    () => { Vec::new() };
    ($( $x:expr ),+ $(,)?) => {{
        let mut v = Vec::new();
        $( v.push($x); )+
        v
    }};
}
macro_rules! sum {
    ($( $x:expr ),* $(,)?) => { 0 $( + $x )* };
}

// ── 6. Embedded (mock): cấu hình nhiều chân GPIO một lần ────────────
#[derive(Debug)]
struct Pin {
    name: &'static str,
    output: bool,
}
impl Pin {
    fn new(name: &'static str) -> Self {
        Pin {
            name,
            output: false,
        }
    }
    fn into_output(mut self) -> Self {
        self.output = true;
        self
    }
}
macro_rules! init_outputs {
    ($( $pin:ident ),+ $(,)?) => {
        [ $( Pin::new(stringify!($pin)).into_output() ),+ ]
    };
}

fn main() {
    hello!("a", "b", "c");
    // hello!();  ⛔ error: unexpected end of macro invocation (dùng `+` nên cần ≥ 1)

    greet!();
    greet!("a");
    greet!("a", "b");
    greet!("a", "b", "c", "d");

    hello_trailing!("x", "y",);
    // hello!("a", "b",);
    //     ⛔ error: unexpected end of macro invocation — rule không có $(,)?

    println!("[4] sep!(1; 2; 3)   = {}", sep!(1; 2; 3));
    println!("[4] term!(1; 2; 3;) = {}", term!(1; 2; 3;));

    let v: Vec<i32> = my_vec![10, 20, 30];
    let empty: Vec<u8> = my_vec![];
    println!("[5] my_vec! = {v:?}, rỗng = {empty:?}");
    println!(
        "[5] sum!(1, 2, 3, 4) = {}, sum!() = {}",
        sum!(1, 2, 3, 4),
        sum!()
    );

    let pins = init_outputs!(PA0, PA1, PA5);
    for p in &pins {
        println!("[6] {} output = {}", p.name, p.output);
    }
}
```
**Output:**
```
[1] Hello, a
[1] Hello, b
[1] Hello, c
[2] (rule 0) Hello, world!
[2] (rule 1) Hello, a
[2] (rule 2) Hello, a and b
[2] (rule 3+) Hello, a
[2] (rule 3+) Hello, b
[2] (rule 3+) Hello, c
[2] (rule 3+) Hello, d
[3] Hello, x
[3] Hello, y
[4] sep!(1; 2; 3)   = 3
[4] term!(1; 2; 3;) = 3
[5] my_vec! = [10, 20, 30], rỗng = []
[5] sum!(1, 2, 3, 4) = 10, sum!() = 0
[6] PA0 output = true
[6] PA1 output = true
[6] PA5 output = true
```

### 🏋️ Bài tập
**Bài 1 (bài của giảng viên):** Lời giải ở mục 5 và output `[2]`.

**Bài 2:** Viết `max!(a, b, c, ...)` trả về số lớn nhất, nhận ≥ 1 biểu thức, cho phép dấu phẩy cuối.
- Gợi ý: phần tử đầu là giá trị khởi tạo, lặp cho phần còn lại.
- Lời giải:
```rust
macro_rules! max {
    ($first:expr $(, $rest:expr)* $(,)?) => {{
        #[allow(unused_mut)] // max!(3): không có $rest → m không cần mut
        let mut m = $first;
        $( if $rest > m { m = $rest; } )*
        m
    }};
}
fn main() {
    println!("{}", max!(3));             // 3
    println!("{}", max!(3, 9, 4,));      // 9
}
```
> Để ý mẫu `$first:expr $(, $rest:expr)*`: dấu `,` nằm **trong** khối lặp, ở **đầu** mỗi phần tử.

**Bài 3 (embedded):** Viết `reg_table!(NAME = ADDR, ...)` sinh mảng `[(&str, u32); N]`.
- Lời giải:
```rust
macro_rules! reg_table {
    ($( $name:ident = $addr:literal ),* $(,)?) => {
        [ $( (stringify!($name), $addr) ),* ]
    };
}
fn main() {
    let t = reg_table!(GPIO_OUT = 0x5000_0504, GPIO_IN = 0x5000_0510);
    for (n, a) in t { println!("{n:<9} @ {a:#010x}"); }
}
// GPIO_OUT  @ 0x50000504
// GPIO_IN   @ 0x50000510
```

### ❓ Quiz
**Câu 1.** Quantifier nào nghĩa là "0 hoặc 1"? A. `*` · B. `+` · C. `?`
**Câu 2.** `$( $x:literal ),?` có hợp lệ không? A. Có · B. Không, `?` không nhận separator
**Câu 3.** Dùng `$name` (đã bắt trong lặp) ngoài khối `$( )` của transcriber thì sao? A. Lấy phần tử đầu · B. Lỗi `still repeating at this depth`
**Câu 4.** Với rule 3+ ở mục 5, `greet!("a","b")` khớp rule nào? A. rule 2 · B. rule 3+
**Câu 5.** `$( $x:expr; )*` có nhận `term!(1; 2)` không? A. Có · B. Không, thiếu `;` cuối

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | C | `*` 0..n, `+` 1..n, `?` 0..1 |
| 2 | B | Lỗi thật ở mục 2 |
| 3 | B | Phải dùng ở cùng độ sâu lặp |
| 4 | A | Rule 3+ cần ≥ 3 tham số |
| 5 | B | `;` là terminator, phải có sau mỗi phần tử |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Cú pháp | `$( mẫu ) sep quantifier` → transcriber `$( code ) quantifier` |
| Quantifier | `*` 0..n · `+` 1..n · `?` 0..1 (không separator) |
| Dấu phẩy cuối | Thêm `$(,)?` |
| Lỗi hay gặp | `still repeating at this depth` · `repeats N times, but M times` |
| Kỹ thuật | Bắt riêng vài phần tử đầu + lặp phần còn lại để ép số lượng tối thiểu |

> 🔑 **Ý quan trọng nhất:** repetition cho một rule xử lý được n tham số. Trong transcriber, code trong `$( )` được nhân bản cho mỗi phần tử đã bắt.

---

## Bài 189: Writing repetition pattern contd.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Xem lời giải bài tập 3+ tham số theo đúng cách giảng viên đặt nhãn rule.
- Hiểu tác động của **thứ tự rule** khi có repetition.

### 1. Lời giải của giảng viên (có nhãn)
Mỗi rule in một nhãn để biết rule nào chạy: `Hello1` (0 tham số), `Hello2` (1), `Hello3` (2), `Hello4` (3+).
```rust
($name1:literal, $name2:literal, $( $name:literal ),+) => {
    println!("Hello4 {}", $name1);
    println!("Hello4 {}", $name2);
    $( println!("Hello4 {}", $name); )+
};
```
Ba tham số in ra "Hello4", hai tham số in ra "Hello3". Logic giống lời giải ở [Bài 188, mục 5](#bài-188-writing-repetition-pattern).

> ⚠️ Giảng viên lại gọi `literal` là "format specifier". Tên đúng là **fragment specifier**. Bài sau học thêm các fragment specifier khác.

### 2. Thứ tự rule khi có repetition
| Cách sắp xếp | `(1)` | `(1, 2)` | `(1, 2, 3)` | Vì sao |
|---|---|---|---|---|
| rule 3+ đặt **đầu** | rule 1 | rule 2 | rule 3+ | rule 3+ cần ≥ 3 nên không "nuốt" lời gọi ít tham số |
| rule `$( $n:literal ),*` đặt **đầu** | **rule \*** | **rule \*** | — | `*` khớp mọi số lượng, nên các rule sau không bao giờ được dùng |

→ Quy tắc: rule càng **tổng quát** (khớp được nhiều kiểu lời gọi) càng phải đặt **sau**.

### 3. 💻 Code đầy đủ
📄 [projects/s22_189_repetition_3plus/src/main.rs](../projects/s22_189_repetition_3plus/src/main.rs) · chạy: `cargo run -q -p s22_189_repetition_3plus`
```rust
//! Section 22 - Bài 189: Writing repetition pattern contd.
//! Chạy: cargo run -q -p s22_189_repetition_3plus

// ── 1. Phiên bản của giảng viên: in nhãn để biết rule nào chạy ──────
macro_rules! hello {
    () => {
        println!("[1] Hello1 world");
    };
    ($name:literal) => {
        println!("[1] Hello2 {}", $name);
    };
    ($name1:literal, $name2:literal) => {
        println!("[1] Hello3 {} and {}", $name1, $name2);
    };
    ($name1:literal, $name2:literal, $( $name:literal ),+) => {
        println!("[1] Hello4 {}", $name1);
        println!("[1] Hello4 {}", $name2);
        $( println!("[1] Hello4 {}", $name); )+
    };
}

// ── 2. Đưa rule 3+ lên ĐẦU: vẫn đúng (vì nó cần tối thiểu 3) ────────
macro_rules! three_first {
    ($a:literal, $b:literal, $( $c:literal ),+) => {
        "rule 3+"
    };
    ($a:literal, $b:literal) => {
        "rule 2"
    };
    ($a:literal) => {
        "rule 1"
    };
}

// ── 3. Đưa rule `*` lên ĐẦU: nuốt tất cả ────────────────────────────
macro_rules! star_first {
    ($( $n:literal ),*) => {
        "rule *"
    };
    ($a:literal) => {
        "rule 1"
    };
}

fn main() {
    println!("[1] -- 0 tham số");
    hello!();
    println!("[1] -- 1 tham số");
    hello!("a");
    println!("[1] -- 2 tham số");
    hello!("a", "b");
    println!("[1] -- 3 tham số");
    hello!("a", "b", "c");
    println!("[1] -- 5 tham số");
    hello!("a", "b", "c", "d", "e");

    println!("[2] three_first!(1)       = {}", three_first!(1));
    println!("[2] three_first!(1, 2)    = {}", three_first!(1, 2));
    println!("[2] three_first!(1, 2, 3) = {}", three_first!(1, 2, 3));

    println!("[3] star_first!(1)    = {}", star_first!(1));
    println!("[3] star_first!(1, 2) = {}", star_first!(1, 2));
}
```
**Output:**
```
[1] -- 0 tham số
[1] Hello1 world
[1] -- 1 tham số
[1] Hello2 a
[1] -- 2 tham số
[1] Hello3 a and b
[1] -- 3 tham số
[1] Hello4 a
[1] Hello4 b
[1] Hello4 c
[1] -- 5 tham số
[1] Hello4 a
[1] Hello4 b
[1] Hello4 c
[1] Hello4 d
[1] Hello4 e
[2] three_first!(1)       = rule 1
[2] three_first!(1, 2)    = rule 2
[2] three_first!(1, 2, 3) = rule 3+
[3] star_first!(1)    = rule *
[3] star_first!(1, 2) = rule *
```

### 🏋️ Bài tập
**Bài 1:** Sửa macro `hello` để 2 tham số **cũng** đi vào rule lặp (chỉ giữ rule 0 và 1 tham số riêng).
- Lời giải: đổi rule cuối thành `($name1:literal, $( $name:literal ),+) => { println!("Hello4 {}", $name1); $( println!("Hello4 {}", $name); )+ };` và xóa rule 2 tham số. Khi đó ≥ 2 tham số in ra "Hello4".

**Bài 2:** Trong `star_first!`, nếu đổi `*` thành `+` thì `star_first!()` thế nào?
- Lời giải: lỗi `unexpected end of macro invocation`. `+` cần ≥ 1 tham số, và rule 2 cũng cần đúng 1 literal, nên lời gọi rỗng không khớp rule nào.

### ❓ Quiz
**Câu 1.** Với lời giải của giảng viên, `hello!("a","b","c")` in nhãn gì? A. Hello3 · B. Hello4
**Câu 2.** Rule 3+ đặt đầu tiên thì `hello!("a")` khớp rule nào? A. rule 1 tham số · B. rule 3+
**Câu 3.** Rule `),*` đặt đầu tiên thì sao? A. Nuốt mọi lời gọi · B. Không ảnh hưởng
**Câu 4.** "Fragment specifier" hay "format specifier"? A. Fragment · B. Format

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | B | ≥ 3 tham số → rule 3+ |
| 2 | A | Rule 3+ không khớp được 1 tham số |
| 3 | A | `*` khớp 0..n |
| 4 | A | Giảng viên gọi nhầm |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Ép số lượng tối thiểu | Bắt riêng k phần tử đầu + `$( ),+` → tối thiểu k + 1 |
| Thứ tự rule | Cụ thể trước, tổng quát (`*`, `tt`) sau |

> 🔑 **Ý quan trọng nhất:** compiler không cảnh báo khi một rule bị "nuốt", nên phải tự sắp xếp các rule cho đúng.

---

## Bài 190: About fragment specifiers

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng được các fragment specifier chính: `literal`, `ident`, `expr`, `ty`, `tt`, cùng `block` và `pat`.
- Hiểu vì sao `expr` là **một nút AST đóng gói**. Đây là khác biệt lớn nhất so với macro C.
- Biết quy tắc **follow-set**: sau một fragment chỉ được đặt những token nhất định.
- Ôn lại cách nhận dấu phẩy cuối bằng `$(,)?`.

> ⚠️ Transcript ghi "format specifier", tên đúng là **fragment specifier**. Chữ "T" trong transcript lúc là `ty` (kiểu), lúc là `tt` (token tree).

### 1. Từ `literal` sang `expr`
Với rule `$( $name:literal ),+`, số nguyên vẫn chạy: `hello!(1, 2, 3, 4)`. Nhưng truyền biểu thức thì lỗi:
```
error: no rules expected `+`
 --> i1.rs:2:22
  |
2 | fn main() { hello!(1 + 2, 3 + 4, 99 + 1); }
  |                      ^ no rules expected this token in macro call
  |
  = note: while trying to match `,`
```
`1` khớp `literal`, sau đó macro chờ dấu `,` nhưng lại gặp `+`. Đổi sang `$name:expr` thì chạy, và in ra **giá trị đã tính**: 3, 7, 100.

**Output mở rộng thật** (`-Zunpretty=expanded`):
```rust
fn main() {
    { ::std::io::_print(format_args!("{0}\n", 1 + 2)); };
    { ::std::io::_print(format_args!("{0}\n", 3 + 4)); };
    { ::std::io::_print(format_args!("{0}\n", 99 + 1)); };
    ;
}
```
- Ba câu `println!` được sinh ra từ repetition.
- `expr` là **bất cứ thứ gì tạo ra một giá trị**: `a + b`, lời gọi hàm, block `{ ... }`… Expression không kết thúc bằng `;`.
- Chuỗi `"a"` vẫn khớp `expr` vì literal cũng là một expression ("literal expression").

**Dấu phẩy cuối** (giảng viên làm lại; chi tiết ở [Bài 188, mục 2](#bài-188-writing-repetition-pattern)):
- `hello!("a", "b", "c",)` lỗi → thêm `$(,)?` sau khối lặp.
- Hai dấu phẩy cuối `hello!("a", "b",,)` lại lỗi:
```
error: no rules expected `,`
 --> i4.rs:2:29
  |
2 | fn main() { hello!("a", "b",,); }
  |                             ^ no rules expected this token in macro call
```
- `$(,)*` thì nhận được, nhưng chẳng ai viết nhiều dấu phẩy như vậy. Giữ `?`.

### 2. `expr` là một nút AST "đóng gói" (bổ sung, rất quan trọng)
```rust
macro_rules! double { ($e:expr) => { $e * 2 }; }
double!(1 + 2)   // = 6
```
```c
#define DOUBLE(x) x*2
DOUBLE(1+2)      // text: 1+2*2 = 5   ❌
```
Rust bắt `1 + 2` thành **một nút biểu thức**. Khi thay vào `$e * 2`, nó vẫn là một khối như có ngoặc: `(1 + 2) * 2`. Bạn không cần thêm ngoặc như C.

Cũng vì "đóng gói" như vậy, bạn **không tách được** một `expr` ra thành phần. Ví dụ không thể lấy riêng chữ `x` từ `point.x` khi nó đã là `expr`. Xem [Bài 191](#bài-191-using-different-fragment-specifiers-exercise).

### 3. Bảng fragment specifier (bổ sung)
| Specifier | Khớp với | Ví dụ | Được theo sau bởi (follow-set) |
|---|---|---|---|
| `ident` | tên: biến, hàm, kiểu, field | `speed`, `Point`, `x` | bất kỳ |
| `literal` | literal (có thể có `-` trước) | `42`, `"hi"`, `'c'`, `-1`, `true` | bất kỳ |
| `expr` | biểu thức | `1 + 2`, `f(x)`, `{ a }` | `=>` `,` `;` |
| `ty` | kiểu | `u8`, `Vec<T>`, `&'a str` | `=>` `,` `=` `\|` `;` `:` `>` `[` `{` `as` `where`, block |
| `tt` | một token tree | `x`, `+`, `(a b)` | bất kỳ |
| `block` | khối `{ ... }` | `{ n += 1; n == 3 }` | bất kỳ |
| `stmt` | câu lệnh (không gồm `;` cuối) | `let x = 1` | `=>` `,` `;` |
| `pat` | pattern (cho phép `\|`) | `Some(1..=9)`, `A \| B` | `=>` `,` `=` `if` `in` |
| `pat_param` | pattern không có `\|` ở ngoài cùng | `Some(x)` | `=>` `,` `=` `\|` `if` `in` |
| `path` | đường dẫn | `std::mem::swap`, `Vec::<u8>` | giống `ty` |
| `item` | item: fn, struct, impl… | `fn f() {}` | bất kỳ |
| `meta` | nội dung attribute | `derive(Debug)` | bất kỳ |
| `lifetime` | lifetime | `'a`, `'static` | bất kỳ |
| `vis` | visibility (có thể rỗng) | `pub`, `pub(crate)`, *(trống)* | gần như bất kỳ |

Follow-set là quy tắc để mẫu vẫn **khớp được** khi Rust thêm cú pháp mới trong tương lai. Vi phạm thì lỗi ngay khi định nghĩa macro:
```
error: `$e:expr` is followed by `+`, which is not allowed for `expr` fragments
 --> i2.rs:1:29
  |
1 | macro_rules! bad { ($e:expr + $f:expr) => {}; }
  |                             ^ not allowed after `expr` fragments
  |
  = note: allowed there are: `=>`, `,` or `;`
```

### 4. Ví dụ từng loại (bổ sung)
**`ident`** sinh hàm theo tên người gọi:
```rust
macro_rules! make_getter { ($name:ident, $val:expr) => { fn $name() -> u32 { $val } }; }
make_getter!(speed, 120);   // → fn speed() -> u32 { 120 }
```
Truyền biểu thức vào `ident`:
```
error: no rules expected `1`
 --> i3.rs:2:14
  |
2 | make_getter!(1 + 2);
  |              ^ no rules expected this token in macro call
  |
note: while trying to match meta-variable `$name:ident`
```
**`ty`** tạo buffer theo kiểu:
- `make_buffer!(u8, 16)` → `[u8; 16]`, 16 byte.
- `make_buffer!(u32, 4)` → 16 byte.
- `<$t>::default()` gọi `default()` của kiểu được truyền vào.

**`tt`** chuyển tiếp nguyên cụm token, giống cách `println!`, `log!`, `defmt::info!` hoạt động:
```rust
macro_rules! my_log {
    ($($arg:tt)*) => { println!("[LOG] {}", format_args!($($arg)*)) };
}
my_log!("sensor {} = {:.1} C", id, 25.456);   // [LOG] sensor 7 = 25.5 C
```
**`block`** và **`pat`**:
- `retry!(5, { ...; ok })` chạy block tối đa 5 lần.
- `is_match!(Some(12), Some(1..=9))` gói lại `matches!`.

### 5. 💡 Embedded: sinh accessor cho thanh ghi
```rust
macro_rules! register {
    ($name:ident, $t:ty, $addr:literal) => {
        pub mod $name {
            pub const ADDR: usize = $addr;
            pub fn write(v: $t) { /* ghi vào "bộ nhớ" giả */ }
            pub fn read() -> $t { /* đọc */ }
        }
    };
}
register!(GPIOA_ODR, u32, 0x4800_0014);
```
- Kết hợp `ident` (tên), `ty` (độ rộng thanh ghi) và `literal` (địa chỉ).
- Trong demo, "bộ nhớ" là một `static AtomicU32` để chạy được trên PC.
- Trên MCU thật, `write` sẽ là `core::ptr::write_volatile($addr as *mut $t, v)` (xem [Bài 168](section21-smart-pointers.md)).
- 🆚 C: `#define GPIOA_ODR (*(volatile uint32_t*)0x48000014)`. Không có kiểu riêng, không có namespace.

### 6. 💻 Code đầy đủ
📄 [projects/s22_190_fragment_specifiers/src/main.rs](../projects/s22_190_fragment_specifiers/src/main.rs) · chạy: `cargo run -q -p s22_190_fragment_specifiers`
```rust
//! Section 22 - Bài 190: About fragment specifiers
//! Chạy: cargo run -q -p s22_190_fragment_specifiers
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── 1. literal → expr ───────────────────────────────────────────────
macro_rules! hello_lit {
    ($( $name:literal ),+ $(,)?) => {
        $( println!("[1] literal: {}", $name); )+
    };
}
// hello_lit!(1 + 2, 3 + 4);  ⛔ error: no rules expected `+`

macro_rules! hello {
    ($( $name:expr ),+ $(,)?) => {
        $( println!("[1] expr: {}", $name); )+
    };
}

// ── 2. expr là MỘT nút AST "đóng gói" (như có ngoặc) ────────────────
macro_rules! double {
    ($e:expr) => {
        $e * 2
    };
}
// Theo follow-set: sau $e:expr chỉ được `=>`, `,` hoặc `;`
// macro_rules! bad { ($e:expr + $f:expr) => {}; }
//     ⛔ error: `$e:expr` is followed by `+`, which is not allowed for `expr` fragments

// ── 3. ident: tạo hàm theo tên người gọi ────────────────────────────
macro_rules! make_getter {
    ($name:ident, $val:expr) => {
        fn $name() -> u32 {
            $val
        }
    };
}
make_getter!(speed, 120);
make_getter!(temperature, 36);
// make_getter!(1 + 2, 0);  ⛔ error: no rules expected `1` (cần ident)

// ── 4. ty: tạo buffer theo kiểu ─────────────────────────────────────
macro_rules! make_buffer {
    ($t:ty, $n:expr) => {{
        let buf: [$t; $n] = [<$t>::default(); $n];
        println!(
            "[4] [{}; {}] → {} byte",
            stringify!($t),
            $n,
            std::mem::size_of_val(&buf)
        );
        buf
    }};
}

// ── 5. tt: chuyển tiếp token tùy ý (kiểu log!/defmt) ────────────────
macro_rules! my_log {
    ($($arg:tt)*) => {
        println!("[5] [LOG] {}", format_args!($($arg)*))
    };
}

// ── 6. block và pat ─────────────────────────────────────────────────
macro_rules! retry {
    ($times:expr, $body:block) => {{
        let mut ok = false;
        for attempt in 1..=$times {
            if $body {
                println!("[6] retry: thành công ở lần {attempt}");
                ok = true;
                break;
            }
        }
        ok
    }};
}
macro_rules! is_match {
    ($val:expr, $p:pat) => {
        matches!($val, $p)
    };
}

// ── 7. Embedded (mock): register!(TÊN, kiểu, địa chỉ) ───────────────
#[allow(non_snake_case)] // tên hàm viết hoa theo tên thanh ghi trong datasheet
mod regs {
    use std::sync::atomic::{AtomicU32, Ordering};
    // "bộ nhớ" giả lập cho thanh ghi — chạy được trên PC (không đụng địa chỉ thật)
    pub static MEM: AtomicU32 = AtomicU32::new(0);
    macro_rules! register {
        ($name:ident, $t:ty, $addr:literal) => {
            pub mod $name {
                pub const ADDR: usize = $addr;
                pub fn write(v: $t) {
                    super::MEM.store(v as u32, super::Ordering::SeqCst);
                }
                pub fn read() -> $t {
                    super::MEM.load(super::Ordering::SeqCst) as $t
                }
            }
        };
    }
    register!(GPIOA_ODR, u32, 0x4800_0014);
}

fn main() {
    hello_lit!(1, 2, 3, 4);
    hello!(1 + 2, 3 + 4, 99 + 1);
    hello!("a", "b", "c",); // literal cũng là expr; $(,)? cho phép dấu phẩy cuối

    println!(
        "[2] double!(1 + 2) = {} (C: #define DOUBLE(x) x*2 → 5)",
        double!(1 + 2)
    );

    println!(
        "[3] speed() = {}, temperature() = {}",
        speed(),
        temperature()
    );

    let b = make_buffer!(u8, 16);
    let w = make_buffer!(u32, 4);
    println!("[4] b[0] = {}, w.len() = {}", b[0], w.len());

    let id = 7;
    my_log!("sensor {} = {:.1} C", id, 25.456);

    let mut n = 0;
    let ok = retry!(5, {
        n += 1;
        n == 3
    });
    println!("[6] ok = {ok}, n = {n}");
    println!("[6] is_match!(5, 1..=9) = {}", is_match!(5, 1..=9));
    println!(
        "[6] is_match!(Some(12), Some(1..=9)) = {}",
        is_match!(Some(12), Some(1..=9))
    );

    regs::GPIOA_ODR::write(0b1010);
    println!(
        "[7] GPIOA_ODR @ {:#010x} = {:#06b}",
        regs::GPIOA_ODR::ADDR,
        regs::GPIOA_ODR::read()
    );
}
```
**Output:**
```
[1] literal: 1
[1] literal: 2
[1] literal: 3
[1] literal: 4
[1] expr: 3
[1] expr: 7
[1] expr: 100
[1] expr: a
[1] expr: b
[1] expr: c
[2] double!(1 + 2) = 6 (C: #define DOUBLE(x) x*2 → 5)
[3] speed() = 120, temperature() = 36
[4] [u8; 16] → 16 byte
[4] [u32; 4] → 16 byte
[4] b[0] = 0, w.len() = 4
[5] [LOG] sensor 7 = 25.5 C
[6] retry: thành công ở lần 3
[6] ok = true, n = 3
[6] is_match!(5, 1..=9) = true
[6] is_match!(Some(12), Some(1..=9)) = false
[7] GPIOA_ODR @ 0x48000014 = 0b1010
```

### 🏋️ Bài tập
**Bài 1:** Viết `square_all!(1 + 1, 2 * 3, 4)` in bình phương từng biểu thức.
- Lời giải:
```rust
macro_rules! square_all {
    ($( $e:expr ),* $(,)?) => { $( println!("{} → {}", stringify!($e), ($e) * ($e)); )* };
}
fn main() { square_all!(1 + 1, 2 * 3, 4); }
// 1 + 1 → 4
// 2 * 3 → 36
// 4 → 16
```

**Bài 2 (embedded):** Viết `typed_const!(NAME: ty = expr)` sinh `const NAME: ty = expr;`. Dùng nó để khai báo `BAUD: u32 = 115_200` và `TIMEOUT_MS: u16 = 500`.
- Lời giải:
```rust
macro_rules! typed_const {
    ($( $name:ident : $t:ty = $v:expr ),* $(,)?) => { $( const $name: $t = $v; )* };
}
typed_const!(BAUD: u32 = 115_200, TIMEOUT_MS: u16 = 500);
fn main() { println!("{BAUD} {TIMEOUT_MS}"); } // 115200 500
```
> Mẫu `$t:ty = ...` hợp lệ vì `=` thuộc follow-set của `ty`.

### ❓ Quiz
**Câu 1.** `double!(1 + 2)` với `($e:expr) => { $e * 2 }` bằng? A. 5 · B. 6
**Câu 2.** Sau `$e:expr` được đặt token nào? A. `+` · B. `,`
**Câu 3.** Specifier nào nhận `Vec<u8>`? A. `ident` · B. `ty` · C. `literal`
**Câu 4.** `"hello"` có khớp `$x:expr` không? A. Có · B. Không
**Câu 5.** Muốn chuyển tiếp nguyên cụm tham số kiểu `println!` thì dùng? A. `$($t:tt)*` · B. `$e:expr`
**Câu 6.** `hello!("a", "b",,)` với `$(,)?` thì sao? A. Chạy · B. Lỗi `no rules expected ,`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | B | `expr` được đóng gói → `(1 + 2) * 2` |
| 2 | B | Follow-set của `expr`: `=>` `,` `;` |
| 3 | B | `ty` là kiểu |
| 4 | A | Literal cũng là expression |
| 5 | A | `tt` nhận mọi thứ |
| 6 | B | `?` chỉ cho 0 hoặc 1 dấu phẩy |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Specifier chính | `literal` · `ident` · `expr` · `ty` · `tt` (+ `block`, `pat`, `path`, `item`, `meta`, `vis`, `lifetime`, `stmt`) |
| `expr` | Một nút AST đóng gói, an toàn hơn `#define`, nhưng không tách được |
| Follow-set | Sau `expr`/`stmt` chỉ được `=>` `,` `;` |
| Dấu phẩy cuối | `$(,)?` |

> 🔑 **Ý quan trọng nhất:** chọn fragment specifier là chọn **đơn vị cú pháp** macro nhận vào. Chọn đúng thì macro vừa an toàn vừa linh hoạt.

---

## Bài 191: Using different fragment specifiers (Exercise)

> 📝 Bài tập của khóa: project `macro_example_2` (repo này: `exercises/s22_191_macro_example2`). File khung có `???` trong phần resource của khóa **không có** trong `niekiran-Rust/examples` hay `solutions`, nên note tự dựng lại đề.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Chọn đúng giữa `ident` và `expr` để có output mong muốn.
- Dùng `stringify!` để biến token thành chuỗi lúc biên dịch.
- Đặt macro ở file riêng và dùng `#[macro_export]` đúng cách.

### 1. Đề bài
```rust
struct Point { x: i32, y: i32, z: i32 }
fn main() {
    let point = Point { x: 10, y: 20, z: 30 };
    show!(point.x, point.y, point.z);
}
```
Output mong muốn: **chỉ tên field** (không phải `point.x`):
```
x = 10
y = 20
z = 30
```
Yêu cầu: macro nằm ở `src/utils.rs` và có `#[macro_export]`.

### 2. Kiến thức cần dùng
- **`stringify!(...)`** biến token thành chuỗi literal **lúc biên dịch, không tính giá trị**. Ví dụ `stringify!(1 + 2 * 100)` → `"1 + 2 * 100"`, `stringify!(x)` → `"x"`.
- **`point.x`** xét cả cụm là một `expr`, xét riêng thì là ba token: `point` (ident), `.` (punctuation), `x` (ident).
  - Dùng `expr` thì `stringify!` cho ra `"point.x"`, và không tách được vì `expr` bị đóng gói (Bài 190).
  - Dùng mẫu `$obj:ident . $field:ident` thì lấy riêng được `$field`.

### 3. Lời giải
📄 [exercises/s22_191_macro_example2/src/utils.rs](../exercises/s22_191_macro_example2/src/utils.rs)
```rust
//! utils.rs — chứa macro show! dùng cho toàn crate

/// In tên field + giá trị: show!(point.x, point.y) → "x = 10", "y = 20"
///
/// `#[macro_export]` đặt macro ở GỐC crate → gọi được `show!` / `crate::show!`
/// ở mọi nơi trong crate (và từ crate khác: `ten_crate::show!`).
#[macro_export]
macro_rules! show {
    // Lời giải bài tập: tách `point.x` thành ident `.` ident
    ($( $obj:ident . $field:ident ),* $(,)?) => {
        $( println!("{} = {}", stringify!($field), $obj.$field); )*
    };
}

/// Phiên bản dùng expr: stringify! cho ra "point.x" (cả biểu thức)
#[macro_export]
macro_rules! show_expr {
    ($( $e:expr ),* $(,)?) => {
        $( println!("{} = {}", stringify!($e), $e); )*
    };
}

/// (bổ sung) Nhận cả `obj.field` lẫn biến đơn `var`
#[macro_export]
macro_rules! show_any {
    ($obj:ident . $field:ident) => {
        println!("{} = {}", stringify!($field), $obj.$field)
    };
    ($var:ident) => {
        println!("{} = {}", stringify!($var), $var)
    };
}

/// (bổ sung) Kiểu Debug: Point { x = 10, y = 20 }
#[macro_export]
macro_rules! show_struct {
    ($obj:ident { $( $field:ident ),* $(,)? }) => {{
        let parts: Vec<String> = vec![$( format!("{} = {}", stringify!($field), $obj.$field) ),*];
        println!("{} {{ {} }}", stringify!($obj), parts.join(", "));
    }};
}
```
📄 [exercises/s22_191_macro_example2/src/main.rs](../exercises/s22_191_macro_example2/src/main.rs) · chạy: `cargo run -q -p s22_191_macro_example2`
```rust
//! Section 22 - Bài 191: Using different fragment specifiers (macro_example_2)
//! Chạy: cargo run -q -p s22_191_macro_example2
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

mod utils; // vẫn phải khai báo module để file utils.rs được biên dịch

struct Point {
    x: i32,
    y: i32,
    z: i32,
}

// (bổ sung) Embedded: dump thanh ghi để debug
struct UartRegs {
    cr1: u32,
    sr: u32,
    brr: u32,
}

fn main() {
    let point = Point {
        x: 10,
        y: 20,
        z: 30,
    };

    println!("[1] show! (ident . ident):");
    show!(point.x, point.y, point.z);

    println!("[2] show_expr! (expr) — in cả biểu thức:");
    show_expr!(point.x, point.y);

    println!("[3] crate::show! cũng gọi được (macro nằm ở gốc crate):");
    crate::show!(point.z);

    println!("[4] show_any! (2 rule):");
    let speed = 120;
    show_any!(point.x);
    show_any!(speed);

    print!("[5] ");
    show_struct!(point { x, y, z });

    let regs = UartRegs {
        cr1: 0x200C,
        sr: 0x00C0,
        brr: 0x0683,
    };
    println!("[6] dump thanh ghi UART:");
    show!(regs.cr1, regs.sr, regs.brr);
}
// Nếu utils.rs KHÔNG có #[macro_export] (và không có #[macro_use] mod utils;):
//     ⛔ error: cannot find macro `show` in this scope
//        help: have you added the `#[macro_use]` on the module/import?
```
**Output:**
```
[1] show! (ident . ident):
x = 10
y = 20
z = 30
[2] show_expr! (expr) — in cả biểu thức:
point.x = 10
point.y = 20
[3] crate::show! cũng gọi được (macro nằm ở gốc crate):
z = 30
[4] show_any! (2 rule):
x = 10
speed = 120
[5] point { x = 10, y = 20, z = 30 }
[6] dump thanh ghi UART:
cr1 = 8204
sr = 192
brr = 1667
```
- `[1]` đúng yêu cầu đề.
- `[2]` là bản dùng `expr`: in `point.x = 10`, đúng như dự đoán.
- `[4]` `show_any!` có 2 rule, nhận cả `point.x` lẫn biến đơn `speed`.
- `[5]` in kiểu Debug nhờ `stringify!($obj)`.
- `[6]` dump thanh ghi để debug: `cr1 = 8204` (0x200C).

### 4. Macro ở file khác: `#[macro_export]`, `#[macro_use]` (đã kiểm chứng)
Giảng viên nói: không có `#[macro_export]` thì macro "private trong file đó". Ý này **đúng một phần**. Thực tế có 2 cơ chế tìm macro:

| Cách viết | Kết quả | Cơ chế |
|---|---|---|
| `mod utils;` (không export, không `macro_use`) | ⛔ lỗi | macro chỉ sống trong textual scope của `utils.rs` |
| `#[macro_use] mod utils;` **trước** chỗ dùng | ✅ | textual scope được "kéo dài" ra module cha |
| `#[macro_use] mod utils;` **sau** chỗ dùng | ⛔ lỗi | textual scope: phải định nghĩa trước |
| `#[macro_export]` + `mod utils;` (đặt **đâu cũng được**) | ✅ `show!`, `crate::show!` | macro được đặt ở **gốc crate**, tìm theo đường dẫn |

Lỗi khi thiếu cả hai:
```
error: cannot find macro `show` in this scope
 --> main.rs:3:33
  |
3 | fn main() { let p = P { x: 1 }; show!(p.x); }
  |                                 ^^^^
  |
  = help: have you added the `#[macro_use]` on the module/import?
```
- Vẫn **phải có `mod utils;`**, nếu không file `utils.rs` sẽ không được biên dịch.
- Với `#[macro_export]`, crate khác dùng được bằng `ten_crate::show!`. Khi đó, bên trong macro nên gọi hàm và kiểu bằng `$crate::...` để đường dẫn luôn đúng dù crate nào gọi.

🆚 **So với C:** C có toán tử stringize `#`:
```c
#define SHOW(x) printf(#x " = %d\n", x)
SHOW(point.x);    // in "point.x = 10" — C không tách được "x" ra khỏi "point.x"
```
Muốn in mỗi `x` thì C phải truyền riêng: `SHOW_FIELD(point, x)` → `printf(#f " = %d\n", (o).f)`.

### 🏋️ Bài tập thêm
**Bài 1:** Viết `show_hex!(regs.cr1, regs.sr)` in `cr1 = 0x0000200c`.
- Lời giải:
```rust
macro_rules! show_hex {
    ($( $o:ident . $f:ident ),* $(,)?) => { $( println!("{} = {:#010x}", stringify!($f), $o.$f); )* };
}
```

**Bài 2:** Viết `show!` hỗ trợ field lồng `cfg.uart.baud` (in `baud = ...`).
- Gợi ý: matcher `$( $o:ident ).+` hoặc `$first:ident $( . $rest:ident )*`.
- Lời giải:
```rust
macro_rules! show_path {
    ($first:ident $( . $rest:ident )+) => {
        println!("{} = {}", stringify!($($rest).+), $first$(.$rest)+)
    };
}
struct Uart { baud: u32 }
struct Cfg { uart: Uart }
fn main() {
    let cfg = Cfg { uart: Uart { baud: 115_200 } };
    show_path!(cfg.uart.baud); // uart.baud = 115200
}
```
> Bản này in `uart.baud`, tức mọi thứ sau biến gốc. Muốn chỉ in `baud` thì phải viết rule đệ quy. Đó là kỹ thuật nâng cao hơn, chưa học.

### ❓ Quiz
**Câu 1.** `stringify!(1 + 2)` cho ra? A. `3` · B. `"1 + 2"`
**Câu 2.** Với `$e:expr`, `stringify!($e)` khi gọi `show!(point.x)` là? A. `"x"` · B. `"point.x"`
**Câu 3.** Macro có `#[macro_export]` nằm ở đâu trong cây module? A. Module chứa nó · B. Gốc crate
**Câu 4.** Đã có `#[macro_export]`, có cần `mod utils;` không? A. Có · B. Không

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | B | Không tính giá trị |
| 2 | B | `expr` đóng gói cả cụm |
| 3 | B | Gọi được bằng `crate::show!` |
| 4 | A | Không khai báo `mod` thì file không được biên dịch |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `stringify!` | Token → chuỗi lúc biên dịch, không tính giá trị |
| `ident . ident` | Tách được `obj` và `field`; `expr` thì không |
| `#[macro_export]` | Đưa macro về gốc crate, gọi bằng `show!` / `crate::show!` / `ten_crate::show!` |
| `#[macro_use] mod` | Kéo dài textual scope; phải đặt trước chỗ dùng |

> 🔑 **Ý quan trọng nhất:** muốn **mổ xẻ** cú pháp đầu vào thì dùng specifier nhỏ (`ident`, `tt`). Muốn **nhận trọn** một biểu thức thì dùng `expr`.

---

## Bài 192: Generating boilerplate codes

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết declarative macro mạnh nhất ở đâu.
- Viết macro sinh **nhiều struct kèm `new()`** từ một lời gọi.
- Dùng **repetition lồng nhau**: lặp struct, bên trong lặp field.
- Biết giới hạn của cách này (generic) và khi nào cần proc macro.

### 1. Declarative macro dùng vào việc gì?
- **Giảm boilerplate**: constructor, getter/setter, cài trait cho nhiều kiểu.
- **Mẫu code lặp lại**: test case, bảng ánh xạ lỗi.
- **DSL** (ngôn ngữ nhỏ nhúng trong code): `vec!`, macro kiểu `hashmap!`, HTML.
- **Log và định dạng**: `println!`, `assert!` đều là `macro_rules!` trong std.

> ⚠️ Macro **không sửa** kiểu đã có. Nó chỉ **sinh thêm** code tại chỗ gọi.

### 2. Vấn đề: constructor lặp đi lặp lại
```rust
struct Point { x: i32, y: i32, z: i32 }
impl Point { fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } } }

struct Dimension { length: f64, width: f64, height: f64 }
impl Dimension { fn new(length: f64, width: f64, height: f64) -> Self { Self { length, width, height } } }
// ... thêm struct nữa thì lại chép thêm một khối impl/new
```

### 3. Macro `make_struct_with_new!`
Lời gọi mong muốn:
```rust
make_struct_with_new!(
    struct Point { x: i32, y: i32, z: i32, },
    struct Dimension { length: f64, width: f64, height: f64, },
);
let p = Point::new(100, 200, 300);
```
Matcher, gồm **2 tầng lặp**:
```
( $(                                     ← tầng 1: mỗi struct
      struct $struct_name:ident {        ← `struct` là token cố định
          $( $field:ident : $ty:ty ),*   ← tầng 2: mỗi field (`*`: struct có thể 0 field)
          $(,)?                          ← dấu phẩy cuối trong thân struct
      }
  ),* $(,)? )                            ← dấu phẩy giữa các struct + dấu phẩy cuối
```
Transcriber:
```rust
$(
    struct $struct_name { $( $field: $ty ),* }
    impl $struct_name {
        pub fn new( $( $field: $ty ),* ) -> Self { Self { $( $field ),* } }
    }
)*
```
- Macro nằm ở `src/struct_utils.rs`, có `#[macro_export]`. Trong `main.rs` có `mod struct_utils;`.
- Muốn thêm method thì viết **thêm một khối `impl` bình thường**. Rust cho phép nhiều khối `impl` cho cùng một kiểu.

### 4. Chuyện debug của giảng viên (tái hiện lỗi thật)
**Lỗi 1: quên bọc toàn bộ transcriber trong `$( )*` ngoài cùng.**
```
error: variable `struct_name` is still repeating at this depth
 --> j1.rs:3:16
  |
3 |         struct $struct_name { $( $field: $ty ),* }
  |                ^^^^^^^^^^^^

error[E0433]: cannot find type `Point` in this scope
 --> j1.rs:8:22
  |
8 | fn main() { let _p = Point::new(1, 2); }
  |                      ^^^^^ use of undeclared type `Point`
```
`$struct_name` được bắt ở tầng lặp 1, nên phải dùng trong `$( )*` cùng tầng. Lỗi "undeclared type `Point`" chỉ là hệ quả: macro hỏng nên struct không được sinh ra.

**Lỗi 2: dấu phẩy cuối trong thân struct.**
```
error: no rules expected `}`
 --> j2.rs:7:54
  |
7 | make_struct_with_new!(struct Point { x: i32, y: i32, });
  |                                                      ^ no rules expected this token in macro call
  |
note: while trying to match meta-variable `$field:ident`
```
Sửa bằng `$(,)?` bên trong `{ }`, và thêm một `$(,)?` ở ngoài cho dấu phẩy sau struct cuối.

### 5. Xem code sinh ra
**Output mở rộng thật** (`-Zunpretty=expanded`, trích):
```rust
struct Point {
    x: i32,
    y: i32,
    z: i32,
}
impl Point {
    pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } }
}
struct Dimension {
    length: f64,
    width: f64,
    height: f64,
}
impl Dimension {
    pub fn new(length: f64, width: f64, height: f64) -> Self {
        Self { length, width, height }
    }
}
```

### 6. Mở rộng (bổ sung)
**Attribute và visibility.** Bắt thêm `$(#[$meta:meta])*` và `$vis:vis`:
```rust
make_struct_ex! {
    #[derive(Debug, Clone)]
    pub struct UartConfig { pub baud: u32, pub tx_pin: u8, pub rx_pin: u8 }
}
```

**Giới hạn: generic.** Matcher đơn giản không nhận `<T>`:
```
error: no rules expected `<`
 --> j3.rs:7:37
  |
7 | make_struct_with_new!(struct Wrapper<T> { v: T });
  |                                     ^ no rules expected this token in macro call
  |
note: while trying to match `{`
```
Muốn hỗ trợ đủ generic, lifetime và `where` bằng `macro_rules!` thì matcher rất rối. Cách chuẩn là **derive proc macro** (sẽ học sau), ví dụ crate `derive_new` cung cấp `#[derive(new)]`.

**Cài trait cho nhiều kiểu.** `impl_describe!(u8, u16, u32, f64)`. Chính std dùng kỹ thuật này để cài các trait số học cho `i8..i128`, `u8..u128`, `f32`, `f64`. Crate `bitflags!` cũng là một macro sinh boilerplate rất phổ biến.

🆚 **So với C (X-macro):**
```c
#define UART_FIELDS X(uint32_t, baud) X(uint8_t, tx_pin) X(uint8_t, rx_pin)
#define X(t, n) t n;
struct uart_cfg { UART_FIELDS };
#undef X
#define X(t, n) cfg.n = n;   /* sinh code khởi tạo */
```
X-macro làm được nhưng khó đọc, và lỗi chỉ hiện ra sau khi tiền xử lý.

> 💡 **Embedded:** `make_struct_ex!` sinh `UartConfig`/`SpiConfig` kèm `new()` trong một lời gọi. Rất tiện khi một board có nhiều ngoại vi và mỗi ngoại vi cần struct cấu hình riêng.

### 7. 💻 Code đầy đủ
📄 [projects/s22_192_struct_with_new/src/struct_utils.rs](../projects/s22_192_struct_with_new/src/struct_utils.rs)
```rust
//! struct_utils.rs — macro sinh struct + constructor new()

/// Sinh nhiều struct, mỗi struct kèm `pub fn new(...)`.
#[macro_export]
macro_rules! make_struct_with_new {
    (
        $(                                              // lặp: mỗi struct
            struct $struct_name:ident {
                $( $field:ident : $ty:ty ),* $(,)?      // lặp: mỗi field (0..n)
            }
        ),* $(,)?
    ) => {
        $(
            struct $struct_name {
                $( $field: $ty ),*
            }

            impl $struct_name {
                pub fn new( $( $field: $ty ),* ) -> Self {
                    Self { $( $field ),* }
                }
            }
        )*
    };
}

/// (bổ sung) Cho phép attribute (#[derive]) và visibility (pub)
#[macro_export]
macro_rules! make_struct_ex {
    (
        $(
            $(#[$meta:meta])*
            $vis:vis struct $struct_name:ident {
                $( $fvis:vis $field:ident : $ty:ty ),* $(,)?
            }
        )*
    ) => {
        $(
            $(#[$meta])*
            $vis struct $struct_name {
                $( $fvis $field: $ty ),*
            }

            impl $struct_name {
                #[allow(clippy::too_many_arguments)]
                $vis fn new( $( $field: $ty ),* ) -> Self {
                    Self { $( $field ),* }
                }
            }
        )*
    };
}

/// (bổ sung) Cài một trait cho nhiều kiểu — std làm y hệt cho i8..i128
#[macro_export]
macro_rules! impl_describe {
    ($( $t:ty ),* $(,)?) => {
        $(
            impl $crate::Describe for $t {
                fn describe() -> String {
                    format!("{} ({} byte)", stringify!($t), std::mem::size_of::<$t>())
                }
            }
        )*
    };
}
```
📄 [projects/s22_192_struct_with_new/src/main.rs](../projects/s22_192_struct_with_new/src/main.rs) · chạy: `cargo run -q -p s22_192_struct_with_new`
```rust
//! Section 22 - Bài 192: Generating boilerplate codes
//! Chạy: cargo run -q -p s22_192_struct_with_new
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

mod struct_utils;

// ── 1. Một lời gọi → 2 struct + 2 impl new() ────────────────────────
make_struct_with_new!(
    struct Point {
        x: i32,
        y: i32,
        z: i32,
    },
    struct Dimension {
        length: f64,
        width: f64,
        height: f64,
    }
);
// make_struct_with_new!(struct Wrapper<T> { v: T });
//     ⛔ error: no rules expected `<` — matcher đơn giản không hỗ trợ generic

// Thêm method bằng một impl block bình thường khác (được phép nhiều impl)
impl Dimension {
    fn volume(&self) -> f64 {
        self.length * self.width * self.height
    }
}

// ── 2. (bổ sung) attribute + pub ────────────────────────────────────
make_struct_ex! {
    #[derive(Debug, Clone)]
    pub struct UartConfig {
        pub baud: u32,
        pub tx_pin: u8,
        pub rx_pin: u8,
    }

    #[derive(Debug)]
    pub struct SpiConfig {
        pub freq_hz: u32,
        pub mode: u8,
    }
}

// ── 3. (bổ sung) impl trait cho nhiều kiểu ─────────────────────────
trait Describe {
    fn describe() -> String;
}
impl_describe!(u8, u16, u32, f64);

fn main() {
    let p = Point::new(100, 200, 300);
    println!("[1] Point = ({}, {}, {})", p.x, p.y, p.z);
    let d = Dimension::new(2.0, 3.0, 4.0);
    println!(
        "[1] Dimension = {} x {} x {} → volume = {}",
        d.length,
        d.width,
        d.height,
        d.volume()
    );

    let uart = UartConfig::new(115_200, 17, 16);
    let spi = SpiConfig::new(8_000_000, 0);
    println!("[2] {:?}", uart.clone());
    println!("[2] {spi:?}");

    for s in [
        <u8 as Describe>::describe(),
        <u16 as Describe>::describe(),
        <u32 as Describe>::describe(),
        <f64 as Describe>::describe(),
    ] {
        println!("[3] {s}");
    }
}
```
**Output:**
```
[1] Point = (100, 200, 300)
[1] Dimension = 2 x 3 x 4 → volume = 24
[2] UartConfig { baud: 115200, tx_pin: 17, rx_pin: 16 }
[2] SpiConfig { freq_hz: 8000000, mode: 0 }
[3] u8 (1 byte)
[3] u16 (2 byte)
[3] u32 (4 byte)
[3] f64 (8 byte)
```

### 🏋️ Bài tập
**Bài tập của giảng viên (giải ở [Bài 193](#bài-193-generating-getters-and-setters-of-a-structure)):** viết `generate_getters!` / `generate_setters!` nhận định nghĩa struct và sinh khối `impl` chứa getter/setter.

**Bài 1:** Viết `make_enum_with_names!(enum Mode { Idle, Run, Sleep })` sinh enum kèm `fn name(&self) -> &'static str`.
- Lời giải:
```rust
macro_rules! make_enum_with_names {
    (enum $name:ident { $( $v:ident ),* $(,)? }) => {
        #[derive(Debug, Clone, Copy)]
        enum $name { $( $v ),* }
        impl $name {
            fn name(&self) -> &'static str {
                match self { $( $name::$v => stringify!($v) ),* }
            }
        }
    };
}
make_enum_with_names!(enum Mode { Idle, Run, Sleep });
fn main() {
    for m in [Mode::Idle, Mode::Run, Mode::Sleep] { print!("{} ", m.name()); }
    println!(); // Idle Run Sleep
}
```

### ❓ Quiz
**Câu 1.** Vì sao tầng lặp field dùng `*` chứ không phải `+`? A. Struct có thể không có field · B. Quy định cú pháp
**Câu 2.** Quên `$( )*` ngoài cùng trong transcriber thì lỗi gì? A. `still repeating at this depth` · B. `no rules expected`
**Câu 3.** Macro có sửa được struct đã khai báo sẵn không? A. Có · B. Không, chỉ sinh thêm code
**Câu 4.** `struct Wrapper<T> { v: T }` có khớp matcher của bài không? A. Có · B. Không
**Câu 5.** Thêm method cho `Dimension` ngoài macro bằng cách nào? A. Không được · B. Viết thêm một khối `impl Dimension`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | A | `struct Empty {}` cũng hợp lệ |
| 2 | A | Biến tầng 1 dùng ngoài tầng 1 |
| 3 | B | Chỉ mở rộng tại chỗ |
| 4 | B | Lỗi `no rules expected <` |
| 5 | B | Một kiểu có thể có nhiều khối `impl` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Boilerplate | Macro sinh struct, `new`, impl trait cho nhiều kiểu |
| Lặp lồng | `$( struct $n { $( $f:$t ),* } ),*` → transcriber lặp theo đúng tầng |
| Dấu phẩy cuối | `$(,)?` ở **mỗi** tầng |
| Giới hạn | Generic, lifetime → dùng proc macro (derive) |

> 🔑 **Ý quan trọng nhất:** cấu trúc lặp của transcriber phải **giống hệt** cấu trúc lặp của matcher.

---

## Bài 193: Generating getters and setters of a structure

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Giải bài tập của Bài 192: `generate_getters!` / `generate_setters!`.
- Hiểu vì sao `get_$field` **không** tạo ra được định danh mới trong `macro_rules!`.
- Dùng crate **`paste`** để ghép định danh: `[<get_ $field>]`.
- Biết những lưu ý khi phụ thuộc vào `paste`.

### 1. Thử viết thẳng `get_$field`
```rust
$( impl $struct_name {
    $( pub fn get_$field(&self) -> &$ty { &self.$field } )*
} )*
```
Lỗi thật:
```
error: missing parameters for function definition
 --> j5.rs:1:89
  |
1 | ... impl S { $( pub fn get_$field(&self) -> u8 { 0 } )* } }; }
  |                           ^
help: add a parameter list
...
error: expected one of `->`, `<`, `where`, or `{`, found identifier `x`
```
**Vì sao?**
- `get_` là **một token ident**, và `$field` (ví dụ `x`) là **một token ident khác**.
- Macro chỉ **xếp token cạnh nhau**, không ghép chúng thành một token mới `get_x`.
- Compiler đọc thành `fn get_` rồi đến `x`, nên hiểu sai.

🆚 Đây là một trong số ít việc **C làm dễ hơn**: `#define GETTER(f) int get_##f(void)`, nhờ toán tử `##` ghép token.

### 2. Giải pháp: crate `paste`
Thêm vào `Cargo.toml` của crate:
```toml
[dependencies]
paste = "1"
```
Bọc phần sinh code trong `paste::paste! { ... }` và viết tên cần ghép trong `[< ... >]`:
```rust
::paste::paste! {
    $( impl $struct_name {
        $( pub fn [<get_ $field>](&self) -> &$ty { &self.$field } )*
    } )*
}
```
Setter tương tự: `pub fn [<set_ $field>](&mut self, value: $ty) { self.$field = value; }`.

**Cách dùng: phải truyền lại định nghĩa struct.**
- Macro getter/setter **chỉ sinh khối `impl`**, nên struct phải được định nghĩa ở chỗ khác. Ở đây dùng `make_struct_with_new!` của Bài 192.
- Matcher của nó giống Bài 192, nên ta truyền **lại** cùng định nghĩa:
```rust
make_struct_with_new!(struct Point { x: i32, y: i32, z: i32 });
generate_getters!(struct Point { x: i32, y: i32, z: i32 });
generate_setters!(struct Point { x: i32, y: i32, z: i32 });
```
Nhược điểm: lặp lại danh sách field 3 lần, sửa một chỗ phải nhớ sửa cả 3. Cách gọn hơn là gộp tất cả vào **một** macro `make_data_struct!` (mục `[3]` trong code).

**Output mở rộng thật** (`-Zunpretty=expanded`, trích):
```rust
impl Point {
    pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } }
}
impl Point {
    pub fn get_x(&self) -> &i32 { &self.x }
    pub fn get_y(&self) -> &i32 { &self.y }
    pub fn get_z(&self) -> &i32 { &self.z }
}
impl Point {
    pub fn set_x(&mut self, value: i32) { self.x = value; }
    pub fn set_y(&mut self, value: i32) { self.y = value; }
    pub fn set_z(&mut self, value: i32) { self.z = value; }
}
```

### 3. ⚠️ Lưu ý về `paste` (bổ sung)
- Crate này **tải về được** (máy đã tải `paste v1.0.15`) và chỉ thêm 1 package vào `Cargo.lock`.
- `paste` hiện **không còn được tác giả bảo trì** (repo đã archive) và có advisory dạng *informational / unmaintained* trên RustSec (RUSTSEC-2024-0436). Code vẫn chạy tốt. Dự án mới có thể cân nhắc bản fork còn bảo trì như `pastey`, cú pháp gần như y hệt.
- Tương lai: nightly có tính năng `macro_metavar_expr_concat`, viết `${concat(get_, $field)}` ngay trong `macro_rules!`. Hiện **chỉ có trên nightly**, nên note không chạy thử.
- `concat_idents!` cũ của std chỉ có trên nightly và không dùng để **định nghĩa** tên mới được (README của `paste` cũng nói vậy).
- **Bẫy khi export:** macro dùng `paste!` mà được crate khác gọi thì crate đó **cũng phải** khai báo `paste` trong `[dependencies]`. Nếu không, macro sinh ra lời gọi `::paste::paste!` mà crate gọi không tìm thấy. Thư viện lớn thường tự re-export (`pub use paste;`) rồi gọi `$crate::paste::paste!`.

**Getter trả `&T` hay `T`?** Macro chung trả `&$ty` cho mọi field, đúng cả với `String`. Với kiểu `Copy` nhỏ (`u32`, `bool`), trả giá trị (`-> $ty { self.$field }`) tiện hơn. Có thể làm 2 rule hoặc 2 macro riêng.

> 💡 **Embedded:** `make_data_struct!` sinh `UartConfig` với `get_baud`/`set_baud`, `get_parity`/`set_parity`. PAC/HAL thật (svd2rust) sinh hàng nghìn accessor kiểu này cho từng field thanh ghi, nhưng bằng công cụ sinh code chứ không bằng tay.

### 4. 💻 Code đầy đủ
📄 [projects/s22_193_getters_setters/Cargo.toml](../projects/s22_193_getters_setters/Cargo.toml) có thêm `paste = "1"`.

📄 [projects/s22_193_getters_setters/src/struct_utils.rs](../projects/s22_193_getters_setters/src/struct_utils.rs)
```rust
//! struct_utils.rs — sinh struct/new (bài 192) + getter/setter (bài 193)

#[macro_export]
macro_rules! make_struct_with_new {
    ( $( struct $struct_name:ident { $( $field:ident : $ty:ty ),* $(,)? } ),* $(,)? ) => {
        $(
            struct $struct_name { $( $field: $ty ),* }
            impl $struct_name {
                pub fn new( $( $field: $ty ),* ) -> Self { Self { $( $field ),* } }
            }
        )*
    };
}

/// Sinh `get_<field>(&self) -> &T` — cần paste! để ghép tên `get_` + `$field`
#[macro_export]
macro_rules! generate_getters {
    ( $( struct $struct_name:ident { $( $field:ident : $ty:ty ),* $(,)? } ),* $(,)? ) => {
        ::paste::paste! {
            $(
                impl $struct_name {
                    $(
                        pub fn [<get_ $field>](&self) -> &$ty {
                            &self.$field
                        }
                    )*
                }
            )*
        }
    };
}

/// Sinh `set_<field>(&mut self, value: T)`
#[macro_export]
macro_rules! generate_setters {
    ( $( struct $struct_name:ident { $( $field:ident : $ty:ty ),* $(,)? } ),* $(,)? ) => {
        ::paste::paste! {
            $(
                impl $struct_name {
                    $(
                        pub fn [<set_ $field>](&mut self, value: $ty) {
                            self.$field = value;
                        }
                    )*
                }
            )*
        }
    };
}

/// (bổ sung) Gộp tất cả: struct + new + getter + setter trong MỘT macro
#[macro_export]
macro_rules! make_data_struct {
    ( $( $(#[$meta:meta])* struct $name:ident { $( $field:ident : $ty:ty ),* $(,)? } ),* $(,)? ) => {
        ::paste::paste! {
            $(
                $(#[$meta])*
                struct $name { $( $field: $ty ),* }
                impl $name {
                    pub fn new( $( $field: $ty ),* ) -> Self { Self { $( $field ),* } }
                    $(
                        pub fn [<get_ $field>](&self) -> &$ty { &self.$field }
                        pub fn [<set_ $field>](&mut self, value: $ty) { self.$field = value; }
                    )*
                }
            )*
        }
    };
}
```
📄 [projects/s22_193_getters_setters/src/main.rs](../projects/s22_193_getters_setters/src/main.rs) · chạy: `cargo run -q -p s22_193_getters_setters`
```rust
//! Section 22 - Bài 193: Generating getters and setters of a structure
//! Chạy: cargo run -q -p s22_193_getters_setters
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.
//! Crate này dùng dependency `paste = "1"` (xem Cargo.toml).

mod struct_utils;

// ── 1. Struct + new() do macro bài 192 sinh ra ──────────────────────
make_struct_with_new!(
    struct Point {
        x: i32,
        y: i32,
        z: i32,
    }
);

// ── 2. getter/setter: truyền LẠI định nghĩa struct (macro chỉ sinh impl) ─
generate_getters!(
    struct Point {
        x: i32,
        y: i32,
        z: i32,
    }
);
generate_setters!(
    struct Point {
        x: i32,
        y: i32,
        z: i32,
    }
);
// Nếu viết thẳng `pub fn get_$field(...)` (không có paste!):
//     ⛔ error: missing parameters for function definition
//     ⛔ error: expected one of `->`, `<`, `where`, or `{`, found identifier `x`

// ── 3. (bổ sung) Gộp tất cả trong một macro — embedded config ───────
make_data_struct!(
    #[derive(Debug)]
    struct UartConfig {
        baud: u32,
        parity: bool,
    }
);

fn main() {
    let mut p = Point::new(1, 2, 3);
    println!(
        "[1] get_x = {}, get_y = {}, get_z = {}",
        p.get_x(),
        p.get_y(),
        p.get_z()
    );
    p.set_x(100);
    p.set_y(2_000);
    p.set_z(-7);
    println!(
        "[2] sau set: x = {}, y = {}, z = {}",
        p.get_x(),
        p.get_y(),
        p.get_z()
    );

    let mut cfg = UartConfig::new(9_600, false);
    cfg.set_baud(115_200);
    cfg.set_parity(true);
    println!(
        "[3] {cfg:?} → get_baud = {}, get_parity = {}",
        cfg.get_baud(),
        cfg.get_parity()
    );
}
```
**Output:**
```
[1] get_x = 1, get_y = 2, get_z = 3
[2] sau set: x = 100, y = 2000, z = -7
[3] UartConfig { baud: 115200, parity: true } → get_baud = 115200, get_parity = true
```

### 🏋️ Bài tập
**Bài 1:** Viết `generate_is!` sinh `is_<field>()` cho các field `bool`. Ví dụ `generate_is!(Flags { ready, busy })` → `is_ready()`, `is_busy()`.
- Lời giải:
```rust
macro_rules! generate_is {
    ($name:ident { $( $f:ident ),* $(,)? }) => {
        ::paste::paste! {
            impl $name { $( pub fn [<is_ $f>](&self) -> bool { self.$f } )* }
        }
    };
}
struct Flags { ready: bool, busy: bool }
generate_is!(Flags { ready, busy });
fn main() {
    let f = Flags { ready: true, busy: false };
    println!("{} {}", f.is_ready(), f.is_busy()); // true false
}
```

**Bài 2:** Không dùng `paste`, làm sao có getter? (gợi ý: người gọi tự đặt tên)
- Lời giải: cho người gọi viết tên getter trong lời gọi:
```rust
macro_rules! getters {
    ($name:ident { $( $f:ident : $t:ty => $getter:ident ),* $(,)? }) => {
        impl $name { $( pub fn $getter(&self) -> &$t { &self.$f } )* }
    };
}
struct P { x: i32 }
getters!(P { x: i32 => get_x });
fn main() { println!("{}", P { x: 5 }.get_x()); } // 5
```

### ❓ Quiz
**Câu 1.** `get_$field` trong `macro_rules!` cho ra gì? A. Ident `get_x` · B. Hai token `get_` và `x` → lỗi
**Câu 2.** Trong `paste!`, cú pháp ghép tên là? A. `get_##field` · B. `[<get_ $field>]`
**Câu 3.** `generate_getters!` có tự định nghĩa struct không? A. Có · B. Không, chỉ sinh khối `impl`
**Câu 4.** Crate khác gọi macro dùng `::paste::paste!` cần gì? A. Không cần gì · B. Phụ thuộc `paste` (hoặc crate gốc re-export)

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | B | `macro_rules!` không ghép định danh |
| 2 | B | `##` là của C |
| 3 | B | Phải dùng kèm macro hoặc định nghĩa struct khác |
| 4 | B | Đường dẫn `::paste` phải tồn tại ở crate gọi |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Ghép định danh | `macro_rules!` không làm được → `paste::paste! { [<get_ $f>] }` |
| Getter/setter | Matcher giống Bài 192; transcriber chỉ sinh `impl` |
| `paste` | Nhỏ, không phụ thuộc gì, nhưng đã archive; thay thế: `pastey`; tương lai: `${concat(..)}` (nightly) |
| Gộp | Một macro sinh struct + `new` + getter + setter → không lặp danh sách field |

> 🔑 **Ý quan trọng nhất:** macro xếp token, không tạo tên mới. Muốn **tạo tên mới** thì cần `paste` (hoặc proc macro).

---

## Bài 194: About macro hygiene

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu **hygiene**: biến cục bộ trong macro và ở nơi gọi không lẫn vào nhau.
- Biết **item** (fn, struct, mod…) sinh ra từ macro **không** được bảo vệ như vậy, nên có thể trùng tên.
- Biết cách "cố ý phá" hygiene bằng cách truyền ident vào.
- Biết các cách tránh trùng item.

Bài 183 đã có demo hygiene ngắn ([Bài 183, mục 5](#bài-183-writing-declarative-macros)). Bài này đi đầy đủ.

### 1. Biến cục bộ: hygienic
```rust
macro_rules! test {
    () => {
        let x = 10;
        println!("x inside macro = {}", x);
    };
}
fn main() {
    let x = 42;
    test!();
    println!("x = {}", x);   // 42 — không bị macro che (shadow)
}
```
```
 main:  x (#ngữ cảnh main) = 42 ─────────────────────┐
 test!: x (#ngữ cảnh macro) = 10  ← tên giống, "màu" khác │
 println!("x = {}", x) ──── tìm x có "màu" main ──────┘  → 42
```
Compiler gắn cho mỗi định danh một **ngữ cảnh cú pháp** ("màu"). `x` sinh trong macro và `x` viết ở `main` là **hai biến khác nhau**, dù cùng tên.

### 2. Item: KHÔNG hygienic
```rust
macro_rules! test_function {
    () => { fn hello() { println!("hello"); } };
}
test_function!();
test_function!();   // gọi lần 2
```
```
error[E0428]: the name `hello` is defined multiple times
 --> k1.rs:1:38
  |
1 | macro_rules! test_function { () => { fn hello() { println!("hello"); } }; }
  |                                      ^^^^^^^^^^
  |                                      |
  |                                      `hello` redefined here
  |                                      previous definition of the value `hello` here
2 | test_function!();
3 | test_function!();
  | ---------------- in this macro invocation
  |
  = note: `hello` must be defined only once in the value namespace of this module
```
fn, struct, enum, mod… do macro sinh ra nằm **chung namespace của module**, nên có thể trùng hoặc che item khác.

### 3. Chiều ngược lại và cách "phá" hygiene có chủ đích (bổ sung)
Macro không nhìn thấy biến của người gọi (lỗi thật ở [Bài 183](#bài-183-writing-declarative-macros): `not accessible due to macro hygiene`). Muốn dùng thì **truyền tên vào**:
```rust
macro_rules! print_var { ($v:ident) => { println!("{} = {}", stringify!($v), $v); }; }
macro_rules! make_var  { ($name:ident) => { let $name = 0; }; }
print_var!(speed);       // speed = 120
make_var!(counter);      // người gọi dùng được `counter` vì tên đến từ người gọi
```

### 4. Hygiene "mixed site" (bổ sung)
`macro_rules!` có hygiene **pha trộn**:
| Thứ gì | Tìm ở đâu |
|---|---|
| biến cục bộ, label (`'outer`), `$crate` | **nơi định nghĩa** macro → hygienic |
| tên hàm, kiểu, module, item khác | **nơi gọi** macro (call-site) |

Hệ quả:
- Gọi `helper()` trong macro sẽ gọi `helper` **ở nơi dùng macro**. Output `[4]` cho thấy cùng một macro gọi ra 2 hàm khác nhau. Vì vậy macro được export nên viết `$crate::helper()` để luôn trỏ đúng hàm của crate định nghĩa.
- Label cũng hygienic:
```
error[E0426]: use of undeclared label `'outer`
 --> k2.rs:1:34
  |
1 | macro_rules! brk { () => { break 'outer; }; }
  |                                  ^^^^^^ undeclared label `'outer`
2 | fn main() { 'outer: loop { brk!(); } }
  |                            ------ in this macro invocation
```

### 5. Cách tránh trùng item (bổ sung)
- **Bọc item trong module do người gọi đặt tên**, ví dụ `make_handler!(uart_isr, "...")` sinh `mod uart_isr { pub fn handler() }`. Gọi nhiều lần không trùng.
- **Cho người gọi truyền tên hàm hoặc struct** (`$name:ident`), như các macro Bài 192.
- **Impl ẩn danh:** `const _: () = { impl Trait for T { ... } };`. Khối `const _` không thêm tên nào ra ngoài.

### 6. So với C: bẫy kinh điển (bổ sung)
```c
#define SWAP(a, b) { int tmp = a; a = b; b = tmp; }
int tmp = 1, other = 2;
SWAP(tmp, other);   // → { int tmp = tmp; tmp = other; other = tmp; }
                    //   tmp bên trong che tmp bên ngoài → swap SAI, không báo lỗi
```
- Macro C nhiều câu lệnh còn cần mẹo `do { ... } while (0)` để dùng an toàn sau `if` không có ngoặc nhọn.

Rust:
```rust
macro_rules! swap { ($a:ident, $b:ident) => { let tmp = $a; $a = $b; $b = tmp; }; }
let mut tmp = 1;
let mut other_val = 2;
swap!(tmp, other_val);   // ✅ tmp = 2, other_val = 1 (output [6])
```
`tmp` của macro và `tmp` của người gọi khác "màu", nên swap đúng.
> Clippy gợi ý dùng `std::mem::swap`. Crate bài này tắt lint đó (`#[allow(clippy::manual_swap)]`) vì đang cố ý minh họa.

> 💡 **Embedded:** code embedded dùng rất nhiều macro sinh item: `static` cho ngoại vi, hàm ISR qua `#[interrupt]`, bảng vector ngắt. Gọi 2 lần macro sinh cùng một ISR (ví dụ hai lần `#[interrupt] fn UART0()`) sẽ trùng symbol, lúc compile hoặc lúc link. Quy tắc ở mục 2 chính là lý do.

### 7. 💻 Code đầy đủ
📄 [projects/s22_194_macro_hygiene/src/main.rs](../projects/s22_194_macro_hygiene/src/main.rs) · chạy: `cargo run -q -p s22_194_macro_hygiene`
```rust
//! Section 22 - Bài 194: About macro hygiene
//! Chạy: cargo run -q -p s22_194_macro_hygiene
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── 1. Biến cục bộ trong macro KHÔNG đè biến của người gọi ──────────
macro_rules! test {
    () => {
        let x = 10;
        println!("[1] x inside macro = {}", x);
    };
}

// ── 2. Item (fn/struct) KHÔNG hygienic: gọi 2 lần → trùng tên ───────
macro_rules! test_function {
    () => {
        fn hello() {
            println!("[2] hello");
        }
    };
}
test_function!();
// test_function!();
//     ⛔ error[E0428]: the name `hello` is defined multiple times

// ── 3. Chiều ngược lại: macro KHÔNG thấy biến cục bộ của người gọi ──
// macro_rules! use_y { () => { println!("{}", y); }; }
//     ⛔ error[E0425]: cannot find value `y` in this scope
//        help: ... not accessible due to macro hygiene
// → Muốn dùng thì TRUYỀN tên vào (cố ý "phá" hygiene):
macro_rules! print_var {
    ($v:ident) => {
        println!("[3] {} = {}", stringify!($v), $v);
    };
}
macro_rules! make_var {
    ($name:ident) => {
        let $name = 0; // ident đến từ người gọi → người gọi dùng được
    };
}

// ── 4. Hàm trong macro được tìm ở NƠI GỌI (call-site) ──────────────
macro_rules! call_helper {
    () => {
        helper()
    };
}
fn helper() -> &'static str {
    "helper() của crate gốc"
}
mod other {
    pub fn run() -> &'static str {
        fn helper() -> &'static str {
            "helper() cục bộ trong other::run"
        }
        call_helper!()
    }
}

// ── 5. Label cũng hygienic ─────────────────────────────────────────
// macro_rules! brk { () => { break 'outer; }; }
//     ⛔ error[E0426]: use of undeclared label `'outer`

// ── 6. swap! an toàn kể cả khi người gọi có biến `tmp` ──────────────
macro_rules! swap {
    ($a:ident, $b:ident) => {
        let tmp = $a;
        $a = $b;
        $b = tmp;
    };
}

// ── 7. Tránh trùng item: bọc trong module do người gọi đặt tên ──────
macro_rules! make_handler {
    ($module:ident, $msg:literal) => {
        mod $module {
            pub fn handler() -> &'static str {
                $msg
            }
        }
    };
}
make_handler!(uart_isr, "UART RX interrupt");
make_handler!(timer_isr, "TIMER0 overflow");

// swap! cố ý viết tay (minh họa hygiene với biến tmp) — thực tế dùng std::mem::swap
#[allow(clippy::manual_swap)]
fn main() {
    let x = 42;
    test!();
    println!("[1] x = {}", x);

    hello();

    let speed = 120;
    print_var!(speed);
    make_var!(counter);
    println!("[3] counter (do macro tạo) = {counter}");

    println!("[4] ở gốc: {}", call_helper!());
    println!("[4] trong other::run: {}", other::run());

    let mut tmp = 1;
    let mut other_val = 2;
    swap!(tmp, other_val);
    println!("[6] sau swap!: tmp = {tmp}, other_val = {other_val}");

    println!("[7] {} | {}", uart_isr::handler(), timer_isr::handler());
}
```
**Output:**
```
[1] x inside macro = 10
[1] x = 42
[2] hello
[3] speed = 120
[3] counter (do macro tạo) = 0
[4] ở gốc: helper() của crate gốc
[4] trong other::run: helper() cục bộ trong other::run
[6] sau swap!: tmp = 2, other_val = 1
[7] UART RX interrupt | TIMER0 overflow
```

### 🏋️ Bài tập
**Bài 1:** Viết `counter_fn!(name)` sinh một hàm tên `name` trả về `u32`. Gọi 2 lần với 2 tên khác nhau cho không trùng.
- Lời giải:
```rust
macro_rules! counter_fn { ($name:ident, $v:expr) => { fn $name() -> u32 { $v } }; }
counter_fn!(tx_count, 10);
counter_fn!(rx_count, 20);
fn main() { println!("{} {}", tx_count(), rx_count()); } // 10 20
```

**Bài 2 (embedded):** Viết macro `isr!(NAME, "msg")` sinh `mod NAME { pub fn handler() }`. Nếu gọi `isr!(uart, ..)` hai lần thì lỗi gì?
- Lời giải: dùng `make_handler!` trong crate. Gọi 2 lần cùng tên `uart` báo `error[E0428]: the name 'uart' is defined multiple times`. Đây là cùng quy tắc "item không hygienic".

### ❓ Quiz
**Câu 1.** Macro khai báo `let x = 10;`, người gọi có `let x = 42;` rồi in `x` sau lời gọi. Kết quả? A. 10 · B. 42
**Câu 2.** Gọi 2 lần macro sinh `fn hello()` trong cùng module thì sao? A. OK · B. E0428
**Câu 3.** Macro gọi `helper()` thì tìm `helper` ở đâu? A. Nơi định nghĩa macro · B. Nơi gọi macro
**Câu 4.** Làm sao để macro tạo biến mà người gọi dùng được? A. Không được · B. Truyền tên vào qua `$name:ident`
**Câu 5.** `SWAP(tmp, x)` kiểu C với biến tên `tmp` thì sao? A. Đúng · B. Sai, không báo lỗi

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | B | Biến cục bộ hygienic |
| 2 | B | Item không hygienic |
| 3 | B | Tên hàm/item tìm ở call-site → nên dùng `$crate::` |
| 4 | B | Ident đến từ người gọi thì mang "màu" của người gọi |
| 5 | B | C thay text, `tmp` bị che |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Hygienic | Biến cục bộ, label, `$crate` |
| Không hygienic | Item: fn, struct, enum, mod, static → có thể trùng (E0428) |
| Call-site | Tên hàm và kiểu trong macro được tìm ở nơi gọi → export thì dùng `$crate::` |
| Cố ý chia sẻ | Truyền `$name:ident` từ người gọi |
| Tránh trùng | Bọc trong `mod $name`, cho truyền tên, `const _: () = { ... };` |

> 🔑 **Ý quan trọng nhất:** hygiene bảo vệ **biến**, không bảo vệ **item**. Macro sinh item thì để người gọi đặt tên.

---

## 🏁 Tổng kết Section 22: Macros (tạm thời — đến Bài 194)

| Chủ đề | Nhớ gì |
|---|---|
| Metaprogramming | Code sinh hoặc biến đổi code; Rust có macro + `build.rs`, không có reflection lúc chạy |
| Cú pháp `macro_rules!` | `macro_rules! ten { (matcher) => { transcriber }; ... }` · gọi bằng `ten!()` / `![]` / `!{}` · định nghĩa trước khi dùng |
| Mở rộng / `cargo expand` | Dán transcriber tại chỗ lúc biên dịch, **trước** type check · xem bằng `cargo expand` (hoặc `-Zunpretty=expanded`) |
| Token / token tree | Token = keyword, ident, literal, punct, delimiter · tt = một token **hoặc** một nhóm `()`/`[]`/`{}` |
| Binding / substitution | `$name:spec` bắt token (bind), `$name` trong transcriber thay vào (substitute) · chữ không có `$` là token cố định |
| Repetition | `$( mẫu ) sep quantifier`: `*` 0..n, `+` 1..n, `?` 0..1 · `$(,)?` cho dấu phẩy cuối · transcriber lặp đúng độ sâu |
| Fragment specifier | `literal`, `ident`, `expr` (đóng gói như có ngoặc), `ty`, `tt`, `block`, `pat`, `path`, `item`, `meta`, `vis`, `lifetime`, `stmt` · có follow-set |
| `stringify!` | Token → chuỗi lúc biên dịch, không tính giá trị · `ident . ident` để tách tên field |
| Module wiring | `#[macro_export]` → macro ở gốc crate (`crate::ten!`) · `#[macro_use] mod x;` → kéo dài textual scope · vẫn cần `mod x;` |
| Boilerplate | Lặp lồng `$( struct $n { $( $f:$t ),* } ),*` sinh struct + `new` · impl trait cho nhiều kiểu · generic thì dùng proc macro |
| `paste` | `macro_rules!` không ghép tên được → `paste! { [<get_ $f>] }` · crate đã archive (thay thế: `pastey`) |
| Hygiene | Biến cục bộ và label hygienic · item không (E0428) · tên hàm tìm ở call-site → dùng `$crate::` |
| 🆚 C | `#define` thay **text**: bẫy ưu tiên toán tử, đánh giá 2 lần, không hygiene · C có `#`/`##` · Rust làm việc trên **token tree/AST** |
| 💡 Embedded | `#[entry]`, `#[interrupt]`, `defmt::info!`, sinh accessor thanh ghi · macro nhân bản code → để ý flash · `build.rs` nhúng version |

> 📝 Khóa học còn tiếp phần Procedural macros (derive / attribute-like / function-like) — sẽ bổ sung khi giảng viên đăng video mới.

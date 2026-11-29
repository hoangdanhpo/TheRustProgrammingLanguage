# Section 2: Prints

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 5 | Print related macros in Rust | [Bài 5](#bài-5-print-related-macros-in-rust) | [s02_05_print_macros](../projects/s02_05_print_macros/src/main.rs) |
| 6 | format!() and named place holders | [Bài 6](#bài-6-format-and-named-placeholders) | [s02_06_format_named_placeholders](../projects/s02_06_format_named_placeholders/src/main.rs) |
| 7 | Exercise-diy-1 | [Bài 7](#bài-7-exercise-diy-1-máy-tính-emi-trả-góp-hàng-tháng) | [s02_07_diy1_emi](../exercises/s02_07_diy1_emi/src/main.rs) |
| 8 | Useful cargo tools | [Bài 8](#bài-8-useful-cargo-tools) | [s02_08_cargo_tools](../projects/s02_08_cargo_tools/src/main.rs) |
| 9 | Printing in hex and binary formats | [Bài 9](#bài-9-printing-in-hex-and-binary-formats) | [s02_09_hex_binary](../projects/s02_09_hex_binary/src/main.rs) |
| 10 | Exercise-diy-2 | [Bài 10](#bài-10-exercise-diy-2-in-số-thực-dạng-ký-hiệu-khoa-học) | [s02_10_diy2_scientific](../exercises/s02_10_diy2_scientific/src/main.rs) |
| 11 | Exercise-diy-3 | [Bài 11](#bài-11-exercise-diy-3-in-số-dạng-khoa-học-thành-số-thực-bình-thường) | [s02_11_diy3_float](../exercises/s02_11_diy3_float/src/main.rs) |
| 12 | r and r# tagging of strings | [Bài 12](#bài-12-r-and-r-tagging-of-strings) | [s02_12_raw_strings](../projects/s02_12_raw_strings/src/main.rs) |

---

## Bài 5: Print related macros in Rust

### 1. Các macro in ấn

| Macro | Ghi ra đâu | Xuống dòng? | Tương đương trong C |
|---|---|---|---|
| `print!` | **stdout** | ❌ | `printf("...")` |
| `println!` | **stdout** | ✅ | `printf("...\n")` |
| `eprint!` | **stderr** | ❌ | `fprintf(stderr, "...")` |
| `eprintln!` | **stderr** | ✅ | `fprintf(stderr, "...\n")` |
| `format!` | **không in**, trả về một `String` mới | | `sprintf` |
| `write!` / `writeln!` | ghi vào một **buffer** có sẵn | ❌ / ✅ | `snprintf(buf, ...)` |

- Dấu **`!`** cho biết đây là **macro**, không phải hàm. Các macro này có sẵn trong **standard library**.
- Tất cả đều dùng **placeholder `{}`** để chèn giá trị (giống `%d`, `%s`, nhưng **tự nhận kiểu**, không cần ghi kiểu).
- **Quy ước:** `println!` dùng cho **output chính** của chương trình; `eprintln!` chỉ dùng cho **thông báo lỗi / tiến trình**.

### 2. stdout và stderr

Terminal cung cấp **2 luồng (stream) riêng biệt** để chương trình ghi ra:

```
                    ┌──────────► stdout (luồng 1) ──┐
  Chương trình  ────┤                               ├──► Terminal (mặc định cả 2 cùng hiện ở đây)
                    └──────────► stderr (luồng 2) ──┘
```

| | stdout (`io::stdout`) | stderr (`io::stderr`) |
|---|---|---|
| Dùng bởi | `print!`, `println!` | `eprint!`, `eprintln!` |
| Mục đích | Kết quả chính | Lỗi, cảnh báo, tiến trình |
| **Buffer?** | **CÓ** (line-buffered: gặp `\n` mới đẩy ra) | **KHÔNG** (in ra ngay lập tức) |

### 3. ⚠️ Vì sao thứ tự in bị đảo?

Code trong slide:
```rust
fn main() {
    print!("Hello, ");
    eprintln!("An error occurred: invalid input");
    let name = "John";
    let age = 30;
    let message = format!("My name is {} and I am {} years old", name, age);
    println!("{}", message);
    println!("Hello, World!");
}
```
Output **thực tế** (dòng lỗi lại hiện **trước** "Hello, "):
```
An error occurred: invalid input
Hello, My name is John and I am 30 years old
Hello, World!
```
Diễn biến từng bước:
```
Lệnh                        Buffer stdout           Màn hình
──────────────────────────  ──────────────────────  ──────────────────────────────────
print!("Hello, ")           "Hello, "               (chưa có gì: chưa gặp \n)
eprintln!("An error...")    "Hello, "               An error occurred: invalid input   ← stderr in NGAY
println!("{}", message)     → gặp \n → ĐẨY RA       Hello, My name is John and I am 30 years old
println!("Hello, World!")   → gặp \n → ĐẨY RA       Hello, World!
```

✅ **Cách sửa:** chủ động **flush** (đẩy buffer ra ngay) sau `print!`:
```rust
use std::io::Write;                    // cần để có hàm .flush()

print!("Hello, ");
std::io::stdout().flush().unwrap();    // đẩy "Hello, " ra màn hình ngay
eprintln!("An error occurred: invalid input");
```

> 💡 **Với dân embedded:** giống `printf` qua UART có buffer: in thiếu `\n` thì chữ chưa ra ngay, phải `fflush(stdout)`. Còn stderr giống việc ghi thẳng vào thanh ghi UART, không qua buffer.
>
> 💡 Cũng vì lý do này, khi in câu hỏi bằng `print!("Nhập tên: ")` rồi đợi người dùng gõ, **phải flush**, nếu không câu hỏi sẽ không hiện ra.

### 4. Chuyển hướng (redirect) output ra file

| Lệnh | Kết quả |
|---|---|
| `cargo run -q > out.txt` | **stdout** vào `out.txt`, màn hình chỉ còn stderr |
| `cargo run -q 2> err.txt` | **stderr** vào `err.txt`, màn hình chỉ còn stdout |
| `cargo run -q > out.txt 2> err.txt` | Tách riêng cả hai |

- `>` là viết tắt của `1>` (luồng 1 = stdout), còn `2>` là luồng 2 (stderr). Cú pháp này giống nhau trên PowerShell, cmd và bash.
- ⚠️ Nên thêm **`-q`** (quiet). Các dòng `Compiling...` / `Finished...` của **cargo** cũng ghi ra **stderr**, nên không có `-q` thì chúng sẽ lẫn vào `err.txt`.
- Đây chính là lý do nên tách lỗi ra `eprintln!`: chạy `chuong_trinh > ket_qua.txt` thì file chỉ chứa kết quả sạch, còn lỗi vẫn hiện trên màn hình.

### 5. `format!` trả về `String`

```rust
let message = format!("My name is {} and I am {} years old", name, age);
// message là một String: "My name is John and I am 30 years old"
```
- Placeholder `{}` được thay **theo thứ tự**: `{}` thứ nhất ← `name`, `{}` thứ hai ← `age`.
- Placeholder không phải tính năng riêng của `format!`: `print!`, `println!`, `eprintln!`, `write!` đều dùng được.

⛔ **Không in thẳng một biến được** (khác Python `print(message)`):
```rust
println!(message);        // ❌ error: format argument must be a string literal
println!("{}", message);  // ✅ tham số đầu tiên PHẢI là chuỗi định dạng viết trực tiếp
println!("{message}");    // ✅ cách viết gọn: ghi tên biến ngay trong {} (Rust 2021+, học kỹ ở bài 6)
```
> Lý do: macro xử lý chuỗi định dạng **lúc compile** (kiểm tra số lượng `{}` khớp với số tham số), nên chuỗi đó phải viết trực tiếp, không được là biến. Đây cũng là ưu điểm so với `printf` của C: thiếu hoặc thừa tham số thì báo **lỗi compile**, không gây crash lúc chạy.

### 6. Chạy thử

Code: [projects/s02_05_print_macros/src/main.rs](../projects/s02_05_print_macros/src/main.rs) (giống slide, có thêm tùy chọn flush)

```sh
cargo run -q -p s02_05_print_macros               # thứ tự bị đảo như trong bài
cargo run -q -p s02_05_print_macros -- flush      # đúng thứ tự nhờ flush()
cargo run -q -p s02_05_print_macros > out.txt     # stdout vào file, màn hình chỉ còn dòng lỗi
cargo run -q -p s02_05_print_macros 2> err.txt    # stderr vào file
```

📚 Tài liệu: [macro eprintln!](https://doc.rust-lang.org/std/macro.eprintln.html) · [fn std::io::stderr](https://doc.rust-lang.org/std/io/fn.stderr.html)

---

## Bài 6: format!() and named placeholders

### 1. Cú pháp `format!`
```rust
let output = format!("{}", value);
```
- `value`: giá trị muốn chèn vào chuỗi · `{}`: **placeholder** (chỗ giữ chỗ) cho `value`.
- `format!` **không in gì cả**: nó tạo ra một `String` mới và **trả về** chuỗi đó.
- Có thể dùng nhiều `{}` để chèn nhiều giá trị.
- `let` là từ khóa tạo biến (học kỹ ở section *Variables and data types*).

### 2. Bốn kiểu placeholder

| Kiểu | Cú pháp | Khi nào dùng |
|---|---|---|
| **Positional** (theo thứ tự) | `format!("{} is {}", name, age)` | Ngắn, ít tham số |
| **Positional có số** | `format!("{0} is {1}. Yes, {0}!", name, age)` | Dùng lại 1 tham số nhiều lần |
| **Inline** (tên biến trong `{}`) | `format!("{name} is {age}")` | ✅ **Dễ đọc nhất**, hay dùng nhất. Chỉ ghi được **tên biến**, không ghi được biểu thức như `{age + 1}` |
| **Named** (đặt tên placeholder) | `format!("{user_name} is {user_age}", user_age = age, user_name = name)` | Muốn đặt tên khác tên biến, hoặc giá trị là **biểu thức**: `{next} ..., next = age + 1` |

- Với kiểu **named**, **thứ tự các tham số không quan trọng**, vì mỗi tham số được ghép theo tên.
- Số lượng `{}` và số tham số **phải khớp**, nếu không sẽ **lỗi compile**:
  ```
  format!("My name is {} and I am {} years old");
  error: 2 positional arguments in format string, but no arguments were given

  format!("{} {}", 1);
  error: 2 positional arguments in format string, but there is 1 argument
  ```

### 3. 🆚 So sánh với C/C++

| | C (`printf`/`sprintf`) | C++20 (`std::format`) | Rust (`format!`) |
|---|---|---|---|
| Placeholder | `%s`, `%d`, `%f`... **phải ghi kiểu** | `{}` | `{}` |
| Kiểu dữ liệu | Tự khai báo. Ghi `%d` mà truyền `char*` → **UB** | Tự nhận | Tự nhận |
| Thiếu/thừa tham số | Vẫn compile (gcc chỉ **warning** với `-Wformat`) → đọc rác trên stack, có thể crash | **Lỗi compile** | **Lỗi compile** |
| Đánh số `{0}` `{1}` | ❌ (POSIX có `%1$s`, không chuẩn C) | ✅ | ✅ |
| Tên biến trong `{}` | ❌ | ❌ | ✅ `{name}` |
| Placeholder có tên | ❌ | ❌ | ✅ `{user_name}` |
| Tạo chuỗi | `sprintf(buf, ...)`: buffer cố định, **có thể tràn**. `snprintf` an toàn hơn | `std::string` tự cấp phát | `String` tự cấp phát, **không thể tràn** |

So sánh cùng một việc:
```c
// C
char buf[64];
snprintf(buf, sizeof(buf), "My name is %s and I am %d years old", name, age);
printf("%s\n", buf);

printf("My name is %s and I am %d years old\n", name);   // 💥 thiếu age: vẫn compile, in ra rác (UB)
```
```cpp
// C++20
std::string msg = std::format("My name is {} and I am {} years old", name, age);
std::cout << msg << '\n';
```
```rust
// Rust
let msg = format!("My name is {name} and I am {age} years old");
println!("{msg}");
```

> 💡 **Ý tưởng chung:** Rust lấy cú pháp `{}` giống C++20/Python, nhưng **kiểm tra chuỗi định dạng lúc compile**. Lỗi kinh điển của `printf` (sai kiểu, thiếu tham số) **không thể xảy ra**. Đây là cùng một tinh thần với memory safety ở Section 1.
>
> 🐍 Kiểu inline `{name}` rất giống **f-string** của Python: `f"My name is {name}"`.

### 4. Tip: câu lệnh quá dài → xuống dòng
Viết xuống dòng **sau dấu `(`** và **sau mỗi dấu `,`**:
```rust
let msg_new = format!(
    "My name is {} and I am {} years old",
    name,
    age,
);
```
> Không cần căn chỉnh bằng tay: bấm **lưu file** là `rustfmt` tự format (repo này đã bật *format on save*).

### 5. Tip: chuỗi quá dài → ngắt dòng bằng `\`

```rust
// ❌ Ngắt dòng bình thường: dấu xuống dòng VÀ các dấu cách thụt lề đều thành một phần của chuỗi
let s = format!("My name is {name} and I am {age} years old,
        I live in Vietnam");
// → "My name is John and I am 30 years old,\n        I live in Vietnam"

// ✅ Thêm \ ở cuối dòng: bỏ qua dấu xuống dòng VÀ toàn bộ dấu cách ở đầu dòng tiếp theo
let s = format!("My name is {name} and I am {age} years old, \
                 I live in Vietnam");
// → "My name is John and I am 30 years old, I live in Vietnam"
```
⚠️ Vì dấu cách đầu dòng sau bị bỏ, nếu cần **khoảng trắng giữa 2 từ** thì phải đặt nó **trước dấu `\`** (`"... old, \"`).

| | C/C++ | Rust |
|---|---|---|
| Ngắt chuỗi dài | Viết **2 chuỗi liền nhau**, compiler tự nối: `"abc "` `"def"` | Dùng `\` ở cuối dòng |
| `\` cuối dòng | **Giữ lại** dấu cách ở đầu dòng sau | **Bỏ** dấu cách ở đầu dòng sau ✅ |

### 6. Mọi thứ ở trên đều dùng được với các macro in khác
Placeholder không phải tính năng riêng của `format!`. Mọi cú pháp ở trên đều dùng được với `print!`, `println!`, `eprintln!`, `write!`:
```rust
println!("My name is {user_name}", user_name = name);
```

### 7. Code đầy đủ
📄 [projects/s02_06_format_named_placeholders/src/main.rs](../projects/s02_06_format_named_placeholders/src/main.rs) · chạy: `cargo run -q -p s02_06_format_named_placeholders`

```rust
//! Section 2 - Bài 6: format!() and named placeholders
//! Chạy: cargo run -q -p s02_06_format_named_placeholders

fn main() {
    let name = "John";
    let age = 30;

    // ── 1. In giá trị một biến ─────────────────────────────────────────
    // println!(name);                 // ⛔ error: format argument must be a string literal
    println!("{}", name); // ✅ phải có placeholder {} trong chuỗi định dạng

    // ── 2. format! KHÔNG in, chỉ tạo và trả về một String ──────────────
    #[allow(clippy::useless_format)] // giữ đúng ví dụ bài giảng; thực tế nên dùng name.to_string()
    let message = format!("{}", name);
    println!("[1] {}", message);

    // ── 3. Positional placeholder: thay theo THỨ TỰ ────────────────────
    // let msg = format!("My name is {} and I am {} years old");
    //     ⛔ error: 2 positional arguments in format string, but no arguments were given
    let message = format!("My name is {} and I am {} years old", name, age);
    println!("[2] {}", message);

    // Có thể ghi rõ số thứ tự {0}, {1} → dùng lại 1 tham số nhiều lần
    println!("[3] {0} is {1}. Yes, {0} is {1}!", name, age);

    // ── 4. Inline: ghi thẳng TÊN BIẾN vào {} (Rust 2021+) ──────────────
    let message = format!("My name is {name} and I am {age} years old");
    println!("[4] {message}");

    // ── 5. Named placeholder: đặt TÊN cho placeholder ──────────────────
    let message = format!(
        "My name is {user_name} and I am {user_age} years old",
        user_age = age, // đổi thứ tự tham số thoải mái
        user_name = name,
    );
    println!("[5] {message}");

    // ── 6. Tip: câu lệnh dài → xuống dòng sau dấu ( và sau mỗi dấu , ──
    let msg_new = format!(
        "My name is {} and I am {} years old",
        name, // cargo fmt / rustfmt tự sắp xếp kiểu này khi lưu file
        age,
    );
    println!("[6] {msg_new}");

    // ── 7. Chuỗi quá dài → ngắt dòng trong chuỗi ───────────────────────
    // ❌ Ngắt dòng bình thường: dấu xuống dòng VÀ các dấu cách thụt lề đều nằm trong chuỗi
    let distorted = format!(
        "My name is {name} and I am {age} years old,
        I live in Vietnam"
    );
    println!("[7a] {distorted}");

    // ✅ Thêm \ ở cuối dòng: bỏ qua dấu xuống dòng VÀ các dấu cách ở đầu dòng tiếp theo
    let correct = format!(
        "My name is {name} and I am {age} years old, \
         I live in Vietnam"
    );
    println!("[7b] {correct}");
}
```

**Output:**
```
John
[1] John
[2] My name is John and I am 30 years old
[3] John is 30. Yes, John is 30!
[4] My name is John and I am 30 years old
[5] My name is John and I am 30 years old
[6] My name is John and I am 30 years old
[7a] My name is John and I am 30 years old,
        I live in Vietnam
[7b] My name is John and I am 30 years old, I live in Vietnam
```

---

## Bài 7: Exercise-diy-1: Máy tính EMI (trả góp hàng tháng)

> 📝 Code: [exercises/s02_07_diy1_emi/src/main.rs](../exercises/s02_07_diy1_emi/src/main.rs) · chạy: `cargo run -q -p s02_07_diy1_emi`
> Khung đề của khóa: `niekiran-Rust/examples/emi_calulator_005` · lời giải: `niekiran-Rust/solutions/exercise-diy-1`

### 1. Đề bài
Khung code có sẵn **4 chỗ `println!(TODOs)`**. Hãy sửa chúng để chương trình:
1. Hỏi **số tiền vay** (principal)
2. Hỏi **lãi suất năm** (%)
3. Hỏi **số tháng** trả góp
4. In ra **số tiền phải trả mỗi tháng** (EMI), kèm ký hiệu tiền tệ, 2 chữ số thập phân

Phần đọc input và hàm tính toán **đã có sẵn**, bạn chỉ cần viết các dòng `println!`.

### 2. EMI là gì?
**EMI** (Equated Monthly Installment) = số tiền **trả đều mỗi tháng** khi vay trả góp (gồm cả gốc lẫn lãi).

```
        P × R × (1+R)^N
EMI = ───────────────────
          (1+R)^N − 1

P = số tiền vay
R = lãi suất THÁNG dạng thập phân = lãi năm / 12 / 100   (10%/năm → 0.00833)
N = số tháng
```

Ví dụ: vay **500 triệu**, lãi **10%/năm**, trả trong **12 tháng** → mỗi tháng trả **≈ 43.96 triệu**.

### 3. Lời giải: 4 dòng `println!`
```rust
println!("Enter the loan amount (principal):");                                   // TODO 1
println!("Enter the annual interest rate (as a percentage, e.g., 7 for 7%):");    // TODO 2
println!("Enter the number of months for repayment:");                            // TODO 3
println!("The monthly EMI is: {currency_symbol}{emi:.2}");                        // TODO 4
```
- TODO 1–3: chỉ là in câu hỏi.
- TODO 4: dùng **inline placeholder** (Bài 6) + **`.2`** để lấy 2 chữ số thập phân (Bài 9).
- `currency_symbol` là `char` nên chứa được ký hiệu Unicode như `₹`, `¥`, `₫` (Bài 15). Tôi đổi sang `₫` cho quen.

### 4. Hiểu phần code có sẵn (đọc cho biết, sẽ học kỹ sau)

```rust
let mut input = String::new();                 // buffer chuỗi rỗng, `mut` vì sẽ ghi vào
io::stdin().read_line(&mut input)              // đọc 1 dòng từ bàn phím, NỐI vào input
    .expect("Failed to read line");            // nếu lỗi → dừng chương trình, in thông báo
let principal: f64 = input.trim()              // bỏ '\n' / '\r\n' và khoảng trắng 2 đầu
    .parse()                                   // chuỗi → số; kiểu đích lấy từ `: f64`
    .expect("Input number only!");             // gõ chữ "abc" → dừng, in thông báo
input.clear();                                 // xóa buffer trước khi đọc lần tiếp
```

| Bước | Rust | C tương đương |
|---|---|---|
| Đọc 1 dòng | `stdin().read_line(&mut input)` | `fgets(buf, sizeof buf, stdin)` |
| Bỏ ký tự xuống dòng | `.trim()` | `buf[strcspn(buf, "\r\n")] = 0;` |
| Chuỗi → số | `.parse::<f64>()` | `strtod(buf, &end)` |
| Xử lý lỗi | `.expect("...")`: **bắt buộc** phải xử lý | `scanf` trả về số item đọc được, **dễ quên kiểm tra** |
| Lũy thừa | `x.powf(n)` | `pow(x, n)` (`<math.h>`) |

> ⚠️ **Vì sao phải `input.clear()`?** `read_line` **nối thêm** vào cuối chuỗi, không ghi đè. Quên `clear()` thì lần đọc thứ 2 input sẽ thành `"500000000\n10\n"` → `parse()` lỗi.
>
> ⚠️ **Vì sao phải `trim()`?** Chuỗi đọc được có kèm `"\r\n"` (Windows) hoặc `"\n"` (Linux). `"10\r\n".parse::<f64>()` sẽ lỗi.

### 5. Code đầy đủ và output
```rust
//! Section 2 - Bài 7: Exercise-diy-1 — Máy tính EMI (trả góp hàng tháng)
//!
//! Đề: Sửa 4 chỗ `println!(TODOs)` trong khung code của khóa
//!     (niekiran-Rust/examples/emi_calulator_005) để chương trình:
//!     hỏi số tiền vay, lãi suất năm (%), số tháng → in ra số tiền trả mỗi tháng.
//!
//! Chạy: cargo run -q -p s02_07_diy1_emi
//! Chạy không cần gõ tay (PowerShell / bash):
//!     "500000000`n10`n12" | cargo run -q -p s02_07_diy1_emi        (PowerShell)
//!     printf '500000000\n10\n12\n' | cargo run -q -p s02_07_diy1_emi (bash)

use std::io;

fn main() {
    let mut input = String::new();
    let currency_symbol = '₫'; // char 4 byte nên chứa được ký hiệu Unicode: $, £, ¥, ₹, ₫

    // TODO 1 ✅
    println!("Enter the loan amount (principal):");
    io::stdin()
        .read_line(&mut input) // đọc 1 dòng (kèm cả '\n') NỐI vào cuối `input`
        .expect("Failed to read line");
    let principal: f64 = input.trim().parse().expect("Input number only!");
    input.clear(); // xóa buffer, nếu không lần đọc sau sẽ bị nối thêm vào

    // TODO 2 ✅
    println!("Enter the annual interest rate (as a percentage, e.g., 7 for 7%):");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let annual_rate: f64 = input.trim().parse().expect("Input number only!");
    input.clear();

    // TODO 3 ✅
    println!("Enter the number of months for repayment:");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let months: u32 = input.trim().parse().expect("Input number only!");
    input.clear();

    let emi = calculate_emi(principal, annual_rate, months);
    // TODO 4 ✅
    println!("The monthly EMI is: {currency_symbol}{emi:.2}");
}

/// EMI = [P x R x (1+R)^N] / [(1+R)^N - 1]
/// P: số tiền vay, R: lãi suất THÁNG (dạng thập phân), N: số tháng
fn calculate_emi(principal: f64, annual_rate: f64, months: u32) -> f64 {
    let monthly_rate = annual_rate / 12.0 / 100.0; // 10%/năm → 0.10/12 mỗi tháng
    let numerator = principal * monthly_rate * (1.0 + monthly_rate).powf(months as f64);
    let denominator = (1.0 + monthly_rate).powf(months as f64) - 1.0;
    numerator / denominator
}
```

**Output** (nhập `500000000`, `10`, `12`):
```
Enter the loan amount (principal):
Enter the annual interest rate (as a percentage, e.g., 7 for 7%):
Enter the number of months for repayment:
The monthly EMI is: ₫43957943.62
```

> 💡 Mẹo chạy thử nhanh không cần gõ tay, dùng pipe đưa sẵn input vào stdin:
> ```powershell
> "500000000`n10`n12" | cargo run -q -p s02_07_diy1_emi      # PowerShell
> ```
> ```bash
> printf '500000000\n10\n12\n' | cargo run -q -p s02_07_diy1_emi  # Git Bash
> ```

---

## Bài 8: Useful cargo tools

Rust cung cấp sẵn 3 công cụ **chính thức** giúp viết code **sạch, hiệu quả và đúng phong cách Rust (idiomatic)**:

| Công cụ | Lệnh | Làm gì | Tương đương C/C++ |
|---|---|---|---|
| **rustfmt** | `cargo fmt` | **Format** code theo chuẩn chung của cộng đồng (dấu cách, xuống dòng, thụt lề) | `clang-format` |
| **Clippy** | `cargo clippy` | **Lint**: phân tích tĩnh, tìm code dở/sai/không idiomatic **mà không cần chạy** | `clang-tidy`, `cppcheck`, PC-lint, MISRA checker |
| **cargo fix** | `cargo fix` | **Tự sửa** code theo cảnh báo của compiler | `clang-tidy --fix` |

> Cài đặt: `rustup component add rustfmt clippy`. Máy này đã có sẵn (khai báo trong `rust-toolchain.toml`).

### 1. rustfmt: tự format code

```rust
let arr = [1,2,3];                     // trước
let arr = [1, 2, 3];                   // sau cargo fmt: thêm dấu cách sau dấu phẩy

let x=5;                               // trước
let x = 5;                             // sau: dấu cách quanh toán tử
```
- Câu lệnh quá dài sẽ được tự xuống dòng (như tip ở Bài 6).
- Nên chạy **trước khi commit**, vì cả team sẽ có cùng một kiểu code, không phải tranh cãi khi review.
- `cargo fmt --check`: chỉ **kiểm tra**, không sửa file (hay dùng trong CI).
- ✅ Repo này đã bật **format on save** trong VS Code, nên bấm `Ctrl+S` là code tự được format.

### 2. Clippy: linter "khó tính"

`cargo build` (compiler `rustc`) chỉ có **các lint cơ bản**: biến không dùng (`unused_variables`), code không bao giờ chạy (`dead_code`)... Giống `gcc -Wall`.
**Clippy** có **hàng trăm lint** nâng cao hơn. Code **hợp lệ** (build OK, chạy OK) nhưng **dở** vẫn bị bắt.

| Code | `cargo build` | `cargo clippy` |
|---|---|---|
| `x = x * 1;` | ✅ OK | ⚠️ `identity_op`: *this operation has no effect* |
| `for i in 0..3 { arr[i] }` | ✅ OK | ⚠️ `needless_range_loop`: *the loop variable `i` is only used to index `arr`* → dùng iterator |
| `let pi = 3.14;` | ✅ OK | ⛔ `approx_constant`: *approximate value of `f64::consts::PI` found* → **lỗi** |

**Vì sao vòng lặp theo index bị chê?** Phải tự nghĩ giới hạn `0..3` hay `0..2`. Ghi sai thành `0..4` thì **panic** vì truy cập ngoài mảng (buffer overflow ở Section 1). Cách idiomatic là duyệt thẳng từng phần tử:
```rust
for i in 0..3 { println!("{}", arr[i]); }   // ⚠️ kiểu C
for item in arr { println!("{item}"); }     // ✅ kiểu Rust: không thể vượt ra ngoài mảng
```

**Mức độ (level) của lint:**

| Level | Ý nghĩa | Tương đương gcc |
|---|---|---|
| `allow` | Tắt, không báo | `-Wno-xxx` |
| `warn` | Cảnh báo (**mặc định** của đa số lint) | `-Wxxx` |
| `deny` | Báo **lỗi**, dừng build | `-Werror=xxx` |
| `forbid` | Như `deny`, nhưng **không ai được tắt** bằng `allow` | |

`approx_constant` mặc định là **deny**, nên Clippy báo **error** chứ không phải warning.

**Hai cách xử lý khi Clippy chê:**
```rust
// Cách 1 (nên dùng): sửa theo gợi ý
let pi = std::f64::consts::PI;

// Cách 2: cố ý tắt lint cho đúng chỗ đó, nếu bạn có lý do chính đáng
#[allow(clippy::approx_constant)]
let pi = 3.14;
```
> 💡 Clippy không bắt buộc dùng, nhưng **rất nên dùng**: nó "ép" bạn chuyển từ thói quen viết kiểu C sang viết kiểu Rust.

**Clippy ngay trong VS Code:** thêm vào `settings.json`:
```json
"rust-analyzer.check.command": "clippy"
```
Mỗi lần lưu file, rust-analyzer chạy Clippy và **gạch chân** chỗ có vấn đề. Rê chuột vào để xem thông báo.
✅ Máy này đã cấu hình ở **cả hai nơi**:
- `.vscode/settings.json` của repo (đi theo repo khi clone sang máy khác)
- *User settings* (`Ctrl+Shift+P` → *Preferences: Open User Settings (JSON)*), áp dụng cho **mọi project Rust**, kể cả repo `niekiran-Rust`. Phần format/thụt lề được đặt trong khối `"[rust]": {...}` nên **chỉ áp dụng cho file `.rs`**, không ảnh hưởng code C/C++.

### 3. cargo fix: tự sửa theo cảnh báo của compiler

```sh
cargo fix --allow-dirty     # --allow-dirty: cho phép sửa cả khi còn thay đổi chưa commit trong git
cargo fix --help            # xem tất cả tùy chọn
```
- Dùng nhiều nhất khi **nâng cấp edition** của Rust (2015 → 2018 → 2021 → 2024): tự đổi cú pháp cũ sang cú pháp mới.
- **Rất thận trọng**: chỗ nào không chắc chắn thì **không động vào**.

Kết quả thử trên máy:
```rust
// Trước                                // Sau cargo fix
fn circle_area(radius: f64) -> f64 {    fn circle_area(_radius: f64) -> f64 {
    let area = 0.0;                         let _area = 0.0;
    0.0                                     0.0
}                                       }
```
- ✅ Biến không dùng được thêm **`_` ở đầu tên**.
- ❌ Hàm `circle_area` không ai gọi (*dead code*) thì **vẫn giữ nguyên**. Xóa hay không là quyết định của bạn.

**Dấu `_` ở đầu tên biến** = báo cho compiler *"tôi biết biến này không dùng, đó là cố ý"*, nên compiler không cảnh báo nữa. Giống `(void)x;` hoặc `__attribute__((unused))` trong C.

> 💡 Còn có `cargo clippy --fix`: tự sửa theo gợi ý của **Clippy** (cargo fix chỉ sửa theo cảnh báo của **rustc**).

### 4. Thói quen nên có trước khi commit
```sh
cargo fmt          # format
cargo clippy       # lint, sửa hết cảnh báo
cargo run          # chạy thử
```

### 5. Code đầy đủ
📄 [projects/s02_08_cargo_tools/src/main.rs](../projects/s02_08_cargo_tools/src/main.rs) · chạy: `cargo run -q -p s02_08_cargo_tools`

```rust
//! Section 2 - Bài 8: Useful cargo tools (rustfmt, clippy, cargo fix)
//!
//! Chạy        : cargo run -q -p s02_08_cargo_tools
//! Lint        : cargo clippy -p s02_08_cargo_tools
//! Thử nghiệm  : bỏ comment các dòng ⚠️/⛔ rồi chạy `cargo build` và `cargo clippy` để so sánh
//!
//! `cargo build` coi đoạn code ⚠️/⛔ là HỢP LỆ (không báo gì).
//! Chỉ `cargo clippy` mới phát hiện ra.

fn main() {
    // ── 1. Phép toán vô nghĩa ────────────────────────────────────────
    // let mut x = 100;
    // x = x * 1;
    //     ⚠️ clippy::identity_op       — this operation has no effect
    //     ⚠️ clippy::assign_op_pattern — manual implementation of an assign operation (nên viết x *= 1)
    let x = 100;
    println!("[1] x = {x}");

    // ── 2. Vòng lặp theo index (kiểu C) ──────────────────────────────
    let arr = [1, 2, 3];
    // for i in 0..3 {               // phải tự nghĩ: 0..3 hay 0..2? Ghi sai 0..4 → panic
    //     println!("{}", arr[i]);
    // }
    //     ⚠️ clippy::needless_range_loop — the loop variable `i` is only used to index `arr`
    for item in arr {
        // ✅ Idiomatic: duyệt thẳng từng phần tử, không thể vượt ra ngoài mảng
        println!("[2] item = {item}");
    }

    // ── 3. Hằng số tự gõ tay ─────────────────────────────────────────
    // let pi = 3.14;
    //     ⛔ clippy::approx_constant (mức DENY → là LỖI, không chỉ cảnh báo)
    //        approximate value of `f{32, 64}::consts::PI` found
    let pi = std::f64::consts::PI; // ✅ dùng hằng số có sẵn trong standard library
    let area = pi * 4.0 * 4.0;
    println!("[3] area = {area}");

    // ── 4. Cố ý tắt một lint bằng #[allow(...)] ──────────────────────
    #[allow(clippy::approx_constant)] // "Tôi biết, tôi cố ý dùng 3.14"
    let pi_approx = 3.14;
    println!("[4] pi_approx = {pi_approx}");

    // ── 5. Biến cố ý không dùng: thêm dấu _ ở đầu tên ────────────────
    // let unused = 5;   ⚠️ rustc: unused variable: `unused`  → `cargo fix` sẽ tự đổi thành `_unused`
    let _unused = 5; // ✅ dấu _ báo cho compiler: "tôi biết biến này không dùng"
}
```

**Output:**
```
[1] x = 100
[2] item = 1
[2] item = 2
[2] item = 3
[3] area = 50.26548245743669
[4] pi_approx = 3.14
```

**Tự thử:** bỏ comment từng đoạn ⚠️/⛔, rồi chạy lần lượt `cargo build -p s02_08_cargo_tools` và `cargo clippy -p s02_08_cargo_tools` để thấy sự khác nhau.

📚 [rustfmt](https://github.com/rust-lang/rustfmt) · [Clippy](https://github.com/rust-lang/rust-clippy) · [Danh sách lint của Clippy](https://rust-lang.github.io/rust-clippy/)

---

## Bài 9: Printing in hex and binary formats

> Code gốc của khóa: `niekiran-Rust/examples/print_float_hex_binary_006`

### 1. Format specifier là gì?
Phần **sau dấu `:`** bên trong `{}` cho biết **in giá trị theo kiểu nào**:
```
{ tên_hoặc_số : định_dạng }
   ↑              ↑
   có thể bỏ      .2   #X   #b   08b ...
```
Ví dụ: `{:.2}`, `{:#X}`, `{num:#b}`, `{0:#o}`. Phần trước `:` là tên hoặc số thứ tự của placeholder (đã học ở Bài 6).

### 2. Số thực: số chữ số thập phân
```rust
let real_value = 3.14159;                    // không ghi kiểu → mặc định f64 (double)
println!("{:.2}", real_value);               // 3.14
println!("{:.6}", real_value);               // 3.141590
println!("{}", real_value as i32);           // 3   ← `as i32`: ép sang số nguyên, CẮT phần thập phân
```
- `:.2` = **2 chữ số sau dấu phẩy** (có làm tròn). Giống `%.2f` trong C.
- Số thực không ghi kiểu thì mặc định là **`f64`** (double). Muốn `f32` (float) thì ghi `3.14_f32` (học ở Section 3).

### 3. Hệ 16 (hex)

| Specifier | Output của `6789` | Ý nghĩa |
|---|---|---|
| `{:#X}` | `0x1A85` | có tiền tố `0x`, chữ **HOA** |
| `{:#x}` | `0x1a85` | có tiền tố `0x`, chữ thường |
| `{:X}` | `1A85` | không tiền tố, chữ HOA |
| `{:x}` | `1a85` | không tiền tố, chữ thường |

→ Dấu **`#`** = thêm tiền tố (`0x`, `0b`, `0o`).

### 4. Hệ 2 (binary) và hệ 8 (octal)

| Specifier | Output của `6789` |
|---|---|
| `{:#b}` | `0b1101010000101` |
| `{:b}` | `1101010000101` |
| `{:#o}` | `0o15205` |
| `{:o}` | `15205` |

Ví dụ trong slide dùng **named placeholder** và gán **giá trị trực tiếp** (không cần tạo biến):
```rust
println!("decimal number {num} in binary is {num:#b}", num = 6789);
```

### 5. 🔧 Thêm cho embedded: độ rộng cố định + đệm số 0
In giá trị thanh ghi **luôn đủ số chữ số**, dễ so với datasheet:
```rust
let reg: u32 = 0x1A85;
println!("{:#010X}", reg);    // 0x00001A85   ← tổng 10 ký tự, TÍNH CẢ "0x"
println!("{:#034b}", reg);    // 0b00000000000000000001101010000101   (0b + 32 bit)
let status: u8 = 0b0000_0101; // dấu _ chỉ để dễ đọc, compiler bỏ qua
println!("{:08b}", status);   // 00000101     ← đủ 8 bit
```
⚠️ **Bẫy:** khi có `#`, độ rộng **tính cả tiền tố**. In 32-bit hex phải ghi `{:#010X}` (2 + 8), không phải `{:#08X}`.

Số âm được in theo **bù 2 (two's complement)**, đúng như giá trị lưu trong bộ nhớ:
```rust
let a: i8 = -1;
println!("{:#x} {:#b}", a, a);   // 0xff 0b11111111
let b: i32 = -1;
println!("{:#x}", b);            // 0xffffffff
```

Căn lề (dùng khi in bảng log):
```rust
println!("[{:>8}] [{:<8}] [{:^8}] [{:*^8}]", "hi", "hi", "hi", "hi");
// [      hi] [hi      ] [   hi   ] [***hi***]
//    phải       trái       giữa     giữa, đệm bằng *
```

### 6. 🆚 So sánh với C `printf`

| Muốn in | C | Rust |
|---|---|---|
| 2 số thập phân | `%.2f` | `{:.2}` |
| Hex chữ hoa có `0x` | `%#X` → `0X1A85` ⚠️ | `{:#X}` → `0x1A85` |
| Hex chữ thường | `%x` | `{:x}` |
| Hex 8 chữ số, đệm 0 | `0x%08X` | `{:#010X}` |
| **Binary** | ❌ không có (chỉ có từ **C23**: `%b`). Phải tự viết hàm | ✅ `{:b}` có sẵn |
| Octal | `%o` | `{:o}` |
| Số mũ | `%e` | `{:e}` → `1.2345e3` |
| Sai kiểu (`%d` cho float) | Compile được → **in ra rác** | Lỗi compile |

> 💡 Với dân embedded: chỉ riêng `{:08b}` / `{:#010X}` đã đỡ được rất nhiều code tự viết để debug thanh ghi.

### 7. In ký tự đặc biệt: escape bằng `\`
Trong chuỗi, `"` là **kết thúc chuỗi** và `\` là **bắt đầu escape**. Muốn in chính 2 ký tự này thì thêm `\` phía trước:

```rust
// println!("David says, "Programming is fun"");  // ⛔ lỗi: dấu " thứ 2 đã kết thúc chuỗi
println!("David says, \"Programming is fun\"");    // ✅ David says, "Programming is fun"

// println!("C:\My computer\My folder");          // ⛔ error: unknown character escape: `M`
println!("C:\\My computer\\My folder\\");         // ✅ C:\My computer\My folder\
```

| Escape | Ý nghĩa |
|---|---|
| `\"` | dấu nháy kép `"` |
| `\\` | một dấu `\` |
| `\n` | xuống dòng |
| `\t` | tab |
| `\0` | ký tự null |
| `{{` `}}` | dấu `{` `}` (**riêng trong macro format**, vì `{}` là placeholder) |

🆚 **Khác C:** trong C, escape không hợp lệ như `\M` chỉ là **warning** (gcc bỏ dấu `\` rồi in `M`). Rust báo **lỗi compile**, và gợi ý dùng **raw string** `r"C:\My computer"`: chuỗi không xử lý escape. Raw string sẽ học ở **Bài 12: r and r# tagging of strings**.

### 8. Code đầy đủ
📄 [projects/s02_09_hex_binary/src/main.rs](../projects/s02_09_hex_binary/src/main.rs) · chạy: `cargo run -q -p s02_09_hex_binary`

```rust
//! Section 2 - Bài 9: Printing in hex and binary formats
//! Chạy: cargo run -q -p s02_09_hex_binary
//! Code gốc của khóa: niekiran-Rust/examples/print_float_hex_binary_006

fn main() {
    // ── 1. Số thực: chọn số chữ số thập phân ─────────────────────────
    // Giữ đúng giá trị của slide; Clippy (Bài 8) sẽ chê 3.14159 ≈ PI nên phải allow
    #[allow(clippy::approx_constant)]
    let real_value = 3.14159; // không ghi kiểu → mặc định là f64 (double)
    println!("With 2 decimal places value would be {:.2}", real_value);
    println!("With 6 decimal places value would be {:.6}", real_value);
    println!(
        "int part of the real value {} is {}",
        real_value, real_value as i32
    );

    // ── 2. Hệ 16 (hex) ───────────────────────────────────────────────
    let decimal_num = 6789;
    let output1 = format!(
        "decimal number {} in hex is {:#X}",
        decimal_num, decimal_num
    );
    let output2 = format!(
        "decimal number {} in hex is {:#x}",
        decimal_num, decimal_num
    );
    let output3 = format!("decimal number {} in hex is {:x}", decimal_num, decimal_num);
    println!("{}\n{}\n{}", output1, output2, output3);

    // ── 3. Hệ 2 (binary) ─────────────────────────────────────────────
    println!("decimal number {num} in binary is {num:#b}", num = 6789);
    println!("decimal number {} in binary is {:b}", 6789, 6789);

    // ── 4. Thêm: hệ 8 (octal) ────────────────────────────────────────
    println!("decimal number {0} in octal is {0:#o}", 6789);

    // ── 5. Thêm cho embedded: độ rộng cố định + đệm số 0 ──────────────
    let reg: u32 = 0x1A85;
    println!("REG = {:#010X}", reg); // 0x + 8 chữ số hex = 10 ký tự
    println!("REG = {:#034b}", reg); // 0b + 32 bit
    let status: u8 = 0b0000_0101;
    println!("STATUS = {:08b}", status); // đủ 8 bit, đệm 0 bên trái

    // ── 6. In ký tự đặc biệt: escape bằng \ ──────────────────────────
    // println!("David says, "Programming is fun"");  // ⛔ lỗi: " kết thúc chuỗi quá sớm
    println!("David says, \"Programming is fun\""); // ✅ \" = dấu nháy kép
    // println!("C:\My computer\My folder");          // ⛔ lỗi: \M không phải escape hợp lệ
    println!("C:\\My computer\\My folder\\"); // ✅ \\ = một dấu \
    println!("Tab:\t|  Brace: {{ }}  Backslash-n: \\n"); // {{ }} = dấu { }, \\n = chữ \n (không xuống dòng)
}
```

**Output:**
```
With 2 decimal places value would be 3.14
With 6 decimal places value would be 3.141590
int part of the real value 3.14159 is 3
decimal number 6789 in hex is 0x1A85
decimal number 6789 in hex is 0x1a85
decimal number 6789 in hex is 1a85
decimal number 6789 in binary is 0b1101010000101
decimal number 6789 in binary is 1101010000101
decimal number 6789 in octal is 0o15205
REG = 0x00001A85
REG = 0b00000000000000000001101010000101
STATUS = 00000101
David says, "Programming is fun"
C:\My computer\My folder\
Tab:	|  Brace: { }  Backslash-n: \n
```

---

## Bài 10: Exercise-diy-2: In số thực dạng ký hiệu khoa học

> 📝 Bài tập của bạn: [exercises/s02_10_diy2_scientific/src/main.rs](../exercises/s02_10_diy2_scientific/src/main.rs) · chạy: `cargo run -q -p s02_10_diy2_scientific`
> Lời giải của khóa: `niekiran-Rust/solutions/exercise-diy-2.rs` (⚠️ đề và lời giải nằm chung một file)

### 1. Đề bài
In số thực `12345.6789` ở dạng **ký hiệu khoa học** (scientific notation), làm tròn **2 chữ số thập phân**.

**Output mong muốn:**
```
Scientific notation (2 decimal places): 1.23e4
```
**Gợi ý của đề:** kết hợp *độ chính xác* (`.2`) với *ký hiệu khoa học* (`e`) trong format specifier.

### 2. Kiến thức cần dùng

**Ký hiệu khoa học** là cách viết số dưới dạng `a × 10^n`:
```
12345.6789 = 1.23456789 × 10⁴   →   viết gọn: 1.23456789e4
                                     ("e4" nghĩa là "× 10 mũ 4")
```
Hay dùng cho số **rất lớn hoặc rất nhỏ**: `6.02e23`, `1.6e-19`, tần số `1.6e8` Hz...

Hai specifier đã học ở Bài 9:

| Specifier | Tác dụng | Ví dụ |
|---|---|---|
| `{:.2}` | Lấy 2 chữ số thập phân | `3.14159` → `3.14` |
| `{:e}` | In dạng khoa học | `1234.5` → `1.2345e3` |

Bài này yêu cầu **ghép hai specifier đó thành một**. Câu hỏi là: viết `.2` và `e` theo thứ tự nào bên trong `{: }`?

### 3. Cách làm
1. Mở [exercises/s02_10_diy2_scientific/src/main.rs](../exercises/s02_10_diy2_scientific/src/main.rs). File này giờ đã chứa lời giải.
2. Sửa `{}` ở dòng có `TODO`.
3. Chạy `cargo run -q -p s02_10_diy2_scientific` cho tới khi output là `1.23e4`.

**💡 Gợi ý 1:**
Nhìn lại cú pháp ở Bài 9: phần **độ chính xác** (`.2`) luôn đứng **trước** phần **kiểu hiển thị** (`x`, `b`, `e`...).

**💡 Gợi ý 2:**
Thử luôn các biến thể: chữ hoa `E`, đổi `.2` thành `.4` hoặc `.0`, rồi xem output thay đổi thế nào.

#### ✅ Lời giải

```rust
fn main() {
    let float_value = 12345.6789;
    println!("Scientific notation (2 decimal places): {:.2e}", float_value);
}
```
Cú pháp: `{: .độ_chính_xác  kiểu }` → `{:.2e}`

Thử với `12345.6789` (đã chạy trên máy):

| Specifier | Output |
|---|---|
| `{:e}` | `1.23456789e4` |
| `{:.2e}` | `1.23e4` ✅ |
| `{:.2E}` | `1.23E4` |
| `{:.4e}` | `1.2346e4` (có làm tròn) |
| `{:.0e}` | `1e4` |

### 4. 🆚 So sánh với C
```c
printf("%.2e\n", 12345.6789);   // C in ra:    1.23e+04
```
```rust
println!("{:.2e}", 12345.6789); // Rust in ra: 1.23e4
```
Ý tưởng giống nhau (`.2` = độ chính xác, `e` = kiểu khoa học), nhưng Rust **không in dấu `+`** và **không đệm số 0** trước số mũ.

---

## Bài 11: Exercise-diy-3: In số dạng khoa học thành số thực bình thường

> 📝 Code: [exercises/s02_11_diy3_float/src/main.rs](../exercises/s02_11_diy3_float/src/main.rs) · chạy: `cargo run -q -p s02_11_diy3_float`
> Lời giải của khóa: `niekiran-Rust/solutions/exercise-diy-3.rs`

### 1. Đề bài
Cho biến `float_value = 3.148e2` (viết bằng ký hiệu khoa học ngay trong source code). In ra ở **dạng thập phân bình thường**, **1 chữ số** sau dấu phẩy.

**Output mong muốn:** `314.8`

Đây là bài **ngược lại** với Exercise-diy-2 (Bài 10): diy-2 đổi số thường thành dạng `e`, còn bài này đổi dạng `e` thành số thường.

### 2. Kiến thức cần dùng
- **Literal khoa học trong code:** `3.148e2` = 3.148 × 10² = **314.8**, kiểu mặc định `f64`. Bản chất vẫn là một số `f64` bình thường, chữ `e` chỉ là **cách viết** trong source code.
- **Format specifier** `{:.1}`: 1 chữ số thập phân (Bài 9).

🆚 **So với C:** giống hệt, `double v = 3.148e2; printf("%.1f\n", v);`

### 3. Lời giải
```rust
let float_value = 3.148e2;       // = 314.8
println!("{:.1}", float_value);  // 314.8
```

So sánh các specifier khác (đã chạy trên máy):

| Specifier | Output |
|---|---|
| `{}` | `314.8` (in tự nhiên, không còn dạng `e`) |
| `{:.1}` | `314.8` ✅ |
| `{:.3}` | `314.800` |
| `{:e}` | `3.148e2` |
| `{:.0}` | `315` (làm tròn) |

> 💡 Ghi nhớ: cách bạn **viết** số trong code (`3.148e2` hay `314.8`) **không ảnh hưởng** tới cách số được **in ra**. Cách in chỉ do **format specifier** quyết định.

### 4. Code đầy đủ và output
```rust
//! Section 2 - Bài 11: Exercise-diy-3 — In số dạng khoa học thành số thực bình thường
//!
//! Đề: Cho 3.148e2 (= 3.148 x 10^2), in ra dạng thập phân với 1 chữ số sau dấu phẩy.
//! Output mong muốn: 314.8
//!
//! Chạy: cargo run -q -p s02_11_diy3_float

fn main() {
    // Số thực viết bằng ký hiệu khoa học ngay trong source code
    let float_value = 3.148e2; // = 3.148 x 10^2 = 314.8 (kiểu f64)

    // Lời giải: {:.1} → 1 chữ số thập phân
    println!("{:.1}", float_value);

    // Thử thêm để so sánh
    println!("{{}}     → {}", float_value);
    println!("{{:.3}}  → {:.3}", float_value);
    println!("{{:e}}   → {:e}", float_value);
    println!("{{:.0}}  → {:.0}", float_value);
}
```

**Output:**
```
314.8
{}     → 314.8
{:.3}  → 314.800
{:e}   → 3.148e2
{:.0}  → 315
```

---

## Bài 12: r and r# tagging of strings

### 1. Vấn đề
Muốn in nguyên văn các dòng có **ký tự đặc biệt** `"` và `\`:
```
David says , " Programming is fun !"
 **Conditions apply , "Offers valid until tomorrow"
C:\My computer\My folder\
\ \ \ \ Today is holiday \ \ \ \
This is a triple quoted string """ This month has 30 days """
```
Trong chuỗi thường: `"` = **kết thúc chuỗi**, `\` = **bắt đầu escape**. In thẳng sẽ lỗi.

### 2. Cách 1: escape từng ký tự bằng `\` (giống C/C++)
```rust
println!("David says, \"Programming is fun\"");   // \" → "
println!("C:\\My computer\\My folder");           // \\ → \
```
😩 Ổn với chuỗi ngắn. Nhưng một đoạn văn có **100 ký tự đặc biệt** thì không thể tìm và escape từng cái.

### 3. Cách 2: raw string `r"..."`: không xử lý escape
Gắn chữ **`r`** trước chuỗi → **`\` chỉ là ký tự `\` bình thường**, không còn là escape:
```rust
println!(r"C:\My computer\My folder");              // C:\My computer\My folder
let path = r"C:\My computer\My folder\";
let message = r"\ \ \ \ Today is holiday \ \ \ \";
println!(r"\n \t");                                 // in ra đúng chữ \n \t, KHÔNG xuống dòng
```

⚠️ **Hạn chế:** `r"..."` **không chứa được dấu `"`**, và cũng **không escape được** bằng `\"` (vì `\` đã mất tác dụng):
```rust
let m = r"\ \ \ \ "Today is holiday" \ \ \ \";     // ⛔ dấu " trước Today kết thúc chuỗi luôn
let m = r"\ \ \ \ \"Today is holiday\" \ \ \ \";   // ⛔ error: unknown start of token: \
```

### 4. Cách 3: `r#"..."#`: chứa được cả `"`
Mở bằng **`r#"`**, đóng bằng **`"#`**. Lúc này chuỗi chỉ kết thúc khi gặp `"#`, nên `"` đơn lẻ ở giữa là ký tự bình thường:
```rust
let message = r#"\ \ \ \ "Today is holiday" \ \ \ \"#;
let message = r####"\ \ \ \ "Today is holiday" \ \ \ \"####;   // giống hệt dòng trên
```
- Dùng **bao nhiêu `#` cũng được**, miễn **số `#` ở đầu = số `#` ở cuối**.
- **Khi nào cần nhiều `#`?** Khi trong chuỗi có chứa `"#`:
  ```rust
  let s = r#"có "# ở giữa"#;     // ⛔ chuỗi kết thúc ở "# đầu tiên → error[E0765]: unterminated double quote string
  let s = r##"có "# ở giữa"##;   // ✅ cần gặp "## mới kết thúc
  ```

**Dùng cho đoạn văn dài:** copy nguyên văn vào `r#"..."#`, không cần sửa gì (xuống dòng cũng được giữ nguyên):
```rust
let passage = r#"David says, " Programming is fun !"
C:\My computer\My folder\
This is a triple quoted string """ This month has 30 days """"#;
```

### 5. ⚠️ Bẫy: raw string trong `println!` vẫn có placeholder
`r` chỉ tắt **escape `\`**. Còn `{}` là việc của **macro format**, nên vẫn là placeholder:
```rust
let user = "Danh";
println!(r"C:\Users\{user}");    // C:\Users\Danh   ← {user} vẫn được thay
println!(r"{{ }}");              // { }             ← muốn in { } vẫn phải viết {{ }}
```

### 6. Bảng tổng hợp

| Cú pháp | `\` là escape? | Chứa được `"`? | Dùng khi |
|---|---|---|---|
| `"..."` | ✅ có | phải viết `\"` | Chuỗi bình thường |
| `r"..."` | ❌ không | ❌ không | Đường dẫn Windows, regex: nhiều `\`, không có `"` |
| `r#"..."#` | ❌ không | ✅ có | Có cả `\` và `"`: JSON, HTML, đoạn văn dài |
| `r##"..."##` | ❌ không | ✅ có, kể cả `"#` | Chuỗi có chứa `"#` |

### 7. 🆚 So sánh với C/C++ và Python

| Ngôn ngữ | Raw string | Ví dụ |
|---|---|---|
| **C** | ❌ **không có**: phải escape từng ký tự | `"C:\\My computer\\My folder"` |
| **C++11** | ✅ `R"(...)"` | `R"(C:\My computer\My folder)"` |
| C++11 có chứa `)"` | `R"delim(...)delim"` | `R"xx(say "hi")xx"`: **giống** `r#"..."#` của Rust (`xx` đóng vai trò như `#`) |
| **Python** | `r"..."` | `r"C:\My folder"`. Lưu ý: Python vẫn cho viết `\"` trong raw string, Rust thì **không** |

> 💡 **Embedded:** hay dùng raw string để nhúng **JSON / AT command / HTML** vào firmware (ví dụ trang web cấu hình của ESP32) mà không phải escape từng dấu `"`:
> ```rust
> let json = r#"{"ssid": "MyWifi", "pass": "123456"}"#;
> ```

### 8. Code đầy đủ
📄 [projects/s02_12_raw_strings/src/main.rs](../projects/s02_12_raw_strings/src/main.rs) · chạy: `cargo run -q -p s02_12_raw_strings`

```rust
//! Section 2 - Bài 12: r and r# tagging of strings
//! Chạy: cargo run -q -p s02_12_raw_strings

fn main() {
    // ── 1. Cách 1: escape từng ký tự đặc biệt bằng \ ─────────────────
    // println!("David says, "Programming is fun"");   // ⛔ " thứ 2 kết thúc chuỗi quá sớm
    println!("[1] David says, \"Programming is fun\"");
    // println!("C:\My computer\My folder");           // ⛔ error: unknown character escape: `M`
    println!("[1] C:\\My computer\\My folder");

    // ── 2. Cách 2: raw string r"..." — KHÔNG xử lý escape ────────────
    println!(r"[2] C:\My computer\My folder");
    let path = r"C:\My computer\My folder\";
    println!("[2] {}", path);
    let message = r"\ \ \ \ Today is holiday \ \ \ \";
    println!("[2] {}", message);
    println!(r"[2] \n \t ở đây chỉ là chữ thường, không xuống dòng");

    // ── 3. r"..." KHÔNG chứa được dấu " ──────────────────────────────
    // let message = r"\ \ \ \ "Today is holiday" \ \ \ \";
    //     ⛔ dấu " trước Today đã kết thúc chuỗi
    // let message = r"\ \ \ \ \"Today is holiday\" \ \ \ \";
    //     ⛔ \" cũng không giúp được: trong raw string, \ không phải escape

    // ── 4. r#"..."# — chứa được cả dấu " ─────────────────────────────
    let message = r#"\ \ \ \ "Today is holiday" \ \ \ \"#;
    println!("[4] {}", message);
    let message = r####"\ \ \ \ "Today is holiday" \ \ \ \"####; // số # đầu = số # cuối
    println!("[4] {}", message);
    // Cần nhiều # khi chuỗi có chứa "# : phải dùng r##"..."##
    let tricky = r##"Chuỗi này có "# ở giữa"##;
    println!("[4] {}", tricky);

    // ── 5. Đoạn văn dài, nhiều dòng: copy nguyên văn vào r#"..."# ─────
    let passage = r#"David says, " Programming is fun !"
 **Conditions apply , "Offers valid until tomorrow"
C:\My computer\My folder\
\ \ \ \ Today is holiday \ \ \ \
This is a triple quoted string """ This month has 30 days """"#;
    println!("[5]\n{}", passage);

    // ── 6. ⚠️ Raw string vẫn đi qua macro format: {} vẫn là placeholder ─
    let user = "Danh";
    println!(r"[6] C:\Users\{user}"); // {user} vẫn được thay bằng giá trị biến
    println!(r"[6] Muốn in dấu ngoặc nhọn: {{ }}"); // vẫn phải viết {{ }}
}
```

**Output:**
```
[1] David says, "Programming is fun"
[1] C:\My computer\My folder
[2] C:\My computer\My folder
[2] C:\My computer\My folder\
[2] \ \ \ \ Today is holiday \ \ \ \
[2] \n \t ở đây chỉ là chữ thường, không xuống dòng
[4] \ \ \ \ "Today is holiday" \ \ \ \
[4] \ \ \ \ "Today is holiday" \ \ \ \
[4] Chuỗi này có "# ở giữa
[5]
David says, " Programming is fun !"
 **Conditions apply , "Offers valid until tomorrow"
C:\My computer\My folder\
\ \ \ \ Today is holiday \ \ \ \
This is a triple quoted string """ This month has 30 days """
[6] C:\Users\Danh
[6] Muốn in dấu ngoặc nhọn: { }
```

---

## 🏁 Tổng kết Section 2: Prints

| Chủ đề | Nhớ gì |
|---|---|
| Macro in | `print!` / `println!` → stdout · `eprint!` / `eprintln!` → stderr · `format!` → trả về `String` · `write!` → ghi vào buffer |
| stdout vs stderr | stdout **có buffer** (gặp `\n` mới đẩy ra), stderr **không**. `print!` xong muốn hiện ngay phải `flush()`. Redirect: `>` và `2>` |
| Placeholder | `{}` · `{0}` · `{name}` · `{user_name}` + `user_name = ...` |
| Format specifier | `{:.2}` · `{:e}` · `{:#X}` · `{:#b}` · `{:#o}` · `{:#010X}` · `{:08b}` · `{:>8}` |
| Escape | `\"` `\\` `\n` `\t` · `{{ }}` để in `{ }` |
| Raw string | `r"..."` (không escape) · `r#"..."#` (chứa được `"`) |
| Công cụ | `cargo fmt` · `cargo clippy` · `cargo fix` |
| Khác C | Compiler **kiểm tra chuỗi định dạng**: sai số tham số / sai kiểu / escape lạ → **lỗi compile**, không phải crash lúc chạy |

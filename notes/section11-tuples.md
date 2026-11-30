# Section 11: Tuples

> Slide: `rust-part-1-...pdf` trang 240–258 (mục "10) Tuples" trong PDF. Số bài trên Udemy lệch +1 so với PDF).

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 55 | Tuple datatype | [Bài 55](#bài-55-tuple-datatype) | [s11_55_tuples](../projects/s11_55_tuples/src/main.rs) |
| 56 | Pattern matching with tuples | [Bài 56](#bài-56-pattern-matching-with-tuples) | [s11_56_tuple_patterns](../projects/s11_56_tuple_patterns/src/main.rs) |
| 57 | Tuple matching and Move | [Bài 57](#bài-57-tuple-matching-and-move) | [s11_57_tuple_match_move](../projects/s11_57_tuple_match_move/src/main.rs) |
| 58 | ref keyword | [Bài 58](#bài-58-ref-keyword) | [s11_58_ref_keyword](../projects/s11_58_ref_keyword/src/main.rs) |
| 59 | Exercise-diy-9 | [Bài 59](#bài-59-exercise-diy-9-sắp-xếp-tuple) | [s11_59_diy9_sort_tuples](../exercises/s11_59_diy9_sort_tuples/src/main.rs) |
| 60 | Exercise-diy-10 | [Bài 60](#bài-60-exercise-diy-10-refactor-if-else-thành-match-tuple) | [s11_60_diy10_tuple_match](../exercises/s11_60_diy10_tuple_match/src/main.rs) |

➡️ [Tổng kết Section 11](#-tổng-kết-section-11-tuples)

---

## Bài 55: Tuple datatype

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Tạo tuple, đọc kiểu của nó, in bằng `{:?}`
- Truy cập phần tử bằng `.0 .1 .2` và bằng destructuring
- Hiểu khi nào lấy phần tử ra là **copy**, khi nào là **move**
- Dùng tuple để trả nhiều giá trị và truyền `&mut` vào hàm

### 1. Tuple là gì?
**Tuple** = nhóm **nhiều giá trị, có thể khác kiểu**, thành **một tập có thứ tự**.
```rust
let my_tuple = (42, "hello", true);                     // kiểu suy ra: (i32, &str, bool)
let typed: (i32, &str, bool) = (1, "hello", true);      // ghi rõ kiểu
```
| | Array `[T; N]` | Tuple `(A, B, C)` |
|---|---|---|
| Kiểu phần tử | **Cùng** một kiểu | **Khác** kiểu được |
| Truy cập | `a[i]`, `i` có thể là biến | `t.0`, `t.1`: **hằng số** viết sẵn |
| Duyệt `for` | ✅ | ❌ (không iterate được vì các phần tử khác kiểu, slide trang 258) |

- **Không có tên field** (khác struct). Truy cập **theo vị trí**.
- Không có `Display`, nên in bằng `{:?}`:
  ```
  println!("{}", my_tuple);
  ⛔ error[E0277]: `({integer}, &str, bool)` doesn't implement `std::fmt::Display`
  ```

🆚 **So với C:** C **không có** tuple. Gần nhất là một `struct` vô danh: `struct { int a; const char *b; bool c; } t = {42, "hello", true};`. C++11 có `std::tuple<int, const char*, bool>` với `std::get<0>(t)`. Rust gọn hơn nhiều: `t.0`.

### 2. Truy cập: `.0 .1 .2` hoặc destructuring
```rust
let number  = my_tuple.0;                     // 42
let (number, message, flag) = my_tuple;       // destructuring (pattern matching)
let (_, only_msg, _) = my_tuple;              // `_` = bỏ qua
```
**Index phải là hằng số viết sẵn**, không dùng biến:
```rust
let i = 1;
my_tuple.i
// ⛔ error[E0609]: no field `i` on type `({integer}, &str, bool)`
```
**Vì sao?** Mỗi phần tử có **kiểu khác nhau**, nên compiler phải biết **lúc compile** là phần tử nào để biết kiểu kết quả. `t.i` với `i` tính lúc chạy thì kiểu không xác định được.

### 3. ⭐ Lấy phần tử ra: copy hay move?
Tùy **kiểu của phần tử** (Bài 39):
```rust
let t = (1, String::from("owned"), true);
let s = t.1;              // String không Copy → MOVE phần tử .1 ra ngoài
println!("{} {}", t.0, t.2);   // ✅ i32, bool là Copy → vẫn dùng được
println!("{:?}", t);
// ⛔ error[E0382]: borrow of partially moved value: `t`
```
```
t: ( 1 │ String ✗ │ true )      ← .1 đã bị move đi: tuple "thủng" một lỗ
       │    │
       │    └──► s: String (sở hữu heap)
       └ .0, .2 vẫn còn → dùng riêng lẻ thì được, dùng CẢ tuple thì không
```
Gọi là **partial move** (move một phần). Bài 57–58 sẽ học cách tránh.

### 4. Hàm trả nhiều giá trị
```rust
fn my_function() -> (i32, String, bool) {
    (42, "hello".to_string(), true)        // biểu thức cuối = giá trị trả về
}
let (value, msg, is_ok) = my_function();   // nhận và tách luôn
```
🆚 C phải dùng **con trỏ out** (`int read(int *value)`) hoặc trả struct. Rust trả tuple là xong.

> 💡 **Embedded:** dạng hay gặp là `fn read_sensor(addr: u8) -> (bool, i16)` trả **(thành công?, giá trị)**, hoặc `fn min_max(samples: &[u16]) -> (u16, u16)` quét buffer ADC một lần. (Sau này `Option`/`Result` sẽ thay cho cờ `bool` một cách an toàn hơn.)

### 5. Truyền tuple bằng `&mut`
```rust
fn increment_numbers(num_list: &mut (i32, i32, i32)) {
    num_list.0 += 1;      // không cần (*num_list).0: compiler TỰ dereference khi truy cập field
    num_list.1 += 1;
    num_list.2 += 1;
}
let mut nums = (1, 2, 3);
increment_numbers(&mut nums);   // (2, 3, 4)
```
Cách dài dòng tương đương: copy ra, sửa, rồi ghi ngược lại:
```rust
let (mut a, mut b, mut c) = *num_list;   // được vì i32 là Copy
a += 1; b += 1; c += 1;
*num_list = (a, b, c);
```
🆚 C: `void inc(struct T *p) { p->a += 1; }`. Rust **không có `->`**: dấu `.` tự dereference.

### 6. Tuple lồng nhau
```rust
let grid = ((1, 2, 3), (4, 5, 6), (7, 8, 9));
grid.1.1     // 5: phần tử giữa
```

### 7. Bổ sung: unit, tuple 1 phần tử, so sánh, bố cục bộ nhớ
| Code | Ý nghĩa |
|---|---|
| `()` | **Tuple rỗng** = unit type (Bài 20, 32), 0 byte |
| `(5)` | Chỉ là số `5` trong ngoặc (compiler cảnh báo `unnecessary parentheses`) |
| `(5,)` | Tuple **1 phần tử**: **bắt buộc có dấu phẩy**, kiểu `(i32,)` |
| `(1, 'a') < (1, 'b')` | `true`: so sánh theo thứ tự từ điển (Bài 56) |

⚠️ **Bố cục bộ nhớ không được đảm bảo** (đã đo):
| Kiểu | Kích thước |
|---|---|
| `(u8, u32, u8)` | **8 byte**: Rust tự **sắp xếp lại** field để giảm padding |
| `#[repr(C)] struct { u8, u32, u8 }` | **12 byte**: đúng thứ tự như C, có padding |

> 💡 **Embedded:** **không** dùng tuple để mô tả **thanh ghi, gói tin, hay struct truyền qua FFI/DMA**, vì thứ tự và padding không cố định. Hãy dùng `#[repr(C)] struct` (học ở phần struct).

### 8. 💻 Code đầy đủ
📄 [projects/s11_55_tuples/src/main.rs](../projects/s11_55_tuples/src/main.rs) · chạy: `cargo run -q -p s11_55_tuples`
```rust
//! Section 11 - Bài 55: Tuple datatype
//! Chạy: cargo run -q -p s11_55_tuples
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Tạo tuple: gom nhiều giá trị KHÁC KIỂU, có thứ tự ─────────
    let my_tuple = (42, "hello", true); // kiểu suy ra: (i32, &str, bool)
    let typed: (i32, &str, bool) = (1, "hello", true); // ghi rõ kiểu
    println!("[1] my_tuple = {my_tuple:?}, typed = {typed:?}");
    println!("[1] kiểu: {}", std::any::type_name_of_val(&my_tuple));
    // println!("{}", my_tuple);
    //     ⛔ error[E0277]: `({integer}, &str, bool)` doesn't implement `std::fmt::Display`

    // ── 2. Truy cập theo vị trí: .0 .1 .2 ───────────────────────────
    let number = my_tuple.0;
    let message = my_tuple.1;
    let flag = my_tuple.2;
    println!("[2] .0 = {number}, .1 = {message:?}, .2 = {flag}");
    // let i = 1; my_tuple.i
    //     ⛔ error[E0609]: no field `i` on type `({integer}, &str, bool)`  (index phải là hằng số viết sẵn)

    // ── 3. Destructuring: tách tuple ra nhiều biến ──────────────────
    let (number, message, flag) = my_tuple;
    println!("[3] let (number, message, flag) = my_tuple → {number}, {message:?}, {flag}");
    let (_, only_msg, _) = my_tuple; // `_` bỏ qua phần tử không cần
    println!("[3] chỉ lấy phần giữa: {only_msg:?}");

    // ── 4. Copy hay Move tùy KIỂU của phần tử ────────────────────────
    let t = (1, String::from("owned"), true);
    let s = t.1; // String không có Copy → MOVE phần tử .1 ra ngoài
    println!(
        "[4] s = {s:?}; t.0 = {}, t.2 = {} vẫn dùng được (i32, bool là Copy)",
        t.0, t.2
    );
    // println!("{:?}", t);
    //     ⛔ error[E0382]: borrow of partially moved value: `t`

    // ── 5. Hàm trả về nhiều giá trị ─────────────────────────────────
    let result = my_function();
    println!("[5] my_function() = {result:?}");
    let (value, msg, is_ok) = result;
    println!("[5] tách ra: value = {value}, msg = {msg:?}, is_ok = {is_ok}");

    // ── 6. Truyền tuple bằng &mut ───────────────────────────────────
    let mut nums = (1, 2, 3);
    increment_numbers(&mut nums);
    println!("[6] increment_numbers(&mut (1, 2, 3)) → {nums:?}");
    increment_numbers_verbose(&mut nums);
    println!("[6] increment_numbers_verbose → {nums:?}");

    // ── 7. Tuple lồng nhau ──────────────────────────────────────────
    let grid = ((1, 2, 3), (4, 5, 6), (7, 8, 9));
    println!("[7] Middle element: {}", grid.1.1);

    // ── 8. Bổ sung: unit (), tuple 1 phần tử, so sánh, kích thước ───
    let unit: () = (); // tuple RỖNG = unit type
    let not_tuple = 5; // (5) chỉ là số 5 trong ngoặc
    let one = (5,); // tuple 1 phần tử: PHẢI có dấu phẩy
    println!(
        "[8] unit = {unit:?} ({} byte), 5 = {not_tuple}, (5,) = {one:?} : {}",
        size_of::<()>(),
        std::any::type_name_of_val(&one)
    );
    println!("[8] (1, 'a') < (1, 'b') ? {}", (1, 'a') < (1, 'b'));
    println!(
        "[8] size_of::<(u8, u32, u8)>() = {} byte (Rust tự sắp xếp lại) · #[repr(C)] struct cùng field = {} byte",
        size_of::<(u8, u32, u8)>(),
        size_of::<ReprC>()
    );

    // ── 9. Embedded: (status, value) và (min, max) ──────────────────
    let (ok, temp) = read_sensor(0x48);
    println!("[9] read_sensor(0x48) → ok = {ok}, temp = {temp}");
    let (min, max) = min_max(&[512, 498, 530, 470, 505]);
    println!("[9] min_max(adc samples) → ({min}, {max})");
}

fn my_function() -> (i32, String, bool) {
    let my_int = 42;
    let my_string = "hello".to_string();
    let my_bool = true;
    (my_int, my_string, my_bool) // biểu thức cuối = giá trị trả về (Bài 20)
}

/// Field access tự dereference: num_list.0 tương đương (*num_list).0
fn increment_numbers(num_list: &mut (i32, i32, i32)) {
    num_list.0 += 1;
    num_list.1 += 1;
    num_list.2 += 1;
}

/// Cách dài dòng: copy ra, sửa, ghi ngược lại
fn increment_numbers_verbose(num_list: &mut (i32, i32, i32)) {
    let (mut a, mut b, mut c) = *num_list; // copy được vì i32 là Copy
    a += 1;
    b += 1;
    c += 1;
    *num_list = (a, b, c);
}

#[repr(C)] // bố cục giống struct C: đúng thứ tự field, có padding
struct ReprC {
    _a: u8,
    _b: u32,
    _c: u8,
}

/// Giả lập đọc cảm biến I2C: trả (thành công?, giá trị)
fn read_sensor(addr: u8) -> (bool, i16) {
    if addr == 0x48 {
        (true, 2531)
    } else {
        (false, 0)
    }
}

/// Quét buffer 1 lần, trả về (min, max)
fn min_max(samples: &[u16]) -> (u16, u16) {
    let mut min = u16::MAX;
    let mut max = u16::MIN;
    for &s in samples {
        if s < min {
            min = s;
        }
        if s > max {
            max = s;
        }
    }
    (min, max)
}
```
**Output:**
```
[1] my_tuple = (42, "hello", true), typed = (1, "hello", true)
[1] kiểu: (i32, &str, bool)
[2] .0 = 42, .1 = "hello", .2 = true
[3] let (number, message, flag) = my_tuple → 42, "hello", true
[3] chỉ lấy phần giữa: "hello"
[4] s = "owned"; t.0 = 1, t.2 = true vẫn dùng được (i32, bool là Copy)
[5] my_function() = (42, "hello", true)
[5] tách ra: value = 42, msg = "hello", is_ok = true
[6] increment_numbers(&mut (1, 2, 3)) → (2, 3, 4)
[6] increment_numbers_verbose → (3, 4, 5)
[7] Middle element: 5
[8] unit = () (0 byte), 5 = 5, (5,) = (5,) : (i32,)
[8] (1, 'a') < (1, 'b') ? true
[8] size_of::<(u8, u32, u8)>() = 8 byte (Rust tự sắp xếp lại) · #[repr(C)] struct cùng field = 12 byte
[9] read_sensor(0x48) → ok = true, temp = 2531
[9] min_max(adc samples) → (470, 530)
```

### 🏋️ Bài tập
**Bài 1:** viết `fn div_mod(a: u32, b: u32) -> (u32, u32)` trả (thương, dư). Gọi với `(17, 5)` rồi destructuring.
- **Lời giải:** `fn div_mod(a: u32, b: u32) -> (u32, u32) { (a / b, a % b) }` · `let (q, r) = div_mod(17, 5); // q = 3, r = 2`.

**Bài 2 (embedded):** bạn có `let mut pid = (1.0_f32, 0.1_f32, 0.05_f32);` (Kp, Ki, Kd). Viết `fn scale_gains(g: &mut (f32, f32, f32), k: f32)` nhân cả 3 hệ số với `k`.
- **Lời giải:** `fn scale_gains(g: &mut (f32, f32, f32), k: f32) { g.0 *= k; g.1 *= k; g.2 *= k; }` · `scale_gains(&mut pid, 2.0); // (2.0, 0.2, 0.1)`.

### ❓ Quiz
**Câu 1.** Kiểu của `(42, "hi", 'x')`?  A. `(i32, &str, char)`  B. `[i32; 3]`  C. `(i32, String, char)`
**Câu 2.** `let i = 0; t.i` có compile không?  A. Có  B. Không (`E0609`)
**Câu 3.** `t = (1, String::from("a"))`; sau `let s = t.1;` thì `t.0` còn dùng được không?  A. Có  B. Không
**Câu 4.** Tuple 1 phần tử viết thế nào?  A. `(5)`  B. `(5,)`
**Câu 5.** Có nên dùng tuple để mô tả layout thanh ghi không?  A. Có  B. Không, layout không được đảm bảo, dùng `#[repr(C)] struct`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Literal chuỗi là `&str` |
| 2 | **B** | Index tuple phải là hằng số |
| 3 | **A** | Chỉ `.1` bị move, `.0` là `i32` (Copy) |
| 4 | **B** | Không có dấu phẩy thì chỉ là biểu thức trong ngoặc |
| 5 | **B** | Đã đo: `(u8, u32, u8)` = 8 byte, khác C (12 byte) |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Tạo | `(a, b, c)`, các phần tử khác kiểu được · in bằng `{:?}` |
| Truy cập | `.0 .1 .2` (hằng số) · destructuring `let (x, y, z) = t;` · `_` để bỏ qua |
| Copy/Move | Phần tử Copy được copy, `String`... bị move → **partial move** |
| Hàm | Trả nhiều giá trị `-> (A, B)` · sửa qua `&mut (A, B)` (tự dereference) |
| Đặc biệt | `()` = unit · `(5,)` = 1 phần tử · layout **không** cố định |

> 🔑 **Ý quan trọng nhất:** tuple là **struct không tên field**: tiện để gom tạm vài giá trị, nhất là **trả nhiều giá trị từ hàm**.

---

## Bài 56: Pattern matching with tuples

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- So sánh tuple theo thứ tự từ điển
- Viết pattern tuple với guard, giá trị cụ thể, range `@`, rest `..`
- Hiểu vì sao guard **không** được tính vào exhaustiveness

### 1. So sánh tuple: thứ tự từ điển (lexicographic)
So sánh **từ phần tử 0**. Gặp phần tử **khác nhau đầu tiên** là quyết định luôn, giống tra từ điển:
```
tuple1 = (2, 'a', 3.5)  vs  tuple2 = (8, 'a', 1.0)  → 2 < 8 → tuple1 nhỏ hơn (không xét tiếp)
tuple4 = (5, 'x', true) vs  tuple5 = (5, 'z', true) → 5 == 5 → 'x' < 'z' → tuple5 lớn hơn
```
- Dùng được `== != < > <= >=` khi **mọi kiểu phần tử** đều có `PartialEq` / `PartialOrd` (Bài 36).

### 2. Guard: pattern khớp **và** điều kiện đúng
```rust
match received_data {
    (a, b, c) if a > 0 && c < 10 => println!("process {b:?}"),
    _ => println!("bỏ qua"),
}
```
`(a, b, c)` luôn **khớp** hình dạng, nhưng nếu guard `if` sai thì arm đó **không được chọn** và chuyển sang arm tiếp theo.

### 3. Giá trị cụ thể trong pattern
```rust
match tup {
    (_, "SOP", _) => println!("Middle element is 'SOP'"),   // chỉ kiểm tra phần tử giữa
    _ => println!("Middle element is not 'SOP'"),
}
```
| Lỗi | Thông báo thật |
|---|---|
| Thiếu `_` | ⛔ `error[E0004]: non-exhaustive patterns: '(_, &_, _)' not covered` |
| Pattern 3 phần tử, tuple 4 phần tử | ⛔ `error[E0308]: mismatched types — expected a tuple with 4 elements, found one with 3 elements` |

`(_, _, _)` cũng là catch-all, tương đương `_`.

⭐ **Guard không tính vào exhaustiveness:**
```rust
match t { (a, b, c) if a == 1 && c => ... }
// ⛔ error[E0004]: non-exhaustive patterns: `(_, _, _)` not covered
```
Compiler **không phân tích** điều kiện trong `if`, nên coi như arm đó có thể không khớp. Có 2 cách:
- Thêm `_ => ()`.
- **Tốt hơn:** đưa giá trị vào pattern: `(1, b, true) => ...`. Gọn hơn, và compiler **hiểu được** pattern.

> 🔧 **Clippy:** `match x { P => ..., _ => () }` bị cảnh báo `single_match` và gợi ý dùng **`if let P = x { ... }`** (Bài 35). Code mẫu đã viết lại theo gợi ý này.

### 4. Range + binding `@`
```rust
match t {
    (_, _, x @ 10..=40) => println!("Last element is {x}"),   // kiểm tra khoảng VÀ giữ giá trị
    _ => (),
}
```
| Pattern | 25 | 41 | 30 |
|---|---|---|---|
| `x @ 10..=40` | ✅ `x = 25` | ❌ | ✅ `x = 30` |

- `(_, _, 30)` chỉ **kiểm tra**. `(_, _, x @ 30)` kiểm tra **và** giữ giá trị trong `x` để dùng.

### 5. Rest pattern `..`
`..` = "**bỏ qua tất cả phần còn lại**":
```rust
(_, _, c, ..) if c > 2 => ...                  // chỉ quan tâm phần tử 2
(a @ 10, b @ "hello", ..) => ...               // 2 phần tử đầu (ví dụ slide)
let (first, .., last) = (1, 2, 3, 4, 5);       // đầu và cuối: (1, 5)
```
- `..` chỉ được xuất hiện **một lần** trong mỗi tuple pattern:
  ```
  (.., x, ..)
  ⛔ error: `..` can only be used once per tuple pattern
  ```
  (Nếu có hai `..` thì compiler không biết `x` là phần tử thứ mấy.)

### 6. 🆚 So với C `switch`
| | C `switch` | Rust `match` trên tuple |
|---|---|---|
| Nhiều biến cùng lúc | ❌ phải lồng `switch` hoặc ghép bit `(cmd << 8) \| len` | ✅ `(cmd, len, payload)` |
| Khoảng giá trị | ❌ (GCC có `case 1 ... 5:` không chuẩn) | ✅ `10..=40` |
| Điều kiện phụ | ❌ | ✅ guard `if` |
| Quên trường hợp | Compile được | ⛔ `E0004` |

> 💡 **Embedded: giải mã frame `(cmd, len, value)`**:
> ```rust
> match frame {
>     (0x01, 2, value)            => /* SET_PWM duty = value */,
>     (0x02, _, level @ 0..=0xFF) => /* SET_LED level */,
>     (cmd, ..)                   => /* UNKNOWN cmd */,
> }
> ```
> Mỗi arm là một dòng của **bảng lệnh**, rõ ràng hơn nhiều so với chuỗi `if (buf[0] == 0x01 && buf[1] == 2)`.

### 7. 💻 Code đầy đủ
📄 [projects/s11_56_tuple_patterns/src/main.rs](../projects/s11_56_tuple_patterns/src/main.rs) · chạy: `cargo run -q -p s11_56_tuple_patterns`
```rust
//! Section 11 - Bài 56: Pattern matching with tuples
//! Chạy: cargo run -q -p s11_56_tuple_patterns
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. So sánh tuple: theo thứ tự từ điển (từ phần tử 0) ────────
    let tuple1 = (2, 'a', 3.5);
    let tuple2 = (8, 'a', 1.0);
    let tuple3 = (2, 'a', 9.9);
    let tuple4 = (5, 'x', true);
    let tuple5 = (5, 'z', true);
    let tuple6 = (5, 'x', true);
    if tuple1 < tuple2 {
        println!("[1] tuple1 is smaller  (2 < 8, dừng ngay ở phần tử 0)");
    }
    if tuple1 != tuple3 {
        println!("[1] Tuples are not equal  (khác ở phần tử 2: 3.5 vs 9.9)");
    }
    if tuple5 > tuple4 {
        println!("[1] tuple5 is bigger  (phần tử 0 bằng nhau, phần tử 1: 'z' > 'x')");
    }
    if tuple4 == tuple6 {
        println!("[1] Tuples are equal");
    }

    // ── 2. Guard: pattern khớp VÀ điều kiện đúng thì arm mới chạy ────
    for received_data in [(1, "payload", 5), (0, "payload", 5), (3, "payload", 12)] {
        match received_data {
            (a, b, c) if a > 0 && c < 10 => println!("[2] {received_data:?} → process {b:?}"),
            _ => println!("[2] {received_data:?} → bỏ qua (guard sai)"),
        }
    }

    // ── 3. Giá trị cụ thể trong pattern ─────────────────────────────
    for tup in [(5, "SOP", 8), (5, "EOP", 8)] {
        match tup {
            (_, "SOP", _) => println!("[3] {tup:?} → Middle element is 'SOP' (valid data)"),
            _ => println!("[3] {tup:?} → Middle element is not 'SOP'"),
        }
    }
    // Thiếu arm `_`:
    //     ⛔ error[E0004]: non-exhaustive patterns: `(_, &_, _)` not covered
    // Pattern 3 phần tử cho tuple 4 phần tử:
    //     ⛔ error[E0308]: mismatched types — expected a tuple with 4 elements, found one with 3 elements

    let t = (1, 7, true);
    // Cách dài: guard KHÔNG được tính vào exhaustiveness
    // match t { (a, b, c) if a == 1 && c => ... }
    //     ⛔ error[E0004]: non-exhaustive patterns: `(_, _, _)` not covered
    // Gọn hơn: viết giá trị cụ thể ngay trong pattern.
    // `match t { (1, b, true) => ..., _ => () }` → clippy (single_match) khuyên dùng if let:
    if let (1, b, true) = t {
        println!("[3] (1, b, true) khớp, b = {b}");
    }

    // ── 4. Range + binding @ ────────────────────────────────────────
    for t in [(0, 0, 25), (0, 0, 41), (0, 0, 30)] {
        match t {
            (_, _, x @ 10..=40) => println!("[4] {t:?} → Last element is {x} (trong 10..=40)"),
            _ => println!("[4] {t:?} → không khớp"),
        }
    }
    // (_, _, 30) chỉ kiểm tra; (_, _, x @ 30) kiểm tra VÀ giữ lại giá trị trong x
    if let (_, _, x @ 30) = (0, 0, 30) {
        println!("[4] x @ 30 → vẫn dùng được x = {x}");
    }

    // ── 5. Rest pattern `..` ────────────────────────────────────────
    let big = (1, 2, 3, 4, 5);
    match big {
        (_, _, c, ..) if c > 2 => println!("[5] (_, _, c, ..) với c = {c} > 2"),
        _ => println!("[5] không khớp"),
    }
    let tup = (10, "hello", 2.5, true, 'a');
    match tup {
        (a @ 10, b @ "hello", ..) => println!("[5] The first and second element: {a} and {b}."),
        _ => println!("[5] The tuple does not match the pattern."),
    }
    let (first, .., last) = big; // `..` ở giữa cũng được
    println!("[5] (first, .., last) = ({first}, {last})");
    // (.., x, ..)
    //     ⛔ error: `..` can only be used once per tuple pattern

    // ── 6. Move khi match → xem Bài 57 (s11_57_tuple_match_move) ──

    // ── 7. Embedded: giải mã frame (cmd, len, payload) ──────────────
    for frame in [(0x01_u8, 2_u8, 0x0A0B_u16), (0x02, 1, 0x00FF), (0x7F, 0, 0)] {
        let action = match frame {
            (0x01, 2, value) => format!("SET_PWM duty = {value:#06X}"),
            (0x02, _, level @ 0..=0xFF) => format!("SET_LED level = {level}"),
            (cmd, ..) => format!("UNKNOWN cmd {cmd:#04X}"),
        };
        println!("[7] {frame:02X?} → {action}");
    }
}
```
**Output:**
```
[1] tuple1 is smaller  (2 < 8, dừng ngay ở phần tử 0)
[1] Tuples are not equal  (khác ở phần tử 2: 3.5 vs 9.9)
[1] tuple5 is bigger  (phần tử 0 bằng nhau, phần tử 1: 'z' > 'x')
[1] Tuples are equal
[2] (1, "payload", 5) → process "payload"
[2] (0, "payload", 5) → bỏ qua (guard sai)
[2] (3, "payload", 12) → bỏ qua (guard sai)
[3] (5, "SOP", 8) → Middle element is 'SOP' (valid data)
[3] (5, "EOP", 8) → Middle element is not 'SOP'
[3] (1, b, true) khớp, b = 7
[4] (0, 0, 25) → Last element is 25 (trong 10..=40)
[4] (0, 0, 41) → không khớp
[4] (0, 0, 30) → Last element is 30 (trong 10..=40)
[4] x @ 30 → vẫn dùng được x = 30
[5] (_, _, c, ..) với c = 3 > 2
[5] The first and second element: 10 and hello.
[5] (first, .., last) = (1, 5)
[7] (01, 02, A0B) → SET_PWM duty = 0x0A0B
[7] (02, 01, FF) → SET_LED level = 255
[7] (7F, 00, 00) → UNKNOWN cmd 0x7F
```

### 🏋️ Bài tập
**Bài 1:** phân loại `(sensor_id, value)`: `value` từ 0..=50 là `"LOW"`, 51..=200 là `"OK"`, còn lại `"HIGH"`, và in kèm `sensor_id`.
- **Lời giải:**
  ```rust
  fn classify(s: (u8, u16)) -> String {
      match s {
          (id, v @ 0..=50)   => format!("#{id} LOW ({v})"),
          (id, v @ 51..=200) => format!("#{id} OK ({v})"),
          (id, v)            => format!("#{id} HIGH ({v})"),
      }
  }
  ```
  Không cần `_`: arm cuối `(id, v)` đã bắt mọi trường hợp.

**Bài 2:** với `t = (1, 2, 3, 4, 5, 6)`, dùng `..` lấy ra **2 phần tử cuối**.
- **Lời giải:** `let (.., a, b) = t; // a = 5, b = 6`.

### ❓ Quiz
**Câu 1.** `(1, 9, 9) < (2, 0, 0)`?  A. true  B. false
**Câu 2.** Arm có guard sai thì sao?  A. Panic  B. Chuyển sang arm tiếp theo
**Câu 3.** `match t { (a, b) if a > 0 => ... }` có exhaustive không?  A. Có  B. Không (`E0004`)
**Câu 4.** Pattern nào vừa kiểm tra khoảng vừa giữ giá trị?  A. `10..=40`  B. `x @ 10..=40`
**Câu 5.** `(.., x, ..)` hợp lệ không?  A. Có  B. Không
**Câu 6.** `match t { P => f(), _ => () }`, clippy khuyên gì?  A. Dùng `if let`  B. Bỏ `_`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Quyết định ngay ở phần tử 0 (1 < 2) |
| 2 | **B** | Guard là điều kiện thêm của arm |
| 3 | **B** | Guard không được tính khi kiểm tra exhaustive |
| 4 | **B** | `@` = binding |
| 5 | **B** | `..` chỉ được dùng 1 lần |
| 6 | **A** | Lint `single_match` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| So sánh | Thứ tự từ điển, từ phần tử 0 · cần `PartialEq`/`PartialOrd` |
| Guard | `(a, b, c) if điều_kiện =>` · **không** tính vào exhaustiveness |
| Giá trị cụ thể | `(_, "SOP", _)`, `(1, b, true)`: ưu tiên dùng thay cho guard |
| `@` | `x @ 10..=40`: kiểm tra và giữ giá trị |
| `..` | Bỏ qua phần còn lại, **1 lần** mỗi pattern |

> 🔑 **Ý quan trọng nhất:** đưa càng nhiều điều kiện **vào pattern** càng tốt (giá trị, khoảng, `..`). Compiler kiểm tra được pattern, còn guard thì không.

---

## Bài 57: Tuple matching and Move

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu vì sao `match` có thể **move** một phần tuple, kể cả khi arm không được chọn
- Biết 3 cách tránh: match trên `&tuple`, pattern không bind, `clone`
- Tránh bẫy `_` và `_x`

### 1. Vấn đề: tuple chứa `String`
```rust
let the_date = (String::from("Monday"), String::from("June"), String::from("2023"));
match the_date {
    (day, ..) if day == "Sunday" => println!("It's Sunday"),
    _ => (),
}
println!("{:?}", the_date);
```
```
error[E0382]: borrow of partially moved value: `the_date`
   --- value partially moved here                      (← chữ `day`)
   = note: partial move occurs because `the_date.0` has type `String`,
           which does not implement the `Copy` trait
help: borrow this binding in the pattern to avoid moving the value
```

### 2. ⭐ Vì sao lỗi, dù guard **sai** (hôm nay là Monday)?
- Pattern `(day, ..)` **bind** `the_date.0` vào biến `day` **theo giá trị**, tức là **move** `String`.
- Rust thực ra chỉ move khi arm **thật sự được chọn**: lúc kiểm tra guard, `day` chỉ được **mượn tạm**.
- Nhưng compiler kiểm tra **lúc compile**, mà lúc đó **chưa biết** guard đúng hay sai. Arm **có thể** được chọn, nên sau `match` compiler phải coi như `the_date.0` **có thể đã bị move**.
- Rust chọn cách **bảo thủ**: "có thể đã move" thì coi như đã move, nên **cấm** dùng `the_date` sau đó.

```
              ┌─ arm 1: (day, ..) chọn → the_date.0 MOVE vào day ──┐
match ────────┤                                                    ├──► sau match: the_date.0 = ??? 
              └─ arm 2: _ chọn       → không move gì              ─┘      → compiler: "có thể đã move" ⛔
```

### 3. Cách sửa
**A. Match trên tham chiếu `&the_date`** (cách hiện đại, khuyên dùng):
```rust
match &the_date {
    (day, ..) if day == "Sunday" => ...,    // day: &String (tự động mượn)
    (day, ..) => println!("{day:?}"),
}
println!("{:?}", the_date);                  // ✅ vẫn còn nguyên
```
Khi match trên `&T`, các biến trong pattern **tự động** thành tham chiếu (**default binding mode** / match ergonomics).

**B. Pattern không bind `String`**:
```rust
let the_date2 = ("Sunday".to_string(), 25, "June".to_string());
if let (_, date @ 25, ..) = the_date2 { println!("it's {date}"); }   // ✅ the_date2 còn nguyên
```
- `_`: **không bao giờ bind**, nên không move.
- `date @ 25`: `i32` là **Copy**.
- `..`: bỏ qua, không đụng tới.

**C. `.clone()`**: cách cuối cùng, vì tốn cấp phát heap.

**D. `ref`**: Bài 58.

### 4. ⚠️ Bẫy kinh điển: `_` khác `_x`
```rust
let t = (String::from("payload"), 1);

let (_, n) = t;          // ✅ `_` KHÔNG bind → t còn nguyên
let (_x, _) = t;         // `_x` LÀ biến thật (dấu _ chỉ để tắt warning "unused")
println!("{:?}", t);
// ⛔ error[E0382]: borrow of partially moved value: `t`
```
| Pattern | Bind? | Move `String`? |
|---|---|---|
| `_` | ❌ Không | ❌ Không |
| `_x` | ✅ Có (tên bắt đầu bằng `_`) | ✅ **Có** |
| `..` | ❌ Không | ❌ Không |

> 💡 **Embedded:** khi kiểm tra frame nhận được, hãy **match trên `&rx_frame`** để vẫn còn frame mà log hoặc gửi tiếp:
> ```rust
> let ok = matches!(&rx_frame, (0xA5, payload, _) if payload.starts_with("TEMP"));
> println!("{rx_frame:?}");   // vẫn dùng được
> ```

### 5. 💻 Code đầy đủ
📄 [projects/s11_57_tuple_match_move/src/main.rs](../projects/s11_57_tuple_match_move/src/main.rs) · chạy: `cargo run -q -p s11_57_tuple_match_move`
```rust
//! Section 11 - Bài 57: Tuple matching and Move
//! Chạy: cargo run -q -p s11_57_tuple_match_move
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Ví dụ trong bài giảng: match làm MOVE một phần tuple ──────
    let the_date = (
        String::from("Monday"),
        String::from("June"),
        String::from("2023"),
    );
    // match the_date {
    //     (day, ..) if day == "Sunday" => println!("It's Sunday"),
    //     _ => (),
    // }
    // println!("{:?}", the_date);
    //     ⛔ error[E0382]: borrow of partially moved value: `the_date`
    //        --- value partially moved here
    //        note: partial move occurs because `the_date.0` has type `String`,
    //              which does not implement the `Copy` trait
    //        help: borrow this binding in the pattern to avoid moving the value
    println!("[1] the_date = {the_date:?} (đoạn match ở trên bị comment vì không compile)");

    // ── 2. Cách sửa A: match trên THAM CHIẾU &the_date ──────────────
    match &the_date {
        (day, ..) if day == "Sunday" => println!("[2] It's Sunday"),
        (day, ..) => println!("[2] day = {day:?} : {}", std::any::type_name_of_val(&day)),
    }
    println!("[2] the_date vẫn còn nguyên: {the_date:?}");

    // ── 3. Cách sửa B: pattern KHÔNG bind String (`_`, `..`, Copy) ───
    let the_date2 = ("Sunday".to_string(), 25, "June".to_string());
    // Bài giảng viết bằng match + `_ => ()`; clippy (single_match) khuyên dùng if let — tác dụng như nhau
    if let (_, date @ 25, ..) = the_date2 {
        // `_` không bind, i32 là Copy, `..` bỏ qua → không move gì
        println!("[3] it's {date}");
    }
    println!("[3] the_date2 vẫn dùng được: {the_date2:?}");

    // ── 4. Bẫy: `_` KHÔNG move, nhưng `_x` CÓ move ──────────────────
    let t = (String::from("payload"), 1);
    let (_, n) = t; // `_` = bỏ qua, không đụng tới phần tử
    println!("[4] sau `let (_, n) = t`: t = {t:?}, n = {n}");
    // let (_x, _) = t;
    // println!("{:?}", t);
    //     ⛔ error[E0382]: borrow of partially moved value: `t`   (`_x` là biến thật, chỉ tắt warning unused)

    // ── 5. Cách cuối cùng: clone (tốn bộ nhớ) ───────────────────────
    let (day, ..) = the_date.clone(); // match 1 arm → clippy khuyên viết thành let
    println!("[5] bản clone: day = {day:?}");
    println!("[5] the_date gốc: {the_date:?}");

    // ── 6. Embedded: kiểm tra frame nhận được mà KHÔNG lấy mất buffer ─
    let rx_frame = (0xA5_u8, String::from("TEMP=25.3"), 0x3C_u8); // (header, payload, crc)
    // match trả true/false → clippy khuyên dùng matches! (Bài 33)
    let ok = matches!(&rx_frame, (0xA5, payload, _) if payload.starts_with("TEMP"));
    println!("[6] frame hợp lệ? {ok} · vẫn log được cả frame: {rx_frame:?}");
}
```
**Output:**
```
[1] the_date = ("Monday", "June", "2023") (đoạn match ở trên bị comment vì không compile)
[2] day = "Monday" : &alloc::string::String
[2] the_date vẫn còn nguyên: ("Monday", "June", "2023")
[3] it's 25
[3] the_date2 vẫn dùng được: ("Sunday", 25, "June")
[4] sau `let (_, n) = t`: t = ("payload", 1), n = 1
[5] bản clone: day = "Monday"
[5] the_date gốc: ("Monday", "June", "2023")
[6] frame hợp lệ? true · vẫn log được cả frame: (165, "TEMP=25.3", 60)
```

### 🏋️ Bài tập
**Bài 1:** sửa đoạn sau để in được `user` sau `match`, **không** dùng `clone`:
```rust
let user = (String::from("admin"), 3);
match user { (name, level) if level > 2 => println!("{name} is power user"), _ => () }
println!("{user:?}");
```
- **Lời giải:** `match &user { (name, level) if *level > 2 => println!("{name} is power user"), _ => () }`. Lưu ý `level` giờ là `&i32`, nên so sánh bằng `*level > 2`.

**Bài 2:** đoạn nào compile được?
(a) `let (_, n) = t; println!("{t:?}");`  (b) `let (_s, n) = t; println!("{t:?}");` (với `t: (String, i32)`)
- **Lời giải:** chỉ **(a)**. `_s` bind nên move `String`.

### ❓ Quiz
**Câu 1.** Guard sai lúc chạy, vậy `the_date` có dùng được sau `match` (pattern `(day, ..)`) không?  A. Có  B. Không, compiler kiểm tra bảo thủ
**Câu 2.** `match &t { (s, ..) => ... }` thì `s` có kiểu?  A. `String`  B. `&String`
**Câu 3.** `_` có move giá trị không?  A. Có  B. Không
**Câu 4.** `_x` có move giá trị không?  A. Có  B. Không
**Câu 5.** Pattern `(_, date @ 25, ..)` trên `(String, i32, String)` có move không?  A. Có  B. Không

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Kiểm tra lúc compile: arm có thể được chọn |
| 2 | **B** | Default binding mode |
| 3 | **B** | `_` không bind |
| 4 | **A** | `_x` là biến thật |
| 5 | **B** | `_` không bind, `i32` Copy, `..` bỏ qua |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Lỗi | Pattern bind `String` theo giá trị → **partial move** (`E0382`), kể cả khi guard có thể sai |
| Sửa | `match &tuple` · pattern chỉ dùng `_`, `..`, phần tử Copy · `clone()` · `ref` (Bài 58) |
| Bẫy | `_` không move, `_x` **có** move |

> 🔑 **Ý quan trọng nhất:** muốn **xem** dữ liệu trong `match` mà không lấy mất, hãy **match trên tham chiếu** (`&value`).

---

## Bài 58: ref keyword

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng `ref` / `ref mut` để **mượn** thay vì move khi destructuring
- Phân biệt `ref x` và `&x` khi đứng trong pattern
- Biết cách viết hiện đại: match hoặc destructure trên `&value`

### 1. Sửa lỗi Bài 57 bằng `ref`
```rust
match the_date {
    (ref day, ..) if day == "Sunday" => println!("It's Sunday"),   // day: &String
    _ => (),
}
println!("{:?}", the_date);     // ✅
```
`ref` trong pattern = "**bind bằng tham chiếu**": biến **mượn** giá trị được khớp thay vì lấy quyền sở hữu.

### 2. Destructuring với `let`
```rust
let (x, y, z) = the_date;          // move cả 3 String
println!("{:?}", the_date);
// ⛔ error[E0382]: borrow of partially moved value: `the_date`

let (ref x, ref y, _) = the_date;  // ✅ x, y: &String
let (a, b, _) = &the_date;         // ✅ cách hiện đại, tương đương: a, b: &String
```

### 3. `ref mut`: sửa tại chỗ qua pattern
```rust
let mut log = (String::from("BOOT"), 0_u32);
let (ref mut msg, ref mut count) = log;    // msg: &mut String, count: &mut u32
msg.push_str(" OK");
*count += 1;                               // log = ("BOOT OK", 1)

let (msg, count) = &mut log;               // cách hiện đại tương đương
```

### 4. ⭐ `ref x` khác `&x` (cả hai đều đứng bên trái dấu `=`)
| Pattern | Làm gì | Ví dụ | Kiểu nhận được |
|---|---|---|---|
| `ref r` | **Tạo** tham chiếu tới giá trị | `let ref r = value;` | `r: &i32` |
| `&d` | **Bóc** tham chiếu ra (destructure `&`) | `let &d = &value;` | `d: i32` |

Hai cái **ngược chiều nhau**: `ref` thêm một lớp `&`, còn `&` trong pattern bỏ đi một lớp `&`.

> 🔧 **Clippy:** `let ref r = value;` bị cảnh báo `toplevel_ref_arg`: *"`ref` on an entire `let` pattern is discouraged, take a reference with `&` instead"*. Nên viết `let r = &value;`. Code mẫu giữ lại kèm `#[allow]` để minh họa.

### 5. Khi nào còn cần `ref`?
| Tình huống | Cách viết hiện đại |
|---|---|
| Match / destructure mà không muốn move | `match &value { ... }`, `let (a, b) = &t;` ✅ |
| Cần **trộn**: phần này mượn, phần kia lấy giá trị, trên cùng một giá trị | `let (ref data, ref name, crc) = frame;` (crc là `u16`, Copy) |
| Đọc code cũ (trước 2018) | Sẽ gặp `ref` rất nhiều |

Rust 2018 thêm **match ergonomics** (default binding modes), nên ngày nay **ít khi phải viết `ref`**. Nhưng cần hiểu để đọc code và đọc gợi ý của compiler.

🆚 **So với C:** C không có pattern matching. Gần nhất là lấy con trỏ tới field để khỏi copy struct lớn: `const uint8_t *data = frame.data;` thay vì copy cả mảng. `ref` làm đúng việc đó nhưng an toàn: borrow checker đảm bảo `frame` còn sống trong lúc tham chiếu còn dùng.

> 💡 **Embedded:** frame lớn (`[u8; 64]` + tên + CRC): `let (ref data, ref name, crc) = frame;` **không copy 64 byte**, chỉ lấy tham chiếu, còn `crc` (2 byte) thì copy luôn.

### 6. 💻 Code đầy đủ
📄 [projects/s11_58_ref_keyword/src/main.rs](../projects/s11_58_ref_keyword/src/main.rs) · chạy: `cargo run -q -p s11_58_ref_keyword`
```rust
//! Section 11 - Bài 58: ref keyword
//! Chạy: cargo run -q -p s11_58_ref_keyword
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Sửa lỗi Bài 57 bằng `ref` ────────────────────────────────
    let the_date = (
        String::from("Monday"),
        String::from("June"),
        String::from("2023"),
    );
    match the_date {
        (ref day, ..) if day == "Sunday" => println!("[1] It's Sunday"),
        (ref day, ..) => println!(
            "[1] day = {day:?} : {} (MƯỢN, không move)",
            std::any::type_name_of_val(&day)
        ),
    }
    println!("[1] the_date vẫn dùng được: {the_date:?}");

    // ── 2. Destructuring với let ─────────────────────────────────────
    // let (x, y, z) = the_date;
    // println!("{:?}", the_date);
    //     ⛔ error[E0382]: borrow of partially moved value: `the_date`
    let (ref x, ref y, _) = the_date; // x, y: &String
    println!("[2] let (ref x, ref y, _) → x = {x:?}, y = {y:?}");
    let (a, b, _) = &the_date; // cách hiện đại: destructure THAM CHIẾU → a, b: &String
    println!(
        "[2] let (a, b, _) = &the_date → a = {a:?}, b = {b:?} : {}",
        std::any::type_name_of_val(&a)
    );
    println!("[2] the_date vẫn còn: {the_date:?}");

    // ── 3. `ref mut`: sửa tại chỗ qua pattern ───────────────────────
    let mut log = (String::from("BOOT"), 0_u32);
    {
        let (ref mut msg, ref mut count) = log; // msg: &mut String, count: &mut u32
        msg.push_str(" OK");
        *count += 1;
    }
    println!("[3] sau ref mut: {log:?}");
    let (msg, count) = &mut log; // cách hiện đại tương đương
    msg.push_str(" + WIFI");
    *count += 1;
    println!("[3] sau &mut log: {log:?}");

    // ── 4. `ref x` (bên pattern) vs `&x` (bên pattern) ──────────────
    let value = 5;
    #[allow(clippy::toplevel_ref_arg)] // cố ý: minh họa `ref` ở đầu pattern
    let ref r = value; // r: &i32 — TẠO tham chiếu (clippy: toplevel_ref_arg → nên viết `let r = &value;`)
    let &d = &value; // d: i32  — BÓC tham chiếu ra (destructure &)
    println!(
        "[4] `let ref r = value` → r : {} · `let &d = &value` → d : {}",
        std::any::type_name_of_val(&r),
        std::any::type_name_of_val(&d)
    );

    // ── 5. Embedded: xem frame lớn mà không move ────────────────────
    let frame = ([0x55_u8; 64], String::from("sensor-7"), 0xBEEF_u16);
    let (ref data, ref name, crc) = frame; // data: &[u8; 64] (không copy 64 byte), crc: u16 (Copy)
    println!(
        "[5] {name}: {} byte, byte đầu {:#04X}, crc {crc:#06X} · frame.1 vẫn còn: {:?}",
        data.len(),
        data[0],
        frame.1
    );
}
```
**Output:**
```
[1] day = "Monday" : &alloc::string::String (MƯỢN, không move)
[1] the_date vẫn dùng được: ("Monday", "June", "2023")
[2] let (ref x, ref y, _) → x = "Monday", y = "June"
[2] let (a, b, _) = &the_date → a = "Monday", b = "June" : &alloc::string::String
[2] the_date vẫn còn: ("Monday", "June", "2023")
[3] sau ref mut: ("BOOT OK", 1)
[3] sau &mut log: ("BOOT OK + WIFI", 2)
[4] `let ref r = value` → r : &i32 · `let &d = &value` → d : i32
[5] sensor-7: 64 byte, byte đầu 0x55, crc 0xBEEF · frame.1 vẫn còn: "sensor-7"
```

### 🏋️ Bài tập
**Bài 1:** cho `let cfg = (String::from("wifi"), String::from("secret"));`. In cả 2 phần tử bằng destructuring **2 cách** (`ref` và `&`), rồi in lại `cfg`.
- **Lời giải:** `let (ref ssid, ref pass) = cfg;` và `let (ssid2, pass2) = &cfg;`. Sau đó `println!("{cfg:?}")` vẫn chạy.

**Bài 2:** thêm hậu tố `"_v2"` vào phần tử đầu của `let mut fw = (String::from("app"), 1_u8);` và tăng phần tử thứ hai lên 1, dùng `ref mut`.
- **Lời giải:** `{ let (ref mut name, ref mut ver) = fw; name.push_str("_v2"); *ver += 1; } // fw = ("app_v2", 2)`.

### ❓ Quiz
**Câu 1.** `let (ref a, _) = t;` (t: `(String, i32)`) thì `a` có kiểu?  A. `String`  B. `&String`
**Câu 2.** `let &d = &5;` thì `d` có kiểu?  A. `&i32`  B. `i32`
**Câu 3.** Cách hiện đại tương đương `let (ref a, ref b) = t;`?  A. `let (a, b) = &t;`  B. `let (&a, &b) = t;`
**Câu 4.** Clippy nói gì về `let ref r = x;`?  A. Không sao  B. `toplevel_ref_arg`: nên viết `let r = &x;`
**Câu 5.** `ref mut` dùng để?  A. Mượn và sửa tại chỗ qua pattern  B. Copy

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `ref` tạo tham chiếu |
| 2 | **B** | `&` trong pattern bóc tham chiếu |
| 3 | **A** | Match ergonomics |
| 4 | **B** | Đã chạy clippy |
| 5 | **A** | `&mut` qua pattern |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `ref x` | Bind bằng `&`: mượn thay vì move |
| `ref mut x` | Bind bằng `&mut`: sửa tại chỗ |
| `&x` trong pattern | Ngược lại: bóc tham chiếu |
| Hiện đại | `match &v`, `let (a, b) = &t;` (match ergonomics) |

> 🔑 **Ý quan trọng nhất:** muốn "nhìn" vào bên trong mà không lấy mất thì **mượn**: hoặc `&value`, hoặc `ref` trong pattern.

---

## Bài 59: Exercise-diy-9: Sắp xếp tuple

> 📝 Code: [exercises/s11_59_diy9_sort_tuples/src/main.rs](../exercises/s11_59_diy9_sort_tuples/src/main.rs) · chạy: `cargo run -q -p s11_59_diy9_sort_tuples` · test: `cargo test -p s11_59_diy9_sort_tuples`
> Lời giải của khóa: `niekiran-Rust/solutions/exercise-diy-9`

### 1. Đề bài
Sắp xếp các tuple `(fruit-name, price, quantity)` **tăng dần**. Ưu tiên: **fruit-name > price > quantity**.

| Input | Expected output |
|---|---|
| `Mango-us,50,80` | `("Blackberry", 20, 90)` |
| `Mango-uk,50,80` | `("Blueberry", 17, 91)` |
| `Orange,19,80` | `("Blueberry", 17, 93)` |
| `Blackberry,20,90` | `("Blueberry", 21, 85)` |
| `Blueberry,17,91` | `("Mango-uk", 50, 80)` |
| `Blueberry,17,93` | `("Mango-us", 50, 80)` |
| `Blueberry,21,85` | `("Orange", 19, 80)` |

Gợi ý của đề: tuple so sánh theo thứ tự từ điển · dùng **bubble sort** · so sánh phần tử `i` với `i+1` rồi đổi chỗ bằng `slice::swap()`.

### 2. Kiến thức cần dùng
- **So sánh tuple theo thứ tự từ điển** (Bài 56): `(name, price, qty)` so `name` trước, bằng nhau mới so `price`, rồi mới tới `qty`. **Đúng y** thứ tự ưu tiên của đề, nên không cần viết so sánh từng field.
- Mảng tuple: `[(&str, i32, i32); 7]` (Bài 17).
- `slice::swap(i, j)` (Bài 31): đổi chỗ 2 phần tử, nhận `&mut self`.

**Bubble sort:**
```
Lượt 1: so từng cặp kề nhau, sai thứ tự thì đổi → phần tử LỚN NHẤT "nổi" về cuối
[M-us, M-uk, Or, Bk, Bu17-91, Bu17-93, Bu21]
 └─swap─┘   ...                      →  ... , Orange   (Orange về cuối)
Lượt 2: lặp lại cho phần còn lại  → ...
```

### 3. Lời giải
Khung đề dùng biến `len` nhưng **chưa khai báo**, nên phải thêm `let len = fruits_data.len();`.
```rust
let len = fruits_data.len();
for _ in 0..len {
    for i in 0..len - 1 {
        if fruits_data[i] > fruits_data[i + 1] {     // so sánh CẢ tuple
            fruits_data.swap(i, i + 1);
        }
    }
}
for f in &fruits_data {
    println!("{f:?}");
}
```

**Code đầy đủ** (gồm bản tối ưu, `sort()`, và test):
```rust
//! Section 11 - Bài 59: Exercise-diy-9 — Sắp xếp tuple (fruit-name, price, quantity)
//!
//! Ưu tiên: fruit-name > price > quantity (tăng dần).
//! Chạy:      cargo run -q -p s11_59_diy9_sort_tuples
//! Chạy test: cargo test -p s11_59_diy9_sort_tuples

type Fruit<'a> = (&'a str, i32, i32);

/// Lời giải theo gợi ý của đề: bubble sort + so sánh tuple + slice::swap()
fn bubble_sort(fruits_data: &mut [Fruit]) {
    let len = fruits_data.len(); // khung đề dùng `len` nhưng chưa khai báo
    // vòng ngoài: số lượt duyệt
    for _ in 0..len {
        // vòng trong: so sánh cặp kề nhau, sai thứ tự thì đổi chỗ
        for i in 0..len - 1 {
            if fruits_data[i] > fruits_data[i + 1] {
                // so sánh tuple theo thứ tự từ điển (Bài 56)
                fruits_data.swap(i, i + 1);
            }
        }
    }
}

/// Bổ sung: bubble sort tối ưu — bỏ phần cuối đã đúng chỗ + dừng sớm
fn bubble_sort_optimized(data: &mut [Fruit]) -> usize {
    let mut passes = 0;
    let len = data.len();
    for pass in 0..len {
        let mut swapped = false;
        for i in 0..len - 1 - pass {
            // sau mỗi lượt, phần tử lớn nhất đã "nổi" về cuối
            if data[i] > data[i + 1] {
                data.swap(i, i + 1);
                swapped = true;
            }
        }
        passes += 1;
        if !swapped {
            break; // không đổi chỗ lần nào → đã sắp xong
        }
    }
    passes
}

fn input() -> [Fruit<'static>; 7] {
    [
        ("Mango-us", 50, 80),
        ("Mango-uk", 50, 80),
        ("Orange", 19, 80),
        ("Blackberry", 20, 90),
        ("Blueberry", 17, 91),
        ("Blueberry", 17, 93),
        ("Blueberry", 21, 85),
    ]
}

fn main() {
    let mut fruits_data = input();
    bubble_sort(&mut fruits_data);
    for f in &fruits_data {
        println!("{f:?}");
    }

    let mut opt = input();
    let passes = bubble_sort_optimized(&mut opt);
    println!("--- bản tối ưu: {passes} lượt thay vì {} lượt", opt.len());

    let mut idiomatic = input();
    idiomatic.sort(); // tuple (&str, i32, i32) có Ord → sort() trực tiếp
    println!("--- sort() cho cùng kết quả? {}", idiomatic == fruits_data);

    let mut by_price = input();
    by_price.sort_by_key(|f| f.1); // chỉ theo giá (stable: giá bằng nhau giữ thứ tự cũ) · tương đương sort_by(|a, b| a.1.cmp(&b.1))
    println!("--- sort_by_key giá: {:?}", by_price.map(|f| (f.0, f.1)));

    println!(
        "--- \"Mango-uk\" < \"Mango-us\"? {} ('k' = {:#X} < 's' = {:#X}) · \"apple\" < \"Banana\"? {} ('a' = {:#X} > 'B' = {:#X})",
        "Mango-uk" < "Mango-us",
        b'k',
        b's',
        "apple" < "Banana",
        b'a',
        b'B'
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXPECTED: [Fruit<'static>; 7] = [
        ("Blackberry", 20, 90),
        ("Blueberry", 17, 91),
        ("Blueberry", 17, 93),
        ("Blueberry", 21, 85),
        ("Mango-uk", 50, 80),
        ("Mango-us", 50, 80),
        ("Orange", 19, 80),
    ];

    #[test]
    fn bubble_sort_matches_expected_output() {
        let mut d = input();
        bubble_sort(&mut d);
        assert_eq!(EXPECTED, d);
    }

    #[test]
    fn optimized_and_std_sort_agree() {
        let mut a = input();
        let mut b = input();
        bubble_sort_optimized(&mut a);
        b.sort();
        assert_eq!(a, b);
        assert_eq!(EXPECTED, a);
    }

    #[test]
    fn already_sorted_needs_one_pass() {
        let mut d = EXPECTED;
        assert_eq!(1, bubble_sort_optimized(&mut d));
    }
}
```
**Output:**
```
("Blackberry", 20, 90)
("Blueberry", 17, 91)
("Blueberry", 17, 93)
("Blueberry", 21, 85)
("Mango-uk", 50, 80)
("Mango-us", 50, 80)
("Orange", 19, 80)
--- bản tối ưu: 4 lượt thay vì 7 lượt
--- sort() cho cùng kết quả? true
--- sort_by_key giá: [("Blueberry", 17), ("Blueberry", 17), ("Orange", 19), ("Blackberry", 20), ("Blueberry", 21), ("Mango-us", 50), ("Mango-uk", 50)]
--- "Mango-uk" < "Mango-us"? true ('k' = 0x6B < 's' = 0x73) · "apple" < "Banana"? false ('a' = 0x61 > 'B' = 0x42)
```
**Test:**
```
running 3 tests
test tests::already_sorted_needs_one_pass ... ok
test tests::bubble_sort_matches_expected_output ... ok
test tests::optimized_and_std_sort_agree ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### 4. Giải thích thêm (bổ sung)
- **Vì sao `"Mango-uk" < "Mango-us"`?** Chuỗi được so **từng byte**: `"Mango-u"` giống nhau, tới `'k'` (0x6B) < `'s'` (0x73).
- **Chữ hoa đứng trước chữ thường** (theo mã ASCII): `"apple" < "Banana"` là **false**, vì `'a'` (0x61) > `'B'` (0x42).
- **Bubble sort tối ưu:**
  - Sau lượt thứ k, k phần tử cuối đã đúng chỗ, nên vòng trong chỉ cần chạy tới `len - 1 - pass`.
  - Nếu cả một lượt **không đổi chỗ** lần nào thì dừng sớm.
  - Với dữ liệu này: **4 lượt thay vì 7**. Mảng đã sắp sẵn chỉ cần **1 lượt** (có test kiểm tra).
- **Cách Rust "chuẩn":** `fruits_data.sort();`. Tuple `(&str, i32, i32)` có `Ord` nên sắp được trực tiếp, nhanh hơn bubble sort O(n²) rất nhiều. Test xác nhận cho cùng kết quả.
- **`sort_by_key(|f| f.1)`**: chỉ sắp theo giá. `sort` là **stable**: các phần tử bằng nhau **giữ thứ tự cũ** (hai dòng `Mango` có giá 50 giữ nguyên thứ tự `us`, `uk` như input).

🆚 **So với C:** `qsort(arr, n, sizeof arr[0], cmp)`, và bạn phải **tự viết** hàm `cmp` so từng field: `strcmp` tên, rồi giá, rồi số lượng, kèm ép kiểu `void*`. Rust: tuple tự so sánh được, gọi `.sort()` là xong.

### ❓ Quiz
**Câu 1.** `("Blueberry", 17, 93) > ("Blueberry", 17, 91)`?  A. true  B. false
**Câu 2.** Thiếu `let len = ...` thì khung đề báo lỗi gì?  A. Không lỗi  B. `cannot find value 'len'`
**Câu 3.** Có thể thay bubble sort bằng gì?  A. `fruits_data.sort()`  B. Không thể

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | 2 phần tử đầu bằng nhau, 93 > 91 |
| 2 | **B** | Biến chưa khai báo (`E0425`) |
| 3 | **A** | Tuple các phần tử có `Ord` nên có `Ord` |

---

## Bài 60: Exercise-diy-10: Refactor if-else thành match tuple

> 📝 Code: [exercises/s11_60_diy10_tuple_match/src/main.rs](../exercises/s11_60_diy10_tuple_match/src/main.rs) · chạy: `cargo run -q -p s11_60_diy10_tuple_match` · test: `cargo test -p s11_60_diy10_tuple_match`
> Lời giải của khóa: `niekiran-Rust/solutions/exercise-diy-10`

### 1. Đề bài
Refactor hàm dùng **if-else-if ladder** sau thành `match` trên tuple `(mode, status)`:
```rust
fn execute_command_original(mode: &str, status: &str) {
    if mode == "admin" && status == "active" {
        println!("Admin privileges granted. Executing active command.");
    } else if (mode == "normal" && status == "pending") || (mode == "normal" && status == "active") {
        println!("Normal operation. Execute pending or active commands.");
    } else if mode == "maintenance" && status == "complete" {
        println!("System maintenance complete. Ready for normal operation.");
    } else {
        println!("No action needed or invalid mode/status.");
    }
}
```
`main` gọi bản refactor với `("admin","active")`, `("normal","pending")`, `("maintenance","complete")`, `("admin","pending")`.

### 2. Kiến thức cần dùng
- Gom 2 biến thành **tuple** `(mode, status)` rồi `match` (Bài 33, 56).
- **Or-pattern `|`** (Bài 33), dùng được **lồng bên trong** tuple: `("normal", "pending" | "active")`.
- `_` cho trường hợp còn lại.

### 3. Lời giải
```rust
fn execute_command_refactored(mode: &str, status: &str) {
    match (mode, status) {
        ("admin", "active") => println!("Admin privileges granted. Executing active command."),
        ("normal", "pending" | "active") => println!("Normal operation. Execute pending or active commands."),
        // tương đương: ("normal", "pending") | ("normal", "active") => ...
        ("maintenance", "complete") => println!("System maintenance complete. Ready for normal operation."),
        _ => println!("No action needed or invalid mode/status."),
    }
}
```
So với bản if-else: **mỗi dòng là một trường hợp**, đọc như một **bảng tra**. Không còn lặp lại `mode == ... && status == ...`.

**Chứng minh 2 bản giống nhau bằng test** (bổ sung): tách logic thành hàm trả về `&'static str`, rồi test **mọi tổ hợp** của `{admin, normal, maintenance, guest} × {active, pending, complete, x}`. Hàm in ra màn hình giữ nguyên API của đề.
```rust
//! Section 11 - Bài 60: Exercise-diy-10 — Refactor if-else-if ladder thành match trên tuple
//!
//! Chạy:      cargo run -q -p s11_60_diy10_tuple_match
//! Chạy test: cargo test -p s11_60_diy10_tuple_match

/// Logic GỐC (if-else-if ladder), tách ra trả về &'static str để test được
fn message_original(mode: &str, status: &str) -> &'static str {
    if mode == "admin" && status == "active" {
        "Admin privileges granted. Executing active command."
    } else if (mode == "normal" && status == "pending") || (mode == "normal" && status == "active")
    {
        "Normal operation. Execute pending or active commands."
    } else if mode == "maintenance" && status == "complete" {
        "System maintenance complete. Ready for normal operation."
    } else {
        "No action needed or invalid mode/status."
    }
}

/// Lời giải: match trên tuple (mode, status)
fn message_refactored(mode: &str, status: &str) -> &'static str {
    match (mode, status) {
        ("admin", "active") => "Admin privileges granted. Executing active command.",
        ("normal", "pending" | "active") => "Normal operation. Execute pending or active commands.",
        // tương đương: ("normal", "pending") | ("normal", "active") => ...
        ("maintenance", "complete") => "System maintenance complete. Ready for normal operation.",
        _ => "No action needed or invalid mode/status.",
    }
}

/// Giữ API của đề: hàm in ra màn hình
fn execute_command_original(mode: &str, status: &str) {
    println!("{}", message_original(mode, status));
}

fn execute_command_refactored(mode: &str, status: &str) {
    println!("{}", message_refactored(mode, status));
}

fn main() {
    execute_command_refactored("admin", "active");
    execute_command_refactored("normal", "pending");
    execute_command_refactored("maintenance", "complete");
    execute_command_refactored("admin", "pending");
    print!("(original, để đối chiếu) ");
    execute_command_original("admin", "pending");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refactored_equals_original_for_all_combinations() {
        let modes = ["admin", "normal", "maintenance", "guest"];
        let statuses = ["active", "pending", "complete", "x"];
        for mode in modes {
            for status in statuses {
                assert_eq!(
                    message_original(mode, status),
                    message_refactored(mode, status),
                    "khác nhau ở ({mode}, {status})"
                );
            }
        }
    }
}
```
**Output:**
```
Admin privileges granted. Executing active command.
Normal operation. Execute pending or active commands.
System maintenance complete. Ready for normal operation.
No action needed or invalid mode/status.
(original, để đối chiếu) No action needed or invalid mode/status.
```
**Test** (16 tổ hợp đều giống nhau):
```
running 1 test
test tests::refactored_equals_original_for_all_combinations ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### 4. 🆚 So với C và góc nhìn embedded
- C không `switch` được trên chuỗi, nên phải viết chuỗi `if (strcmp(mode, "admin") == 0 && strcmp(status, "active") == 0)`. Rust `match` trên `&str` cũng **so sánh chuỗi** lúc chạy, nhưng code gọn và rõ hơn nhiều.
- 💡 **Embedded: bảng chuyển trạng thái** của state machine chính là `match (state, event)`:
  ```rust
  match (state, event) {
      (Idle, ButtonPress)    => Running,
      (Running, Timeout)     => Idle,
      (Running, Fault)       => Error,
      (s, _)                 => s,       // các trường hợp khác: giữ nguyên trạng thái
  }
  ```
  Khi học **enum**, `state` và `event` sẽ là enum thay vì chuỗi. Lúc đó compiler kiểm tra **exhaustive**, có khi không cần tới `_`: thêm trạng thái mới mà quên xử lý là **lỗi compile**.

### ❓ Quiz
**Câu 1.** `("normal", "pending" | "active")` tương đương?  A. `("normal", "pending") | ("normal", "active")`  B. `("normal" | "pending", "active")`
**Câu 2.** `("admin", "pending")` rơi vào arm nào?  A. arm admin  B. `_`
**Câu 3.** Làm sao chắc bản refactor giống hệt bản gốc?  A. Đọc kỹ  B. Viết test so sánh mọi tổ hợp đầu vào

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Or-pattern lồng trong tuple |
| 2 | **B** | Arm admin chỉ khớp `"active"` |
| 3 | **B** | Refactor + test = an toàn (Section 5) |

---

## 🏁 Tổng kết Section 11: Tuples

| Chủ đề | Nhớ gì |
|---|---|
| Tuple | `(a, b, c)`, các phần tử khác kiểu được · in bằng `{:?}` · không có tên field · không iterate được |
| Truy cập | `.0 .1` (index là hằng số) · destructuring `let (x, y) = t;` · `_` bỏ qua · `..` bỏ qua phần còn lại |
| Copy/Move | Phần tử Copy được copy · phần tử `String`... bị move → **partial move** (`E0382`) |
| Hàm | Trả nhiều giá trị `-> (A, B)` · sửa qua `&mut (A, B)`, tự dereference |
| Đặc biệt | `()` = unit · `(5,)` = 1 phần tử · layout **không** cố định (dùng `#[repr(C)] struct` cho phần cứng) |
| So sánh | Thứ tự từ điển, từ phần tử 0 · `.sort()` dùng được khi các phần tử có `Ord` |
| Pattern | Giá trị cụ thể `(_, "SOP", _)` · guard `if` (không tính exhaustiveness) · `x @ 10..=40` · `..` (1 lần) · or-pattern lồng `("normal", "a" \| "b")` |
| Match & move | Pattern bind theo giá trị → move (compiler kiểm tra bảo thủ) · `_` không move, `_x` **có** |
| Tránh move | `match &value` / `let (a, b) = &t;` (match ergonomics) · `ref` / `ref mut` · `clone()` cuối cùng |
| Dùng khi | Gom dữ liệu liên quan · trả nhiều giá trị · truyền nhiều tham số · gọn hơn struct cho dữ liệu tạm · sẽ gặp trong enum: `Some((index, item))` |

> 🔑 **Chốt section:** tuple là **struct không tên**: nhẹ, tiện cho dữ liệu tạm và giá trị trả về. Pattern matching trên tuple biến chuỗi `if-else` thành **bảng tra rõ ràng**. Muốn đọc mà không lấy mất dữ liệu thì **mượn** (`&value` / `ref`). Phần tiếp theo: **struct**, với field có tên và layout kiểm soát được.

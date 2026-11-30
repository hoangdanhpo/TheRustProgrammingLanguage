# Section 10: Loops

> Slide: `rust-part-1-...pdf` trang 219–232 (phần "9) Loops" trong mục lục PDF; số section trên Udemy lớn hơn 1).

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 50 | Loop statements in Rust | [Bài 50](#bài-50-loop-statements-in-rust) | [s10_50_loops](../projects/s10_50_loops/src/main.rs) |
| 51 | Different ways of Iteration using for..in loop | [Bài 51](#bài-51-different-ways-of-iteration-using-forin-loop) | [s10_51_for_iteration](../projects/s10_51_for_iteration/src/main.rs) |
| 52 | Solution | [Bài 52](#bài-52-solution-thay-số--10-bằng-0) | [s10_52_solution](../projects/s10_52_solution/src/main.rs) |
| 53 | while and while let loops | [Bài 53](#bài-53-while-and-while-let-loops) | [s10_53_while](../projects/s10_53_while/src/main.rs) |
| 54 | Exercise-diy-8 | [Bài 54](#bài-54-exercise-diy-8-palindrome) | [s10_54_diy8_palindrome](../exercises/s10_54_diy8_palindrome/src/main.rs) |

➡️ [Tổng kết Section 10](#-tổng-kết-section-10-loops)

---

## Bài 50: Loop statements in Rust

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết 4 loại vòng lặp: `loop`, `while`, `while let`, `for .. in`
- Dùng `loop` + `break` và **`break` trả về giá trị** (loop là expression)
- Dùng **label** (`'outer:`) để `break` / `continue` vòng lặp bên ngoài
- Dùng `for .. in` với range, `step_by`, mảng, và hiểu vì sao `&str` phải gọi `.chars()`

### 1. Bốn loại vòng lặp
| Vòng lặp | Dùng khi | C tương đương |
|---|---|---|
| `loop { }` | Lặp **vô hạn** đến khi gặp `break` | `while (1) { }` / `for (;;) { }` |
| `while cond { }` | Lặp khi điều kiện (bool) còn đúng | `while (cond) { }` |
| `while let PAT = EXPR { }` | Lặp khi pattern còn khớp | (không có) |
| `for x in collection { }` | Duyệt từng phần tử của thứ **implement `Iterator`** | `for (i = 0; i < n; i++)` |

### 2. `loop` và `break`
```rust
let mut i = 0;
loop {
    if i == 3 {
        break;          // thoát loop NGAY, chạy tiếp lệnh sau loop
    }
    i += 1;
}
```
Không có `break` → **vòng lặp vô hạn**.

> 💡 **Embedded:** chương trình firmware thường **không bao giờ return**. Đó chính là `loop {}`:
> ```rust
> #[entry]                      // cortex-m-rt: điểm vào của firmware
> fn main() -> ! {              // `!` = kiểu "never": hàm KHÔNG BAO GIỜ trả về
>     init_hardware();
>     loop {                    // super loop, giống while(1) trong main() của C
>         read_sensors();
>         update_outputs();
>     }
> }
> ```
> Kiểu trả về `!` (never type) giúp compiler **kiểm tra** hàm thật sự không thoát. Viết `while true {}` thì Rust cũng cảnh báo, khuyên dùng `loop`.

### 3. ⭐ `break` trả về giá trị: loop là EXPRESSION
Giống `if`/`match` (Bài 20, 32), **loop cũng là expression**:
```rust
let mut i = 0;
let result = loop {
    if i == 3 {
        break i * 2;    // giá trị của cả khối loop = 6
    }
    i += 1;
};                      // `;` kết thúc câu lệnh `let`
println!("result = {}", result);   // 6
```

Trong hàm (slide 224): `loop` là expression cuối cùng nên giá trị `break` cũng là giá trị trả về của hàm:
```rust
fn find_index_of_first_even_number(numbers: &[i32]) -> Option<usize> {
    let mut index = 0;
    loop {
        if index >= numbers.len() {
            break None;              // không tìm thấy
        }
        if numbers[index] % 2 == 0 {
            break Some(index);       // tìm thấy ở vị trí index
        }
        index += 1;
    }
}
// [1, 3, 5, 8, 9] → Some(3) · [1, 3, 5] → None
```
(`Option` = `Some(giá_trị)` hoặc `None`: học kỹ sau.)

🆚 **So với C:** C không có "break kèm giá trị". Phải dùng biến tạm + `break`, hoặc `goto`/`return`.

> 💡 **Embedded: chờ có giới hạn thời gian** (bổ sung):
> ```rust
> let mut tries = 0;
> let ready = loop {
>     if status_reg_ready() { break true; }   // thiết bị sẵn sàng
>     tries += 1;
>     if tries >= 1000 { break false; }       // timeout → không treo máy
> };
> ```

### 4. ⭐ Label: thoát nhiều vòng lặp lồng nhau
Mọi vòng lặp (`loop`, `while`, `for`) đều có thể gắn **label**: `'tên:` (dấu nháy đơn + tên + dấu hai chấm).

Slide 225:
```rust
let result = 'outer: loop {
    println!("Outer loop");
    'inner: loop {
        println!("Inner loop-1");
        loop {
            println!("Inner loop-2");
            break 'outer 20;        // thoát THẲNG ra 'outer, kèm giá trị 20
        } // inner-2 loop ends
    } // inner-1 loop ends
}; // outer loop ends
println!("Exited outer loop with result = {}", result);   // 20
```
```
'outer: loop ─────────────────────────────────┐
│ 'inner: loop ─────────────────────────────┐ │
│ │ loop ────────────────────────────────┐  │ │
│ │ │ break;          → thoát vòng này   │  │ │   (về 'inner)
│ │ │ break 'inner;   → thoát 'inner ────┼──┘ │   (về 'outer)
│ │ │ break 'outer 20;→ thoát 'outer ────┼────┴──► result = 20
│ │ └──────────────────────────────────── ┘
```
- `break` **không có label**: chỉ thoát vòng **trong cùng**.
- `break 'label`: thoát vòng có label đó.
- `break 'label value`: thoát **và** trả giá trị (chỉ với `loop`).
- `continue 'label`: bỏ phần còn lại, sang **vòng tiếp theo** của vòng có label:
  ```rust
  'rows: for row in 0..3 {
      for col in 0..3 {
          if col > row { continue 'rows; }   // sang hàng tiếp theo
          print!("({row},{col}) ");
      }
  }
  // (0,0) (1,0) (1,1) (2,0) (2,1) (2,2)
  ```

> 🔧 **Clippy:** code của slide 225 bị clippy báo **lỗi** (mức `deny`) `never_loop`: "this loop never actually loops", vì mỗi vòng chỉ chạy đúng 1 lần. Rustc cũng cảnh báo `unused_labels` vì `'inner` không được dùng. Trong code mẫu tôi giữ nguyên ví dụ và thêm `#[allow(clippy::never_loop, unused_labels)]`.

🆚 **So với C:** C không có label cho vòng lặp. Thoát nhiều tầng phải dùng **cờ** hoặc **`goto`**:
```c
for (r = 0; r < ROWS; r++)
    for (c = 0; c < COLS; c++)
        if (key_pressed(r, c)) goto found;   // C: goto
found: ...
```
> 💡 **Embedded: quét bàn phím ma trận** (bổ sung):
> ```rust
> let key = 'scan: loop {
>     for row in 0..4 {
>         for col in 0..4 {
>             if is_pressed(row, col) { break 'scan Some((row, col)); }
>         }
>     }
>     break None;   // không phím nào được nhấn
> };
> ```

### 5. `for .. in`
```
for element in collection {
    // chạy 1 lần cho MỖI phần tử
}
```
- `element`: biến lặp, nhận từng phần tử. Chỉ sống trong thân `for`.
- `collection`: mảng, vector, **range**, hoặc **bất cứ thứ gì implement trait `Iterator`**.
- `for` cũng gắn label được. Nhưng **không** `break` kèm giá trị:
  ```rust
  let r = for i in 0..5 { if i == 3 { break i; } };
  // ⛔ error[E0571]: `break` with value from a `for` loop
  //    help: use `break` on its own without a value inside this `for` loop
  ```
  Lý do: `for` có thể chạy **0 lần** (collection rỗng), nên không có gì đảm bảo luôn có giá trị.

**Range** (đã gặp ở slice, Bài 30):
| Range | Giá trị | Ví dụ |
|---|---|---|
| `2..5` | 2, 3, 4 (không gồm 5) | |
| `2..=5` | 2, 3, 4, 5 | slide 227 |
| `-5..=5` | -5 .. 5 | |
| `0..` | 0, 1, 2, ... không có điểm dừng | slide 227: phải tự `break` |
| `(0..=20).step_by(4)` | 0, 4, 8, 12, 16, 20 | **phải có ngoặc** |

```rust
0..=100.step_by(2)
// ⛔ error[E0689]: can't call method `step_by` on type `{integer}`
//    help: you must surround the range in parentheses to call its `step_by` function
```
Không có ngoặc thì Rust hiểu là `0..=(100.step_by(2))`, tức gọi `step_by` trên số 100.

⚠️ **Range mở chạy tới giới hạn kiểu** (đã chạy thử bản debug):
```rust
for i in (i32::MAX - 5).. { println!("{i}"); }
```
```
2147483642
...
2147483646
thread 'main' panicked at ...\core\src\iter\range.rs:548:1:
attempt to add with overflow
```
In tới `i32::MAX - 1` rồi **panic** khi tăng tiếp. Không quay vòng về số âm. (Theo tài liệu `RangeFrom`: hành vi tuân theo cấu hình kiểm tra tràn số, tức panic ở debug và quay vòng ở release. Tôi không chạy bản release vì sẽ lặp mãi.)

### 6. `for` với mảng và chuỗi: nghĩ theo "Iterator"
**Mảng duyệt trực tiếp được**, vì mảng implement `IntoIterator`:
```rust
let array = [1, 2, 3];
for i in array { print!("{i} "); }    // 1 2 3
```

**`&str` thì KHÔNG**:
```rust
let message = "Hello World";
for c in message { ... }
// ⛔ error[E0277]: `&str` is not an iterator
//    = help: the trait `Iterator` is not implemented for `&str`
```
Phải gọi method **trả về iterator**: `.chars()` trả về struct `Chars` (implement `Iterator`):
```rust
let mut count = 0;
for c in message.chars() {
    if c == 'l' { count += 1; }
}
// 'l' xuất hiện 3 lần trong "Hello World"
```
Vì sao chuỗi không duyệt thẳng được? Duyệt theo **byte** (`.bytes()`) hay theo **ký tự** (`.chars()`)? Với UTF-8 (Bài 40), hai cách cho kết quả khác nhau, nên Rust bắt bạn **chọn rõ**.

**Iterator hoạt động thế nào** (slide 229–230): mỗi vòng `for` gọi `next()`, nhận `Some(phần_tử)`. Khi `next()` trả `None` thì `for` dừng:
```rust
let words = ["hello", "world", "how", "are", "you"];
let mut iterator = words.iter();
println!("{:?}", iterator);        // Iter(["hello", "world", "how", "are", "you"])
let first = iterator.next();
println!("{:?}", first);           // Some("hello")
println!("{:?}", iterator);        // Iter(["world", "how", "are", "you"])
```
(Chi tiết 3 cách duyệt: by value / `&` / `&mut` ở Bài 51.)

### 7. 💻 Code đầy đủ
📄 [projects/s10_50_loops/src/main.rs](../projects/s10_50_loops/src/main.rs) · chạy: `cargo run -q -p s10_50_loops`

```rust
//! Section 10 - Bài 50: Loop statements in Rust
//! Chạy: cargo run -q -p s10_50_loops
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. loop + break ──────────────────────────────────────────────
    let mut i = 0;
    loop {
        // không có break → lặp vô hạn (giống while(1) / for(;;) trong C)
        if i == 3 {
            break; // thoát loop, chạy tiếp lệnh SAU loop
        }
        print!("[1] i = {i}  ");
        i += 1;
    }
    println!("→ thoát loop khi i = {i}");

    // ── 2. loop là EXPRESSION: break trả về giá trị ──────────────────
    let mut i = 0;
    let result = loop {
        if i == 3 {
            break i * 2; // giá trị của cả khối loop
        }
        i += 1;
    }; // `;` này kết thúc câu lệnh `let`
    println!("[2] result = {result}");

    // break trả giá trị trong hàm (slide 224)
    let numbers = [1, 3, 5, 8, 9];
    println!(
        "[2] index của số chẵn đầu tiên trong {numbers:?} = {:?}",
        find_index_of_first_even_number(&numbers)
    );
    println!(
        "[2] với [1, 3, 5]: {:?}",
        find_index_of_first_even_number(&[1, 3, 5])
    );

    // ── 3. Label: break / continue vòng lặp NGOÀI ────────────────────
    // Code y hệt slide 225. Clippy báo LỖI (deny) `never_loop` vì mỗi vòng chỉ chạy 1 lần,
    // rustc báo `unused_labels` vì 'inner không được dùng → cố ý tắt để giữ ví dụ
    #[allow(clippy::never_loop, unused_labels)]
    let result = 'outer: loop {
        println!("[3] Outer loop");
        'inner: loop {
            println!("[3]   Inner loop-1");
            loop {
                println!("[3]     Inner loop-2");
                break 'outer 20; // thoát thẳng ra 'outer, kèm giá trị
            } // inner-2 loop ends
        } // inner-1 loop ends
    }; // outer loop ends
    println!("[3] Exited outer loop with result = {result}");

    // continue 'label: bỏ phần còn lại, sang vòng tiếp theo của vòng NGOÀI
    'rows: for row in 0..3 {
        for col in 0..3 {
            if col > row {
                continue 'rows; // sang hàng tiếp theo
            }
            print!("({row},{col}) ");
        }
    }
    println!("← tam giác dưới (continue 'rows)");

    // ── 4. for .. in với range ───────────────────────────────────────
    print!("[4] 2..=5   :");
    for i in 2..=5 {
        print!(" {i}"); // i: i32, chỉ sống trong thân for
    }
    println!();

    print!("[4] -5..=5  :");
    for i in -5..=5 {
        print!(" {i}");
    }
    println!();

    print!("[4] 0..   (break 'outer ở 10):");
    'outer: for i in 0.. {
        print!(" {i}");
        if i == 10 {
            break 'outer; // for KHÔNG được break kèm giá trị
        }
    }
    println!();
    // let r = for i in 0..5 { if i == 3 { break i; } };
    //     ⛔ error[E0571]: `break` with value from a `for` loop

    print!("[4] (0..=20).step_by(4):");
    for i in (0..=20).step_by(4) {
        // 0..=20.step_by(4)
        //     ⛔ error[E0689]: can't call method `step_by` on type `{integer}`
        //        help: you must surround the range in parentheses
        print!(" {i}");
    }
    println!();

    // ── 5. for với mảng: mảng duyệt trực tiếp được (IntoIterator) ────
    let array = [1, 2, 3];
    print!("[5] for i in array:");
    for i in array {
        print!(" {i}");
    }
    println!();

    // ── 6. &str KHÔNG duyệt trực tiếp được → .chars() ────────────────
    let message = "Hello World";
    let target_char = 'l';
    let mut count = 0;
    // for c in message { }
    //     ⛔ error[E0277]: `&str` is not an iterator
    for c in message.chars() {
        if c == target_char {
            count += 1;
        }
    }
    println!("[6] '{target_char}' xuất hiện {count} lần trong \"{message}\"");

    // ── 7. Iterator: next() trả Some(..) rồi None → for dừng ─────────
    let words = ["hello", "world", "how", "are", "you"];
    let mut iterator = words.iter();
    println!("[7] {iterator:?}");
    let first = iterator.next();
    println!("[7] next() = {first:?}");
    println!("[7] {iterator:?}");
}

/// Trả về Some(index) của số chẵn đầu tiên, None nếu không có
fn find_index_of_first_even_number(numbers: &[i32]) -> Option<usize> {
    let mut index = 0;
    loop {
        if index >= numbers.len() {
            break None; // giá trị của loop = giá trị trả về của hàm
        }
        if numbers[index] % 2 == 0 {
            break Some(index);
        }
        index += 1;
    }
}
```

**Output:**
```
[1] i = 0  [1] i = 1  [1] i = 2  → thoát loop khi i = 3
[2] result = 6
[2] index của số chẵn đầu tiên trong [1, 3, 5, 8, 9] = Some(3)
[2] với [1, 3, 5]: None
[3] Outer loop
[3]   Inner loop-1
[3]     Inner loop-2
[3] Exited outer loop with result = 20
(0,0) (1,0) (1,1) (2,0) (2,1) (2,2) ← tam giác dưới (continue 'rows)
[4] 2..=5   : 2 3 4 5
[4] -5..=5  : -5 -4 -3 -2 -1 0 1 2 3 4 5
[4] 0..   (break 'outer ở 10): 0 1 2 3 4 5 6 7 8 9 10
[4] (0..=20).step_by(4): 0 4 8 12 16 20
[5] for i in array: 1 2 3
[6] 'l' xuất hiện 3 lần trong "Hello World"
[7] Iter(["hello", "world", "how", "are", "you"])
[7] next() = Some("hello")
[7] Iter(["world", "how", "are", "you"])
```

### 🏋️ Bài tập
**Bài 1:** dùng `loop` + `break` có giá trị: tìm số nhỏ nhất `n` sao cho `n * n > 200`.
- **Lời giải:**
  ```rust
  let mut n = 0;
  let first = loop {
      if n * n > 200 { break n; }
      n += 1;
  };
  // first = 15  (14² = 196, 15² = 225)
  ```

**Bài 2 (embedded):** in bảng nhân 1..=9 nhưng dừng **toàn bộ** ngay khi tích vượt 40. Dùng label.
- **Lời giải:**
  ```rust
  'table: for a in 1..=9 {
      for b in 1..=9 {
          if a * b > 40 { break 'table; }
          print!("{a}x{b}={} ", a * b);
      }
  }
  ```
  Đã chạy thử: in tới `5x8=40`, gặp `5x9=45` thì `break 'table` thoát **cả vòng ngoài**, không in tiếp hàng 6.

**Bài 3:** đếm số nguyên âm (`a e i o u`) trong `"embedded rust"` bằng `for` + `.chars()`.
- **Lời giải:**
  ```rust
  let mut vowels = 0;
  for c in "embedded rust".chars() {
      if "aeiou".contains(c) { vowels += 1; }
  }
  // vowels = 4  (e, e, e, u)
  ```

### ❓ Quiz
**Câu 1.** `let r = loop { break 5; };`: `r` bằng?
A. `()`  B. `5`  C. Lỗi compile

**Câu 2.** `let r = for i in 0..3 { break i; };`?
A. `r = 0`  B. Lỗi `E0571`: `for` không được break kèm giá trị

**Câu 3.** `break 'outer;` trong vòng lặp thứ 3 lồng nhau làm gì?
A. Thoát vòng trong cùng  B. Thoát thẳng vòng có label `'outer`

**Câu 4.** `for i in 0..=100.step_by(2)`?
A. Chạy bình thường  B. Lỗi: phải viết `(0..=100).step_by(2)`

**Câu 5.** `for c in "abc" { }`?
A. Duyệt từng ký tự  B. Lỗi `E0277`: `&str` is not an iterator → dùng `.chars()`

**Câu 6.** `for i in (i32::MAX - 2).. { }` ở bản debug?
A. Quay vòng về số âm  B. Panic `attempt to add with overflow`

**Câu 7.** Kiểu trả về `!` của `fn main() -> !` trong firmware nghĩa là gì?
A. Hàm trả về bool  B. Hàm **không bao giờ** trả về

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `loop` là expression, giá trị là giá trị của `break` |
| 2 | **B** | `for` có thể chạy 0 lần nên không bảo đảm có giá trị |
| 3 | **B** | Label chọn vòng cần thoát |
| 4 | **B** | Gọi method trên `100` thay vì trên range |
| 5 | **B** | Phải chọn `.chars()` hoặc `.bytes()` |
| 6 | **B** | Đã chạy thử ở mục 5 |
| 7 | **B** | "Never type": super loop không bao giờ thoát |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `loop` | Vô hạn tới khi `break` · ≈ `while(1)` · firmware: `fn main() -> ! { loop {} }` |
| `break value` | Loop là expression: `let r = loop { break x; };` · **chỉ** với `loop` |
| Label | `'name: loop/for/while` · `break 'name` · `break 'name value` · `continue 'name` · thay `goto` của C |
| `for x in c` | `c` phải implement `Iterator`/`IntoIterator`: range, mảng, `.chars()`... |
| Range | `a..b` (không gồm b) · `a..=b` · `a..` (vô hạn) · `(a..b).step_by(n)` cần ngoặc |
| `&str` | Không duyệt trực tiếp được → `.chars()` / `.bytes()` |
| Iterator | `next()` trả `Some(x)`... rồi `None` → `for` dừng |

> 🔑 **Ý quan trọng nhất:** `loop` / `if` / `match` đều là **expression**, nên `break` có thể **trả về giá trị**. Còn `for` thì luôn nghĩ theo **iterator**: thứ gì cho ra `Some(x)` liên tục rồi `None` thì đều duyệt được.

---

## Bài 51: Different ways of Iteration using for..in loop

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu `for` dừng khi iterator trả `None`
- Phân biệt 3 cách duyệt: **by value**, **by `&`**, **by `&mut`** và ảnh hưởng tới ownership
- Biết `iter()` / `iter_mut()` / `into_iter()` tương đương với 3 cách đó
- Sửa phần tử mảng **tại chỗ** khi duyệt

### 1. `for` chạy tới khi iterator trả `None`
Trait `Iterator` bắt buộc có method `next()`, trả về `Option<Item>`:
- `Some(phần_tử)`: còn phần tử, `for` chạy thân vòng lặp
- `None`: hết, `for` dừng

```
[10, 20].iter()   next() → Some(10)   next() → Some(20)   next() → None  ⇒ for dừng
```

### 2. ⭐ Ba cách duyệt một mảng `String`
```rust
let words = ["hello".to_string(), "world".to_string(), ...];   // [String; 5]
```

| Cách | Cú pháp | Kiểu biến lặp | Mảng sau vòng lặp | ≈ method |
|---|---|---|---|---|
| ① By value | `for s in words` | `String` | ❌ **bị tiêu thụ** (moved) | `words.into_iter()` |
| ② By reference | `for s in &words` | `&String` | ✅ còn nguyên | `words.iter()` |
| ③ By mutable reference | `for s in &mut words` | `&mut String` | ✅ còn, **đã bị sửa** | `words.iter_mut()` |

**① By value: mảng bị "ăn" mất** (slide 231):
```rust
for s in words {
    println!("{}", s.to_uppercase());
}
println!("{:?}", words);
// ⛔ error[E0382]: borrow of moved value: `words`
//    help: consider iterating over a slice of the `[String; 5]`'s content
//          to avoid moving into the `for` loop
```
Mỗi vòng, một `String` bị **move** ra khỏi mảng vào `s` (Bài 48: `String` không `Copy`). Hết vòng lặp, mảng không còn hợp lệ.

**② By reference: chỉ mượn để đọc** (slide 230):
```rust
for s in &words {               // s: &String
    println!("{}", s.to_uppercase());
}
println!("{:?}", words);        // ✅ vẫn dùng được
```

**③ By mutable reference: sửa tại chỗ:**
```rust
let mut words = [...];          // mảng phải `mut`
for s in &mut words {           // s: &mut String
    if s == "hello" {           // so sánh tham chiếu = so sánh GIÁ TRỊ (Bài 49)
        s.push_str(" good morning");   // gọi method: tự deref, không cần (*s)
    }
}
// ["hello good morning", "world", "how"]
```

```
words (stack):  [ String | String | String ]
                   │ ①for s in words   → s LẤY String (mảng mất quyền sở hữu)
                   │ ②for s in &words  → s = &words[i]      (chỉ đọc)
                   │ ③for s in &mut words → s = &mut words[i] (đọc + sửa)
heap:           "hello"  "world"  "how"
```

🆚 **So với C:**
| Rust | C |
|---|---|
| `for s in &words` | `for (i...) { const char *s = words[i]; }` |
| `for s in &mut words` | `for (i...) { char *s = words[i]; /* sửa *s */ }` |
| `for s in words` | Không có khái niệm: C không có ownership. "Lấy đi" phần tử thì phải tự nhớ đừng dùng lại hay `free` 2 lần |

### 3. `into_iter()` cũng tiêu thụ mảng (slide 232)
```rust
let words = ["hello".to_string(), "world".to_string()];
let mut iterator = words.into_iter();   // lấy quyền sở hữu mảng
let first = iterator.next();            // Some("hello")
println!("{:?}", words);
// ⛔ error[E0382]: borrow of moved value: `words`
```

### 4. 💡 Embedded
- **Sửa buffer tại chỗ, không copy:** `for s in &mut adc_samples { *s = s.saturating_sub(offset); }` hiệu chỉnh offset cho cả buffer DMA ngay trong RAM.
- **Mảng số nguyên** (`[u16; N]`) là `Copy`, nên `for x in buf` chỉ copy từng giá trị, mảng vẫn dùng được. "Tiêu thụ mảng" chỉ xảy ra với phần tử **không `Copy`** như `String`.

### 5. 💻 Code đầy đủ
📄 [projects/s10_51_for_iteration/src/main.rs](../projects/s10_51_for_iteration/src/main.rs) · chạy: `cargo run -q -p s10_51_for_iteration`

```rust
//! Section 10 - Bài 51: Different ways of Iteration using for..in loop
//! Chạy: cargo run -q -p s10_51_for_iteration
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. for dừng khi iterator trả None ────────────────────────────
    let nums = [10, 20];
    let mut it = nums.iter();
    println!("[1] next() = {:?}", it.next()); // Some(10)
    println!("[1] next() = {:?}", it.next()); // Some(20)
    println!("[1] next() = {:?}  ← for loop dừng ở đây", it.next()); // None

    // ── 2. Cách 1: BY VALUE — for s in words ─────────────────────────
    let words = [
        "hello".to_string(),
        "world".to_string(),
        "how".to_string(),
        "are".to_string(),
        "you".to_string(),
    ];
    print!("[2] by value      :");
    for s in words {
        // s: String — mỗi phần tử bị MOVE ra khỏi mảng
        print!(" {}", s.to_uppercase());
    }
    println!();
    // println!("{:?}", words);
    //     ⛔ error[E0382]: borrow of moved value: `words`
    //        help: consider iterating over a slice of the `[String; 5]`'s content
    //              to avoid moving into the `for` loop

    // ── 3. Cách 2: BY REFERENCE — for s in &words ────────────────────
    let words = ["hello".to_string(), "world".to_string(), "how".to_string()];
    print!("[3] by &reference :");
    for s in &words {
        // s: &String — chỉ MƯỢN, mảng vẫn còn
        print!(" {}", s.to_uppercase());
    }
    println!();
    println!("[3] words vẫn dùng được: {words:?}");

    // ── 4. Cách 3: BY MUTABLE REFERENCE — for s in &mut words ────────
    let mut words = ["hello".to_string(), "world".to_string(), "how".to_string()];
    for s in &mut words {
        // s: &mut String — sửa TẠI CHỖ phần tử trong mảng
        if s == "hello" {
            // so sánh tham chiếu → so sánh GIÁ TRỊ
            s.push_str(" good morning"); // tự deref khi gọi method
            // (*s).push_str(" good morning");  ← cũng đúng, nhưng không cần
        }
    }
    println!("[4] sau &mut      : {words:?}");

    // ── 5. Tương đương bằng method (bổ sung) ─────────────────────────
    let mut v = [1, 2, 3];
    let by_ref: Vec<&i32> = v.iter().collect(); //      ≈ for x in &v
    println!("[5] iter()      → {by_ref:?}");
    for x in v.iter_mut() {
        //                                                 ≈ for x in &mut v
        *x *= 10;
    }
    println!("[5] iter_mut()  → {v:?}");
    let owned: Vec<i32> = v.into_iter().collect(); //     ≈ for x in v
    println!("[5] into_iter() → {owned:?}");

    // into_iter() trên mảng String: lấy QUYỀN SỞ HỮU (slide 232)
    let words = ["hello".to_string(), "world".to_string()];
    let mut iterator = words.into_iter();
    let first = iterator.next();
    println!("[5] into_iter().next() = {first:?}");
    // println!("{:?}", words);
    //     ⛔ error[E0382]: borrow of moved value: `words`
}
```

**Output:**
```
[1] next() = Some(10)
[1] next() = Some(20)
[1] next() = None  ← for loop dừng ở đây
[2] by value      : HELLO WORLD HOW ARE YOU
[3] by &reference : HELLO WORLD HOW
[3] words vẫn dùng được: ["hello", "world", "how"]
[4] sau &mut      : ["hello good morning", "world", "how"]
[5] iter()      → [1, 2, 3]
[5] iter_mut()  → [10, 20, 30]
[5] into_iter() → [10, 20, 30]
[5] into_iter().next() = Some("hello")
```

### 🏋️ Bài tập (giảng viên giao)
**Đề:** mảng `numbers = [23, 34, 5, 6, 7, 88]`. Duyệt mảng và **thay mọi số < 10 bằng 0**.

Gợi ý: cần sửa phần tử mảng nên phải duyệt bằng `&mut`. Lời giải ở **Bài 52**.

### ❓ Quiz
**Câu 1.** `for s in &words` với `words: [String; 3]`: kiểu của `s`?
A. `String`  B. `&String`  C. `&mut String`

**Câu 2.** Sau `for s in words { }` (mảng `String`), dùng `words` được không?
A. Được  B. Không: `E0382 borrow of moved value`

**Câu 3.** Muốn sửa phần tử khi duyệt, viết gì?
A. `for s in words`  B. `for s in &words`  C. `for s in &mut words` (mảng phải `mut`)

**Câu 4.** `for s in &words` tương đương method nào?
A. `words.iter()`  B. `words.into_iter()`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Duyệt qua `&` → mượn từng phần tử |
| 2 | **B** | By value move từng `String` ra khỏi mảng |
| 3 | **C** | `&mut` cho phép sửa |
| 4 | **A** | `iter()` → `&T`, `iter_mut()` → `&mut T`, `into_iter()` → `T` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Dừng vòng lặp | `next()` trả `None` |
| `for x in v` | By value · `x: T` · `v` bị tiêu thụ (nếu `T` không `Copy`) · ≈ `into_iter()` |
| `for x in &v` | Đọc · `x: &T` · ≈ `iter()` |
| `for x in &mut v` | Sửa tại chỗ · `x: &mut T` · `v` phải `mut` · ≈ `iter_mut()` |
| Gọi method trên `&`/`&mut` | Tự deref: `s.push_str(..)` không cần `(*s)` |

> 🔑 **Ý quan trọng nhất:** chọn cách duyệt = chọn **ownership**: lấy luôn (`v`), mượn đọc (`&v`), hay mượn để sửa (`&mut v`).

---

## Bài 52: Solution: thay số < 10 bằng 0

### 🎯 Mục tiêu
- Giải bài tập của Bài 51 bằng `&mut`, và hiểu **vì sao cần `*n`**
- So sánh với cách duyệt bằng chỉ số kiểu C

### 1. Lời giải của giảng viên: duyệt bằng `&mut`
```rust
let mut numbers = [23, 34, 5, 6, 7, 88];
for n in &mut numbers {      // n: &mut i32
    if *n < 10 {             // *n: lấy giá trị i32 để so với 10
        *n = 0;              // *n: ghi vào phần tử mà n trỏ tới
    }
}
// [23, 34, 0, 0, 0, 88]
```

⭐ **Vì sao ở đây phải viết `*n`, còn `s.push_str(..)` ở Bài 51 thì không?**
| Thao tác | Tự deref? | Ví dụ |
|---|---|---|
| **Gọi method** (`.`) | ✅ Có | `s.push_str("x")` |
| `println!("{}", n)` | ✅ Có (Display của `&T`) | |
| **So sánh** với một giá trị (`n < 10`) | ❌ Không: `&mut i32` khác `i32` | phải `*n < 10` |
| **Gán** (`n = 0`) | ❌ Không: đó là gán lại *biến tham chiếu* | phải `*n = 0` |

Thiếu `*` thì báo lỗi (đã chạy thử):
```rust
if n < 10 { n = 0; }
// ⛔ error[E0308]: mismatched types — help: consider dereferencing the borrow
// ⛔ error[E0308]: mismatched types — help: consider dereferencing here to assign to the mutably borrowed value
```
🆚 Giống hệt C: `int *n = &arr[i]; if (*n < 10) *n = 0;`. Khác ở chỗ C cho phép `n = 0` (gán con trỏ thành NULL, compile được). Rust báo lỗi kiểu.

### 2. Cách 2: duyệt bằng chỉ số (kiểu C)
```rust
for i in 0..numbers.len() {
    if numbers[i] < 10 {
        numbers[i] = 0;
    }
}
```
Kết quả giống hệt. Nhưng clippy cảnh báo `needless_range_loop` (đã gặp ở Bài 8, 17).

| | `for n in &mut numbers` | `for i in 0..numbers.len()` |
|---|---|---|
| Kiểm tra biên | Không cần (iterator tự biết điểm dừng) | Mỗi `numbers[i]` là một lần kiểm tra (compiler thường tối ưu bỏ được) |
| Lỗi off-by-one (`<=`) | **Không thể** | Có thể nếu viết range sai |
| Đọc code | Ý định rõ: "với mỗi phần tử" | Phải đọc chỉ số |
| Dùng khi | Hầu hết trường hợp | Cần **chỉ số**, hoặc truy cập phần tử **khác** (vd `numbers[i + 1]`) |

### 3. Cách 3 (bổ sung, xem trước closure)
```rust
numbers.iter_mut().for_each(|n| {
    if *n < 10 {
        *n = 0;
    }
});
```
`|n| { ... }` là **closure** (hàm ẩn danh), sẽ học sau.

### 4. 💻 Code đầy đủ
📄 [projects/s10_52_solution/src/main.rs](../projects/s10_52_solution/src/main.rs) · chạy: `cargo run -q -p s10_52_solution`

```rust
//! Section 10 - Bài 52: Solution — thay mọi số < 10 trong mảng bằng 0
//! Chạy: cargo run -q -p s10_52_solution
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── Cách 1 (bài giảng): duyệt bằng &mut ──────────────────────────
    let mut numbers = [23, 34, 5, 6, 7, 88];
    for n in &mut numbers {
        // n: &mut i32
        if *n < 10 {
            // phải *n: so sánh i32 với i32
            *n = 0; //          phải *n: ghi vào phần tử mà n trỏ tới
        }
        // if n < 10 { n = 0; }
        //     ⛔ error[E0308]: mismatched types — help: consider dereferencing the borrow
    }
    println!("[1] &mut      : {numbers:?}");

    // ── Cách 2: duyệt bằng chỉ số (kiểu C) ───────────────────────────
    let mut numbers = [23, 34, 5, 6, 7, 88];
    #[allow(clippy::needless_range_loop)] // giữ để so sánh; clippy khuyên dùng cách 1
    for i in 0..numbers.len() {
        if numbers[i] < 10 {
            numbers[i] = 0; // mỗi lần [i] là một lần kiểm tra biên
        }
    }
    println!("[2] chỉ số    : {numbers:?}");

    // ── Cách 3 (bổ sung, xem trước closure): iter_mut().for_each ─────
    let mut numbers = [23, 34, 5, 6, 7, 88];
    numbers.iter_mut().for_each(|n| {
        if *n < 10 {
            *n = 0;
        }
    });
    println!("[3] for_each  : {numbers:?}");
}
```

**Output:**
```
[1] &mut      : [23, 34, 0, 0, 0, 88]
[2] chỉ số    : [23, 34, 0, 0, 0, 88]
[3] for_each  : [23, 34, 0, 0, 0, 88]
```

### ❓ Quiz
**Câu 1.** Trong `for n in &mut numbers`, viết `if n < 10` thì sao?
A. Chạy bình thường  B. Lỗi `E0308`: phải `*n < 10`

**Câu 2.** `s.push_str("x")` với `s: &mut String` có cần `(*s)` không?
A. Có  B. Không: gọi method tự deref

**Câu 3.** Vì sao clippy khuyên bỏ `for i in 0..numbers.len()`?
A. Chậm hơn hẳn  B. Iterator rõ ý hơn và tránh lỗi off-by-one; dùng chỉ số khi thật sự cần `i`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `&mut i32` không so sánh trực tiếp với `i32` |
| 2 | **B** | Auto-deref khi gọi method |
| 3 | **B** | `needless_range_loop` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Sửa tại chỗ | `for n in &mut arr { if *n < 10 { *n = 0; } }` |
| `*n` | Bắt buộc khi **so sánh với giá trị** và khi **gán**. Không cần khi gọi method / in |
| Chỉ số vs iterator | Ưu tiên iterator. Dùng chỉ số khi cần `i` |

---

## Bài 53: while and while let loops

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng `while` và biết khi nào chọn `while` thay vì `for`
- Biết Rust **không có `do-while`** và cách thay thế
- Dùng `while let` để lặp khi pattern còn khớp
- Dùng `loop` + label + `break 'label value` như một expression

### 1. `while`: giống C, điều kiện phải là `bool`
Làm lại bài "< 10 → 0" bằng `while`:
```rust
let mut numbers = [23, 34, 5, 6, 7, 88];
let mut i = 0;
while i < numbers.len() {
    if numbers[i] < 10 {
        numbers[i] = 0;
    }
    i += 1;              // ⚠️ QUÊN dòng này → lặp vô hạn
}
// [23, 34, 0, 0, 0, 88]
```
- `while` **không dùng iterator**: bạn tự quản lý biến đếm, tự tăng.
- Điều kiện **phải** là `bool` (Bài 15): `while n { }` với `n` là số sẽ báo lỗi.

### 2. Khi nào `for`, khi nào `while`?
| Dùng `for` khi | Dùng `while` khi |
|---|---|
| Duyệt **collection** (mảng, vector, chuỗi `.chars()`) | Lặp theo **điều kiện**, **không biết trước** số vòng |
| Duyệt **range** số | Chờ một trạng thái thay đổi (cờ, cảm biến, ngắt) |
| Sửa phần tử **tại chỗ** (`&mut`) | |
| Bất cứ thứ gì implement `Iterator` | |

Ví dụ trong bài giảng: bơm nước **trong khi bồn chưa đầy**:
```rust
while water_level < 100 {     // "water_level_not_full"
    water_level += 30;        // thực tế: giá trị đọc từ cảm biến, cập nhật bất đồng bộ
}
```

> 💡 **Embedded:** `while` là vòng **polling** quen thuộc:
> ```rust
> while !uart_tx_ready() {}          // busy-wait: chờ thanh ghi TX trống
> uart_write(byte);
> ```
> Giống `while (!(USART1->SR & USART_SR_TXE));` trong C. Busy-wait đốt CPU; trong RTOS nên chờ bằng semaphore hoặc notification. Thêm **bộ đếm timeout** (xem `loop` + `break value`, Bài 50) để không bị treo nếu phần cứng lỗi.

### 3. Rust không có `do-while` (bổ sung)
C có `do { ... } while (cond);`: thân chạy **ít nhất 1 lần**. Rust thì không. Thay bằng `loop` + `break`:
```rust
loop {
    attempts += 1;             // chạy ít nhất 1 lần
    if attempts >= 3 { break; }
}
```

### 4. `while let`: lặp khi pattern còn khớp
Giống `if let` (Bài 35), nhưng **lặp lại**:
```rust
let arr = [1, 2, 3, 4, 5, 6];
let mut it = arr.iter();
while let Some(n) = it.next() {      // next() trả Some(&n) → khớp → chạy thân
    if n % 2 == 0 { even += 1; } else { odd += 1; }
}                                    // next() trả None → không khớp → DỪNG
// 3 số chẵn, 3 số lẻ
```
> 🔧 **Clippy** gợi ý `while_let_on_iterator`: "this loop could be written as a `for` loop", `help: try: 'for n in it'`. Với iterator, `for` gọn hơn. Code mẫu giữ `while let` bằng `#[allow]` để minh họa.

**`while let` thật sự hữu ích khi nguồn dữ liệu không phải iterator**, ví dụ **rút hết dữ liệu trong FIFO**:
```rust
let mut rx_fifo: VecDeque<u8> = VecDeque::from(*b"AT\r\n");   // hàng đợi byte
while let Some(byte) = rx_fifo.pop_front() {   // còn byte → xử lý; hết → None → dừng
    process(byte);
}
```
> 💡 **Embedded:** đúng mẫu xử lý **ring buffer UART** trong main loop: ISR đẩy byte vào, main `while let Some(b) = rb.pop()` lấy ra. Trong C: `while (rb_pop(&rb, &b)) { ... }`, hàm trả `bool` kèm con trỏ out. Rust gộp 2 thứ đó vào `Option`.

### 5. Loop là expression + label: kiểm tra mảng có số âm
```rust
let message = 'outer: loop {
    for n in numbers {
        if n < 0 {
            break 'outer "Invalid array";   // thoát cả for lẫn loop, trả giá trị
        }
    }
    break 'outer "Valid array";
};
// [1, 2, 3, 4]  → Valid array
// [1, -2, 3, 4] → Invalid array
```
`for` không trả giá trị được, nên bọc nó trong `loop` để có `break 'outer value`. Giảng viên nói rõ đây **chưa phải cách idiomatic**:
- Clippy cũng báo **lỗi** `never_loop` (loop luôn thoát ngay vòng đầu), nên code mẫu có `#[allow(clippy::never_loop)]`.
- Cách gọn (học sau): `let invalid = numbers.iter().any(|&n| n < 0);`

### 6. 💻 Code đầy đủ
📄 [projects/s10_53_while/src/main.rs](../projects/s10_53_while/src/main.rs) · chạy: `cargo run -q -p s10_53_while`

```rust
//! Section 10 - Bài 53: while and while let loops
//! Chạy: cargo run -q -p s10_53_while

use std::collections::VecDeque;

fn main() {
    // ── 1. while: lặp khi điều kiện (bool) còn đúng ──────────────────
    let mut numbers = [23, 34, 5, 6, 7, 88];
    let mut i = 0;
    #[allow(clippy::needless_range_loop)] // giữ như bài giảng để so sánh với for
    while i < numbers.len() {
        if numbers[i] < 10 {
            numbers[i] = 0;
        }
        i += 1; // QUÊN dòng này → lặp vô hạn
    }
    println!("[1] while (<10 → 0): {numbers:?}");

    // ── 2. while khi KHÔNG biết trước số vòng: chờ một điều kiện ─────
    let mut water_level = 0; // giả lập cảm biến mực nước
    let mut seconds = 0;
    while water_level < 100 {
        // "water_level_not_full"
        water_level += 30; // bơm thêm (thực tế: giá trị đọc từ cảm biến / ISR)
        seconds += 1;
    }
    println!("[2] Bồn đầy sau {seconds} lần kiểm tra (mức = {water_level})");

    // ── 3. Rust không có do-while → loop + break ─────────────────────
    let mut attempts = 0;
    loop {
        attempts += 1; // thân lặp chạy ÍT NHẤT 1 lần
        if attempts >= 3 {
            break;
        }
    }
    println!("[3] do-while giả lập: chạy {attempts} lần");

    // ── 4. while let: lặp khi pattern còn khớp ───────────────────────
    let arr = [1, 2, 3, 4, 5, 6];
    let mut it = arr.iter();
    let (mut even, mut odd) = (0, 0);
    #[allow(clippy::while_let_on_iterator)] // giữ như bài giảng; clippy khuyên `for n in it`
    while let Some(n) = it.next() {
        // next() trả Some(&n) → khớp, chạy thân · trả None → dừng
        if n % 2 == 0 {
            even += 1;
        } else {
            odd += 1;
        }
    }
    println!("[4] {arr:?}: {even} số chẵn, {odd} số lẻ");

    // Embedded: rút hết dữ liệu trong FIFO (ring buffer) của UART
    let mut rx_fifo: VecDeque<u8> = VecDeque::from(*b"AT\r\n");
    print!("[4] FIFO:");
    while let Some(byte) = rx_fifo.pop_front() {
        // hết byte → pop_front() trả None → dừng
        print!(" {byte:#04X}");
    }
    println!("  (FIFO rỗng: {})", rx_fifo.is_empty());

    // ── 5. loop làm EXPRESSION + label: kiểm tra mảng có số âm ───────
    for numbers in [[1, 2, 3, 4], [1, -2, 3, 4]] {
        // Clippy báo LỖI `never_loop`: loop này luôn break ngay vòng đầu → chỉ dùng loop
        // để có `break 'outer GIÁ_TRỊ` (bài giảng nói rõ: cách này chưa idiomatic)
        #[allow(clippy::never_loop)]
        let message = 'outer: loop {
            for n in numbers {
                if n < 0 {
                    break 'outer "Invalid array";
                }
            }
            break 'outer "Valid array";
        };
        println!("[5] {numbers:?} → {message}");
    }
    // Cách gọn (bổ sung, học sau): numbers.iter().any(|&n| n < 0)
}
```

**Output:**
```
[1] while (<10 → 0): [23, 34, 0, 0, 0, 88]
[2] Bồn đầy sau 4 lần kiểm tra (mức = 120)
[3] do-while giả lập: chạy 3 lần
[4] [1, 2, 3, 4, 5, 6]: 3 số chẵn, 3 số lẻ
[4] FIFO: 0x41 0x54 0x0D 0x0A  (FIFO rỗng: true)
[5] [1, 2, 3, 4] → Valid array
[5] [1, -2, 3, 4] → Invalid array
```

### 🏋️ Bài tập
**Bài 1:** dùng `while` tính tổng các chữ số của `9071` (kết quả 17).
- **Lời giải:**
  ```rust
  let mut n = 9071;
  let mut sum = 0;
  while n > 0 {
      sum += n % 10;   // lấy chữ số cuối
      n /= 10;         // bỏ chữ số cuối
  }
  // sum = 17
  ```
  Đây là bài toán `while` điển hình: không biết trước số vòng (số chữ số).

**Bài 2 (embedded):** chờ cờ `ready` với **timeout 5 lần kiểm tra**. Mô phỏng: `ready` thành `true` ở lần thứ 3.
- **Lời giải:**
  ```rust
  let mut checks = 0;
  let mut ready = false;
  while !ready && checks < 5 {
      checks += 1;
      ready = checks == 3;      // giả lập phần cứng sẵn sàng ở lần 3
  }
  println!("ready = {ready} sau {checks} lần");   // ready = true sau 3 lần
  ```

### ❓ Quiz
**Câu 1.** Rust có `do { } while (cond);` không?
A. Có  B. Không: dùng `loop { ...; if !cond { break; } }`

**Câu 2.** `while let Some(x) = stack.pop() { }` dừng khi nào?
A. Không bao giờ  B. Khi `pop()` trả `None`

**Câu 3.** Duyệt mọi phần tử mảng, nên chọn?
A. `for`  B. `while` với biến đếm

**Câu 4.** `let mut i = 0; while i < 3 { }` (quên `i += 1`)?
A. Lỗi compile  B. Lặp vô hạn

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `loop` + `break` thay thế |
| 2 | **B** | Pattern `Some(x)` không còn khớp |
| 3 | **A** | `for` không cần biến đếm, không lo off-by-one |
| 4 | **B** | Compiler không phát hiện, giống C |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `while cond` | Giống C · `cond` phải `bool` · tự tăng biến đếm |
| `for` vs `while` | Collection/range → `for` · điều kiện, không biết số vòng → `while` |
| `do-while` | Không có → `loop` + `break` |
| `while let P = e` | Lặp khi pattern khớp · hợp với `pop()` từ FIFO/stack · với iterator nên dùng `for` |
| Loop expression | `'outer: loop { for .. { break 'outer v; } break 'outer w; }` (chưa idiomatic → sau dùng `.any()`) |

---

## Bài 54: Exercise-diy-8: Palindrome

> 📝 Code: [exercises/s10_54_diy8_palindrome/src/main.rs](../exercises/s10_54_diy8_palindrome/src/main.rs) · Lời giải của khóa: `niekiran-Rust/solutions/exercise-diy-8`

### 1. Đề bài
Kiểm tra một **mảng ký tự** có phải **palindrome** (đọc xuôi hay ngược đều giống nhau) không. Viết hàm `fn is_palindrome(TODO) -> bool`.

```rust
let char_array_1 = ['r', 'a', 'd', 'a', 'r'];   // → given array is a palindrome.
let char_array_2 = ['b', 'a', 'd', 'a', 'r'];   // → given array is not a palindrome
is_palindrome(&char_array_1)
```

**Gợi ý của đề:** chỉ cần lặp **nửa mảng**: so `arr[i]` với `arr[len - 1 - i]`. Mọi cặp đều bằng nhau thì là palindrome.

### 2. Kiến thức cần dùng
```
index:   0    1    2    3    4
        'r'  'a'  'd'  'a'  'r'
         └────┼────┼────┼────┘   i=0 ↔ len-1-0 = 4
              └────┼────┘        i=1 ↔ len-1-1 = 3
                   ⌂             i=2: phần tử giữa, không cần so (5/2 = 2 → i chạy 0, 1)
```
| Kiến thức | Bài |
|---|---|
| Tham số **slice** `&[char]` | 30 |
| `for i in 0..len / 2` (chia nguyên) | 19, 50 |
| `return false` sớm, `true` ở cuối (expression) | 20 |
| `char` | 15 |

**Vì sao tham số là `&[char]` mà không phải `&[char; 5]`?** `&[char; 5]` chỉ nhận mảng **đúng 5 phần tử**. `&[char]` (slice) nhận **mọi độ dài**. Khi gọi `is_palindrome(&char_array_1)`, compiler tự chuyển `&[char; 5]` thành `&[char]` (unsized coercion).

### 3. Lời giải (giống lời giải của khóa)
```rust
fn is_palindrome(chars: &[char]) -> bool {
    let len = chars.len();
    for i in 0..len / 2 {
        if chars[i] != chars[len - 1 - i] {
            return false;     // một cặp khác nhau là đủ kết luận
        }
    }
    true
}
```
- Mảng rỗng: `len / 2 = 0` → không lặp → `true` (theo định nghĩa, chuỗi rỗng là palindrome).
- `len - 1 - i` không bao giờ âm, vì vòng lặp chỉ chạy khi `len ≥ 2`.

**Cách gọn (bổ sung):** so dãy xuôi với dãy đảo ngược:
```rust
fn is_palindrome_idiomatic(chars: &[char]) -> bool {
    chars.iter().eq(chars.iter().rev())
}
```

Code đầy đủ (kèm unit test theo Section 5):
```rust
//! Section 10 - Bài 54: Exercise-diy-8 — mảng ký tự có phải palindrome?
//!
//! Chạy:      cargo run -q -p s10_54_diy8_palindrome
//! Chạy test: cargo test -p s10_54_diy8_palindrome

/// &[char]: nhận slice → dùng được cho mảng MỌI độ dài
fn is_palindrome(chars: &[char]) -> bool {
    let len = chars.len();
    for i in 0..len / 2 {
        // chỉ cần đi nửa mảng
        if chars[i] != chars[len - 1 - i] {
            return false; // một cặp khác nhau là đủ kết luận
        }
    }
    true
}

/// Cách gọn (bổ sung): so dãy xuôi với dãy ngược
fn is_palindrome_idiomatic(chars: &[char]) -> bool {
    chars.iter().eq(chars.iter().rev())
}

fn main() {
    let char_array_1 = ['r', 'a', 'd', 'a', 'r'];
    if is_palindrome(&char_array_1) {
        // &[char; 5] tự chuyển (coerce) thành &[char]
        println!("given array is a palindrome.");
    } else {
        println!("given array is not a palindrome");
    }

    let char_array_2 = ['b', 'a', 'd', 'a', 'r'];
    if is_palindrome(&char_array_2) {
        println!("given array is a palindrome.");
    } else {
        println!("given array is not a palindrome");
    }

    println!(
        "(idiomatic) radar: {}, badar: {}",
        is_palindrome_idiomatic(&char_array_1),
        is_palindrome_idiomatic(&char_array_2)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_length_palindrome() {
        assert!(is_palindrome(&['r', 'a', 'd', 'a', 'r']));
    }

    #[test]
    fn even_length_palindrome() {
        assert!(is_palindrome(&['a', 'b', 'b', 'a']));
    }

    #[test]
    fn not_palindrome() {
        assert!(!is_palindrome(&['b', 'a', 'd', 'a', 'r']));
        assert!(!is_palindrome(&['a', 'b']));
    }

    #[test]
    fn empty_and_single_are_palindromes() {
        assert!(is_palindrome(&[]));
        assert!(is_palindrome(&['x']));
    }

    #[test]
    fn idiomatic_matches_loop_version() {
        let cases: [&[char]; 5] = [
            &['r', 'a', 'd', 'a', 'r'],
            &['a', 'b', 'b', 'a'],
            &['b', 'a', 'd', 'a', 'r'],
            &[],
            &['x'],
        ];
        for c in cases {
            assert_eq!(
                is_palindrome(c),
                is_palindrome_idiomatic(c),
                "input = {c:?}"
            );
        }
    }
}
```

**Output** `cargo run -q -p s10_54_diy8_palindrome`:
```
given array is a palindrome.
given array is not a palindrome
(idiomatic) radar: true, badar: false
```

**Output** `cargo test -p s10_54_diy8_palindrome`:
```
running 5 tests
test tests::odd_length_palindrome ... ok
test tests::not_palindrome ... ok
test tests::idiomatic_matches_loop_version ... ok
test tests::even_length_palindrome ... ok
test tests::empty_and_single_are_palindromes ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### 4. 🆚 So với C
```c
bool is_palindrome(const char *arr, size_t len) {    // phải truyền thêm len
    for (size_t i = 0; i < len / 2; i++)
        if (arr[i] != arr[len - 1 - i]) return false;
    return true;
}
```
- Thuật toán **giống hệt**.
- C phải truyền **2 tham số** (con trỏ + độ dài) và tự đảm bảo `len` đúng. `&[char]` của Rust là **fat pointer** (Bài 30) mang sẵn độ dài.

> 💡 **Embedded:** mẫu "so 2 đầu tiến vào giữa" dùng để kiểm tra frame đối xứng, hoặc đảo ngược buffer tại chỗ (`buf.reverse()`, Bài 31) khi đổi thứ tự byte (endianness).

### ❓ Quiz
**Câu 1.** Với mảng 5 phần tử, vòng `for i in 0..len / 2` chạy mấy lần?
A. 2  B. 3  C. 5

**Câu 2.** `fn f(a: &[char; 5])` có nhận được mảng 4 phần tử không?
A. Có  B. Không: dùng `&[char]` để nhận mọi độ dài

**Câu 3.** `is_palindrome(&[])` trả về?
A. `true`  B. `false`  C. Panic

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | `5 / 2 = 2` (chia nguyên) |
| 2 | **B** | Độ dài là một phần của kiểu mảng (Bài 17) |
| 3 | **A** | Không lặp lần nào → `true` (test `empty_and_single_are_palindromes`) |

---

## 🏁 Tổng kết Section 10: Loops

| Chủ đề | Nhớ gì |
|---|---|
| `loop` | Lặp vô hạn tới khi gặp `break` · ≈ `while(1)` / `for(;;)` của C · super-loop của firmware |
| `break` có giá trị | `let r = loop { ... break v; };`: loop là **expression** · chỉ `loop` mới `break` kèm giá trị được (`for`/`while` → `E0571`) |
| Label | `'outer: loop { ... break 'outer; }` · `continue 'outer` · thoát vòng lặp lồng nhau không cần `goto` / cờ |
| `for x in` | Chạy trên mọi thứ là **iterator** (implement `IntoIterator`): range `a..b`, `a..=b`, `(a..b).step_by(n)`, mảng, `s.chars()` · `&str` không lặp trực tiếp được (`E0277`) |
| 3 cách duyệt | `for x in arr` (by value, tiêu thụ) · `for x in &arr` (mượn) · `for x in &mut arr` (sửa tại chỗ, cần `*x = ...`) |
| `while` | Điều kiện `bool` · tự tăng biến đếm · dùng khi **không biết trước số vòng** (chờ cờ, polling) · không có `do-while` → `loop` + `break` |
| `while let` | Lặp khi pattern còn khớp: `while let Some(x) = it.next()` · rút hết FIFO |
| Iterator dừng | Khi `next()` trả `None` |
| Range mở | `for i in (MAX-5)..` → debug: panic `attempt to add with overflow` |
| Chọn gì | Duyệt tập hợp/range → `for` · chờ điều kiện → `while` · vô hạn hoặc cần trả giá trị → `loop` |
| Exercise-diy-8 | Palindrome: so `arr[i]` với `arr[len-1-i]` tới nửa mảng · nhận `&[char]` để dùng cho mọi độ dài |

> 🔑 Ý chính: `for` của Rust **không có chỉ số để viết sai**, nên không tràn mảng, và vòng lặp cũng là expression (`loop` + `break value`).

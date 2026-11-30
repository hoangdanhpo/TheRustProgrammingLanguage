# Section 16: Generics

> ⚠️ Tên section **tạm đặt** theo PDF (`rust-part-2-...pdf`, mục lục: "16) Generics"). Nếu tên trên Udemy khác thì sửa lại.
>
> Slide: `rust-part-2-...pdf` trang 121–141.

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 105 | Generics syntax and Writing generic functions | [Bài 105](#bài-105-generics-syntax-and-writing-generic-functions) | [s16_105_generic_functions](../projects/s16_105_generic_functions/src/main.rs) |
| 106 | Function with multiple generic type parameters | [Bài 106](#bài-106-function-with-multiple-generic-type-parameters) | [s16_106_multiple_type_params](../projects/s16_106_multiple_type_params/src/main.rs) |
| 107 | Generic structs and Enums | [Bài 107](#bài-107-generic-structs-and-enums) | [s16_107_generic_struct_enum](../projects/s16_107_generic_struct_enum/src/main.rs) |
| 108 | Exercise-diy-13 *(số bài tạm đoán)* | [Bài 108](#bài-108-exercise-diy-13-generic-stack) | [s16_108_diy13_generic_stack](../exercises/s16_108_diy13_generic_stack/src/main.rs) |

➡️ [Tổng kết Section 16](#-tổng-kết-section-16-generics)

---

## Bài 105: Generics syntax and Writing generic functions

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu generics là gì và vì sao nó vừa **dùng lại được** vừa **an toàn kiểu**
- Biến một hàm chỉ nhận `&[i32]` thành hàm nhận **mọi kiểu** `&[T]`
- Đọc hiểu chuỗi lỗi compiler dẫn tới cú pháp `<T: PartialOrd + Copy>` và mệnh đề `where`
- Hiểu **pattern `&n`** trong vòng `for`
- Hiểu **monomorphization**: vì sao generics không tốn chi phí lúc chạy

### 1. Generics là gì?
- Viết **một lần**, dùng cho **nhiều kiểu**, mà vẫn được compiler **kiểm tra kiểu** đầy đủ.
- Giảm lặp code, code rõ ràng hơn: cùng một logic áp dụng cho mọi kiểu dữ liệu.
- Dùng được với: **hàm**, **struct**, **enum**, **trait**, **closure**, **method** (slide trang 123).
- Bạn đã dùng generics từ lâu: `Vec<T>`, `Option<T>`, `Result<T, E>`, `HashMap<K, V>`.

### 2. Bài toán: hàm chỉ chạy cho `i32`
```rust
fn find_max_i32(v: &[i32]) -> Option<i32> {
    let mut max = v[0];          // ⚠️ slice rỗng → panic
    for n in v {                 // n: &i32
        if *n > max { max = *n; }
    }
    Some(max)
}
find_max_i32(&[1.5_f32, 2.5]);
// ⛔ error[E0308]: mismatched types — expected reference `&[i32]`
```
Muốn dùng cho `f32` thì phải chép nguyên hàm rồi đổi `i32` → `f32`. Có 10 kiểu là 10 bản sao.

### 3. ⭐ Pattern `&n`: dấu `&` có 2 nghĩa (slide trang 126)
| Vị trí | `&` nghĩa là | Ví dụ | Kết quả |
|---|---|---|---|
| Trong **biểu thức** | **Mượn** (tạo tham chiếu) | `let r = &x;` | `r: &i32` |
| Trong **pattern** | **Mở** tham chiếu (lấy giá trị bên trong) | `for &n in v` | `n: i32` |

```rust
for n in v  { ... }    // n: &i32 → phải viết *n
for &n in v { ... }    // n: i32  → dùng thẳng n
```
Viết `if n > max` khi `n: &i32` và `max: i32` → ⛔ `error[E0308]: mismatched types` (help: *consider dereferencing the borrow*). Đây chính là `for &i in my_slice` ở Bài 30.

### 4. ⭐ Từng bước biến hàm thành generic: đi theo lỗi của compiler
Thay `i32` bằng `T`:

| Bước | Code | Compiler nói (đã chạy thử) |
|---|---|---|
| ① | `fn find_max_element(v: &[T]) -> Option<T>` | ⛔ `error[E0425]: cannot find type 'T' in this scope` · *help: you might be missing a type parameter* |
| ② | `fn find_max_element<T>(v: &[T]) -> Option<T>` | ⛔ `error[E0369]: binary operation '>' cannot be applied to type 'T'` · *help: consider restricting type parameter 'T' with trait 'PartialOrd'* |
| ③ | `fn find_max_element<T: PartialOrd>(...)` | ⛔ `error[E0508]: cannot move out of type '[T]', a non-copy slice` + `error[E0507]: cannot move out of a shared reference` |
| ④ | `fn find_max_element<T: PartialOrd + Copy>(...)` | ✅ |

**Giải thích từng bước:**
- ① `T` chưa được **khai báo**, compiler tưởng bạn gõ nhầm tên một kiểu nào đó. Phải liệt kê `<T>` ngay sau tên hàm (**generic type parameter list**).
  > 📝 Bài giảng (rustc cũ) báo mã `E0412`; rustc 1.100 báo `E0425`, cùng nội dung.
- ② `T` có thể là **bất kỳ** kiểu gì, nhưng không phải kiểu nào cũng so sánh được. Phép `>` đến từ trait **`PartialOrd`** (Bài 36), nên phải giới hạn: chỉ nhận các kiểu `T` có `PartialOrd`. Đó là **trait bound**.
  > 📝 Giảng viên viết `use std::cmp;`. Thực ra `PartialOrd` nằm sẵn trong **prelude**, không cần import.
- ③ `let mut max = v[0];` và `for &n in v` đều **chép giá trị ra** khỏi slice mà mình chỉ đang mượn. Với `i32` thì được (Copy). Nhưng `T` có thể là `String`, và **không được move** dữ liệu ra khỏi chỗ đang mượn (Bài 48). Vì vậy thêm bound **`Copy`**, nối bằng `+`.

**Mệnh đề `where`** (slide trang 127): bound dài thì tách xuống dòng cho dễ đọc:
```rust
fn find_max_element<T>(v: &[T]) -> Option<T>
where
    T: PartialOrd + Copy,
{
    if v.is_empty() { return None; }   // slide: xử lý slice rỗng
    let mut max = v[0];
    for &n in v {
        if n > max { max = n; }
    }
    Some(max)
}
```
```
fn find_max_element<T>(v: &[T]) -> Option<T>  where T: PartialOrd + Copy
                   └┬┘     └─┬─┘      └───┬───┘        └────────┬────────┘
     khai báo tham số kiểu   slice của T   Option của T   trait bound: T phải so sánh được VÀ copy được
```
Kết quả: cùng **một** hàm chạy cho `&[i32]`, `&[f32]`, `&[char]`… và trả `None` cho slice rỗng.

### 5. Turbofish và suy luận kiểu
- Thường `T` được **suy ra** từ đối số: `find_max_element(&ints)` → `T = i32`.
- Muốn ghi rõ thì dùng **turbofish** `::<>`: `find_max_element::<f32>(&floats)` (slide trang 133).
- Slide trang 129: gọi với `&["apple", "banana"]` thì `T = &str`.
- Quy ước đặt tên: một chữ in hoa `T`, `U`, `V`; `E` cho kiểu lỗi; `K`, `V` cho key/value.

### 6. ⭐ Monomorphization: generics không tốn chi phí lúc chạy (slide trang 128)
Lúc compile, Rust **sinh riêng một bản hàm cho mỗi kiểu cụ thể** được dùng:
```
Bạn viết 1 hàm:                  Compiler sinh ra (ngầm):
find_max_element<T>(...)   ──►   find_max_element::<i32>(...)   // code tối ưu riêng cho i32
                                 find_max_element::<f32>(...)   // code tối ưu riêng cho f32
                                 find_max_element::<char>(...)
```
- **Không** có kiểm tra kiểu hay "dispatch" lúc chạy, nên nhanh như code viết tay cho từng kiểu.
- Đổi lại: **binary to hơn**, vì mỗi kiểu thêm một bản code.

Bằng chứng (code mục 4 bên dưới): cùng hàm `show_type<T>`, mỗi lần gọi in ra một `T` khác nhau:
```
[4] show_type::<u8>(42)  (hàm này có 1 byte tham số)
[4] show_type::<f64>(3.5)  (hàm này có 8 byte tham số)
[4] show_type::<&str>(hello)  (hàm này có 16 byte tham số)
```

🆚 **So với C/C++:**
| | C | C++ template | Rust generics |
|---|---|---|---|
| Cách làm | `void*` + kích thước + con trỏ hàm so sánh (`qsort`, `bsearch`), hoặc macro `#define MAX(a,b)` | `template<typename T>` | `fn f<T: Bound>` |
| An toàn kiểu | ❌ `void*` mất thông tin kiểu · macro tính `a` 2 lần (`MAX(i++, j)`) | ✅ | ✅ |
| Kiểm tra lúc nào | — | Khi **dùng** template với kiểu cụ thể → lỗi dài, khó đọc | Ngay khi **viết** hàm: thân hàm chỉ được dùng những gì bound cho phép |
| Chi phí lúc chạy | Gọi qua con trỏ hàm (chậm hơn) | 0 (sinh code riêng) | 0 (monomorphization) |

> 💡 **Embedded:** monomorphization làm **flash tăng** theo số kiểu bạn dùng. Trên MCU 64 KB flash, một hàm generic to dùng với 6 kiểu là 6 bản code. Khi flash chật, có cách khác là `dyn Trait` (một bản code, gọi qua vtable, giống con trỏ hàm của C). Phần này học ở section Traits.

### 7. Không cần `Copy`: trả về tham chiếu (bổ sung)
Bound `Copy` loại bỏ `String`, `Vec`… Nếu chỉ cần **xem** phần tử lớn nhất thì trả `&T`:
```rust
fn find_max_ref<T: PartialOrd>(v: &[T]) -> Option<&T> {
    let mut max = v.first()?;          // slice rỗng → None ngay (Bài 91)
    for n in v {
        if n > max { max = n; }        // &T so với &T: so GIÁ TRỊ (Bài 49)
    }
    Some(max)
}
find_max_ref(&vec!["apple".to_string(), "kiwi".to_string(), "mango".to_string()])  // Some("mango")
find_max_element(&names);   // ⛔ error[E0277]: the trait bound `String: Copy` is not satisfied
```

### 8. Embedded: một hàm `clamp` cho mọi kiểu
```rust
fn clamp<T: PartialOrd>(x: T, lo: T, hi: T) -> T {
    if x < lo { lo } else if x > hi { hi } else { x }
}
let pwm: u8   = clamp(130, 0, 100);      // 100
let temp: i16 = clamp(-55, -40, 125);    // -40
let volt: f32 = clamp(3.47, 0.0, 3.3);   // 3.3
```
Trong C phải viết `clamp_u8`, `clamp_i16`, `clamp_f32`, hoặc dùng macro (kèm bẫy tính 2 lần). (Thư viện chuẩn có sẵn `Ord::clamp` / `f32::clamp`.)

### 9. 💻 Code đầy đủ
📄 [projects/s16_105_generic_functions/src/main.rs](../projects/s16_105_generic_functions/src/main.rs) · chạy: `cargo run -q -p s16_105_generic_functions`

```rust
//! Section 16 - Bài 105: Generics syntax and Writing generic functions
//! Chạy: cargo run -q -p s16_105_generic_functions
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::fmt::Display;

// ── 1. Hàm KHÔNG generic: chỉ nhận slice i32 ────────────────────────
fn find_max_i32(v: &[i32]) -> Option<i32> {
    let mut max = v[0]; // ⚠️ slice rỗng → panic: index out of bounds
    for n in v {
        // n: &i32 → phải *n
        if *n > max {
            max = *n;
        }
    }
    Some(max)
}
// find_max_i32(&[1.5_f32, 2.5]);
//     ⛔ error[E0308]: mismatched types — expected `&[i32]`, found `&[f32; 2]`

// ── 2. Hàm GENERIC: <T> + trait bound ───────────────────────────────
// fn find_max_element(v: &[T]) -> Option<T>                → ⛔ E0425: cannot find type `T` in this scope
// fn find_max_element<T>(v: &[T]) -> Option<T>             → ⛔ E0369: binary operation `>` cannot be applied to type `T`
// fn find_max_element<T: PartialOrd>(v: &[T]) -> Option<T> → ⛔ E0508 / E0507: cannot move out of ... (T có thể không Copy)
fn find_max_element<T>(v: &[T]) -> Option<T>
where
    T: PartialOrd + Copy, // T phải so sánh được VÀ copy được
{
    if v.is_empty() {
        return None; // slide: xử lý slice rỗng trước
    }
    let mut max = v[0];
    for &n in v {
        // pattern &n: "mở" &T → n: T
        if n > max {
            max = n;
        }
    }
    Some(max)
}

// ── 3. Không cần Copy: trả về THAM CHIẾU ─────────────────────────────
fn find_max_ref<T: PartialOrd>(v: &[T]) -> Option<&T> {
    let mut max = v.first()?; // slice rỗng → return None ngay (Bài 91)
    for n in v {
        if n > max {
            max = n;
        }
    }
    Some(max)
}

// ── 4. Bằng chứng monomorphization: mỗi kiểu một bản hàm riêng ──────
fn show_type<T: Display>(x: T) {
    println!(
        "[4] show_type::<{}>({x})  (hàm này có {} byte tham số)",
        std::any::type_name::<T>(),
        size_of::<T>()
    );
}

// ── 5. Embedded: clamp dùng chung cho mọi kiểu so sánh được ─────────
fn clamp<T: PartialOrd>(x: T, lo: T, hi: T) -> T {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}

fn main() {
    // 1
    println!(
        "[1] find_max_i32(&[3, 9, 2]) = {:?}",
        find_max_i32(&[3, 9, 2])
    );

    // 2
    let ints = [10, 45, 7, 33];
    let floats = [1.5_f32, -2.0, 9.25, 3.0];
    println!("[2] ints   → {:?}", find_max_element(&ints));
    println!("[2] floats → {:?}", find_max_element(&floats));
    println!("[2] chars  → {:?}", find_max_element(&['r', 'u', 's', 't']));
    let empty: [i32; 0] = [];
    println!("[2] empty  → {:?}", find_max_element(&empty));
    println!(
        "[2] turbofish find_max_element::<f32> → {:?}",
        find_max_element::<f32>(&floats)
    );

    // 3
    let names = vec![
        String::from("apple"),
        String::from("kiwi"),
        String::from("mango"),
    ];
    println!(
        "[3] find_max_ref(&Vec<String>) → {:?}",
        find_max_ref(&names)
    );
    // find_max_element(&names);
    //     ⛔ error[E0277]: the trait bound `String: Copy` is not satisfied

    // 4
    show_type(42_u8);
    show_type(3.5_f64);
    show_type("hello");

    // 5
    let pwm: u8 = clamp(130, 0, 100);
    let temp: i16 = clamp(-55, -40, 125);
    let volt: f32 = clamp(3.47, 0.0, 3.3);
    println!("[5] clamp: pwm = {pwm}, temp = {temp}, volt = {volt}");
}
```

**Output:**
```
[1] find_max_i32(&[3, 9, 2]) = Some(9)
[2] ints   → Some(45)
[2] floats → Some(9.25)
[2] chars  → Some('u')
[2] empty  → None
[2] turbofish find_max_element::<f32> → Some(9.25)
[3] find_max_ref(&Vec<String>) → Some("mango")
[4] show_type::<u8>(42)  (hàm này có 1 byte tham số)
[4] show_type::<f64>(3.5)  (hàm này có 8 byte tham số)
[4] show_type::<&str>(hello)  (hàm này có 16 byte tham số)
[5] clamp: pwm = 100, temp = -40, volt = 3.3
```

### 🏋️ Bài tập
**Bài 1:** viết `fn find_min<T: PartialOrd + Copy>(v: &[T]) -> Option<T>`.
- **Lời giải:** giống `find_max_element`, đổi `n > max` thành `n < min`. Ngắn hơn với iterator: `v.iter().copied().reduce(|a, b| if b < a { b } else { a })`.

**Bài 2:** vì sao `fn largest<T>(a: T, b: T) -> T { if a > b { a } else { b } }` **không** cần `Copy`?
- **Lời giải:** `a`, `b` được **truyền theo giá trị** (hàm sở hữu chúng), nên trả về một trong hai chỉ là **move**, không phải chép ra từ chỗ mượn. Chỉ cần `T: PartialOrd`.

**Bài 3 (embedded):** viết `fn average<T: Into<f32> + Copy>(samples: &[T]) -> Option<f32>` dùng cho buffer ADC `u16` và `u8`.
- **Lời giải:**
  ```rust
  fn average<T: Into<f32> + Copy>(samples: &[T]) -> Option<f32> {
      if samples.is_empty() { return None; }
      let sum: f32 = samples.iter().map(|&s| s.into()).sum();
      Some(sum / samples.len() as f32)
  }
  ```

### ❓ Quiz
**Câu 1.** `fn f(v: &[T])` (chưa có `<T>`) báo gì?
A. Chạy bình thường  B. ⛔ không tìm thấy kiểu `T`

**Câu 2.** Vì sao cần `T: PartialOrd` cho hàm có `n > max`?
A. Để chạy nhanh  B. Vì `>` chỉ dùng được với kiểu có trait `PartialOrd`

**Câu 3.** `for &n in v` (v: `&[i32]`), `n` có kiểu gì?
A. `&i32`  B. `i32`

**Câu 4.** Monomorphization là gì?
A. Kiểm tra kiểu lúc chạy  B. Compiler sinh riêng một bản code cho mỗi kiểu cụ thể

**Câu 5.** Gọi `find_max_element(&vec_of_strings)` (bound `PartialOrd + Copy`)?
A. Chạy được  B. ⛔ `String: Copy` không thỏa

**Câu 6.** `find_max_element::<f32>(&a)` gọi là gì?
A. Turbofish  B. Closure

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Phải khai báo `<T>` sau tên hàm |
| 2 | **B** | Bound cho phép thân hàm dùng `>` |
| 3 | **B** | `&` trong pattern **mở** tham chiếu |
| 4 | **B** | Không tốn chi phí lúc chạy, đổi lại binary to hơn |
| 5 | **B** | Dùng bản `find_max_ref` trả `&T` |
| 6 | **A** | `::<Kiểu>` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Cú pháp | `fn name<T>(x: T)`: `<T>` **khai báo** tham số kiểu, bắt buộc |
| Trait bound | `<T: PartialOrd + Copy>` hoặc `where T: PartialOrd + Copy` → thân hàm chỉ dùng được những gì bound cho phép |
| Đi theo lỗi | thiếu `<T>` → E0425 · thiếu `PartialOrd` → E0369 · chép ra khỏi chỗ mượn → E0507/E0508 (thêm `Copy` hoặc trả `&T`) |
| Pattern `&n` | `&` trong pattern = mở tham chiếu → `n: T` |
| Suy kiểu | `T` suy ra từ đối số · ghi rõ bằng turbofish `f::<T>()` |
| Monomorphization | Mỗi kiểu một bản code → 0 chi phí lúc chạy, binary to hơn |
| So với C | Thay `void*` / macro bằng code an toàn kiểu, nhanh như viết tay |

> 🔑 **Ý quan trọng nhất:** generics = "viết một lần cho mọi kiểu **thỏa điều kiện**". Trait bound chính là "điều kiện" đó, và compiler kiểm tra nó **ngay khi viết hàm**.

---

## Bài 106: Function with multiple generic type parameters

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Phân biệt `<T>` (mọi đối số **cùng** kiểu) và `<T, U>` (đối số có thể **khác** kiểu)
- Gắn bound riêng cho từng tham số kiểu
- Biết khi nào compiler **không suy ra được** `T` và cách sửa bằng turbofish

### 1. `<T>`: một tham số kiểu, dùng nhiều lần (slide trang 130)
```rust
fn combine<T>(a: T, b: T) -> Vec<T> {
    let mut v = Vec::new();
    v.push(a);
    v.push(b);
    v
}
combine(3, 4)                                          // [3, 4]
combine("hello".to_string(), "world".to_string())      // ["hello", "world"]
combine(3, 4.0);
// ⛔ error[E0308]: mismatched types
//    help: the return type of this call is `{float}` due to the type of the argument passed
```
`T` chỉ khai báo **một lần** trong `<T>`, dùng cho cả `a` và `b`, nên **2 đối số phải cùng kiểu**. Gặp `3` thì compiler đã chốt `T` là số nguyên, nên `4.0` không khớp.

> 🔧 Clippy nhắc `vec_init_then_push` (nên viết `vec![a, b]`); code giữ y slide kèm `#[allow]`.

### 2. `<T, U>`: hai tham số kiểu (slide trang 131)
```rust
fn combine2<T, U>(a: T, b: U) -> (T, U) {
    (a, b)
}
combine2(3, "three")             // (3, "three")        T = i32,  U = &str
combine2("two", 2.0)             // ("two", 2.0)        T = &str, U = f64
combine2("one", "two".to_string())
combine2(3, 4)                   // (3, 4)  ✅ T = U = i32: vẫn được, không mâu thuẫn
```
Slide trang 132:
| | `<T>` | `<T, U>` |
|---|---|---|
| Ý nghĩa | Mọi chỗ dùng `T` là **cùng một** kiểu | `T` và `U` **có thể** khác nhau |
| Hai đối số khác kiểu | ⛔ E0308 | ✅ |
| Hai đối số cùng kiểu | ✅ | ✅ (T và U trùng nhau cũng được) |

### 3. Bound riêng cho từng tham số
```rust
fn print_pair<T, U>(a: T, b: U)
where
    T: Display,   // a in bằng {}
    U: Debug,     // b in bằng {:?}
{
    println!("a = {a}, b = {b:?}");
}
print_pair("sensor", [1, 2, 3]);    // mảng không có Display, nhưng có Debug → OK cho vị trí U
```

### 4. Khi compiler không suy ra được `T`
Nếu `T` chỉ xuất hiện ở **kiểu trả về**, không có trong đối số, thì không có gì để suy ra:
```rust
fn make<T: Default>() -> T { T::default() }
let x = make();
// ⛔ error[E0283]: type annotations needed  (help: consider giving `x` an explicit type)
let x: u32 = make();             // ✅ ghi kiểu cho biến
let y = make::<String>();        // ✅ turbofish
```
(Giống `"42".parse::<u32>()` ở Bài 26, và `collect::<Vec<_>>()`.)

### 5. T và U liên quan nhau (nâng cao, xem trước)
```rust
fn add<T, U>(a: T, b: U) -> T
where
    T: Add<U, Output = T>,       // "T cộng được với U, kết quả là T"
{
    a + b
}
add(2, 3)      // 5
add(1.5, 2.0)  // 3.5
```
Cú pháp `Output = T` (associated type) sẽ học ở section Traits.

### 6. 💡 Embedded: trộn số ADC thô với hệ số
```rust
fn scale<T, U>(raw: T, factor: U) -> f32
where
    T: Into<f32>,
    U: Into<f32>,
{
    raw.into() * factor.into()
}
scale(2048_u16, 0.805_f32)   // 1648.64 mV
scale(100_u8, 2_u16)         // 200
scale(5_i32, 1.0_f32);
// ⛔ error[E0277]: the trait bound `f32: From<i32>` is not satisfied
```
Vì sao `i32` không đổi sang `f32` được bằng `Into`? `f32` chỉ có 24 bit mantissa, `i32` lớn có thể **mất chính xác**. Rust chỉ cài `From` cho các phép đổi **không mất dữ liệu** (`u8`, `u16`, `i8`, `i16` → `f32`). Muốn ép thì phải viết rõ `as f32` (Bài 14).

### 7. 💻 Code đầy đủ
📄 [projects/s16_106_multiple_type_params/src/main.rs](../projects/s16_106_multiple_type_params/src/main.rs) · chạy: `cargo run -q -p s16_106_multiple_type_params`

```rust
//! Section 16 - Bài 106: Function with multiple generic type parameters
//! Chạy: cargo run -q -p s16_106_multiple_type_params
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::fmt::{Debug, Display};
use std::ops::Add;

// ── 1. MỘT tham số kiểu T dùng 2 lần → 2 đối số phải CÙNG kiểu ──────
#[allow(clippy::vec_init_then_push)] // giữ y hệt slide; clippy khuyên vec![a, b]
fn combine<T>(a: T, b: T) -> Vec<T> {
    let mut v = Vec::new();
    v.push(a);
    v.push(b);
    v
}
// combine(3, 4.0);
//     ⛔ error[E0308]: mismatched types — expected integer, found floating-point number

// ── 2. HAI tham số kiểu T, U → có thể khác nhau (hoặc giống nhau) ───
fn combine2<T, U>(a: T, b: U) -> (T, U) {
    (a, b)
}

fn swap<T, U>(pair: (T, U)) -> (U, T) {
    (pair.1, pair.0)
}

fn type_names<T, U>(_: &T, _: &U) -> (&'static str, &'static str) {
    (std::any::type_name::<T>(), std::any::type_name::<U>())
}

// ── 3. Bound riêng cho từng tham số + where ─────────────────────────
fn print_pair<T, U>(a: T, b: U)
where
    T: Display,
    U: Debug,
{
    println!("[3] a = {a} (Display), b = {b:?} (Debug)");
}

// ── 4. T và U liên quan nhau (nâng cao, xem trước) ──────────────────
fn add<T, U>(a: T, b: U) -> T
where
    T: Add<U, Output = T>, // "T cộng được với U và kết quả là T"
{
    a + b
}

// ── 5. Không suy ra được T → cần ghi rõ ─────────────────────────────
fn make<T: Default>() -> T {
    T::default()
}

// ── 6. Embedded: trộn ADC thô (u16) với hệ số (f32) ──────────────────
fn scale<T, U>(raw: T, factor: U) -> f32
where
    T: Into<f32>,
    U: Into<f32>,
{
    raw.into() * factor.into()
}
// scale(5_i32, 1.0_f32);
//     ⛔ error[E0277]: the trait bound `f32: From<i32>` is not satisfied (i32 → f32 có thể mất chính xác)

fn main() {
    // 1
    println!("[1] combine(3, 4) = {:?}", combine(3, 4));
    println!(
        "[1] combine(String, String) = {:?}",
        combine("hello".to_string(), "world".to_string())
    );

    // 2
    let t1 = combine2(3, "three");
    let t2 = combine2("two", 2.0);
    let t3 = combine2("one", "two".to_string());
    println!("[2] {t1:?}\n[2] {t2:?}\n[2] {t3:?}");
    println!(
        "[2] combine2(3, 4) = {:?} (T = U = i32 vẫn được)",
        combine2(3, 4)
    );
    println!("[2] kiểu của t2: {:?}", type_names(&t2.0, &t2.1));
    println!("[2] swap((1, 'x')) = {:?}", swap((1, 'x')));

    // 3
    print_pair("sensor", [1, 2, 3]);

    // 4
    println!("[4] add(2, 3) = {}", add(2, 3));
    println!("[4] add(1.5, 2.0) = {}", add(1.5, 2.0));

    // 5
    // let x = make();
    //     ⛔ error[E0283]: type annotations needed
    let x: u32 = make();
    let y = make::<String>(); // turbofish
    println!("[5] make::<u32>() = {x}, make::<String>() = {y:?}");

    // 6
    let mv = scale(2048_u16, 0.805_f32); // 12-bit ADC * mV/count
    println!("[6] scale(2048_u16, 0.805_f32) = {mv} mV");
    println!("[6] scale(100_u8, 2_u16) = {}", scale(100_u8, 2_u16));
}
```

**Output:**
```
[1] combine(3, 4) = [3, 4]
[1] combine(String, String) = ["hello", "world"]
[2] (3, "three")
[2] ("two", 2.0)
[2] ("one", "two")
[2] combine2(3, 4) = (3, 4) (T = U = i32 vẫn được)
[2] kiểu của t2: ("&str", "f64")
[2] swap((1, 'x')) = ('x', 1)
[3] a = sensor (Display), b = [1, 2, 3] (Debug)
[4] add(2, 3) = 5
[4] add(1.5, 2.0) = 3.5
[5] make::<u32>() = 0, make::<String>() = ""
[6] scale(2048_u16, 0.805_f32) = 1648.64 mV
[6] scale(100_u8, 2_u16) = 200
```

### 🏋️ Bài tập
**Bài 1:** viết `fn swap<T, U>(pair: (T, U)) -> (U, T)`.
- **Lời giải:** `(pair.1, pair.0)` → `swap((1, 'x')) = ('x', 1)` (có trong code).

**Bài 2:** `fn same<T>(a: T, b: T)` gọi với `same(1_u8, 2_u16)` có compile không?
- **Lời giải:** không, ⛔ E0308. `T` không thể vừa là `u8` vừa là `u16`. Muốn nhận 2 kiểu khác nhau thì dùng `<T, U>`.

### ❓ Quiz
**Câu 1.** `fn f<T>(a: T, b: T)` gọi `f(3, 4.0)`?
A. Chạy  B. ⛔ E0308

**Câu 2.** `fn g<T, U>(a: T, b: U)` gọi `g(3, 4)`?
A. ⛔ Lỗi vì T, U phải khác nhau  B. Chạy, T = U = i32

**Câu 3.** `let x = make();` với `fn make<T: Default>() -> T`?
A. x = 0  B. ⛔ E0283 type annotations needed

**Câu 4.** `5_i32.into()` thành `f32` được không?
A. Được  B. Không, vì có thể mất chính xác, Rust không cài `From<i32> for f32`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Một `T` = một kiểu |
| 2 | **B** | `T`, `U` **có thể** khác, không bắt buộc khác |
| 3 | **B** | Không có gì để suy ra `T` → ghi kiểu / turbofish |
| 4 | **B** | Dùng `as f32` nếu chấp nhận mất chính xác |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `<T>` | Mọi chỗ dùng `T` cùng một kiểu → đối số khác kiểu báo E0308 |
| `<T, U>` | Hai kiểu độc lập, trùng nhau cũng được |
| Bound riêng | `where T: Display, U: Debug` |
| Không suy ra được | `T` chỉ ở kiểu trả về → ghi kiểu biến hoặc turbofish |
| `Into<f32>` | Chỉ có cho phép đổi không mất dữ liệu (u8/u16/i8/i16 → f32) |

---

## Bài 107: Generic structs and Enums

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Định nghĩa struct và enum generic (`Point<T>`, `Pair<T, U>`, `MyEnum<T>`)
- Viết `impl<T>` cho mọi kiểu, `impl<T: Bound>` có điều kiện, và `impl Pair<i32>` cho riêng một kiểu
- Phân biệt `Self` và `self`
- Hiểu vì sao enum `Option<T>`, `Result<T, E>` lại là generic

### 1. Struct generic (slide trang 134–135)
```rust
struct Point<T> { x: T, y: T }               // x, y cùng kiểu T

let p_int = Point { x: 5, y: 10 };            // Point<i32>
let p_f   = Point { x: 1.5, y: 4.0 };         // Point<f64>
let p_u8  = Point::<u8> { x: 5, y: 10 };      // turbofish ép T = u8
let bad   = Point { x: 5, y: 4.0 };           // ⛔ error[E0308]: mismatched types

struct Pair2<T, U> { first: T, second: U }    // hai kiểu khác nhau
let pr = Pair2 { first: 5, second: "hi" };    // Pair2<i32, &str>
```
Struct generic cũng được **monomorphize**: mỗi kiểu cụ thể là một kiểu riêng, kích thước riêng (đã đo):
| Kiểu | Kích thước |
|---|---|
| `Point<u8>` | 2 byte |
| `Point<i32>` | 8 byte |
| `Point<f64>` | 16 byte |

Một struct có thể trộn field generic và field cụ thể: `struct Pair<T> { x: T, y: T, label: String }`.

### 2. Method cho struct generic: `impl<T>` (slide trang 136–139)
```rust
impl<T> Pair<T> {                       // <T> sau impl: "khai báo T cho cả khối"
    fn new(x: T, y: T, label: &str) -> Self { ... }
    fn get_label(&self) -> &str { &self.label }
    fn set_label(&mut self, new_label: &str) { ... }
    fn first(&self) -> &T { &self.x }   // trả &T → dùng cho MỌI T
}
impl Pair<T> { ... }
// ⛔ error[E0425]: cannot find type `T` in this scope → phải viết impl<T>
```
```
impl<T>   Pair<T>
    └┬┘       └┬┘
 khai báo T    dùng T: "cài method cho Pair<T> với mọi T"
```

### 3. Method có điều kiện, method cho riêng một kiểu
| Khối impl | Method có cho | Ví dụ |
|---|---|---|
| `impl<T> Pair<T>` | **Mọi** `T` | `new`, `get_label`, `first` |
| `impl<T: Copy> Pair<T>` | Chỉ khi `T: Copy` | `get_first(&self) -> T` |
| `impl<T: Display> Pair<T>` | Chỉ khi `T: Display` | `show()` |
| `impl Pair<i32>` | **Chỉ** `Pair<i32>` | `sum()` (slide trang 138–139) |
| `impl Pair<String>` | **Chỉ** `Pair<String>` | `get_first_string()` |

Các lỗi gặp trên đường đi (đã chạy thử):
```rust
impl<T> Pair<T> { fn get_first(&self) -> T { self.x } }
// ⛔ error[E0507]: cannot move out of `self.x` which is behind a shared reference
//    → thêm bound: impl<T: Copy> Pair<T>

let ps = Pair::new("a".to_string(), "b".to_string(), "...");
ps.get_first();
// ⛔ error[E0599]: the method `get_first` exists for struct `Pair<String>`,
//    but its trait bounds were not satisfied        (String không Copy)

impl Pair<String> { fn get_first(self) -> String { self.x } }
// ⛔ error[E0592]: duplicate definitions with name `get_first`
//    note: upstream crates may add a new impl of trait `Copy` for type `String` in future versions
//    → đổi tên: get_first_string
```
> 💡 Lỗi E0592 ở trên rất đáng chú ý. Hiện tại `String` **không** Copy, nên 2 khối impl chưa thật sự trùng. Nhưng compiler cẩn thận: *biết đâu sau này thư viện chuẩn cài `Copy` cho `String`*, khi đó `Pair<String>` sẽ có 2 hàm `get_first`. Vì vậy Rust cấm ngay từ bây giờ.

### 4. `Self` và `self` (slide trang 140)
| | Là gì | Ví dụ |
|---|---|---|
| `Self` (S hoa) | **Kiểu** đang được impl, kèm cả tham số generic | trong `impl<T> Point<T>`: `Self` = `Point<T>` |
| `self` (s thường) | **Instance** đang gọi method | `self.x` |

```rust
impl<T: PartialOrd + Copy> Point<T> {
    fn origin_like(x: T) -> Self { Self { x, y: x } }       // Self = Point<T>
    fn larger(&self, other: &Self) -> T { ... }             // &Self = &Point<T>
}
```

### 5. Enum generic (slide trang 141)
```rust
enum MyEnum<T> { A(T), B(T) }

impl<T> MyEnum<T> {
    fn get(&self) -> &T {
        match self { MyEnum::A(t) => t, MyEnum::B(t) => t }
    }
    fn set(&mut self, t: T) {
        match self { MyEnum::A(x) => *x = t, MyEnum::B(x) => *x = t }
    }
}
let mut e1 = MyEnum::A(5);          // MyEnum<i32>
let e2 = MyEnum::B("hello");        // MyEnum<&str>
let e3 = MyEnum::<u8>::A(5);        // turbofish
e1.set(10);
```
> 📝 Slide dùng `MyEnum::A(ref mut x) => *x = t`. Với `match self` (self là `&mut`), match ergonomics (Bài 58) đã tự cho `x: &mut T`, nên code mẫu viết gọn `MyEnum::A(x)`.

**Đây chính là cách thư viện chuẩn định nghĩa:**
```rust
enum Option<T>    { None, Some(T) }
enum Result<T, E> { Ok(T), Err(E) }
```

🆚 **So với C/C++:** C không có generics. Muốn "struct cho nhiều kiểu" thì phải dùng macro sinh struct (`DECLARE_POINT(int)`) hoặc field `void*` kèm `size`. C++ có class template `template<typename T> struct Point`.

### 6. 💡 Embedded (bổ sung)
**Cùng một struct cho số thô và số đã đổi đơn vị:**
```rust
struct Measurement<T> { value: T, timestamp: u32 }
Measurement { value: 2048_u16, timestamp: 1000 }    // giá trị ADC thô
Measurement { value: 1648.6_f32, timestamp: 1000 }  // đã đổi sang mV
```

**Const generics: tham số là một SỐ, không phải một kiểu** (xem trước):
```rust
struct RingBuffer<T, const N: usize> {
    buf: [T; N],          // mảng cố định N phần tử: KHÔNG heap
    head: usize,
    len: usize,
}
let mut rb: RingBuffer<u16, 4> = RingBuffer::new();   // 24 byte, nằm trên stack/static
```
Đây đúng là cách crate `heapless` làm `heapless::Vec<T, N>`: dung lượng cố định, biết trước RAM lúc compile, rất hợp với MCU. Push 5 phần tử vào buffer 4 chỗ thì ghi đè phần tử cũ nhất: `oldest = Some(20)`.

### 7. 💻 Code đầy đủ
📄 [projects/s16_107_generic_struct_enum/src/main.rs](../projects/s16_107_generic_struct_enum/src/main.rs) · chạy: `cargo run -q -p s16_107_generic_struct_enum`

```rust
//! Section 16 - Bài 107: Generic structs and Enums
//! Chạy: cargo run -q -p s16_107_generic_struct_enum
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::fmt::Display;

// ── 1. Struct generic một tham số ───────────────────────────────────
#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}
// Point { x: 5, y: 4.0 }
//     ⛔ error[E0308]: mismatched types — x, y cùng là T nên phải cùng kiểu

// ── 2. Struct hai tham số ────────────────────────────────────────────
#[derive(Debug)]
struct Pair2<T, U> {
    first: T,
    second: U,
}

// ── 3. Method: impl<T> + impl cụ thể (slide trang 139) ──────────────
#[derive(Debug)]
struct Pair<T> {
    x: T,
    y: T,
    label: String, // field cụ thể, không generic
}

// impl Pair<T> { ... }
//     ⛔ error[E0425]: cannot find type `T` in this scope  → phải viết impl<T>
impl<T> Pair<T> {
    fn new(x: T, y: T, label: &str) -> Self {
        Pair {
            x,
            y,
            label: String::from(label),
        }
    }
    fn get_label(&self) -> &str {
        &self.label
    }
    fn set_label(&mut self, new_label: &str) {
        self.label = String::from(new_label);
    }
    fn first(&self) -> &T {
        &self.x // trả &T → KHÔNG cần T: Copy
    }
}

impl<T: Copy> Pair<T> {
    // fn get_first(&self) -> T { self.x }  không có bound Copy:
    //     ⛔ error[E0507]: cannot move out of `self.x` which is behind a shared reference
    fn get_first(&self) -> T {
        self.x // T: Copy → copy ra được
    }
}

impl<T: Display> Pair<T> {
    fn show(&self) -> String {
        format!("{}: ({}, {})", self.label, self.x, self.y) // chỉ có khi T: Display
    }
}

impl Pair<i32> {
    fn sum(&self) -> i32 {
        self.x + self.y // chỉ có cho Pair<i32>
    }
}

impl Pair<String> {
    // fn get_first(self) -> String  → ⛔ error[E0592]: duplicate definitions with name `get_first`
    fn get_first_string(self) -> String {
        self.x
    }
}

// ── 4. Self vs self ─────────────────────────────────────────────────
impl<T: PartialOrd + Copy> Point<T> {
    fn origin_like(x: T) -> Self {
        Self { x, y: x } // Self = Point<T>
    }
    fn larger(&self, other: &Self) -> T {
        // self = instance, &Self = &Point<T>
        if self.x > other.x { self.x } else { other.x }
    }
}

// ── 5. Enum generic (slide trang 141) ───────────────────────────────
enum MyEnum<T> {
    A(T),
    B(T),
}

impl<T> MyEnum<T> {
    fn get(&self) -> &T {
        match self {
            MyEnum::A(t) => t,
            MyEnum::B(t) => t,
        }
    }
    fn set(&mut self, t: T) {
        match self {
            MyEnum::A(x) => *x = t,
            MyEnum::B(x) => *x = t,
        }
    }
}

// ── 6. Embedded (bổ sung): Measurement<T> + const generics ──────────
#[derive(Debug)]
struct Measurement<T> {
    value: T,
    timestamp: u32,
}

struct RingBuffer<T, const N: usize> {
    buf: [T; N],
    head: usize,
    len: usize,
}

impl<T: Copy + Default, const N: usize> RingBuffer<T, N> {
    fn new() -> Self {
        Self {
            buf: [T::default(); N],
            head: 0,
            len: 0,
        }
    }
    fn push(&mut self, x: T) {
        self.buf[(self.head + self.len) % N] = x;
        if self.len < N {
            self.len += 1;
        } else {
            self.head = (self.head + 1) % N; // đầy → ghi đè phần tử cũ nhất
        }
    }
    fn oldest(&self) -> Option<T> {
        (self.len > 0).then(|| self.buf[self.head])
    }
}

fn main() {
    // 1
    let p_int = Point { x: 5, y: 10 };
    let p_f = Point { x: 1.5, y: 4.0 };
    let p_u8 = Point::<u8> { x: 5, y: 10 }; // turbofish ép T = u8
    println!("[1] {p_int:?} {p_f:?} {p_u8:?}  (p_int.y = {})", p_int.y);
    println!(
        "[1] size_of Point<u8> = {}, Point<i32> = {}, Point<f64> = {}",
        size_of::<Point<u8>>(),
        size_of::<Point<i32>>(),
        size_of::<Point<f64>>()
    );

    // 2
    let pr = Pair2 {
        first: 5,
        second: "hi",
    };
    println!("[2] {pr:?} → first = {}, second = {}", pr.first, pr.second);

    // 3
    let mut p = Pair::new(3, 4, "pair-int");
    p.set_label("toạ độ");
    println!(
        "[3] label = {}, get_first = {}, first = {}, sum = {}, show = {}",
        p.get_label(),
        p.get_first(),
        p.first(),
        p.sum(),
        p.show()
    );
    let ps = Pair::new("a".to_string(), "b".to_string(), "pair-string");
    println!("[3] Pair<String>.first() = {}", ps.first());
    // ps.get_first();
    //     ⛔ error[E0599]: the method `get_first` exists for struct `Pair<String>`, but its trait bounds were not satisfied
    println!(
        "[3] Pair<String>.get_first_string() = {}",
        ps.get_first_string()
    );

    // 4
    let a = Point::origin_like(7);
    let b = Point { x: 9, y: 0 };
    println!(
        "[4] origin_like(7) = {a:?}, a.larger(&b) = {}",
        a.larger(&b)
    );

    // 5
    let mut e1 = MyEnum::A(5);
    let e2 = MyEnum::B("hello");
    let e3 = MyEnum::<u8>::A(5);
    println!("[5] e1.get() = {}, e2.get() = {}", e1.get(), e2.get());
    e1.set(10);
    println!(
        "[5] e1.get() after set() = {}, e3: MyEnum<u8> = {}",
        e1.get(),
        e3.get()
    );

    // 6
    let raw = Measurement {
        value: 2048_u16,
        timestamp: 1000,
    };
    let mv = Measurement {
        value: 1648.6_f32,
        timestamp: 1000,
    };
    println!(
        "[6] {raw:?} ({} byte) | {mv:?} ({} byte)",
        size_of::<Measurement<u16>>(),
        size_of::<Measurement<f32>>()
    );
    println!(
        "[6] t = {} ms: raw = {} → {} mV",
        raw.timestamp, raw.value, mv.value
    );
    let mut rb: RingBuffer<u16, 4> = RingBuffer::new();
    for s in [10, 20, 30, 40, 50] {
        rb.push(s);
    }
    println!(
        "[6] RingBuffer<u16, 4> sau 5 lần push: oldest = {:?}, len = {}, {} byte",
        rb.oldest(),
        rb.len,
        size_of::<RingBuffer<u16, 4>>()
    );
}
```

**Output:**
```
[1] Point { x: 5, y: 10 } Point { x: 1.5, y: 4.0 } Point { x: 5, y: 10 }  (p_int.y = 10)
[1] size_of Point<u8> = 2, Point<i32> = 8, Point<f64> = 16
[2] Pair2 { first: 5, second: "hi" } → first = 5, second = hi
[3] label = toạ độ, get_first = 3, first = 3, sum = 7, show = toạ độ: (3, 4)
[3] Pair<String>.first() = a
[3] Pair<String>.get_first_string() = a
[4] origin_like(7) = Point { x: 7, y: 7 }, a.larger(&b) = 9
[5] e1.get() = 5, e2.get() = hello
[5] e1.get() after set() = 10, e3: MyEnum<u8> = 5
[6] Measurement { value: 2048, timestamp: 1000 } (8 byte) | Measurement { value: 1648.6, timestamp: 1000 } (8 byte)
[6] t = 1000 ms: raw = 2048 → 1648.6 mV
[6] RingBuffer<u16, 4> sau 5 lần push: oldest = Some(20), len = 4, 24 byte
```

### 🏋️ Bài tập
**Bài 1:** thêm cho `Point<T>` method `fn swap(self) -> Point<T>` đổi chỗ `x`, `y`. Có cần bound không?
- **Lời giải:** `fn swap(self) -> Self { Self { x: self.y, y: self.x } }` đặt trong `impl<T> Point<T>`. **Không cần bound**, vì `self` được nhận theo giá trị (sở hữu), nên chỉ là move các field.

**Bài 2:** chỉ cho `Point<f32>` method `fn distance(&self) -> f32` (khoảng cách tới gốc).
- **Lời giải:** `impl Point<f32> { fn distance(&self) -> f32 { (self.x * self.x + self.y * self.y).sqrt() } }`. Gọi trên `Point<i32>` sẽ báo lỗi không có method.

**Bài 3 (embedded):** khai báo `enum Reading<T> { Valid(T), OutOfRange(T), Missing }` và viết `fn value(&self) -> Option<&T>`.
- **Lời giải:** `match self { Reading::Valid(v) | Reading::OutOfRange(v) => Some(v), Reading::Missing => None }`

### ❓ Quiz
**Câu 1.** `impl Pair<T> { ... }` (thiếu `<T>` sau `impl`)?
A. Chạy  B. ⛔ E0425: không tìm thấy `T`

**Câu 2.** Method trong `impl Pair<i32>` có gọi được trên `Pair<f64>` không?
A. Có  B. Không

**Câu 3.** `get_first(&self) -> T { self.x }` cần bound gì?
A. Không cần  B. `T: Copy` (hoặc đổi sang trả `&T`)

**Câu 4.** Trong `impl<T> Point<T>`, `Self` là gì?
A. Instance hiện tại  B. Kiểu `Point<T>`

**Câu 5.** `Option<T>` có phải enum generic không?
A. Có  B. Không

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `impl<T>` khai báo `T` cho cả khối |
| 2 | **B** | Method cho riêng kiểu cụ thể |
| 3 | **B** | Không được move ra khỏi `&self` |
| 4 | **B** | `self` (thường) mới là instance |
| 5 | **A** | `enum Option<T> { None, Some(T) }` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Struct generic | `struct Point<T> { x: T, y: T }` · `Point::<u8> { .. }` · mỗi kiểu là một kiểu riêng (size riêng) |
| `impl<T>` | Bắt buộc khai báo `<T>` sau `impl` |
| Impl có điều kiện | `impl<T: Copy>`, `impl<T: Display>` → method chỉ có khi bound thỏa (E0599 nếu không) |
| Impl cụ thể | `impl Pair<i32>` → method chỉ cho kiểu đó · trùng tên với impl generic → E0592 |
| `Self` / `self` | Kiểu / instance |
| Enum generic | `enum MyEnum<T>`, chính là `Option<T>`, `Result<T, E>` |
| Embedded | `const N: usize` → buffer cố định không heap (heapless) |

---

## Bài 108: Exercise-diy-13: Generic Stack

> ⚠️ Số bài **108** là tạm đoán (đề được gửi không kèm số bài).
>
> 📝 Code: [exercises/s16_108_diy13_generic_stack/src/main.rs](../exercises/s16_108_diy13_generic_stack/src/main.rs) · Lời giải của khóa: `niekiran-Rust/solutions/exercise-diy-13.rs`

### 1. Đề bài
Cài đặt một **stack generic** đơn giản.
- Định nghĩa struct `Stack` generic, chứa phần tử **kiểu bất kỳ**.
- Các method:

| Method | Việc |
|---|---|
| `new` | Tạo stack rỗng |
| `push` | Thêm phần tử vào đỉnh |
| `pop` | Lấy ra và trả về phần tử ở đỉnh |
| `peek` | Trả về **tham chiếu** tới phần tử đỉnh, không lấy ra |
| `is_empty` | Stack rỗng? |
| `size` | Số phần tử |
| `clear` | Xóa hết |

- **Gợi ý:** struct `Stack` generic theo `T`, dùng `Vec` để chứa phần tử. Code khung `stack.rs`: `cargo new stack` rồi chép vào `main.rs`.

### 2. Kiến thức cần dùng
| Kiến thức | Bài |
|---|---|
| Struct generic + `impl<T>` | 107 |
| `Vec`: `push`, `pop`, `last`, `len`, `clear` | 74–78 |
| `Option` cho trường hợp rỗng | 72 |
| `&self` / `&mut self` | 65 |
| Unit test | 23–26 |

### 3. Lời giải: vì sao chọn từng chữ ký hàm
```
           push(&mut self, T)         pop(&mut self) -> Option<T>
                 │                          ▲
                 ▼                          │
        ┌────────────────┐  ◄── đỉnh (items.last())   peek(&self) -> Option<&T>
        │      "run"     │
        ├────────────────┤
        │    "config"    │
        ├────────────────┤
        │     "init"     │  ◄── đáy (items[0])
        └────────────────┘
         items: Vec<T>
```
| Method | Chữ ký | Vì sao |
|---|---|---|
| `new` | `fn new() -> Self` | Associated function (constructor, Bài 66) |
| `push` | `fn push(&mut self, item: T)` | Sửa stack → `&mut self` · nhận **quyền sở hữu** item |
| `pop` | `fn pop(&mut self) -> Option<T>` | Stack rỗng → `None` (không panic) · trả **quyền sở hữu** cho người gọi |
| `peek` | `fn peek(&self) -> Option<&T>` | Chỉ xem → `&self` · trả **tham chiếu**, nên **không cần `T: Copy`** |
| `is_empty`, `size` | `&self` | Chỉ đọc |
| `clear` | `&mut self` | Sửa stack |

Nhờ không có bound nào trên `T`, `Stack<i32>`, `Stack<String>`, `Stack<f64>` đều chạy.

**Bổ sung:**
- `peek_mut(&mut self) -> Option<&mut T>`: sửa phần tử đỉnh tại chỗ.
- `impl<T: Debug> Stack<T> { fn print(&self) }`: method chỉ có khi `T` in được (Bài 107).
- **Clippy `new_without_default`:** nếu struct và `new()` là `pub`, clippy nhắc *"you should consider adding a `Default` implementation"* (đã chạy thử). Code thêm `#[derive(Default)]`.

```rust
//! Section 16 - Bài 108: Exercise-diy-13 — Generic Stack
//!
//! Chạy:      cargo run -q -p s16_108_diy13_generic_stack
//! Chạy test: cargo test -p s16_108_diy13_generic_stack

use std::fmt::Debug;

/// Stack generic: chứa phần tử kiểu T bất kỳ
#[derive(Default)] // clippy new_without_default: có new() không tham số thì nên có Default
struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    /// Tạo stack rỗng
    fn new() -> Self {
        Stack { items: Vec::new() }
    }

    /// Thêm vào đỉnh (cần &mut self vì thay đổi stack)
    fn push(&mut self, item: T) {
        self.items.push(item);
    }

    /// Lấy ra phần tử đỉnh — None nếu rỗng (trả quyền sở hữu T cho người gọi)
    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    /// Xem phần tử đỉnh, KHÔNG lấy ra → trả &T (không cần T: Copy)
    fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    /// Sửa phần tử đỉnh tại chỗ (bổ sung)
    fn peek_mut(&mut self) -> Option<&mut T> {
        self.items.last_mut()
    }

    fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    fn size(&self) -> usize {
        self.items.len()
    }

    fn clear(&mut self) {
        self.items.clear();
    }
}

impl<T: Debug> Stack<T> {
    /// Chỉ có khi T in được bằng {:?} — in từ ĐỈNH xuống đáy
    fn print(&self) {
        let top_down: Vec<&T> = self.items.iter().rev().collect();
        println!("    (đỉnh → đáy) {top_down:?}");
    }
}

// ── Mở rộng (embedded): stack dung lượng cố định, không heap ────────
struct FixedStack<T, const N: usize> {
    items: [Option<T>; N],
    len: usize,
}

impl<T, const N: usize> FixedStack<T, N> {
    fn new() -> Self {
        Self {
            items: [const { None }; N],
            len: 0,
        }
    }
    /// Đầy → trả lại item trong Err (không panic, không mất dữ liệu)
    fn push(&mut self, item: T) -> Result<(), T> {
        if self.len == N {
            return Err(item);
        }
        self.items[self.len] = Some(item);
        self.len += 1;
        Ok(())
    }
    fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        self.items[self.len].take()
    }
}

fn main() {
    // Demo của khóa
    let mut stack = Stack::new();
    stack.push(1);
    stack.push(2);
    println!("Top element is: {:?}", stack.peek());
    println!("Stack size: {}", stack.size());

    // Stack<String>: chứng minh generic, không cần Copy
    let mut words: Stack<String> = Stack::new();
    for w in ["init", "config", "run"] {
        words.push(w.to_string());
    }
    words.print();
    if let Some(top) = words.peek_mut() {
        top.push('!');
    }
    println!("pop → {:?}, pop → {:?}", words.pop(), words.pop());
    println!("size = {}, is_empty = {}", words.size(), words.is_empty());
    words.clear();
    println!(
        "sau clear: is_empty = {}, pop → {:?}",
        words.is_empty(),
        words.pop()
    );

    // RPN (ký pháp Ba Lan ngược) "3 4 + 2 *" = 14
    let mut rpn: Stack<i32> = Stack::new();
    for tok in "3 4 + 2 *".split_whitespace() {
        match tok {
            "+" | "*" => {
                let b = rpn.pop().expect("thiếu toán hạng");
                let a = rpn.pop().expect("thiếu toán hạng");
                rpn.push(if tok == "+" { a + b } else { a * b });
            }
            n => rpn.push(n.parse().expect("số không hợp lệ")),
        }
    }
    println!("RPN \"3 4 + 2 *\" = {:?}", rpn.pop());

    // FixedStack<u8, 2>
    let mut fs: FixedStack<u8, 2> = FixedStack::new();
    println!(
        "FixedStack<u8, 2>: push 1 → {:?}, push 2 → {:?}, push 3 → {:?}, pop → {:?}",
        fs.push(1),
        fs.push(2),
        fs.push(3),
        fs.pop()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_stack_is_empty() {
        let s: Stack<i32> = Stack::new();
        assert!(s.is_empty());
        assert_eq!(s.size(), 0);
        assert_eq!(s.peek(), None);
    }

    #[test]
    fn lifo_order() {
        let mut s = Stack::new();
        s.push('a');
        s.push('b');
        s.push('c');
        assert_eq!(s.pop(), Some('c'));
        assert_eq!(s.pop(), Some('b'));
        assert_eq!(s.pop(), Some('a'));
        assert_eq!(s.pop(), None);
    }

    #[test]
    fn peek_does_not_remove() {
        let mut s = Stack::new();
        s.push(String::from("x"));
        assert_eq!(s.peek(), Some(&String::from("x")));
        assert_eq!(s.size(), 1);
    }

    #[test]
    fn clear_empties_stack() {
        let mut s = Stack::new();
        s.push(33.3);
        s.push(34.9);
        s.clear();
        assert!(s.is_empty());
        assert_eq!(s.pop(), None);
    }

    #[test]
    fn fixed_stack_full_returns_err() {
        let mut fs: FixedStack<u8, 1> = FixedStack::new();
        assert_eq!(fs.push(7), Ok(()));
        assert_eq!(fs.push(8), Err(8));
        assert_eq!(fs.pop(), Some(7));
        assert_eq!(fs.pop(), None);
    }
}
```

**Output** `cargo run -q -p s16_108_diy13_generic_stack`:
```
Top element is: Some(2)
Stack size: 2
    (đỉnh → đáy) ["run", "config", "init"]
pop → Some("run!"), pop → Some("config")
size = 1, is_empty = false
sau clear: is_empty = true, pop → None
RPN "3 4 + 2 *" = Some(14)
FixedStack<u8, 2>: push 1 → Ok(()), push 2 → Ok(()), push 3 → Err(3), pop → Some(2)
```

**Output** `cargo test -p s16_108_diy13_generic_stack`:
```
running 5 tests
test tests::clear_empties_stack ... ok
test tests::new_stack_is_empty ... ok
test tests::peek_does_not_remove ... ok
test tests::lifo_order ... ok
test tests::fixed_stack_full_returns_err ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Demo **RPN** (ký pháp Ba Lan ngược) `"3 4 + 2 *"`: gặp số thì push; gặp toán tử thì pop 2 số, tính, rồi push kết quả. Ra `(3 + 4) * 2 = 14`. Đây là cách các máy tính bỏ túi đời đầu và nhiều parser lệnh hoạt động.

### 4. 🆚 So với C
```c
#define STACK_MAX 32
typedef struct { int items[STACK_MAX]; int top; } IntStack;   // chỉ cho int
int  push(IntStack *s, int v) { if (s->top == STACK_MAX) return -1; s->items[s->top++] = v; return 0; }
int  pop(IntStack *s, int *out) { if (s->top == 0) return -1; *out = s->items[--s->top]; return 0; }
```
- Muốn stack cho `float`, cho struct… thì phải chép code, hoặc dùng `void*` + `elem_size` + `memcpy` (mất an toàn kiểu).
- Rust: **một** `Stack<T>` cho mọi kiểu. Stack rỗng trả `Option`, không có mã lỗi `-1` để quên kiểm tra.

> 💡 **Embedded (mở rộng):** MCU thường không có heap, nên dùng `FixedStack<T, const N: usize>` với mảng cố định `[Option<T>; N]`. Khi đầy, `push` trả `Err(item)` (trả lại item, không mất dữ liệu, không panic):
> ```
> FixedStack<u8, 2>: push 1 → Ok(()), push 2 → Ok(()), push 3 → Err(3), pop → Some(2)
> ```
> Dùng cho: undo stack, stack trạng thái menu lồng nhau trên LCD, máy tính RPN qua UART. (Crate `heapless::Vec<T, N>` làm sẵn việc này.)

### ❓ Quiz
**Câu 1.** Vì sao `peek` trả `Option<&T>` mà không phải `Option<T>`?
A. Cho nhanh  B. Không lấy phần tử ra, và không bắt `T` phải `Copy`

**Câu 2.** `pop()` trên stack rỗng?
A. Panic  B. `None`

**Câu 3.** `Stack<String>` có dùng được không, khi `impl<T> Stack<T>` không có bound nào?
A. Có  B. Không

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `Vec::last()` trả `Option<&T>` |
| 2 | **B** | `Vec::pop()` trả `Option<T>` |
| 3 | **A** | Không bound → mọi `T` |

---

## 🏁 Tổng kết Section 16: Generics

| Chủ đề | Nhớ gì |
|---|---|
| Ý tưởng | Viết code **một lần** cho nhiều kiểu mà vẫn kiểm tra kiểu chặt chẽ · dùng cho hàm, struct, enum, method, trait |
| Cú pháp hàm | `fn f<T>(x: T) -> T` · khai báo `<T>` sau tên hàm, thiếu thì compiler báo "cannot find type `T`" |
| Trait bound | `T: PartialOrd + Copy` hoặc mệnh đề `where T: ...` · chỉ dùng được thao tác mà bound cho phép |
| Nhiều tham số | `<T>` dùng cho 2 đối số thì 2 đối số **cùng kiểu** · muốn khác kiểu dùng `<T, U>` |
| Suy kiểu | `T` được suy từ đối số · không suy được thì dùng turbofish `f::<u8>()` |
| Struct/enum generic | `struct Point<T> { x: T, y: T }` · `impl<T> Point<T> { .. }` · impl riêng cho kiểu cụ thể: `impl Point<f32> { .. }` · `enum Option<T>`, `Result<T, E>` |
| Method có điều kiện | `impl<T: Display> Pair<T> { .. }`: method chỉ tồn tại khi `T` thỏa bound |
| Monomorphization | Compiler sinh **một bản riêng cho mỗi kiểu** → không tốn chi phí lúc chạy, nhưng binary lớn hơn (lưu ý flash trên MCU) |
| Const generics | `struct Stack<T, const N: usize>`: dung lượng cố định lúc compile, không cần heap (hợp với embedded) |
| So với C/C++ | C: `void*` + hàm callback (mất kiểm tra kiểu) hoặc macro · C++ template kiểm tra lúc dùng, Rust kiểm tra bound ngay lúc viết |

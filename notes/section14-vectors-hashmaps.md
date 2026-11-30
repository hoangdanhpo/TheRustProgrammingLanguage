# Section 14: Vectors and HashMaps

> ⚠️ Tên section đang **đặt tạm** ("in this section, we will understand how to use Vectors and hashmap data structures"), bạn xác nhận lại trên Udemy giúp nhé.
> Slide: `rust-part-2-Section-13-Vectors-to-Section-20-Closures.pdf`, trang 4–16 (mục "13) Vectors" trong PDF).

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 74 | Introduction to Vectors | [Bài 74](#bài-74-introduction-to-vectors) | [s14_74_vectors_intro](../projects/s14_74_vectors_intro/src/main.rs) |
| 75 | Vectors under the hood | [Bài 75](#bài-75-vectors-under-the-hood) | [s14_75_vec_internals](../projects/s14_75_vec_internals/src/main.rs) |
| 76 | Vector indexing | [Bài 76](#bài-76-vector-indexing) | [s14_76_vec_indexing](../projects/s14_76_vec_indexing/src/main.rs) |
| 77 | Slice of a vector | [Bài 77](#bài-77-slice-of-a-vector) | [s14_77_vec_slice](../projects/s14_77_vec_slice/src/main.rs) |
| 78 | Vector methods: push(), pop(), shrink_to_fit() | [Bài 78](#bài-78-vector-methods-push-pop-shrink_to_fit) | [s14_78_vec_push_pop](../projects/s14_78_vec_push_pop/src/main.rs) |
| 79 | Exercise-diy-11 | [Bài 79](#bài-79-exercise-diy-11-weather-station) | [s14_79_diy11_weather_station](../exercises/s14_79_diy11_weather_station/src/main.rs) |
| 80 | Vector methods: drain(), extract_if() | [Bài 80](#bài-80-vector-methods-drain-extract_if) | [s14_80_vec_drain](../projects/s14_80_vec_drain/src/main.rs) |
| 81 | Vector methods: retain(), retain_mut() | [Bài 81](#bài-81-vector-methods-retain-retain_mut) | [s14_81_vec_retain](../projects/s14_81_vec_retain/src/main.rs) |
| 82 | Vector methods: split() and friends | [Bài 82](#bài-82-vector-methods-split-and-friends) | [s14_82_vec_split](../projects/s14_82_vec_split/src/main.rs) |
| 83 | Vector methods: splice(), append(), extend() | [Bài 83](#bài-83-vector-methods-splice-append-extend) | [s14_83_vec_splice_append_extend](../projects/s14_83_vec_splice_append_extend/src/main.rs) |
| 84 | Vector methods: prepend using index() and splice() | [Bài 84](#bài-84-so-sánh-vector-và-prepend) | [s14_84_vec_compare_prepend](../projects/s14_84_vec_compare_prepend/src/main.rs) |
| 85 | VecDeque | [Bài 85](#bài-85-vecdeque) | [s14_85_vecdeque](../projects/s14_85_vecdeque/src/main.rs) |
| 86 | HashMap and its methods part-1 | [Bài 86](#bài-86-hashmap-and-its-methods-part-1) | [s14_86_hashmap](../projects/s14_86_hashmap/src/main.rs) |
| 87 | HashMap and its methods part-2 | [Bài 87](#bài-87-hashmap-and-its-methods-part-2) | [s14_87_hashmap_word_count](../projects/s14_87_hashmap_word_count/src/main.rs) |

➡️ [Tổng kết phần Vectors](#-tổng-kết-phần-vectors-bài-7485) · [Tổng kết Section 14](#-tổng-kết-section-14-vectors-and-hashmaps)

---

## Bài 74: Introduction to Vectors

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết `Vec<T>` là gì, khác array ở đâu
- Tạo `Vec` bằng `Vec::new()`, `vec![]`, và từ array
- Biết vì sao `Vec` cần ghi kiểu khi rỗng, và in bằng `{:?}`

### 1. Array cố định → Vec co giãn được
| | Array `[T; N]` (Bài 17) | `Vec<T>` |
|---|---|---|
| Kích thước | **Cố định** lúc compile | **Thay đổi** lúc chạy |
| Dữ liệu nằm ở | Stack (thường) | **Heap**, liên tục (contiguous) |
| Thêm / bớt phần tử | ❌ | ✅ `push`, `pop`, `insert`, `remove`... |
| Truy cập ngẫu nhiên `v[i]` | ✅ | ✅ |

- `Vec<T>` là một **struct generic** trong module `std::vec`. `T` là kiểu phần tử, **mọi phần tử cùng kiểu**: `Vec<i32>`, `Vec<f32>`, `Vec<String>`, `Vec<Option<i32>>`...
- Tài liệu: [doc.rust-lang.org/std/vec/struct.Vec.html](https://doc.rust-lang.org/std/vec/struct.Vec.html) có `push`, `pop`, `reserve`, `shrink_to_fit`, `split_off`...

🆚 **So với C/C++:** `Vec` chính là cái **mảng động** mà dân C vẫn tự viết:
```c
typedef struct { int *ptr; size_t len; size_t cap; } IntVec;   // ← đúng y bố cục của Vec<i32>
void push(IntVec *v, int x) {
    if (v->len == v->cap) { v->cap = v->cap ? v->cap * 2 : 4; v->ptr = realloc(v->ptr, v->cap * sizeof(int)); }
    v->ptr[v->len++] = x;
}
```
Các bẫy của bản C: quên kiểm tra `realloc` trả `NULL`, giữ con trỏ cũ sau `realloc`, quên `free`, ghi tràn `ptr[len]`. `Vec` của Rust xử lý **tất cả**. C++ có `std::vector<int>`.

### 2. Tạo Vec
```rust
let mut v = Vec::new();         // kiểu CHƯA biết...
v.push(1);                      // ...tới đây compiler suy ra Vec<i32>
let mut typed: Vec<i32> = Vec::new();   // ghi rõ kiểu
let a = vec![1, 2, 3];          // macro vec!
let zeros = vec![0u8; 8];       // 8 số 0
let empty: Vec<f32> = vec![];   // rỗng → phải ghi kiểu
```
| Code | Lỗi thật |
|---|---|
| `let v = Vec::new();` (không dùng gì thêm) | ⛔ `error[E0282]: type annotations needed for 'Vec<_>'` |
| `let v = vec![1, 2]; v.push(3);` | ⛔ `error[E0596]: cannot borrow 'v' as mutable, as it is not declared as mutable` |
| `let mut m = vec![1, 2]; m.push(3.5);` | ⛔ `error[E0308]: mismatched types` |

- `Vec::new()` **chưa cấp phát heap**: `len = 0, capacity = 0` (đã chạy thử). Push lần đầu mới cấp phát (capacity 4 với `i32`).

### 3. Array → Vec
```rust
let arr = [1, 2, 3, 4];
let vec1 = arr.to_vec();              // copy sang heap
let vec2 = Vec::from(arr);
let vec3 = Vec::from([1, 2, 3, 4]);
let vec4 = Vec::from([10; 5]);        // [10, 10, 10, 10, 10]
```

### 4. In Vec: `{:?}`
```rust
println!("{}", a);
// ⛔ error[E0277]: `Vec<{integer}>` doesn't implement `std::fmt::Display`
println!("{:?}", a);    // ✅ [1, 2, 3]
```

### 5. Capacity tăng dần (chi tiết ở [Bài 75](#bài-75-vectors-under-the-hood))
Push 10 phần tử `i32`, capacity sau mỗi lần push: `[4, 4, 4, 4, 8, 8, 8, 8, 16, 16]`. Biết trước số lượng thì dùng `Vec::with_capacity(10)`: **cấp phát 1 lần**.

> 💡 **Embedded:**
> - `Vec` cần **bộ cấp phát heap** (allocator). Firmware `#![no_std]` thuần **không có** `Vec`.
> - Thay thế: **array** `[T; N]`, hoặc crate **`heapless::Vec<T, N>`** (capacity cố định N, nằm trên stack hoặc static, `push` trả `Err` khi đầy).
> - MCU lớn (ESP32 + ESP-IDF `std`, hoặc dùng crate `alloc` với global allocator) thì có `Vec`. Khi đó nên cấp phát **một lần lúc khởi động** (`with_capacity`) để tránh phân mảnh.

### 6. 💻 Code đầy đủ
📄 [projects/s14_74_vectors_intro/src/main.rs](../projects/s14_74_vectors_intro/src/main.rs) · chạy: `cargo run -q -p s14_74_vectors_intro`
```rust
//! Section 14 - Bài 74: Introduction to Vectors
//! Chạy: cargo run -q -p s14_74_vectors_intro
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[allow(clippy::vec_init_then_push)]
fn main() {
    // ── 1. Vec::new() + push (ví dụ trên slide) ─────────────────────
    // (clippy vec_init_then_push khuyên viết vec![1, 2, 3, 4, 5]; giữ như slide → #[allow] trên main)
    let mut v = Vec::new(); // kiểu CHƯA biết...
    v.push(1); // ...tới đây compiler suy ra Vec<i32>
    v.push(2);
    v.push(3);
    v.push(4);
    v.push(5);
    print!("[1] for i in v:");
    for i in &v {
        print!(" {i}");
    }
    println!("  (kiểu: {})", std::any::type_name_of_val(&v));
    // let v = Vec::new();   (không dùng gì thêm)
    //     ⛔ error[E0282]: type annotations needed for `Vec<_>`

    // ── 2. Ghi rõ kiểu; Vec rỗng chưa cấp phát heap ─────────────────
    let mut typed: Vec<i32> = Vec::new();
    println!(
        "[2] Vec::new(): len = {}, capacity = {} (chưa cấp phát heap)",
        typed.len(),
        typed.capacity()
    );
    typed.push(42);
    println!(
        "[2] sau push(42): len = {}, capacity = {}",
        typed.len(),
        typed.capacity()
    );
    // let v = vec![1, 2]; v.push(3);
    //     ⛔ error[E0596]: cannot borrow `v` as mutable, as it is not declared as mutable

    // ── 3. Macro vec! ───────────────────────────────────────────────
    let a = vec![1, 2, 3];
    let zeros = vec![0u8; 8]; // 8 số 0 (giống [0u8; 8] nhưng trên heap)
    let empty: Vec<f32> = vec![]; // rỗng → phải ghi kiểu
    println!("[3] vec![1, 2, 3] = {a:?}, vec![0u8; 8] = {zeros:?}, vec![] = {empty:?}");

    // ── 4. Array → Vec ──────────────────────────────────────────────
    let arr = [1, 2, 3, 4]; // [i32; 4]
    let vec1 = arr.to_vec(); // Vec<i32>
    let vec2 = Vec::from(arr);
    let vec3 = Vec::from([1, 2, 3, 4]);
    let vec4 = Vec::from([10; 5]); // [giá trị; số lượng]
    println!(
        "[4] to_vec = {vec1:?}, from(arr) = {vec2:?}, from([..]) = {vec3:?}, from([10; 5]) = {vec4:?}"
    );

    // ── 5. In Vec: {:?}, không dùng {} ──────────────────────────────
    // println!("{}", a);
    //     ⛔ error[E0277]: `Vec<{integer}>` doesn't implement `std::fmt::Display`
    println!("[5] {{:?}} → {a:?}");

    // ── 6. Mọi phần tử CÙNG kiểu ────────────────────────────────────
    // let mut m = vec![1, 2]; m.push(3.5);
    //     ⛔ error[E0308]: mismatched types
    let names: Vec<String> = vec!["UART".to_string(), "SPI".to_string()];
    println!("[6] Vec<String> = {names:?}");

    // ── 7. Tăng trưởng và with_capacity (chi tiết ở Bài 75) ─────────
    let mut grow: Vec<i32> = Vec::new();
    let mut caps = vec![];
    for i in 0..10 {
        grow.push(i);
        caps.push(grow.capacity());
    }
    println!("[7] capacity sau mỗi push 0..10: {caps:?}");
    let mut pre: Vec<i32> = Vec::with_capacity(10);
    for i in 0..10 {
        pre.push(i);
    }
    println!(
        "[7] with_capacity(10): len = {}, capacity = {} (cấp phát 1 lần)",
        pre.len(),
        pre.capacity()
    );

    // ── 8. Vec có thể pop / co lại lúc chạy (array thì không) ────────
    let last = grow.pop();
    println!("[8] pop() = {last:?}, còn lại len = {}", grow.len());
}
```
**Output:**
```
[1] for i in v: 1 2 3 4 5  (kiểu: alloc::vec::Vec<i32>)
[2] Vec::new(): len = 0, capacity = 0 (chưa cấp phát heap)
[2] sau push(42): len = 1, capacity = 4
[3] vec![1, 2, 3] = [1, 2, 3], vec![0u8; 8] = [0, 0, 0, 0, 0, 0, 0, 0], vec![] = []
[4] to_vec = [1, 2, 3, 4], from(arr) = [1, 2, 3, 4], from([..]) = [1, 2, 3, 4], from([10; 5]) = [10, 10, 10, 10, 10]
[5] {:?} → [1, 2, 3]
[6] Vec<String> = ["UART", "SPI"]
[7] capacity sau mỗi push 0..10: [4, 4, 4, 4, 8, 8, 8, 8, 16, 16]
[7] with_capacity(10): len = 10, capacity = 10 (cấp phát 1 lần)
[8] pop() = Some(9), còn lại len = 9
```

### 🏋️ Bài tập
**Bài 1:** tạo `Vec<u16>` chứa 5 mẫu ADC `[512, 498, 530, 470, 505]` bằng 3 cách: `vec!`, `Vec::from`, `Vec::new()` + `push`.
- **Lời giải:** `let a = vec![512u16, 498, 530, 470, 505];` · `let b = Vec::from([512u16, 498, 530, 470, 505]);` · `let mut c: Vec<u16> = Vec::new(); for s in [512, 498, 530, 470, 505] { c.push(s); }`. Cả 3 đều `== a`.

**Bài 2:** đọc số từ bàn phím (như Bài 26) cho tới khi nhập `0`, lưu vào `Vec<u32>`, rồi in ra.
- **Lời giải:**
  ```rust
  let mut values: Vec<u32> = Vec::new();
  loop {
      let mut s = String::new();
      std::io::stdin().read_line(&mut s).unwrap();
      let n: u32 = s.trim().parse().unwrap();
      if n == 0 { break; }
      values.push(n);
  }
  println!("{values:?}");
  ```
  Đây đúng là trường hợp array **không làm được**: số lượng chỉ biết lúc chạy.

### ❓ Quiz
**Câu 1.** Dữ liệu của `Vec` nằm ở?  A. Stack  B. Heap
**Câu 2.** `Vec::new()` có cấp phát heap ngay không?  A. Có  B. Không (capacity 0)
**Câu 3.** `let v = vec![];` (không dùng gì thêm)?  A. OK  B. `E0282`, cần ghi kiểu
**Câu 4.** In Vec bằng?  A. `{}`  B. `{:?}`
**Câu 5.** Có `Vec` trong firmware `no_std` thuần không?  A. Có  B. Không, cần allocator (dùng `heapless::Vec` / array)

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Trên stack chỉ có 3 word (ptr, len, cap) |
| 2 | **B** | Push lần đầu mới cấp phát |
| 3 | **B** | Không đoán được kiểu phần tử |
| 4 | **B** | `Vec` không có `Display` |
| 5 | **B** | `Vec` nằm trong crate `alloc` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `Vec<T>` | Mảng động trên heap, phần tử cùng kiểu, co giãn lúc chạy |
| Tạo | `Vec::new()` · `vec![..]` · `vec![x; n]` · `arr.to_vec()` · `Vec::from(arr)` · `Vec::with_capacity(n)` |
| Lưu ý | Rỗng thì phải ghi kiểu · sửa thì cần `mut` · in bằng `{:?}` |
| Embedded | Cần allocator → `no_std` dùng `heapless::Vec` / array |

> 🔑 **Ý quan trọng nhất:** `Vec` = struct `{ptr, len, cap}` mà dân C vẫn tự viết, nhưng **không thể** dùng sai.

---

## Bài 75: Vectors under the hood

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Vẽ được bộ nhớ của `Vec`: 3 word trên stack + buffer trên heap
- Hiểu **len** và **capacity**, khi nào cấp phát lại
- Biết vì sao Rust **chặn** giữ tham chiếu qua lệnh `push`

### 1. ⭐ Bố cục bộ nhớ (slide trang 10)
```rust
let v = vec![1, 2, 3, 4];
```
```
      Stack (v)                          Heap
 ┌───────────────────┐        0x200   0x204   0x208   0x20C   0x210 ...
 │ ptr      = 0x200  │ ─────► ┌──────┬──────┬──────┬──────┬──────┬──────┬──────┬──────┐
 │ len      = 4      │        │  1   │  2   │  3   │  4   │ U.I. │ U.I. │ U.I. │ U.I. │
 │ capacity = 8      │        └──────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┘
 └───────────────────┘         ◄────── len = 4 ──────►◄──── chưa khởi tạo (U.I.) ────►
   3 word = 24 byte            ◄──────────────── capacity = 8 ─────────────────────►
```
- **len**: số phần tử **đang có**.
- **capacity**: số phần tử chứa được **mà không phải cấp phát lại**.
- Bài giảng nói "mỗi word 4 byte". Trên **máy 64-bit** thì mỗi word **8 byte**: `size_of::<Vec<i32>>()` = **24 byte** (đã đo), bất kể `T` là gì.
- Bộ nhớ heap = `capacity × size_of::<T>()`. Ví dụ `cap 8 × 4 byte = 32 byte`.

### 2. Theo dõi khi push (đã chạy thật)
| push | len | cap | heap bytes | Địa chỉ heap |
|---|---|---|---|---|
| (new) | 0 | 0 | 0 | chưa có |
| 1 | 1 | **4** | 16 | cấp phát lần đầu |
| 2..4 | 2..4 | 4 | 16 | giữ nguyên |
| 5 | 5 | **8** | 32 | **đổi** (cấp phát lại + copy) |
| 9 | 9 | **16** | 64 | **đổi** |
| 17 | 17 | **32** | 128 | **đổi** |

Khi **len == cap** mà vẫn push:
```
TRƯỚC (cap 4, đầy)                   SAU push(5)
ptr ──► [1][2][3][4]  0x...6a0        ptr ──► [1][2][3][4][5][ ][ ][ ]  0x...200 (vùng MỚI)
                                               ▲ copy 4 phần tử cũ sang
        [1][2][3][4]  ← giải phóng vùng cũ
```
- Capacity **gấp đôi** (4 → 8 → 16 → 32), nên push có chi phí **O(1) khấu hao** (amortized): hiếm khi phải copy.
- ⚠️ Con số cụ thể (4, gấp đôi...) là **chi tiết cài đặt**, đừng viết code phụ thuộc vào nó. Capacity đầu tiên còn tùy kích thước phần tử: `Vec<u8>` → **8**, `Vec<i32>` → **4**, `Vec<[u8; 2000]>` → **1** (đã đo).

### 3. Điều khiển capacity
| Method | Tác dụng | Kết quả đo |
|---|---|---|
| `Vec::with_capacity(100)` + 100 lần push | Cấp phát **một lần** | cap = 100, địa chỉ **không đổi** |
| `reserve(50)` | Đảm bảo còn chỗ cho **ít nhất** 50 phần tử nữa | len 3 → cap 53 |
| `shrink_to_fit()` | Trả bớt bộ nhớ thừa | cap 53 → 3 |

Lưu ý: capacity **có thể lớn hơn** giá trị bạn yêu cầu, tài liệu chỉ đảm bảo "ít nhất".

### 4. ⭐ Vì sao Rust chặn giữ tham chiếu qua `push`
**Trong C**, đây là bug kinh điển:
```c
int *first = &v.ptr[0];
push(&v, 4);          // realloc → buffer chuyển chỗ, vùng cũ bị free
printf("%d", *first); // ❌ use-after-free: đọc vùng nhớ đã giải phóng
```
**Trong Rust:**
```rust
let first = &d[0];
d.push(4);            // có thể realloc
println!("{first}");
// ⛔ error[E0502]: cannot borrow `d` as mutable because it is also borrowed as immutable
```
`push` cần `&mut d`, trong khi `first` đang mượn `&d`. Quy tắc mượn (Bài 29) **cấm** điều này, nhờ vậy loại bug trên **không thể xảy ra**. Nếu `first` không còn được dùng sau đó thì `push` vẫn hợp lệ.

> 💡 **Embedded:**
> - Cấp phát lại = gọi allocator + copy dữ liệu, **thời gian không xác định trước** (non-deterministic). Đừng `push` vượt capacity trong **ISR** hay vòng lặp real-time.
> - Heap bị cấp phát / giải phóng liên tục sẽ **phân mảnh** (fragmentation) trên RAM nhỏ.
> - Cách làm: `with_capacity` **lúc khởi động**, hoặc dùng `heapless::Vec` (không bao giờ cấp phát).

### 5. 💻 Code đầy đủ
📄 [projects/s14_75_vec_internals/src/main.rs](../projects/s14_75_vec_internals/src/main.rs) · chạy: `cargo run -q -p s14_75_vec_internals`
```rust
//! Section 14 - Bài 75: Vectors under the hood
//! Chạy: cargo run -q -p s14_75_vec_internals
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[allow(clippy::vec_init_then_push)] // cố ý: tạo rỗng rồi push để quan sát capacity
fn main() {
    // ── 1. Vec trên stack = 3 word: ptr, len, capacity ──────────────
    println!(
        "[1] size_of::<Vec<i32>>() = {} byte · size_of::<Vec<u8>>() = {} · size_of::<Vec<String>>() = {}",
        size_of::<Vec<i32>>(),
        size_of::<Vec<u8>>(),
        size_of::<Vec<String>>()
    );

    // ── 2. Theo dõi len / capacity / địa chỉ heap khi push ──────────
    let mut v: Vec<i32> = Vec::new();
    println!(
        "[2] Vec::new(): len = {}, cap = {} (chưa có heap)",
        v.len(),
        v.capacity()
    );
    println!("[2]  push | len | cap | heap bytes | ptr                | ");
    let mut last_ptr = v.as_ptr();
    for i in 1..=20 {
        v.push(i);
        let moved = if v.as_ptr() != last_ptr {
            "← địa chỉ đổi"
        } else {
            ""
        };
        last_ptr = v.as_ptr();
        println!(
            "[2] {i:5} | {:3} | {:3} | {:10} | {:18p} | {moved}",
            v.len(),
            v.capacity(),
            v.capacity() * size_of::<i32>(),
            v.as_ptr()
        );
    }

    // ── 3. Capacity đầu tiên phụ thuộc kích thước phần tử ───────────
    let mut a: Vec<u8> = Vec::new();
    a.push(1);
    let mut b: Vec<i32> = Vec::new();
    b.push(1);
    let mut c: Vec<[u8; 2000]> = Vec::new();
    c.push([0; 2000]);
    println!(
        "[3] capacity sau push đầu tiên: Vec<u8> = {}, Vec<i32> = {}, Vec<[u8; 2000]> = {}",
        a.capacity(),
        b.capacity(),
        c.capacity()
    );

    // ── 4. with_capacity: cấp phát 1 lần, không cấp phát lại ────────
    let mut w: Vec<i32> = Vec::with_capacity(100);
    let start = w.as_ptr();
    for i in 0..100 {
        w.push(i);
    }
    println!(
        "[4] with_capacity(100) + 100 push: cap = {}, địa chỉ không đổi? {}",
        w.capacity(),
        start == w.as_ptr()
    );

    // ── 5. reserve / shrink_to_fit ──────────────────────────────────
    let mut r: Vec<i32> = vec![1, 2, 3];
    r.reserve(50); // đảm bảo còn chỗ cho ÍT NHẤT 50 phần tử nữa
    println!(
        "[5] sau reserve(50): len = {}, cap = {}",
        r.len(),
        r.capacity()
    );
    r.shrink_to_fit(); // trả bớt bộ nhớ thừa
    println!(
        "[5] sau shrink_to_fit(): len = {}, cap = {}",
        r.len(),
        r.capacity()
    );

    // ── 6. Borrow checker chặn "con trỏ treo sau realloc" ────────────
    let mut d = vec![1, 2, 3];
    let first = &d[0];
    println!("[6] first = {first}");
    // let first = &d[0];
    // d.push(4);               // có thể realloc → first trỏ vào vùng nhớ đã giải phóng
    // println!("{first}");
    //     ⛔ error[E0502]: cannot borrow `d` as mutable because it is also borrowed as immutable
    d.push(4); // OK: `first` không còn được dùng sau dòng println ở trên
    println!("[6] d = {d:?}");
}
```
**Output** (địa chỉ thay đổi mỗi lần chạy):
```
[1] size_of::<Vec<i32>>() = 24 byte · size_of::<Vec<u8>>() = 24 · size_of::<Vec<String>>() = 24
[2] Vec::new(): len = 0, cap = 0 (chưa có heap)
[2]  push | len | cap | heap bytes | ptr                | 
[2]     1 |   1 |   4 |         16 |      0x260b6df84b0 | ← địa chỉ đổi
[2]     2 |   2 |   4 |         16 |      0x260b6df84b0 | 
[2]     3 |   3 |   4 |         16 |      0x260b6df84b0 | 
[2]     4 |   4 |   4 |         16 |      0x260b6df84b0 | 
[2]     5 |   5 |   8 |         32 |      0x260b6df7610 | ← địa chỉ đổi
[2]     6 |   6 |   8 |         32 |      0x260b6df7610 | 
[2]     7 |   7 |   8 |         32 |      0x260b6df7610 | 
[2]     8 |   8 |   8 |         32 |      0x260b6df7610 | 
[2]     9 |   9 |  16 |         64 |      0x260b6df08a0 | ← địa chỉ đổi
[2]    10 |  10 |  16 |         64 |      0x260b6df08a0 | 
[2]    11 |  11 |  16 |         64 |      0x260b6df08a0 | 
[2]    12 |  12 |  16 |         64 |      0x260b6df08a0 | 
[2]    13 |  13 |  16 |         64 |      0x260b6df08a0 | 
[2]    14 |  14 |  16 |         64 |      0x260b6df08a0 | 
[2]    15 |  15 |  16 |         64 |      0x260b6df08a0 | 
[2]    16 |  16 |  16 |         64 |      0x260b6df08a0 | 
[2]    17 |  17 |  32 |        128 |      0x260b6df35f0 | ← địa chỉ đổi
[2]    18 |  18 |  32 |        128 |      0x260b6df35f0 | 
[2]    19 |  19 |  32 |        128 |      0x260b6df35f0 | 
[2]    20 |  20 |  32 |        128 |      0x260b6df35f0 | 
[3] capacity sau push đầu tiên: Vec<u8> = 8, Vec<i32> = 4, Vec<[u8; 2000]> = 1
[4] with_capacity(100) + 100 push: cap = 100, địa chỉ không đổi? true
[5] sau reserve(50): len = 3, cap = 53
[5] sau shrink_to_fit(): len = 3, cap = 3
[6] first = 1
[6] d = [1, 2, 3, 4]
```

### 🏋️ Bài tập
**Bài 1:** `Vec<u64>` có capacity 10 chiếm bao nhiêu byte heap? Bao nhiêu byte stack?
- **Lời giải:** heap = 10 × 8 = **80 byte**. Stack = **24 byte** (ptr + len + cap, máy 64-bit).

**Bài 2:** bạn cần lưu 1000 mẫu ADC. Viết code sao cho **không** cấp phát lại lần nào, và kiểm chứng bằng `as_ptr()`.
- **Lời giải:**
  ```rust
  let mut samples: Vec<u16> = Vec::with_capacity(1000);
  let p = samples.as_ptr();
  for i in 0..1000 { samples.push(i); }
  assert_eq!(p, samples.as_ptr());   // địa chỉ không đổi → không cấp phát lại
  ```

### ❓ Quiz
**Câu 1.** `size_of::<Vec<String>>()` trên máy 64-bit?  A. 8  B. 24  C. Tùy số phần tử
**Câu 2.** Push khi `len == cap` thì sao?  A. Panic  B. Cấp phát vùng lớn hơn, copy sang, giải phóng vùng cũ
**Câu 3.** `with_capacity(100)` rồi push 100 lần có cấp phát lại không?  A. Có  B. Không
**Câu 4.** Giữ `&v[0]` rồi `v.push(x)` rồi dùng tham chiếu đó?  A. OK  B. `E0502`
**Câu 5.** Có nên phụ thuộc vào việc capacity "gấp đôi" không?  A. Có  B. Không, đó là chi tiết cài đặt

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | 3 word, không phụ thuộc `T` hay số phần tử |
| 2 | **B** | Có thể đổi địa chỉ |
| 3 | **B** | Đã đo |
| 4 | **B** | Chặn use-after-free |
| 5 | **B** | Có thể thay đổi giữa các phiên bản |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Bố cục | Stack: ptr, len, cap (24 byte) · Heap: `cap × size_of::<T>()` byte liên tục |
| Tăng trưởng | Đầy thì cấp phát lớn hơn + copy · push O(1) khấu hao |
| Điều khiển | `with_capacity`, `reserve`, `shrink_to_fit` |
| An toàn | Không giữ được tham chiếu qua `push` (`E0502`) → không có use-after-free |

> 🔑 **Ý quan trọng nhất:** `push` có thể **dời cả buffer** sang chỗ khác. C cho phép bạn giữ con trỏ cũ (bug), Rust thì không.

---

## Bài 76: Vector indexing

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Thấy tận mắt việc cấp phát lại qua `as_ptr()`
- Hiểu bộ nhớ 2 tầng của `Vec<String>`
- Biết khi nào dùng `v[i]`, khi nào dùng `get(i)`, và cách lấy `String` ra khỏi `Vec`

### 1. Quan sát cấp phát lại bằng `as_ptr()`
```rust
let mut v = Vec::with_capacity(4);
// push 4 String...
let p1 = v.as_ptr();        // *const String: RAW POINTER (giống const T* trong C)
v.push("Another string".to_string());   // phần tử thứ 5 > capacity 4
let p2 = v.as_ptr();        // khác p1 → cả buffer đã bị dời đi
```
Kết quả thật: cap 4 thì **đổi địa chỉ** (cap mới = 8). Với `with_capacity(20)` thì **không đổi**.

- `as_ptr()` trả **raw pointer**: chỉ là một **con số** (địa chỉ). Dùng nó để đọc hoặc ghi cần `unsafe`, nên in ra thì an toàn. Raw pointer và smart pointer sẽ học sau.

### 2. ⭐ Bộ nhớ `Vec<String>`: 2 tầng heap
```
Stack            Heap: buffer của Vec (mỗi ô 1 String header 24 byte)     Heap: nội dung chuỗi
v ┌──────┐       ┌───────────────┬───────────────┬─────┐
  │ ptr ─┼──────►│ ptr│len 3│cap 3│ ptr│len 3│cap 3│ ... │
  │ len  │       └──┬────────────┴──┬────────────┴─────┘
  │ cap  │          │               └──────────────────────────────────► "two"
  └──────┘          └─────────────────────────────────────────────────► "one"
```
Chạy thật: `v` (stack) @ `0xa6...` → buffer @ `0x278...5a60` → byte của `v[0]` @ `0x278...7360`, ba vùng khác nhau.

### 3. Vec là move, không phải Copy
```rust
let nums = vec![1, 2, 3];
let moved = nums;
println!("{nums:?}");
// ⛔ error[E0382]: borrow of moved value: `nums`
//    move occurs because `nums` has type `Vec<i32>`, which does not implement the `Copy` trait
```
Muốn có 2 bản thì `nums.clone()`: **deep copy** cả buffer, và với `Vec<String>` thì clone **từng String**.

### 4. Index `v[i]`
| Code | Kết quả |
|---|---|
| `let x = v[0];` (`Vec<i32>`) | ✅ copy ra (vì `i32` là Copy) |
| `v[10]` (len 3) | 💥 panic: `index out of bounds: the len is 3 but the index is 10` |
| `let s = v[0];` (`Vec<String>`) | ⛔ `error[E0507]: cannot move out of index of 'Vec<String>'` · help: consider borrowing here |
| `let s = &v[0];` | ✅ mượn |

**Vì sao `E0507`?** Nếu move `String` ra khỏi `v[0]` thì Vec sẽ có một ô "rỗng" không hợp lệ. Rust không cho, buộc bạn **mượn**, hoặc dùng các method bên dưới.

### 5. `get` / `get_mut`: an toàn, trả `Option`
```rust
if let Some(value) = data.get(1) { println!("{value}"); }   // 2
if let Some(x) = data.get_mut(2) { *x = 30; }               // cần `let mut data`
data.get(100)    // None, không panic
data.first()     // Some(&1)
data.last()      // Some(&30)
```
| Dùng `v[i]` khi | Dùng `v.get(i)` khi |
|---|---|
| **Chắc chắn** `i` hợp lệ (vd vòng `for i in 0..v.len()`) | `i` đến từ bên ngoài: input người dùng, gói tin, tính toán |
| Index sai là **bug**, nên dừng (panic) | Index sai là **chuyện bình thường**, cần xử lý |

### 6. Lấy `String` ra khỏi `Vec` an toàn (bổ sung)
| Cách | Kết quả (code mẫu) | Ghi chú |
|---|---|---|
| `std::mem::take(&mut v[0])` | lấy `"one"`, để lại `""` | Kiểu phải có giá trị mặc định |
| `std::mem::replace(&mut v[1], x)` | lấy `"two"`, đặt `"TWO"` vào | |
| `v.remove(2)` | lấy `"three"`, dịch các phần tử sau lên | O(n) |
| `v.swap_remove(0)` | lấy `""`, đưa phần tử **cuối** lấp chỗ | O(1), **đổi thứ tự** |

🆚 C: `arr[10]` với mảng 3 phần tử là **đọc rác** (UB). Rust thì panic, hoặc trả `None` với `get`.

> 💡 **Embedded: ring buffer.** Index **quay vòng** `head = (head + 1) % len` (Bài 19) nên **không bao giờ** vượt biên. Nếu tính sai, `v[i]` panic ngay (dễ debug) thay vì âm thầm ghi đè RAM như C.

### 7. 💻 Code đầy đủ
📄 [projects/s14_76_vec_indexing/src/main.rs](../projects/s14_76_vec_indexing/src/main.rs) · chạy: `cargo run -q -p s14_76_vec_indexing`
```rust
//! Section 14 - Bài 76: Vector indexing
//! Chạy: cargo run -q -p s14_76_vec_indexing
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Cấp phát lại: as_ptr() trước/sau khi vượt capacity ───────
    let mut v: Vec<String> = Vec::with_capacity(4);
    for s in ["one", "two", "three", "four"] {
        v.push(s.to_string());
    }
    let p1 = v.as_ptr(); // *const String: raw pointer (giống const T* trong C)
    v.push("Another string".to_string()); // phần tử thứ 5 > capacity 4
    let p2 = v.as_ptr();
    println!(
        "[1] cap 4: {p1:p} → sau push thứ 5: {p2:p} · đổi địa chỉ? {} (cap mới = {})",
        p1 != p2,
        v.capacity()
    );

    let mut big: Vec<String> = Vec::with_capacity(20);
    for s in ["one", "two", "three", "four"] {
        big.push(s.to_string());
    }
    let q1 = big.as_ptr();
    big.push("Another string".to_string());
    println!(
        "[1] cap 20: đổi địa chỉ sau push thứ 5? {}",
        q1 != big.as_ptr()
    );

    // ── 2. Bộ nhớ Vec<String>: 2 tầng heap ──────────────────────────
    println!(
        "[2] v (stack) @ {:p} → buffer header @ {:p} → bytes của v[0] @ {:p}",
        &v,
        v.as_ptr(),
        v[0].as_ptr()
    );

    // ── 3. Vec là move, không Copy ──────────────────────────────────
    let nums = vec![1, 2, 3];
    let nums2 = nums.clone(); // deep copy
    let moved = nums; // move
    println!("[3] moved = {moved:?}, nums2 (clone) = {nums2:?}");
    // println!("{nums:?}");
    //     ⛔ error[E0382]: borrow of moved value: `nums`
    //        move occurs because `nums` has type `Vec<i32>`, which does not implement the `Copy` trait

    // ── 4. Index: v[i] ──────────────────────────────────────────────
    let x = moved[0]; // i32 là Copy → copy ra
    println!("[4] moved[0] = {x}");
    // moved[10] → panic: index out of bounds: the len is 3 but the index is 10
    // let s = v[0];
    //     ⛔ error[E0507]: cannot move out of index of `Vec<String>`
    //        help: consider borrowing here
    let s = &v[0]; // mượn
    println!("[4] &v[0] = {s:?}");

    // ── 5. get / get_mut: an toàn, trả Option ───────────────────────
    let mut data = vec![1, 2, 3];
    if let Some(value) = data.get(1) {
        println!("[5] get(1) = {value}");
    }
    if let Some(x) = data.get_mut(2) {
        *x = 30; // cần `let mut data`
    }
    println!("[5] sau get_mut(2) = 30: {data:?}");
    println!(
        "[5] get(100) = {:?} · first() = {:?} · last() = {:?}",
        data.get(100),
        data.first(),
        data.last()
    );

    // ── 6. Lấy String ra khỏi Vec một cách an toàn ──────────────────
    let taken = std::mem::take(&mut v[0]); // để lại "" ở vị trí 0
    let replaced = std::mem::replace(&mut v[1], "TWO".to_string());
    let removed = v.remove(2); // dịch các phần tử sau lên — O(n)
    let swapped = v.swap_remove(0); // lấy phần tử cuối lấp chỗ — O(1), đổi thứ tự
    println!(
        "[6] take = {taken:?}, replace = {replaced:?}, remove(2) = {removed:?}, swap_remove(0) = {swapped:?} → v = {v:?}"
    );

    // ── 7. Embedded: ring buffer — index quay vòng, không bao giờ tràn ─
    let mut ring = vec![0u16; 4];
    let mut head = 0;
    for sample in [100, 200, 300, 400, 500, 600] {
        ring[head] = sample;
        head = (head + 1) % ring.len(); // Bài 19
    }
    println!("[7] ring = {ring:?}, head = {head}");
}
```
**Output:**
```
[1] cap 4: 0x27831694ea0 → sau push thứ 5: 0x27831695a60 · đổi địa chỉ? true (cap mới = 8)
[1] cap 20: đổi địa chỉ sau push thứ 5? false
[2] v (stack) @ 0xa6cf5fed38 → buffer header @ 0x27831695a60 → bytes của v[0] @ 0x27831697360
[3] moved = [1, 2, 3], nums2 (clone) = [1, 2, 3]
[4] moved[0] = 1
[4] &v[0] = "one"
[5] get(1) = 2
[5] sau get_mut(2) = 30: [1, 2, 30]
[5] get(100) = None · first() = Some(1) · last() = Some(30)
[6] take = "one", replace = "two", remove(2) = "three", swap_remove(0) = "" → v = ["Another string", "TWO", "four"]
[7] ring = [500, 600, 300, 400], head = 2
```

### 🏋️ Bài tập
**Bài 1:** viết `fn sensor_name(names: &[String], id: usize) -> &str` trả tên, hoặc `"unknown"` nếu `id` không hợp lệ (không panic).
- **Lời giải:** `fn sensor_name(names: &[String], id: usize) -> &str { names.get(id).map(|s| s.as_str()).unwrap_or("unknown") }`. Hoặc dùng `match names.get(id) { Some(s) => s, None => "unknown" }`.

**Bài 2:** trong `Vec<String>`, lấy phần tử đầu ra (sở hữu) **mà không làm Vec mất phần tử nào khác**, và vị trí đó còn lại chuỗi rỗng.
- **Lời giải:** `let first = std::mem::take(&mut v[0]);`.

### ❓ Quiz
**Câu 1.** `let s = v[0];` với `v: Vec<String>`?  A. OK  B. `E0507`
**Câu 2.** `v.get(100)` với len 3?  A. Panic  B. `None`
**Câu 3.** `v[10]` với len 3?  A. Lỗi compile  B. Panic lúc chạy
**Câu 4.** `swap_remove` khác `remove` ở đâu?  A. O(1) nhưng đổi thứ tự  B. Không khác
**Câu 5.** `as_ptr()` trả về gì?  A. `&T`  B. Raw pointer `*const T`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Không thể move ra khỏi index |
| 2 | **B** | `get` trả `Option` |
| 3 | **B** | Index tính lúc chạy, lúc compile không biết |
| 4 | **A** | Phần tử cuối được đưa vào chỗ trống |
| 5 | **B** | Dùng để đọc/ghi phải có `unsafe` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `as_ptr()` | Raw pointer, dùng để quan sát cấp phát lại |
| `Vec<String>` | 2 tầng heap: buffer header + nội dung từng chuỗi |
| Move | `Vec` không Copy · `clone()` = deep copy |
| `v[i]` | Copy (nếu `T: Copy`) / `&v[i]` để mượn · sai index thì panic · `E0507` nếu move |
| `get` / `get_mut` / `first` / `last` | Trả `Option`, không panic |
| Lấy ra | `mem::take`, `mem::replace`, `remove`, `swap_remove` |

> 🔑 **Ý quan trọng nhất:** index sai là **bug** thì dùng `v[i]` (panic). Index đến từ **bên ngoài** thì dùng `get(i)`.

---

## Bài 77: Slice of a vector

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Cắt slice từ `Vec` như từ array, và hiểu kiểu `&[T]`
- Viết hàm nhận `&[T]` để dùng được cho cả `Vec` lẫn array
- Biết `split_at`, `chunks`, `windows`

### 1. Slice của Vec = `&[T]`
```rust
let vector = vec![10, 20, 30, 40, 50];
let s = &vector[1..4];      // [20, 30, 40]
let s2 = &vector[1..=4];    // [20, 30, 40, 50]
let all = &vector[..];
```
```
Stack                Heap (buffer của vector)
vector [ptr|5|5] ──► [10][20][30][40][50]
s      [ptr|3]  ───────►^          (slice: ptr + len, trỏ VÀO buffer, không copy)
```
- **Kiểu `&[i32]`**, giống hệt slice của array (`&arr[1..4]` cũng là `&[i32]`). Slice **không biết** nó đến từ Vec hay array.
- Slice luôn đứng sau một tham chiếu.

### 2. ⭐ Hàm nhận `&[T]`: dùng được cho mọi nguồn
```rust
fn bar(s: &[i32]) { ... s.get(1) ... }

bar(&vector[1..4]);   // slice của Vec
bar(&arr[1..4]);      // slice của array
bar(&vector);         // &Vec<i32> → &[i32] (deref coercion, Bài 42)
```
- `get`, `get_mut`, `len`, `first`, `iter`, `sort`, `contains`... là **method của slice** ([primitive slice](https://doc.rust-lang.org/std/primitive.slice.html)), không riêng gì `Vec`.

> 🔧 **Clippy `ptr_arg`:** viết `fn sum(v: &Vec<i32>)` sẽ bị cảnh báo *"writing `&Vec` instead of `&[_]` involves a new object where a slice will do"* (đã chạy thử). Quy tắc: **tham số nhận `&[T]`**, giống "nhận `&str` thay cho `&String`" ở Bài 42.

### 3. `&mut [T]`: sửa Vec qua slice
```rust
fn double_first(s: &mut [i32]) { if let Some(x) = s.get_mut(0) { *x *= 2; } }
double_first(&mut m[2..]);     // [1, 2, 3, 4] → [1, 2, 6, 4]
```

### 4. Lỗi thường gặp
| Code | Kết quả |
|---|---|
| Giữ `let s = &m[0..2];` rồi `m.push(5);` rồi dùng `s` | ⛔ `error[E0502]`: push có thể realloc làm slice trỏ vào vùng cũ (giống Bài 75) |
| `&vector[1..10]` (len 5) | 💥 panic: `range end index 10 out of range for slice of length 5` |

### 5. Bổ sung: `split_at`, `chunks`, `windows`
```rust
let (head, tail) = samples.split_at(3);       // 2 slice
for chunk in samples.chunks(4) { ... }         // từng khối 4 phần tử (khối cuối có thể ngắn hơn)
samples.windows(3)                             // cửa sổ trượt 3 phần tử: [0..3], [1..4], ...
```
> 💡 **Embedded:**
> - `chunks(64)`: xử lý buffer mẫu theo khối cho DMA hoặc FFT.
> - `windows(3)`: **trung bình trượt** (moving average) để lọc nhiễu ADC. Code mẫu ra `[200, 300, ..., 900]`.

### 6. 💻 Code đầy đủ
📄 [projects/s14_77_vec_slice/src/main.rs](../projects/s14_77_vec_slice/src/main.rs) · chạy: `cargo run -q -p s14_77_vec_slice`
```rust
//! Section 14 - Bài 77: Slice of a vector
//! Chạy: cargo run -q -p s14_77_vec_slice
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

/// Nhận &[i32]: dùng được cho slice của Vec, của array, và cả &Vec (deref coercion)
fn bar(s: &[i32]) {
    let second = s.get(1); // get là method của SLICE, không riêng gì Vec (get(0) → clippy khuyên first())
    println!(
        "    bar: {s:?} (len {}), get(1) = {second:?}, get(9) = {:?}",
        s.len(),
        s.get(9)
    );
}

/// &mut [i32]: sửa phần tử qua slice
fn double_first(s: &mut [i32]) {
    if let Some(x) = s.get_mut(0) {
        *x *= 2;
    }
}

// fn sum(v: &Vec<i32>) -> i32
//     🔧 clippy ptr_arg: writing `&Vec` instead of `&[_]` involves a new object where a slice will do

fn main() {
    // ── 1. Slice của Vec ────────────────────────────────────────────
    let vector = vec![10, 20, 30, 40, 50];
    let s = &vector[1..4]; // [20, 30, 40]
    let s_incl = &vector[1..=4]; // [20, 30, 40, 50]
    let whole = &vector[..];
    println!(
        "[1] &vector[1..4] = {s:?} · [1..=4] = {s_incl:?} · [..] = {whole:?} · kiểu: {}",
        std::any::type_name_of_val(&s)
    );
    println!(
        "[1] s trỏ vào heap của vector? {} (s.as_ptr() == &vector[1])",
        std::ptr::eq(s.as_ptr(), &vector[1])
    );

    // ── 2. Cùng kiểu &[i32] dù nguồn là Vec hay array ────────────────
    let arr = [1, 2, 3, 4, 5];
    let s2 = &arr[1..4];
    println!(
        "[2] &arr[1..4] = {s2:?} · kiểu: {}",
        std::any::type_name_of_val(&s2)
    );
    bar(&vector[1..4]);
    bar(&arr[1..4]);
    bar(&vector); // &Vec<i32> → &[i32]

    // ── 3. &mut slice: sửa Vec qua slice ────────────────────────────
    let mut m = vec![1, 2, 3, 4];
    double_first(&mut m[2..]);
    println!("[3] sau double_first(&mut m[2..]): {m:?}");

    // ── 4. Giữ slice rồi push: không được ───────────────────────────
    // let s = &m[0..2];
    // m.push(5);              // push có thể realloc → s trỏ vào vùng nhớ cũ
    // println!("{s:?}");
    //     ⛔ error[E0502]: cannot borrow `m` as mutable because it is also borrowed as immutable
    // &vector[1..10] → panic: range end index 10 out of range for slice of length 5

    // ── 5. Bổ sung: split_at, chunks, windows ───────────────────────
    let samples: Vec<u16> = (1..=10).map(|x| x * 100).collect();
    let (head, tail) = samples.split_at(3);
    println!("[5] split_at(3) → {head:?} | {tail:?}");
    for (i, chunk) in samples.chunks(4).enumerate() {
        println!("[5] chunks(4) #{i}: {chunk:?}"); // khối cuối có thể ngắn hơn
    }
    let averages: Vec<u16> = samples
        .windows(3)
        .map(|w| w.iter().sum::<u16>() / 3)
        .collect();
    println!("[5] trung bình trượt windows(3): {averages:?}");
}
```
**Output:**
```
[1] &vector[1..4] = [20, 30, 40] · [1..=4] = [20, 30, 40, 50] · [..] = [10, 20, 30, 40, 50] · kiểu: &[i32]
[1] s trỏ vào heap của vector? true (s.as_ptr() == &vector[1])
[2] &arr[1..4] = [2, 3, 4] · kiểu: &[i32]
    bar: [20, 30, 40] (len 3), get(1) = Some(30), get(9) = None
    bar: [2, 3, 4] (len 3), get(1) = Some(3), get(9) = None
    bar: [10, 20, 30, 40, 50] (len 5), get(1) = Some(20), get(9) = None
[3] sau double_first(&mut m[2..]): [1, 2, 6, 4]
[5] split_at(3) → [100, 200, 300] | [400, 500, 600, 700, 800, 900, 1000]
[5] chunks(4) #0: [100, 200, 300, 400]
[5] chunks(4) #1: [500, 600, 700, 800]
[5] chunks(4) #2: [900, 1000]
[5] trung bình trượt windows(3): [200, 300, 400, 500, 600, 700, 800, 900]
```

### 🏋️ Bài tập
**Bài 1:** viết `fn average(s: &[u16]) -> Option<u16>`, trả `None` nếu slice rỗng. Gọi được với cả `Vec` và array.
- **Lời giải:**
  ```rust
  fn average(s: &[u16]) -> Option<u16> {
      if s.is_empty() { return None; }
      Some((s.iter().map(|&x| x as u32).sum::<u32>() / s.len() as u32) as u16)
  }
  ```
  Cộng bằng `u32` để không tràn. Gọi được: `average(&vec)`, `average(&arr[..3])`.

**Bài 2:** từ `Vec<u8>` 10 byte, tính tổng từng khối 4 byte.
- **Lời giải:** `let sums: Vec<u32> = data.chunks(4).map(|c| c.iter().map(|&b| b as u32).sum()).collect();`.

### ❓ Quiz
**Câu 1.** `&vec![1, 2, 3][..2]` có kiểu?  A. `Vec<i32>`  B. `&[i32]`
**Câu 2.** Hàm `fn f(s: &[i32])` nhận `&my_vec` được không?  A. Có  B. Không
**Câu 3.** Clippy nói gì về tham số `&Vec<i32>`?  A. Không sao  B. `ptr_arg`: dùng `&[i32]`
**Câu 4.** `&v[1..10]` với len 5?  A. Lấy tới hết  B. Panic

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Slice |
| 2 | **A** | Deref coercion |
| 3 | **B** | Đã chạy clippy |
| 4 | **B** | `range end index 10 out of range` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Slice | `&v[a..b]` → `&[T]`, giống slice của array, trỏ vào buffer của Vec |
| API | Hàm nhận **`&[T]`** / `&mut [T]` (clippy `ptr_arg`) |
| Lỗi | Giữ slice qua `push` → `E0502` · vượt biên → panic |
| Tiện ích | `split_at`, `chunks`, `windows` |

> 🔑 **Ý quan trọng nhất:** viết hàm nhận **`&[T]`** để dùng được cho Vec, array và slice.

---

## Bài 78: Vector methods: push(), pop(), shrink_to_fit()

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng `push` / `pop` và xử lý `Option` từ `pop`
- Biết `pop`, `truncate`, `clear` **không** giảm capacity, còn `shrink_to_fit` thì có
- Dùng Vec như một **stack** (LIFO)

### 1. `push`: thêm vào cuối
```rust
let mut numbers = Vec::new();
numbers.push(1);            // giờ là Vec<i32>, các lần push sau phải cùng kiểu
let mut grid = Vec::new();
grid.push([1, 2, 3]);
grid.push([4]);
// ⛔ error[E0308]: mismatched types — expected an array with a size of 3, found one with a size of 1
grid.push([4, 5, 6]);       // ✅ [[1, 2, 3], [4, 5, 6]]
```
**`push` move giá trị vào Vec:**
```rust
let name = String::from("sensor-1");
names.push(name);
println!("{name}");   // ⛔ error[E0382]: borrow of moved value: `name`
```

### 2. `pop`: lấy phần tử cuối → `Option<T>`
| Cách xử lý | Khi nào |
|---|---|
| `v.pop().unwrap()` | **Chắc chắn** không rỗng (rỗng thì panic) |
| `if let Some(val) = v.pop() { } else { "Vec is empty" }` | Chỉ quan tâm trường hợp có giá trị |
| `match v.pop() { Some(val) => ..., None => ... }` | Xử lý đủ cả hai |

Vec rỗng thì `pop()` trả **`None`**, không panic.

### 3. ⭐ len và capacity sau từng thao tác (đã chạy thật)
| Thao tác | len | cap |
|---|---|---|
| `with_capacity(10)` + 3 lần push | 3 | 10 |
| `pop()` | 2 | **10** (không đổi) |
| push + `shrink_to_fit()` | 3 | **3** |
| `vec![10..50]` (5 phần tử) → `truncate(3)` | 3 | **5** (không đổi) |
| `clear()` | 0 | **5** (giữ bộ nhớ để dùng lại) |

Capacity **chỉ đổi** khi Vec cần lớn thêm, hoặc khi bạn **yêu cầu** (`shrink_to_fit`, `reserve`...).

**Các thao tác khác:**
| Method | Tác dụng | Độ phức tạp |
|---|---|---|
| `push` / `pop` | Thêm / lấy ở cuối | O(1) |
| `insert(i, x)` | Chèn vào vị trí `i`, dịch phần sau ra | **O(n)** |
| `remove(i)` | Lấy ở vị trí `i`, dịch phần sau lên | **O(n)** |
| `truncate(n)` | Giữ `n` phần tử đầu | |
| `clear()` | Xóa hết, giữ capacity | |
| `extend(iter)` | Thêm nhiều phần tử (Bài 83) | |

### 4. Vec làm **stack** (LIFO)
```rust
let mut pending = vec!["INIT_UART", "INIT_SPI", "START_ADC"];
pending.push("READ_SENSOR");
while let Some(cmd) = pending.pop() {    // vào sau → ra trước
    println!("xử lý lệnh: {cmd}");
}
```

> 💡 **Embedded:**
> - Vec làm **stack lệnh chờ xử lý** (undo, quay lui trong state machine).
> - ⚠️ `shrink_to_fit()` có thể **cấp phát lại + copy**, không dùng trong đường xử lý real-time.
> - `heapless::Vec::push` trả **`Result`**: đầy thì trả `Err(value)` thay vì cấp phát.

### 5. 💻 Code đầy đủ
📄 [projects/s14_78_vec_push_pop/src/main.rs](../projects/s14_78_vec_push_pop/src/main.rs) · chạy: `cargo run -q -p s14_78_vec_push_pop`
```rust
//! Section 14 - Bài 78: Vector methods: push(), pop(), shrink_to_fit()
//! Chạy: cargo run -q -p s14_78_vec_push_pop
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[allow(clippy::vec_init_then_push)] // cố ý: tạo rỗng rồi push như bài giảng
fn main() {
    // ── 1. push: thêm vào CUỐI, len += 1 ────────────────────────────
    let mut numbers = Vec::new(); // chưa biết kiểu...
    numbers.push(1); // ...giờ là Vec<i32>
    numbers.push(2);
    numbers.push(3);
    println!("[1] {numbers:?} len = {}", numbers.len());

    // Vec các mảng: mọi phần tử phải CÙNG kiểu [i32; 3]
    let mut grid = Vec::new();
    grid.push([1, 2, 3]);
    // grid.push([4]);
    //     ⛔ error[E0308]: mismatched types — expected an array with a size of 3, found one with a size of 1
    grid.push([4, 5, 6]);
    println!("[1] {grid:?}");

    // push MOVE giá trị vào Vec
    let mut names = Vec::new();
    let name = String::from("sensor-1");
    names.push(name);
    // println!("{name}");
    //     ⛔ error[E0382]: borrow of moved value: `name`
    println!("[1] names = {names:?}");

    // ── 2. pop: lấy phần tử CUỐI → Option<T> ────────────────────────
    let a = numbers.pop().unwrap(); // chỉ dùng unwrap khi CHẮC CHẮN Vec không rỗng
    println!("[2] pop().unwrap() = {a}, còn {numbers:?}");
    if let Some(val) = numbers.pop() {
        println!("[2] if let: {val}");
    } else {
        println!("[2] Vec is empty");
    }
    match numbers.pop() {
        Some(val) => println!("[2] match: {val}"),
        None => println!("[2] Vec is empty"),
    }
    match numbers.pop() {
        Some(val) => println!("[2] match: {val}"),
        None => println!("[2] match: Vec is empty → None, không panic"),
    }

    // ── 3. pop giảm len nhưng KHÔNG giảm capacity ───────────────────
    let mut v: Vec<i32> = Vec::with_capacity(10);
    v.push(1);
    v.push(2);
    v.push(3);
    println!("[3] sau 3 push: len = {}, cap = {}", v.len(), v.capacity());
    v.pop();
    println!("[3] sau pop:    len = {}, cap = {}", v.len(), v.capacity());
    v.push(3);
    v.shrink_to_fit();
    println!(
        "[3] shrink_to_fit: len = {}, cap = {}",
        v.len(),
        v.capacity()
    );

    // ── 4. Bổ sung: truncate, clear, insert, remove, extend ─────────
    let mut w = vec![10, 20, 30, 40, 50];
    let cap0 = w.capacity();
    w.truncate(3);
    println!("[4] truncate(3) → {w:?} (cap {} → {})", cap0, w.capacity());
    w.insert(1, 15); // dịch các phần tử phía sau → O(n)
    println!("[4] insert(1, 15) → {w:?}");
    let r = w.remove(0); // dịch lên → O(n)
    println!("[4] remove(0) = {r} → {w:?}");
    w.extend([60, 70]);
    println!("[4] extend([60, 70]) → {w:?}");
    w.clear();
    println!(
        "[4] clear() → len = {}, cap = {} (giữ bộ nhớ)",
        w.len(),
        w.capacity()
    );

    // ── 5. Vec làm STACK (LIFO): while let + pop ────────────────────
    let mut pending = vec!["INIT_UART", "INIT_SPI", "START_ADC"];
    pending.push("READ_SENSOR");
    while let Some(cmd) = pending.pop() {
        println!("[5] xử lý lệnh: {cmd}"); // vào sau → ra trước
    }
}
```
**Output:**
```
[1] [1, 2, 3] len = 3
[1] [[1, 2, 3], [4, 5, 6]]
[1] names = ["sensor-1"]
[2] pop().unwrap() = 3, còn [1, 2]
[2] if let: 2
[2] match: 1
[2] match: Vec is empty → None, không panic
[3] sau 3 push: len = 3, cap = 10
[3] sau pop:    len = 2, cap = 10
[3] shrink_to_fit: len = 3, cap = 3
[4] truncate(3) → [10, 20, 30] (cap 5 → 5)
[4] insert(1, 15) → [10, 15, 20, 30]
[4] remove(0) = 10 → [15, 20, 30]
[4] extend([60, 70]) → [15, 20, 30, 60, 70]
[4] clear() → len = 0, cap = 5 (giữ bộ nhớ)
[5] xử lý lệnh: READ_SENSOR
[5] xử lý lệnh: START_ADC
[5] xử lý lệnh: INIT_SPI
[5] xử lý lệnh: INIT_UART
```

### 🏋️ Bài tập
**Bài 1:** kiểm tra dấu ngoặc cân bằng trong chuỗi `"{[()]}"` bằng Vec làm stack.
- **Lời giải:**
  ```rust
  fn balanced(s: &str) -> bool {
      let mut st = Vec::new();
      for c in s.chars() {
          match c {
              '(' | '[' | '{' => st.push(c),
              ')' => if st.pop() != Some('(') { return false; },
              ']' => if st.pop() != Some('[') { return false; },
              '}' => if st.pop() != Some('{') { return false; },
              _ => {}
          }
      }
      st.is_empty()
  }
  // balanced("{[()]}") == true · balanced("{[(])}") == false
  ```

**Bài 2:** Vec 1000 phần tử, `clear()` rồi push lại 10 phần tử. Có cấp phát lại không?
- **Lời giải:** **không**. `clear` giữ capacity 1000, nên 10 lần push dùng lại bộ nhớ cũ. Muốn trả RAM thì `shrink_to_fit()`.

### ❓ Quiz
**Câu 1.** `pop()` trên Vec rỗng?  A. Panic  B. `None`
**Câu 2.** Sau `pop()`, capacity?  A. Giảm 1  B. Không đổi
**Câu 3.** `clear()` có giải phóng heap không?  A. Có  B. Không (giữ capacity)
**Câu 4.** `insert(0, x)` có độ phức tạp?  A. O(1)  B. O(n)
**Câu 5.** Sau `v.push(name)` (`name: String`), dùng `name` được không?  A. Có  B. Không (`E0382`)

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `Option` |
| 2 | **B** | Đã đo: 10 → 10 |
| 3 | **B** | Đã đo: cap 5 |
| 4 | **B** | Dịch toàn bộ |
| 5 | **B** | `push` move |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `push` | Thêm cuối, move giá trị vào, cùng kiểu |
| `pop` | `Option<T>` · `unwrap` / `if let` / `match` · rỗng → `None` |
| Capacity | `pop`, `truncate`, `clear` giữ nguyên · `shrink_to_fit` thu nhỏ |
| Stack | `push` + `while let Some(x) = v.pop()` |

> 🔑 **Ý quan trọng nhất:** **len** đổi theo dữ liệu, **capacity** chỉ đổi khi cần lớn thêm hoặc khi bạn yêu cầu.

---

## Bài 79: Exercise-diy-11: Weather Station

> 📝 Code: [exercises/s14_79_diy11_weather_station/src/main.rs](../exercises/s14_79_diy11_weather_station/src/main.rs) · Khung code và UML của khóa: `niekiran-Rust/solutions/exercise-diy-11` (phần **update** trong khung để `todo!()`, lời giải dưới đây viết đầy đủ)

### 1. Đề bài
Xây dựng một ứng dụng **trạm thời tiết** đơn giản, dùng **struct + enum + vector**, để ghi nhận và quản lý thời tiết của nhiều thành phố. Chương trình hiện menu:

| Lựa chọn | Chức năng |
|---|---|
| `0` | Hiện **tất cả** báo cáo. Chưa có gì thì in `Nothing to display` |
| `1` | **Thêm** báo cáo: hỏi tên thành phố, nhiệt độ, độ ẩm, **mô tả** (vd `It's raining today`) |
| `2` | Hiện báo cáo của **một** thành phố |
| `3` | **Cập nhật** báo cáo của một thành phố |
| số khác | Thoát |

Sau mỗi thao tác: `Press Enter key to continue...`.

Mô tả thời tiết (chuỗi tự do) được **chuyển thành biến thể enum** `WeatherCondition` (Sunny, Cloudy, Rainy, Snowy, Unknown) và hiển thị kèm **biểu tượng** (☔ khi Rainy).

### 2. Sơ đồ UML (vẽ lại)
```
┌───────────────────────────┐
│      WeatherStation       │
├───────────────────────────┤
│ - cities: Vec<CityWeather>│
├───────────────────────────┤
│ + new() -> Self           │
│ + add_city(..)            │
│ + find_city(..)           │
│ + list_cities()           │
│ + update_city(..)         │
└────────────◇──────────────┘   ◇ (rỗng) = aggregation trên slide
             │ 0..*                (thực chất là composition, xem bảng dưới)
             ▼
┌───────────────────────────┐
│        CityWeather        │
├───────────────────────────┤
│ - city: String            │
│ - weather: Weather        │
├───────────────────────────┤
│ + new(city, weather)      │
│ + display() -> String     │
└────────────◆──────────────┘   ◆ (đặc) = composition
             │ 1
             ▼
┌───────────────────────────┐        ┌──────────────────────┐
│          Weather          │        │ «enum»               │
├───────────────────────────┤ - - - >│ WeatherCondition     │
│ - temperature: f32        │ depends├──────────────────────┤
│ - humidity: u32           │        │ Sunny, Cloudy, Rainy,│
│ - condition: WeatherCond. │        │ Snowy, Unknown       │
├───────────────────────────┤        └──────────────────────┘
│ + new(..)                 │
│ + update_temperature(..)  │        + = public, - = private
│ + update_humidity(..)     │        (module và pub học sau)
│ + update_condition(..)    │
│ + display() -> String     │
└───────────────────────────┘
```

**Ba loại quan hệ** trong sơ đồ:
| Quan hệ | Ký hiệu UML | Nghĩa | Trong bài | 🆚 C |
|---|---|---|---|---|
| **Composition** | ◆ nét liền | "Phần" **thuộc hẳn** về "toàn thể": toàn thể bị hủy thì phần cũng mất. Phần **không tồn tại độc lập** | `CityWeather` **chứa** `Weather` theo giá trị | `struct City { struct Weather w; };`: struct nằm **bên trong** struct |
| **Aggregation** | ◇ nét liền | Toàn thể chỉ **tham chiếu** tới phần. Phần **sống độc lập** | Slide vẽ `WeatherStation ◇ CityWeather` | `struct Station { struct City *cities[N]; };`: chỉ giữ **con trỏ** |
| **Dependency** | - - -> nét đứt | Một bên **dùng** bên kia | `Weather` dùng `WeatherCondition` | `#include "condition.h"` và dùng kiểu đó |

> 📝 **Giảng viên giải thích:** slide vẽ `WeatherStation`–`CityWeather` là aggregation, nhưng `Vec<CityWeather>` **sở hữu** các `CityWeather` (hủy `WeatherStation` thì `Vec` và mọi `CityWeather` bị drop theo), nên thực chất là **composition**. Aggregation đúng nghĩa cần `Vec<&CityWeather>` (chỉ tham chiếu), và khi đó phải dùng **lifetime**, sẽ học sau.

### 3. Kiến thức cần dùng
| Kiến thức | Dùng ở đâu | Bài |
|---|---|---|
| Struct + `impl`, constructor `new` | `Weather`, `CityWeather`, `WeatherStation` | 61, 65, 66 |
| `&self` / `&mut self` | `display(&self)`, `update_*(&mut self)`, `add_city(&mut self)` | 65 |
| Enum + `match` | `WeatherCondition`, `symbol()` | 33, Enum |
| `Vec`: `push`, `iter()`, `iter_mut()`, `is_empty()` | `cities` | Vector |
| `Option<&T>` / `Option<&mut T>` | `find_city`, `find_city_mut` | Enum Option |
| `String`: `to_uppercase()`, `contains()`, `eq_ignore_ascii_case()` | Phân tích mô tả, tìm thành phố | 39–44 |
| `format!` với căn lề `{:<10}` | Bảng hiển thị thẳng cột | 9 |
| `loop` + `match` + `break` | Menu | 33, 50 |
| `print!` + `flush()` | Dấu nhắc trên cùng dòng | 5 |
| Unit test, **tách logic khỏi I/O** | Module `tests` | 23–26 |

### 4. Lời giải
**Thiết kế:** mọi hàm **logic** trả về `String` / `Option` / `WeatherCondition` thay vì tự `println!`, nên test được. Phần **I/O** (`main`, `prompt`, `read_weather_from_user`) chỉ đọc stdin rồi in kết quả.
```
           stdin                                     stdout
             │                                         ▲
   ┌─────────▼─────────┐    gọi    ┌───────────────────┴───────┐
   │ I/O: main, prompt │──────────►│ LOGIC: WeatherStation...  │◄── cargo test
   │ read_weather_...  │◄──────────│ trả String / Option       │
   └───────────────────┘   kết quả └───────────────────────────┘
```

**Phân tích mô tả thành enum** (tìm từ khóa, không phân biệt hoa thường):
```rust
fn from_description(desc: &str) -> Self {
    let d = desc.to_uppercase();
    if d.contains("SNOW") { Snowy } else if d.contains("RAIN") { Rainy }
    else if d.contains("CLOUD") { Cloudy } else if d.contains("SUN") { Sunny }
    else { Unknown }
}
```

**Cập nhật** (phần khóa để `todo!()`): tìm thành phố bằng `iter_mut().find(..)` để lấy `Option<&mut CityWeather>`, rồi gọi các method `&mut self` của `Weather`:
```rust
fn update_city(&mut self, city: &str, weather: Weather) -> String {
    match self.find_city_mut(city) {
        Some(cw) => {
            cw.weather.update_temperature(weather.temperature);
            cw.weather.update_humidity(weather.humidity);
            cw.weather.update_condition(weather.condition);
            format!("✓ Weather report of {} updated", cw.city)
        }
        None => "City not found!".to_string(),
    }
}
```
> 📝 So với khung của khóa:
> - Đã **bỏ** `CityWeather::update_weather` (thay cả `Weather` một lần). Lời giải dùng các method `update_*` của `Weather` để cập nhật từng phần, nên `update_weather` không ai gọi tới và rustc sẽ báo `dead_code`.
> - Đã **bỏ** mã màu ANSI (`\x1b[31m`...) để output dán vào note dễ đọc.
> - Tìm thành phố **không phân biệt hoa thường** (`eq_ignore_ascii_case`).

Code đầy đủ:
```rust
//! Section 14 - Bài 79: Exercise-diy-11 — Weather Station (struct + enum + Vec)
//!
//! Chạy:      cargo run -q -p s14_79_diy11_weather_station
//! Chạy test: cargo test -p s14_79_diy11_weather_station
//!
//! Tên struct/method theo khung code của khóa (niekiran-Rust/solutions/exercise-diy-11);
//! phần update (khóa để todo!()) được viết đầy đủ. Logic thuần (trả String/Option) tách
//! khỏi I/O (stdin/stdout) để unit test được.

use std::io::Write;

// ════════════════════════ LOGIC (test được) ═════════════════════════

#[derive(Debug, Clone, Copy, PartialEq)]
enum WeatherCondition {
    Sunny,
    Cloudy,
    Rainy,
    Snowy,
    Unknown,
}

impl WeatherCondition {
    /// "It's raining today" → Rainy (tìm từ khóa, không phân biệt hoa thường)
    fn from_description(desc: &str) -> Self {
        let d = desc.to_uppercase();
        if d.contains("SNOW") {
            WeatherCondition::Snowy
        } else if d.contains("RAIN") {
            WeatherCondition::Rainy
        } else if d.contains("CLOUD") {
            WeatherCondition::Cloudy
        } else if d.contains("SUN") {
            WeatherCondition::Sunny
        } else {
            WeatherCondition::Unknown
        }
    }

    fn symbol(self) -> char {
        match self {
            WeatherCondition::Cloudy => '\u{2601}',  // ☁
            WeatherCondition::Sunny => '\u{2600}',   // ☀
            WeatherCondition::Snowy => '\u{2603}',   // ☃
            WeatherCondition::Rainy => '\u{2614}',   // ☔
            WeatherCondition::Unknown => '\u{2613}', // ☓
        }
    }
}

/// Thành phần (composition) của CityWeather — không tồn tại độc lập
struct Weather {
    temperature: f32,
    humidity: u32,
    condition: WeatherCondition, // phụ thuộc (dependency) vào enum
}

impl Weather {
    fn new(temperature: f32, humidity: u32, condition: WeatherCondition) -> Self {
        Self {
            temperature,
            humidity,
            condition,
        }
    }

    fn update_temperature(&mut self, temperature: f32) {
        self.temperature = temperature;
    }

    fn update_humidity(&mut self, humidity: u32) {
        self.humidity = humidity;
    }

    fn update_condition(&mut self, condition: WeatherCondition) {
        self.condition = condition;
    }

    fn display(&self) -> String {
        format!(
            "Temperature: {:<10} Humidity: {:<10} Condition: {:<10} {}",
            format!("{}°C", self.temperature),
            format!("{}%", self.humidity),
            format!("{:?}", self.condition),
            self.condition.symbol()
        )
    }
}

struct CityWeather {
    city: String,
    weather: Weather, // chứa THEO GIÁ TRỊ → composition
}

impl CityWeather {
    fn new(city: &str, weather: Weather) -> Self {
        Self {
            city: city.to_string(),
            weather,
        }
    }

    fn display(&self) -> String {
        format!("City: {:<20} {}", self.city, self.weather.display())
    }
}

struct WeatherStation {
    cities: Vec<CityWeather>, // sở hữu các CityWeather
}

impl WeatherStation {
    fn new() -> Self {
        Self { cities: Vec::new() }
    }

    fn add_city(&mut self, city_weather: CityWeather) -> String {
        self.cities.push(city_weather);
        "✓ Weather report added successfully".to_string()
    }

    fn find_city(&self, city: &str) -> Option<&CityWeather> {
        // so tên không phân biệt hoa thường
        self.cities
            .iter()
            .find(|cw| cw.city.eq_ignore_ascii_case(city))
    }

    fn find_city_mut(&mut self, city: &str) -> Option<&mut CityWeather> {
        self.cities
            .iter_mut()
            .find(|cw| cw.city.eq_ignore_ascii_case(city))
    }

    fn list_cities(&self) -> String {
        if self.cities.is_empty() {
            return "Nothing to display".to_string();
        }
        let mut out = String::new();
        for city_weather in &self.cities {
            out.push_str(&city_weather.display());
            out.push('\n');
        }
        out.pop(); // bỏ '\n' cuối
        out
    }

    /// Cập nhật báo cáo của 1 thành phố (phần khóa để todo!())
    fn update_city(&mut self, city: &str, weather: Weather) -> String {
        match self.find_city_mut(city) {
            Some(cw) => {
                // cập nhật TỪNG PHẦN qua các method &mut self của Weather
                cw.weather.update_temperature(weather.temperature);
                cw.weather.update_humidity(weather.humidity);
                cw.weather.update_condition(weather.condition);
                format!("✓ Weather report of {} updated", cw.city)
            }
            None => "City not found!".to_string(),
        }
    }
}

// ════════════════════════ I/O (giao diện) ═══════════════════════════

fn display_prompt() {
    print!(
        r"
\\\\\\Simple Weather Station\\\\\\\\\\
\\\\\\Display all weather reports -- 0
\\\\\\Add a new weather report    -- 1
\\\\\\Display city weather report -- 2
\\\\\\Update weather report       -- 3
\\\\\\Exit                        -- any other number
\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\
Enter your choice: "
    );
    stdout_flush();
}

fn prompt(msg: &str) -> String {
    print!("{msg}");
    stdout_flush();
    stdin_read_string()
}

fn read_weather_from_user() -> Weather {
    let temperature = prompt("Enter temperature(°C): ")
        .parse::<f32>()
        .expect("Error while converting string to f32");
    let humidity = prompt("Enter humidity(%): ")
        .parse::<u32>()
        .expect("Error while converting string to u32");
    let desc = prompt("Describe weather condition: ");
    Weather::new(
        temperature,
        humidity,
        WeatherCondition::from_description(&desc),
    )
}

fn main() {
    let mut weather_station = WeatherStation::new();

    loop {
        display_prompt();
        let choice = stdin_read_string().parse::<u32>().unwrap_or(u32::MAX);
        println!();

        match choice {
            0 => println!("{}", weather_station.list_cities()),
            1 => {
                let city = prompt("Enter city name: ");
                let weather = read_weather_from_user();
                println!(
                    "{}",
                    weather_station.add_city(CityWeather::new(&city, weather))
                );
            }
            2 => {
                let city = prompt("Enter city name: ");
                match weather_station.find_city(&city) {
                    Some(cw) => println!("{}", cw.display()),
                    None => println!("City not found!"),
                }
            }
            3 => {
                let city = prompt("Enter city name: ");
                if weather_station.find_city(&city).is_some() {
                    let weather = read_weather_from_user();
                    println!("{}", weather_station.update_city(&city, weather));
                } else {
                    println!("City not found!");
                }
            }
            _ => {
                println!("Exiting...");
                break;
            }
        }

        print!("Press Enter key to continue...");
        stdout_flush();
        let _ = stdin_read_string();
    }
}

fn stdout_flush() {
    let _ = std::io::stdout().flush();
}

fn stdin_read_string() -> String {
    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Error reading from stdin");
    input.trim().to_string()
}

// ════════════════════════════ TEST ══════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    fn station_with_hanoi() -> WeatherStation {
        let mut ws = WeatherStation::new();
        ws.add_city(CityWeather::new(
            "Hanoi",
            Weather::new(31.0, 80, WeatherCondition::Rainy),
        ));
        ws
    }

    mod condition {
        use super::super::*;

        #[test]
        fn keywords_map_to_variants() {
            assert_eq!(
                WeatherCondition::Rainy,
                WeatherCondition::from_description("It's raining today")
            );
            assert_eq!(
                WeatherCondition::Snowy,
                WeatherCondition::from_description("SNOW storm")
            );
            assert_eq!(
                WeatherCondition::Cloudy,
                WeatherCondition::from_description("cloudy sky")
            );
            assert_eq!(
                WeatherCondition::Sunny,
                WeatherCondition::from_description("Sunny")
            );
        }

        #[test]
        fn unknown_description() {
            assert_eq!(
                WeatherCondition::Unknown,
                WeatherCondition::from_description("windy")
            );
            assert_eq!(
                WeatherCondition::Unknown,
                WeatherCondition::from_description("")
            );
        }
    }

    #[test]
    fn empty_station_has_nothing_to_display() {
        assert_eq!("Nothing to display", WeatherStation::new().list_cities());
    }

    #[test]
    fn add_then_find_is_case_insensitive() {
        let ws = station_with_hanoi();
        let cw = ws.find_city("hanoi").expect("city should exist");
        assert_eq!(31.0, cw.weather.temperature);
        assert!(ws.find_city("Hue").is_none());
    }

    #[test]
    fn update_changes_weather() {
        let mut ws = station_with_hanoi();
        let msg = ws.update_city("Hanoi", Weather::new(25.0, 60, WeatherCondition::Sunny));
        assert_eq!("✓ Weather report of Hanoi updated", msg);
        let w = &ws.find_city("Hanoi").unwrap().weather;
        assert_eq!(
            (25.0, 60, WeatherCondition::Sunny),
            (w.temperature, w.humidity, w.condition)
        );
    }

    #[test]
    fn update_unknown_city() {
        let mut ws = station_with_hanoi();
        assert_eq!(
            "City not found!",
            ws.update_city("Hue", Weather::new(0.0, 0, WeatherCondition::Unknown))
        );
    }

    #[test]
    fn weather_partial_updates() {
        let mut w = Weather::new(10.0, 50, WeatherCondition::Cloudy);
        w.update_temperature(12.5);
        w.update_humidity(55);
        w.update_condition(WeatherCondition::Snowy);
        assert!(w.display().contains("12.5°C"));
        assert!(w.display().contains("Snowy"));
    }
}
```

**Chạy thử bằng input soạn sẵn** (thêm Hanoi và Da Lat, xem, tìm, cập nhật Hanoi, tìm Hue không có, xem lại, thoát):
```sh
printf '0\n\n1\nHanoi\n31\n80\nIt is raining today\n\n1\nDa Lat\n18.5\n65\ncloudy and cool\n\n0\n\n2\nhanoi\n\n3\nHanoi\n25\n60\nSunny now\n\n2\nHue\n\n0\n\n9\n' | cargo run -q -p s14_79_diy11_weather_station
```
Output (menu lặp lại đã được rút gọn; các dấu nhắc nằm chung dòng vì input đến từ pipe chứ không phải gõ tay):
```
\\\\\\Simple Weather Station\\\\\\\\\\
\\\\\\Display all weather reports -- 0
\\\\\\Add a new weather report    -- 1
\\\\\\Display city weather report -- 2
\\\\\\Update weather report       -- 3
\\\\\\Exit                        -- any other number
\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\
Enter your choice: 
Nothing to display
Press Enter key to continue...
   ... (menu lặp lại) ...
Enter your choice: 
Enter city name: Enter temperature(°C): Enter humidity(%): Describe weather condition: ✓ Weather report added successfully
Press Enter key to continue...
   ... (menu lặp lại) ...
Enter your choice: 
Enter city name: Enter temperature(°C): Enter humidity(%): Describe weather condition: ✓ Weather report added successfully
Press Enter key to continue...
   ... (menu lặp lại) ...
Enter your choice: 
City: Hanoi                Temperature: 31°C       Humidity: 80%        Condition: Rainy      ☔
City: Da Lat               Temperature: 18.5°C     Humidity: 65%        Condition: Cloudy     ☁
Press Enter key to continue...
   ... (menu lặp lại) ...
Enter your choice: 
Enter city name: City: Hanoi                Temperature: 31°C       Humidity: 80%        Condition: Rainy      ☔
Press Enter key to continue...
   ... (menu lặp lại) ...
Enter your choice: 
Enter city name: Enter temperature(°C): Enter humidity(%): Describe weather condition: ✓ Weather report of Hanoi updated
Press Enter key to continue...
   ... (menu lặp lại) ...
Enter your choice: 
Enter city name: City not found!
Press Enter key to continue...
   ... (menu lặp lại) ...
Enter your choice: 
City: Hanoi                Temperature: 25°C       Humidity: 60%        Condition: Sunny      ☀
City: Da Lat               Temperature: 18.5°C     Humidity: 65%        Condition: Cloudy     ☁
Press Enter key to continue...
   ... (menu lặp lại) ...
Enter your choice: 
Exiting...
```

**Output** `cargo test -p s14_79_diy11_weather_station`:
```
running 7 tests
test tests::add_then_find_is_case_insensitive ... ok
test tests::condition::keywords_map_to_variants ... ok
test tests::empty_station_has_nothing_to_display ... ok
test tests::condition::unknown_description ... ok
test tests::weather_partial_updates ... ok
test tests::update_unknown_city ... ok
test tests::update_changes_weather ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### 5. 🆚 So với C
| | C | Rust |
|---|---|---|
| Danh sách thành phố | `struct City cities[MAX]; size_t count;`: tự quản lý `count`, dễ tràn mảng | `Vec<CityWeather>`: tự lớn, kiểm tra biên |
| Tìm kiếm | `struct City *find(...)` trả `NULL` khi không có → quên kiểm tra là crash | `Option<&CityWeather>`: **bắt buộc** xử lý `None` |
| Tình trạng thời tiết | `enum { SUNNY, ... }` + `switch` có thể thiếu `case` | `enum` + `match` **phải phủ hết** biến thể |
| Chuỗi | `char name[32]` + `strcmp` / `strcasecmp`, nguy cơ tràn buffer | `String` + `eq_ignore_ascii_case` |
| Giải phóng | `free` từng phần tử nếu dùng `malloc` | Tự `drop` khi `WeatherStation` hết scope |

> 💡 **Embedded:** cùng cấu trúc này dùng cho một **data logger** trên MCU: `struct Reading { temperature, humidity, condition }` cho mỗi node cảm biến, gom vào một danh sách các node. Trên `no_std` thay `Vec` bằng `heapless::Vec<Node, 8>` (sức chứa cố định, không cần heap), còn phần logic và test **giữ nguyên**.

### ❓ Quiz
**Câu 1.** `CityWeather` chứa `weather: Weather` (theo giá trị) là quan hệ gì?
A. Aggregation  B. Composition  C. Dependency

**Câu 2.** Muốn `WeatherStation` chỉ **tham chiếu** (aggregation đúng nghĩa) tới `CityWeather` có sẵn ở nơi khác, cần gì?
A. `Vec<CityWeather>`  B. `Vec<&CityWeather>` + lifetime

**Câu 3.** Vì sao `find_city_mut` trả `Option<&mut CityWeather>` mà không phải `&mut CityWeather`?
A. Cho đẹp  B. Thành phố có thể không tồn tại; `Option` buộc bên gọi xử lý trường hợp `None`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Phần nằm bên trong, sống chết cùng toàn thể |
| 2 | **B** | Tham chiếu cần lifetime để compiler chứng minh `CityWeather` sống lâu hơn `WeatherStation` |
| 3 | **B** | Tương đương trả `NULL` trong C, nhưng không thể quên kiểm tra |

---

## Bài 80: Vector methods: drain(), extract_if()

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng `drain(range)` để xóa hoặc chuyển một đoạn
- Dùng `extract_if` đúng cú pháp **Rust hiện tại** (khác bài giảng)
- So sánh với `retain`, `split_off`

### 1. `drain(range)`: xóa một đoạn, trả iterator các phần tử bị xóa
```rust
let mut v = vec![1, 2, 3, 4, 5];
v.drain(1..3);              // bỏ qua iterator → vẫn xóa → [1, 4, 5]
```
```
v:  [1][2][3][4][5]          sau drain(1..3):   [1][4][5]
        └──┘ bị lấy ra                           (len 3, cap vẫn 5)
```
- **Capacity giữ nguyên** (đã đo 5 → 5).

**Ứng dụng:**
```rust
v_new.extend(v.drain(1..3));        // chuyển [2, 3] sang Vec khác (cả hai đều mut)
for e in queue.drain(..) { ... }    // lấy ra TẤT CẢ theo thứ tự đầu → cuối, xong thì queue rỗng
```
So với `while let Some(x) = v.pop()`: `drain(..)` lấy **từ đầu**, còn `pop` lấy **từ cuối**.

### 2. ⭐ `extract_if`: lấy ra các phần tử **thỏa điều kiện**
**Bài giảng** (Rust cũ, chỉ có trên nightly):
```rust
#![feature(extract_if)]
let c1: Vec<i32> = numbers.extract_if(greater_than_5).collect();
```
**Trên Rust 1.100 stable** (đã chạy thử), cách viết này báo lỗi:
```
error[E0554]: `#![feature]` may not be used on the stable release channel
warning: the feature `extract_if` has been stable since 1.87.0 and no longer requires an attribute to enable
error[E0061]: this method takes 2 arguments but 1 argument was supplied
```
✅ **Từ Rust 1.87**, `extract_if` đã **stable** và nhận **2 tham số**: `extract_if(RANGE, điều_kiện)`:
```rust
fn greater_than_5(e: &mut i32) -> bool { *e > 5 }

let c1: Vec<i32> = numbers.extract_if(.., greater_than_5).collect();  // hàm đặt tên
let c2: Vec<i32> = numbers.extract_if(.., |e| *e > 5).collect();      // closure
let c3: Vec<i32> = numbers.extract_if(2.., |e| *e > 5).collect();     // chỉ xét từ index 2
// [1, 7, 3, 9, 6, 2] → lấy ra [7, 9, 6], còn lại [1, 3, 2]
```
- **Closure** `|e| *e > 5` = **hàm ẩn danh** viết tại chỗ (học kỹ ở phần Closures). `e` có kiểu `&mut i32`, nên phải `*e`.
- `.collect()` gom các phần tử từ iterator thành một `Vec`.

### 3. Các cách "xóa theo điều kiện / theo đoạn"
| Method | Xóa gì | Trả về | Ghi chú |
|---|---|---|---|
| `drain(range)` | Một **đoạn** | Iterator các phần tử bị xóa | Giữ capacity |
| `extract_if(range, f)` | Phần tử **thỏa `f`** | Iterator các phần tử bị xóa | Stable từ 1.87 |
| `retain(f)` | Phần tử **không** thỏa `f` | Không trả gì | Bài 81 |
| `split_off(i)` | `[i..]` | **Vec mới** | `[1, 2, 3, 4, 5].split_off(3)` → `[4, 5]` |
| `truncate(n)` | `[n..]` | Không trả gì | |

> 💡 **Embedded: buffer nhận UART.** Bytes đổ vào một `Vec<u8>`. Tìm thấy `'\n'` là có đủ 1 frame: `rx.drain(..=pos)` lấy frame ra, phần còn lại (frame chưa nhận xong) vẫn nằm trong buffer:
> ```
> rx = "AT+OK\r\nAT+RDY\r\nAT"  → frame "AT+OK" · còn "AT+RDY\r\nAT"
>                               → frame "AT+RDY" · còn "AT"   (chờ thêm byte)
> ```

### 4. 💻 Code đầy đủ
📄 [projects/s14_80_vec_drain/src/main.rs](../projects/s14_80_vec_drain/src/main.rs) · chạy: `cargo run -q -p s14_80_vec_drain`
```rust
//! Section 14 - Bài 80: Vector methods: drain(), extract_if()
//! Chạy: cargo run -q -p s14_80_vec_drain
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

/// Hàm đặt tên, dùng làm điều kiện lọc (bài giảng)
fn greater_than_5(e: &mut i32) -> bool {
    *e > 5
}

fn main() {
    // ── 1. drain(range): xóa một đoạn, trả về iterator các phần tử bị xóa ─
    let mut v = vec![1, 2, 3, 4, 5];
    let cap = v.capacity();
    v.drain(1..3); // bỏ qua iterator → vẫn xóa
    println!(
        "[1] drain(1..3) → {v:?} (len {}, cap {cap} → {})",
        v.len(),
        v.capacity()
    );

    // ── 2. Chuyển một phần sang Vec khác ────────────────────────────
    let mut v = vec![1, 2, 3, 4, 5];
    let mut v_new = Vec::new();
    v_new.extend(v.drain(1..3));
    println!("[2] v = {v:?}, v_new = {v_new:?}");

    // ── 3. Lấy ra tất cả: drain(..) ─────────────────────────────────
    let mut queue = vec!["a", "b", "c"];
    for e in queue.drain(..) {
        print!("[3] {e} ");
    }
    println!("→ queue rỗng: {queue:?}");

    // ── 4. extract_if: lấy ra các phần tử THỎA điều kiện ─────────────
    // Bài giảng (cũ, nightly):
    //   #![feature(extract_if)]
    //   let c1: Vec<i32> = numbers.extract_if(greater_than_5).collect();
    // Trên Rust stable hiện tại:
    //   ⛔ error[E0554]: `#![feature]` may not be used on the stable release channel
    //   warning: the feature `extract_if` has been stable since 1.87.0 and no longer requires an attribute
    //   ⛔ error[E0061]: this method takes 2 arguments but 1 argument was supplied
    // → Từ Rust 1.87: extract_if(RANGE, điều_kiện)
    let mut numbers = vec![1, 7, 3, 9, 6, 2];
    let c1: Vec<i32> = numbers.extract_if(.., greater_than_5).collect();
    println!("[4] extract_if(.., greater_than_5) → lấy ra {c1:?}, còn lại {numbers:?}");

    let mut numbers = vec![1, 7, 3, 9, 6, 2];
    let c2: Vec<i32> = numbers.extract_if(.., |e| *e > 5).collect(); // closure
    println!("[4] closure |e| *e > 5      → lấy ra {c2:?}, còn lại {numbers:?}");

    let mut numbers = vec![1, 7, 3, 9, 6, 2];
    let c3: Vec<i32> = numbers.extract_if(2.., |e| *e > 5).collect(); // chỉ xét từ index 2
    println!("[4] extract_if(2.., ..)     → lấy ra {c3:?}, còn lại {numbers:?}");

    // ── 5. retain: cách cổ điển (giữ lại, KHÔNG trả về phần bị xóa) ──
    let mut numbers = vec![1, 7, 3, 9, 6, 2];
    numbers.retain(|e| *e <= 5);
    println!("[5] retain(|e| *e <= 5) → {numbers:?}");

    // ── 6. split_off / truncate ─────────────────────────────────────
    let mut s = vec![1, 2, 3, 4, 5];
    let tail = s.split_off(3); // Vec MỚI chứa [3..]
    println!("[6] split_off(3): s = {s:?}, tail = {tail:?}");

    // ── 7. Embedded: buffer nhận UART — parse xong 1 frame thì drain ─
    let mut rx: Vec<u8> = b"AT+OK\r\nAT+RDY\r\nAT".to_vec();
    while let Some(pos) = rx.iter().position(|&b| b == b'\n') {
        let frame: Vec<u8> = rx.drain(..=pos).collect(); // lấy cả '\n'
        println!(
            "[7] frame: {:?} · còn trong buffer: {:?}",
            String::from_utf8_lossy(&frame).trim_end(),
            String::from_utf8_lossy(&rx)
        );
    }
}
```
**Output:**
```
[1] drain(1..3) → [1, 4, 5] (len 3, cap 5 → 5)
[2] v = [1, 4, 5], v_new = [2, 3]
[3] a [3] b [3] c → queue rỗng: []
[4] extract_if(.., greater_than_5) → lấy ra [7, 9, 6], còn lại [1, 3, 2]
[4] closure |e| *e > 5      → lấy ra [7, 9, 6], còn lại [1, 3, 2]
[4] extract_if(2.., ..)     → lấy ra [9, 6], còn lại [1, 7, 3, 2]
[5] retain(|e| *e <= 5) → [1, 3, 2]
[6] split_off(3): s = [1, 2, 3], tail = [4, 5]
[7] frame: "AT+OK" · còn trong buffer: "AT+RDY\r\nAT"
[7] frame: "AT+RDY" · còn trong buffer: "AT"
```

### 🏋️ Bài tập
**Bài 1:** từ `vec![3, 8, 1, 12, 7, 20]`, tách các số **≥ 10** sang Vec khác, giữ phần còn lại.
- **Lời giải:** `let big: Vec<i32> = v.extract_if(.., |x| *x >= 10).collect(); // big = [12, 20], v = [3, 8, 1, 7]`.

**Bài 2:** buffer log `Vec<String>` có 100 dòng. Chỉ giữ 10 dòng **mới nhất** (ở cuối) và trả về các dòng cũ để ghi xuống flash.
- **Lời giải:** `let old: Vec<String> = logs.drain(..logs.len() - 10).collect();`. Nhớ kiểm tra trước `logs.len() > 10`, nếu không phép trừ `usize` sẽ tràn.

### ❓ Quiz
**Câu 1.** `v.drain(1..3);` không dùng kết quả thì có xóa không?  A. Có  B. Không
**Câu 2.** Cú pháp `extract_if` trên Rust stable hiện tại?  A. `extract_if(f)`  B. `extract_if(range, f)`
**Câu 3.** Cần `#![feature(extract_if)]` không?  A. Có  B. Không (stable từ 1.87, có attribute là lỗi `E0554` trên stable)
**Câu 4.** `drain` có giảm capacity không?  A. Có  B. Không

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Đã chạy: `[1, 4, 5]` |
| 2 | **B** | Bài giảng dùng bản nightly cũ |
| 3 | **B** | Đã chạy thử |
| 4 | **B** | Đã đo |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `drain(range)` | Xóa đoạn, trả iterator · `extend(v.drain(..))` để chuyển · giữ capacity |
| `extract_if(range, f)` | Lấy ra phần tử thỏa `f` (**2 tham số**, stable 1.87) |
| `retain` / `split_off` | Giữ lại theo điều kiện / tách đuôi thành Vec mới |

> 🔑 **Ý quan trọng nhất:** bài giảng dùng API nightly cũ. Trên Rust hiện tại viết **`extract_if(.., |e| ...)`**, không cần `#![feature]`.

---

## Bài 81: Vector methods: retain(), retain_mut()

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Lọc Vec **tại chỗ** bằng `retain` / `retain_mut`
- Viết điều kiện bằng hàm đặt tên hoặc closure, hiểu vì sao phải `*x`
- Chọn đúng giữa `retain`, `extract_if`, `filter().collect()`

### 1. `retain(f)`: giữ phần tử thỏa `f`, xóa phần còn lại
```rust
fn retain_positive(x: &i32) -> bool { *x > 0 }

let mut numbers = vec![-3, 1, -2, 2, 0, 3];
numbers.retain(retain_positive);      // [1, 2, 3]
numbers.retain(|x| *x > 0);           // closure: x là &i32 → *x
numbers.retain(|&x| x > 0);           // pattern &x bóc tham chiếu (Bài 30, 58)
```
Bên trong, `retain` duyệt từng phần tử và **cho mượn `&T`** vào hàm/closure: trả `true` thì giữ, `false` thì xóa.
```
[-3][ 1][-2][ 2][ 0][ 3]   f(&x): x > 0 ?
  ✗   ✓   ✗   ✓   ✗   ✓   →   [1][2][3]   (giữ THỨ TỰ, O(n), capacity giữ nguyên: 6 → 6)
```

### 2. `retain_mut(f)`: vừa lọc vừa **sửa** (`&mut T`)
Giữ số dương (bỏ 0) **và** cộng thêm 10:
```rust
fn modify_positives(x: &mut i32) -> bool {
    if *x > 0 { *x += 10; true } else { false }
}
numbers.retain_mut(modify_positives);                                  // [11, 12, 13]
numbers.retain_mut(|x| if *x > 0 { *x += 10; true } else { false });   // closure
```

### 3. Bài tập của giảng viên
```rust
// (a) Vec<&str>: giữ phần tử có độ dài < 6
words.retain(|w| w.len() < 6);
// ["cat", "elephant", "dog", "giraffe", "ant", "monkey"] → ["cat", "dog", "ant"]

// (b) Vec<String>: giữ phần tử có độ dài > 6 và thêm ":<len>"
animals.retain_mut(|w| {
    if w.len() > 6 {
        let len = w.len();
        w.push_str(&format!(":{len}"));
        true
    } else {
        false
    }
});
// → ["elephant:8", "giraffe:7", "kangaroo:8"]
```

### 4. Chọn cách lọc nào?
| Cách | Vec gốc | Phần bị loại | Dùng khi |
|---|---|---|---|
| `retain(f)` | Sửa **tại chỗ** | Bị bỏ đi | Chỉ cần giữ lại phần tốt |
| `retain_mut(f)` | Sửa tại chỗ + **sửa phần tử** | Bị bỏ đi | Lọc và cập nhật cùng lúc |
| `extract_if(.., f)` | Sửa tại chỗ | **Trả về** | Cần cả phần bị lấy ra |
| `iter().filter(f).collect()` | **Không đổi** | (Vec mới chỉ chứa phần giữ) | Cần giữ nguyên bản gốc |

> 💡 **Embedded:**
> - **Lọc mẫu ADC hỏng tại chỗ**: `adc.retain(|&s| (100..4000).contains(&s));` bỏ mẫu bão hòa (4095) hoặc mất kết nối (0).
> - **Danh sách thử lại** `(id, số lượt còn lại)`: mỗi tick dùng `retain_mut` để giảm số lượt, hết lượt thì tự bị xóa:
>   ```
>   tick 1: [(1, 1), (3, 0)]   ← (2, 0) hết lượt bị xóa, các mục khác giảm 1
>   tick 2: [(1, 0)]
>   tick 3: []
>   ```

### 5. 💻 Code đầy đủ
📄 [projects/s14_81_vec_retain/src/main.rs](../projects/s14_81_vec_retain/src/main.rs) · chạy: `cargo run -q -p s14_81_vec_retain`
```rust
//! Section 14 - Bài 81: Vector methods: retain(), retain_mut()
//! Chạy: cargo run -q -p s14_81_vec_retain

fn retain_positive(x: &i32) -> bool {
    *x > 0
}

fn modify_positives(x: &mut i32) -> bool {
    if *x > 0 {
        *x += 10;
        true
    } else {
        false
    }
}

fn main() {
    // ── 1. retain với hàm đặt tên ───────────────────────────────────
    let mut numbers = vec![-3, 1, -2, 2, 0, 3];
    let cap = numbers.capacity();
    numbers.retain(retain_positive);
    println!(
        "[1] retain(retain_positive) → {numbers:?} (len {}, cap {cap} → {})",
        numbers.len(),
        numbers.capacity()
    );

    // ── 2. retain với closure: x là &i32 → phải *x ──────────────────
    let mut numbers = vec![-3, 1, -2, 2, 0, 3];
    numbers.retain(|x| *x > 0);
    println!("[2] retain(|x| *x > 0)  → {numbers:?}");
    let mut numbers = vec![-3, 1, -2, 2, 0, 3];
    numbers.retain(|&x| x > 0); // pattern &x bóc tham chiếu (Bài 30, 58)
    println!("[2] retain(|&x| x > 0)  → {numbers:?}");

    // ── 3. retain_mut: vừa lọc vừa SỬA (&mut T) ─────────────────────
    let mut numbers = vec![-3, 1, -2, 2, 0, 3];
    numbers.retain_mut(modify_positives);
    println!("[3] retain_mut(modify_positives) → {numbers:?}");
    let mut numbers = vec![-3, 1, -2, 2, 0, 3];
    numbers.retain_mut(|x| {
        if *x > 0 {
            *x += 10;
            true
        } else {
            false
        }
    });
    println!("[3] retain_mut(closure)          → {numbers:?}");

    // ── 4. Bài tập của giảng viên ───────────────────────────────────
    let mut words: Vec<&str> = vec!["cat", "elephant", "dog", "giraffe", "ant", "monkey"];
    words.retain(|w| w.len() < 6);
    println!("[4a] Vec<&str>, giữ len < 6 → {words:?}");

    let mut animals: Vec<String> = ["cat", "elephant", "dog", "giraffe", "ant", "kangaroo"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    animals.retain_mut(|w| {
        if w.len() > 6 {
            let len = w.len();
            w.push_str(&format!(":{len}"));
            true
        } else {
            false
        }
    });
    println!("[4b] Vec<String>, giữ len > 6 và thêm \":len\" → {animals:?}");

    // ── 5. retain vs filter().collect() ─────────────────────────────
    let original = vec![5, -1, 8, -7];
    let positives: Vec<i32> = original.iter().copied().filter(|x| *x > 0).collect();
    println!("[5] filter().collect() → Vec MỚI {positives:?}, original vẫn còn {original:?}");

    // ── 6. Embedded ─────────────────────────────────────────────────
    let mut adc: Vec<u16> = vec![512, 4095, 498, 0, 530, 4095, 505];
    adc.retain(|&s| (100..4000).contains(&s)); // bỏ mẫu bão hòa / mất kết nối
    println!("[6] ADC hợp lệ: {adc:?}");

    // (id, số lần thử lại còn lại): mỗi tick giảm 1, hết lượt thì bỏ
    let mut retries: Vec<(u8, u8)> = vec![(1, 2), (2, 0), (3, 1)];
    for tick in 1..=3 {
        retries.retain_mut(|(_, left)| {
            if *left == 0 {
                false // hết lượt → xóa khỏi danh sách
            } else {
                *left -= 1;
                true
            }
        });
        println!("[6] tick {tick}: pending = {retries:?}");
    }
}
```
**Output:**
```
[1] retain(retain_positive) → [1, 2, 3] (len 3, cap 6 → 6)
[2] retain(|x| *x > 0)  → [1, 2, 3]
[2] retain(|&x| x > 0)  → [1, 2, 3]
[3] retain_mut(modify_positives) → [11, 12, 13]
[3] retain_mut(closure)          → [11, 12, 13]
[4a] Vec<&str>, giữ len < 6 → ["cat", "dog", "ant"]
[4b] Vec<String>, giữ len > 6 và thêm ":len" → ["elephant:8", "giraffe:7", "kangaroo:8"]
[5] filter().collect() → Vec MỚI [5, 8], original vẫn còn [5, -1, 8, -7]
[6] ADC hợp lệ: [512, 498, 530, 505]
[6] tick 1: pending = [(1, 1), (3, 0)]
[6] tick 2: pending = [(1, 0)]
[6] tick 3: pending = []
```

### 🏋️ Bài tập
**Bài 1:** xóa các chuỗi rỗng và chuỗi chỉ có khoảng trắng khỏi `Vec<String>`.
- **Lời giải:** `lines.retain(|s| !s.trim().is_empty());`.

**Bài 2 (embedded):** `Vec<(u8, u16)>` là `(sensor_id, giá trị)`. Giữ cảm biến có giá trị ≤ 1000, đồng thời **kẹp** giá trị < 10 lên 10.
- **Lời giải:**
  ```rust
  readings.retain_mut(|(_, v)| {
      if *v > 1000 { return false; }
      if *v < 10 { *v = 10; }
      true
  });
  ```

### ❓ Quiz
**Câu 1.** Trong `retain(|x| ...)`, `x` có kiểu?  A. `i32`  B. `&i32`
**Câu 2.** Muốn **sửa** phần tử trong lúc lọc thì dùng?  A. `retain`  B. `retain_mut`
**Câu 3.** `retain` có giữ thứ tự không?  A. Có  B. Không
**Câu 4.** Cần giữ nguyên Vec gốc thì dùng?  A. `retain`  B. `iter().filter().collect()`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Mượn, nên phải `*x` hoặc dùng pattern `\|&x\|` |
| 2 | **B** | Nhận `&mut T` |
| 3 | **A** | Ổn định thứ tự |
| 4 | **B** | Tạo Vec mới |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `retain(f)` | Giữ phần tử thỏa `f` (`&T`), tại chỗ, giữ thứ tự, O(n), giữ capacity |
| `retain_mut(f)` | Như trên nhưng `f` nhận `&mut T`, sửa được phần tử |
| Hàm / closure | `retain(ten_ham)` hoặc `retain(\|x\| *x > 0)` / `\|&x\| x > 0` |

> 🔑 **Ý quan trọng nhất:** `retain` = "lọc tại chỗ, không cấp phát Vec mới", rất hợp với RAM hạn chế.

---

## Bài 82: Vector methods: split() and friends

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Phân biệt `split_at` (mượn, 2 view) và `split_off` (Vec mới, sở hữu)
- Dùng `split` / `splitn` / `rsplit` theo điều kiện, hiểu vì sao có slice rỗng
- Biết vì sao cần `split_at_mut`

### 1. `split_at(i)`: 2 slice **mượn** từ cùng một buffer
```rust
let (left, right) = v.split_at(3);    // [1, 2, 3] | [7, 11, 4, 3, 67, 8, 2]
```
```
buffer của v: [1][2][3][7][11][4][3][67][8][2]
               └left─┘└────────── right ─────────┘   (2 view, không copy)
```
`split_at` là method của **slice**, dùng được cho Vec, array, slice.

### 2. ⭐ `split(điều_kiện)`: cắt tại phần tử thỏa điều kiện (bỏ phần tử đó)
```rust
let v = vec![1, 2, 3, 7, 11, 4, 3, 67, 8, 2];
let vec_of_ss: Vec<&[i32]> = v.split(|e| e % 2 == 0).collect();
// → [[1], [3, 7, 11], [3, 67], [], []]
```
- `e` có kiểu `&i32`, nhưng `e % 2` vẫn chạy được mà không cần `*e`, vì phép `%` có sẵn cho `&i32` (trait `Rem`).

**Giải thích bằng hình "các rổ":** mỗi số chẵn là một **vách ngăn**, phần giữa hai vách là một rổ:
```
 1 │2│ 3 7 11 │4│ 3 67 │8│   │2│
rổ0   rổ1         rổ2     rổ3   rổ4
[1]  [3,7,11]   [3,67]   []    []
                          ▲     ▲
           giữa 8 và 2 không có gì    sau 2 (phần tử cuối là vách) cũng không có gì
```

| Method | Kết quả (code mẫu) |
|---|---|
| `splitn(2, chẵn)` | Tối đa 2 phần: `[[1], [3, 7, 11, 4, 3, 67, 8, 2]]` |
| `rsplit(chẵn)` | Duyệt **từ cuối**: `[[], [], [3, 67], [3, 7, 11], [1]]` |
| `rsplitn(2, chẵn)` | `[[], [1, 2, 3, 7, 11, 4, 3, 67, 8]]` |

### 3. `split_off(i)`: Vec **mới**, sở hữu riêng
```rust
let mut a = vec![10, 20, 30, 40, 50];
let b = a.split_off(2);   // a = [10, 20], b = [30, 40, 50], 2 buffer KHÁC nhau
```
| | `split_at` | `split_off` |
|---|---|---|
| Kết quả | 2 slice `&[T]` (mượn) | Vec gốc bị cắt + **Vec mới** |
| Cấp phát | Không | Có (buffer mới cho phần sau) |
| Có trên slice không? | Có | **Không**: chỉ `Vec`, vì phải đổi `len` và cấp phát |

### 4. ⭐ `split_at_mut`: 2 slice `&mut` không chồng nhau
```rust
let x = &mut buf[..4];
let y = &mut buf[4..];
// ⛔ error[E0499]: cannot borrow `buf` as mutable more than once at a time
//    help: use `.split_at_mut(position)` to obtain two mutable non-overlapping sub-slices
let (front, back) = buf.split_at_mut(4);   // ✅
```
Borrow checker không "nhìn ra" được rằng `[..4]` và `[4..]` không chồng nhau, nên chỉ thấy 2 lần mượn `&mut buf`. `split_at_mut` **đảm bảo** hai nửa không chồng nhau, nên cho phép.

> 💡 **Embedded: double buffering.** DMA ghi nửa đầu (`front`) trong khi CPU xử lý nửa sau (`back`), sau đó đổi vai. `split_at_mut` cho đúng 2 vùng `&mut` an toàn.

### 5. Bổ sung: `split_first` / `split_last`
```rust
v.split_first()     // Some((&1, [2, 3, ...]))
empty.split_first() // None: Vec rỗng không panic
```

> 💡 **Embedded:**
> - Giao thức dòng qua UART: `rx.split(|&b| b == b'\n')` → `"TEMP=25"`, `"HUM=60"`, `"PRES=1013"` (lọc bỏ dòng rỗng cuối).
> - Tách header / payload: `packet.split_at(2)` → `[A5, 03]` | `[10, 20, 30]`.

### 6. 💻 Code đầy đủ
📄 [projects/s14_82_vec_split/src/main.rs](../projects/s14_82_vec_split/src/main.rs) · chạy: `cargo run -q -p s14_82_vec_split`
```rust
//! Section 14 - Bài 82: Vector methods: split() and friends
//! Chạy: cargo run -q -p s14_82_vec_split
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    let v = vec![1, 2, 3, 7, 11, 4, 3, 67, 8, 2];

    // ── 1. split_at: 2 slice MƯỢN từ cùng 1 buffer ───────────────────
    let (left, right) = v.split_at(3);
    println!("[1] split_at(3) → {left:?} | {right:?}");

    // ── 2. split(điều kiện): cắt tại phần tử thỏa (bỏ phần tử đó) ─────
    let vec_of_ss: Vec<&[i32]> = v.split(|e| e % 2 == 0).collect(); // &i32 % 2: Rem tự xử lý
    println!("[2] split(chẵn) → {vec_of_ss:?}");
    for (i, part) in vec_of_ss.iter().enumerate() {
        println!("[2]   rổ #{i}: {part:?}");
    }

    // ── 3. splitn / rsplit / rsplitn ────────────────────────────────
    let n2: Vec<&[i32]> = v.splitn(2, |e| e % 2 == 0).collect();
    println!("[3] splitn(2, chẵn) → {n2:?}");
    let r: Vec<&[i32]> = v.rsplit(|e| e % 2 == 0).collect();
    println!("[3] rsplit(chẵn)    → {r:?}");
    let rn: Vec<&[i32]> = v.rsplitn(2, |e| e % 2 == 0).collect();
    println!("[3] rsplitn(2, chẵn) → {rn:?}");

    // ── 4. split_off: Vec MỚI, sở hữu riêng ─────────────────────────
    let mut a = vec![10, 20, 30, 40, 50];
    let b = a.split_off(2);
    println!(
        "[4] split_off(2): a = {a:?} @ {:p}, b = {b:?} @ {:p} (2 buffer khác nhau)",
        a.as_ptr(),
        b.as_ptr()
    );

    // ── 5. split_at_mut: 2 slice &mut không chồng nhau ───────────────
    let mut buf = vec![0u8; 8];
    // let x = &mut buf[..4];
    // let y = &mut buf[4..];
    //     ⛔ error[E0499]: cannot borrow `buf` as mutable more than once at a time
    //        help: use `.split_at_mut(position)` to obtain two mutable non-overlapping sub-slices
    let (front, back) = buf.split_at_mut(4);
    front.fill(0xAA); // ví dụ: DMA ghi nửa đầu
    back.fill(0x55); // CPU xử lý nửa sau
    println!("[5] double buffer: {buf:02X?}");

    // ── 6. split_first / split_last / chunks ────────────────────────
    if let Some((first, rest)) = v.split_first() {
        println!("[6] split_first → {first} | {rest:?}");
    }
    if let Some((last, rest)) = v.split_last() {
        println!("[6] split_last  → {last} | {rest:?}");
    }
    let empty: Vec<i32> = vec![];
    println!("[6] split_first trên Vec rỗng → {:?}", empty.split_first());

    // ── 7. Embedded: tách dòng UART + header/payload ────────────────
    let rx = b"TEMP=25\nHUM=60\nPRES=1013\n";
    for line in rx.split(|&b| b == b'\n').filter(|l| !l.is_empty()) {
        println!("[7] dòng: {:?}", String::from_utf8_lossy(line));
    }
    let packet = [0xA5u8, 0x03, 0x10, 0x20, 0x30];
    let (header, payload) = packet.split_at(2);
    println!("[7] header = {header:02X?}, payload = {payload:02X?}");
}
```
**Output:**
```
[1] split_at(3) → [1, 2, 3] | [7, 11, 4, 3, 67, 8, 2]
[2] split(chẵn) → [[1], [3, 7, 11], [3, 67], [], []]
[2]   rổ #0: [1]
[2]   rổ #1: [3, 7, 11]
[2]   rổ #2: [3, 67]
[2]   rổ #3: []
[2]   rổ #4: []
[3] splitn(2, chẵn) → [[1], [3, 7, 11, 4, 3, 67, 8, 2]]
[3] rsplit(chẵn)    → [[], [], [3, 67], [3, 7, 11], [1]]
[3] rsplitn(2, chẵn) → [[], [1, 2, 3, 7, 11, 4, 3, 67, 8]]
[4] split_off(2): a = [10, 20] @ 0x250cfd2c630, b = [30, 40, 50] @ 0x250cfd2c7d0 (2 buffer khác nhau)
[5] double buffer: [AA, AA, AA, AA, 55, 55, 55, 55]
[6] split_first → 1 | [2, 3, 7, 11, 4, 3, 67, 8, 2]
[6] split_last  → 2 | [1, 2, 3, 7, 11, 4, 3, 67, 8]
[6] split_first trên Vec rỗng → None
[7] dòng: "TEMP=25"
[7] dòng: "HUM=60"
[7] dòng: "PRES=1013"
[7] header = [A5, 03], payload = [10, 20, 30]
```

### 🏋️ Bài tập
**Bài 1:** tách `b"key=value"` thành key và value bằng split trên `b'='`, chỉ cắt **lần đầu** (value có thể chứa `=`).
- **Lời giải:** `let mut it = data.splitn(2, |&b| b == b'='); let key = it.next(); let value = it.next();`. Với `b"url=a=b"` sẽ ra `key = "url"`, `value = "a=b"`.

**Bài 2:** đổi 2 nửa của một buffer cho nhau (nửa đầu ↔ nửa sau) bằng `split_at_mut`.
- **Lời giải:** `let (a, b) = buf.split_at_mut(buf.len() / 2); a.swap_with_slice(b);`.

### ❓ Quiz
**Câu 1.** `[2, 4].split(chẵn)` cho bao nhiêu slice?  A. 0  B. 3 (`[], [], []`)
**Câu 2.** `split_off` có trên `&[T]` không?  A. Có  B. Không, chỉ `Vec`
**Câu 3.** `let a = &mut v[..2]; let b = &mut v[2..];` dùng cả hai?  A. OK  B. `E0499`, dùng `split_at_mut`
**Câu 4.** `rsplit` khác `split` ở đâu?  A. Duyệt từ cuối  B. Không khác

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Trước 2, giữa 2 và 4, sau 4 |
| 2 | **B** | Phải đổi len + cấp phát |
| 3 | **B** | Đã chạy thử |
| 4 | **A** | |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `split_at(i)` | 2 slice mượn, không copy |
| `split(f)` / `splitn` / `rsplit` | Cắt tại phần tử thỏa `f` (bỏ phần tử đó), có thể ra slice rỗng |
| `split_off(i)` | Vec mới sở hữu `[i..]`, chỉ có trên `Vec` |
| `split_at_mut` | 2 slice `&mut` không chồng nhau (tránh `E0499`) |
| `split_first` / `split_last` | `Option` |

> 🔑 **Ý quan trọng nhất:** `split_*` trả **view mượn** (không copy). Riêng `split_off` tạo **Vec mới**.

---

## Bài 83: Vector methods: splice(), append(), extend()

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Thay một đoạn bằng dữ liệu khác với `splice`
- Phân biệt `append` (rút sạch nguồn) và `extend` (nhận iterator bất kỳ)
- Biết ai bị move, ai còn dùng được sau mỗi thao tác

### 1. `splice(range, replace_with)`: thay một đoạn
Ví dụ bài giảng: các mẫu nhiệt độ lỗi (`-99.0`) ở vị trí `3..6` được thay bằng dữ liệu dự phòng:
```rust
let mut temps = vec![25.1, 25.3, 25.2, -99.0, -99.0, -99.0, 25.4, 25.6];
temps.splice(3..6, backup_readings);   // backup_readings bị MOVE
// → [25.1, 25.3, 25.2, 25.2, 25.3, 25.3, 25.4, 25.6]
```
- `replace_with` là **bất kỳ thứ gì duyệt được** (IntoIterator): Vec, array, range...
- **Không cần cùng độ dài:** `3..=6` (xóa 4) chèn 3 phần tử; `3..6` (xóa 3) chèn `[4, 5]` (2 phần tử).
- Muốn giữ `backup` thì dùng `backup.iter().copied()` hoặc `backup.clone()`.
- `splice` trả về iterator **các phần tử bị xóa**: `let removed: Vec<_> = t.splice(...).collect();` → `[0, 0, 0, 0]`. Việc thay thế được hoàn tất khi iterator này bị **drop** (kể cả khi bạn bỏ qua nó).

### 2. `append(&mut other)`: rút **hết** phần tử của `other`
```rust
vec1.append(&mut vec2);   // vec1 = [1, 2, 3, 4, 5, 6], vec2 = [] (len 0, cap 3 → 3)
```
`vec2` **còn sống** (rỗng nhưng giữ capacity), nên dùng lại được ngay.

### 3. `extend(iter)`: thêm từ **bất kỳ iterator nào**
```rust
v.extend(4..=6);          // range
v.extend([7, 8, 9]);      // array
v.extend(&arr[0..2]);     // slice &i32 → copy (vì i32 là Copy)
v.extend(vec_a.iter());   // mượn → vec_a còn nguyên
v.extend(vec_a);          // MOVE cả Vec
println!("{vec_a:?}");    // ⛔ error[E0382]: borrow of moved value: `vec_a`
```
Với kiểu **không Copy** (`String`): `extend_from_slice(&more)` **clone** từng phần tử, `more` vẫn còn nguyên.

### 4. ⭐ Bảng so sánh: ai bị move?
| Thao tác | Nguồn sau khi gọi | Vị trí | Ghi chú |
|---|---|---|---|
| `v.splice(r, src)` | `src` bị move (nếu là Vec) | **Thay** đoạn `r` | Trả iterator phần bị xóa |
| `v.append(&mut src)` | `src` **rỗng**, vẫn sống | Cuối | Chỉ nhận `Vec` · nhanh (copy một khối) |
| `v.extend(src_vec)` | `src_vec` **bị move** (`E0382`) | Cuối | |
| `v.extend(src.iter())` / `(&src[..])` | Còn nguyên | Cuối | Cần `T: Copy` |
| `v.extend_from_slice(&src)` | Còn nguyên | Cuối | `T: Clone` |
| `v.insert(i, x)` | `x` bị move | Vị trí `i` | O(n) |

> 💡 **Embedded:**
> - **Vá đoạn mẫu hỏng** trong buffer bằng `splice`.
> - **Gom các nửa buffer DMA** vào bộ tích lũy bằng `extend_from_slice`.
> - **Gửi gói theo lô** bằng `append`: `batch` rỗng sau đó nhưng **giữ capacity**, nên lượt sau không cần cấp phát lại.

### 5. 💻 Code đầy đủ
📄 [projects/s14_83_vec_splice_append_extend/src/main.rs](../projects/s14_83_vec_splice_append_extend/src/main.rs) · chạy: `cargo run -q -p s14_83_vec_splice_append_extend`
```rust
//! Section 14 - Bài 83: Vector methods: splice(), append(), extend()
//! Chạy: cargo run -q -p s14_83_vec_splice_append_extend
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. splice: thay một đoạn bằng dữ liệu khác ──────────────────
    let mut temps = vec![25.1, 25.3, 25.2, -99.0, -99.0, -99.0, 25.4, 25.6];
    let backup_readings = vec![25.2, 25.3, 25.3];
    temps.splice(3..6, backup_readings); // backup_readings bị MOVE
    println!("[1] splice(3..6, backup) → {temps:?}");
    // println!("{backup_readings:?}");  ⛔ error[E0382]: borrow of moved value: `backup_readings`

    let mut t2 = vec![1, 2, 3, 0, 0, 0, 0, 8];
    let backup = vec![4, 5, 6];
    let removed: Vec<i32> = t2.splice(3..=6, backup.iter().copied()).collect(); // backup vẫn dùng được
    println!("[1] splice(3..=6, 3 phần tử) → {t2:?}, đã xóa {removed:?}, backup còn {backup:?}");

    let mut t3 = vec![1, 2, 3, 0, 0, 0, 7];
    t3.splice(3..6, [4, 5]); // xóa 3, chèn 2
    println!("[1] splice(3..6, [4, 5]) → {t3:?}");

    // ── 2. append: chuyển HẾT từ vec2 sang vec1, vec2 rỗng nhưng còn sống ─
    let mut vec1 = vec![1, 2, 3];
    let mut vec2 = vec![4, 5, 6];
    let cap2 = vec2.capacity();
    vec1.append(&mut vec2);
    println!(
        "[2] append → vec1 = {vec1:?}, vec2 = {vec2:?} (len {}, cap {cap2} → {})",
        vec2.len(),
        vec2.capacity()
    );

    // ── 3. extend: thêm từ BẤT KỲ iterator nào ──────────────────────
    let mut v = vec![1, 2, 3];
    v.extend(4..=6); // range
    v.extend([7, 8, 9]); // array
    let arr = [10, 11, 12];
    v.extend(&arr[0..2]); // slice &i32 → copy (i32 là Copy)
    println!("[3] extend range/array/slice → {v:?}");

    let vec_a = vec![100, 200];
    v.extend(vec_a.iter()); // mượn → vec_a còn nguyên
    println!("[3] extend(vec_a.iter()) → vec_a vẫn còn: {vec_a:?}");
    v.extend(vec_a); // MOVE cả Vec
    // println!("{vec_a:?}");
    //     ⛔ error[E0382]: borrow of moved value: `vec_a`
    println!("[3] sau extend(vec_a): len = {}", v.len());

    // ── 4. extend_from_slice: cho kiểu Clone (vd String) ─────────────
    let mut names = vec![String::from("UART")];
    let more = [String::from("SPI"), String::from("I2C")];
    names.extend_from_slice(&more); // clone từng phần tử
    println!("[4] extend_from_slice → {names:?}, more vẫn còn: {more:?}");

    // ── 5. Embedded ─────────────────────────────────────────────────
    let mut acc: Vec<u8> = Vec::with_capacity(16);
    for dma_chunk in [[1u8, 2, 3, 4], [5, 6, 7, 8]] {
        acc.extend_from_slice(&dma_chunk); // gom các nửa buffer DMA
    }
    println!("[5] accumulator = {acc:?}");
    let mut outgoing: Vec<&str> = Vec::with_capacity(8);
    let mut batch = vec!["PKT1", "PKT2"];
    outgoing.append(&mut batch); // batch rỗng nhưng giữ capacity → dùng lại cho lượt sau
    batch.push("PKT3");
    println!("[5] outgoing = {outgoing:?}, batch dùng lại = {batch:?}");
}
```
**Output:**
```
[1] splice(3..6, backup) → [25.1, 25.3, 25.2, 25.2, 25.3, 25.3, 25.4, 25.6]
[1] splice(3..=6, 3 phần tử) → [1, 2, 3, 4, 5, 6, 8], đã xóa [0, 0, 0, 0], backup còn [4, 5, 6]
[1] splice(3..6, [4, 5]) → [1, 2, 3, 4, 5, 7]
[2] append → vec1 = [1, 2, 3, 4, 5, 6], vec2 = [] (len 0, cap 3 → 3)
[3] extend range/array/slice → [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]
[3] extend(vec_a.iter()) → vec_a vẫn còn: [100, 200]
[3] sau extend(vec_a): len = 15
[4] extend_from_slice → ["UART", "SPI", "I2C"], more vẫn còn: ["SPI", "I2C"]
[5] accumulator = [1, 2, 3, 4, 5, 6, 7, 8]
[5] outgoing = ["PKT1", "PKT2"], batch dùng lại = ["PKT3"]
```

### 🏋️ Bài tập
**Bài 1:** thay toàn bộ phần tử `0` ở **đầu** Vec `[0, 0, 5, 6]` bằng `[1, 2, 3]`.
- **Lời giải:** `let n = v.iter().take_while(|&&x| x == 0).count(); v.splice(..n, [1, 2, 3]); // [1, 2, 3, 5, 6]`.

**Bài 2:** gộp 3 Vec `a`, `b`, `c` thành `all`, và sau đó `b`, `c` **vẫn dùng được** (rỗng).
- **Lời giải:** `let mut all = a; all.append(&mut b); all.append(&mut c);`. `b`, `c` phải khai báo `mut`.

### ❓ Quiz
**Câu 1.** Sau `v1.append(&mut v2)`, `v2` thế nào?  A. Bị move, không dùng được  B. Rỗng nhưng còn dùng được
**Câu 2.** Sau `v.extend(v2)` (v2 là Vec), dùng `v2`?  A. Được  B. `E0382`
**Câu 3.** `splice(3..6, [9])` thì Vec dài thêm hay ngắn đi?  A. Ngắn đi 2  B. Không đổi
**Câu 4.** Thêm `String` từ slice mà giữ nguyên nguồn thì dùng?  A. `extend_from_slice`  B. `append`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Đã đo: len 0, cap giữ nguyên |
| 2 | **B** | Đã chạy thử |
| 3 | **A** | Xóa 3, chèn 1 |
| 4 | **A** | Clone từng phần tử |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `splice` | Thay đoạn `range` bằng iterator bất kỳ, độ dài không cần bằng nhau |
| `append` | Rút sạch Vec nguồn (nguồn rỗng nhưng còn sống) |
| `extend` | Thêm từ iterator · truyền Vec là move · `.iter()` / slice thì copy |
| `extend_from_slice` | Clone từ slice |

> 🔑 **Ý quan trọng nhất:** muốn **giữ nguồn** thì truyền `.iter()` / `&slice` / `extend_from_slice`. Truyền nguyên Vec là **move**.

---

## Bài 84: So sánh Vector và prepend

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- So sánh Vec theo thứ tự từ điển, và so sánh `Vec<struct>` bằng `derive`
- Biết vì sao `Vec<f64>` không `sort()` được
- Hiểu prepend bằng `insert(0, ..)` là **O(n)**, và cách prepend cả một Vec

### 1. So sánh Vec: thứ tự từ điển
- `Vec<T>` có `==` khi `T: PartialEq`, và có `< > <= >=` khi `T: PartialOrd`.
- So từng phần tử (giống tuple, Bài 56):
  | So sánh | Kết quả | Vì sao |
  |---|---|---|
  | `[1, 2] == [1, 2]` | true | |
  | `[1, 2] < [1, 2, 3]` | true | Là **tiền tố** ngắn hơn, nên nhỏ hơn |
  | `[4, 0] > [1, 9, 9]` | true | Quyết định ngay ở phần tử 0 (4 > 1) |

### 2. `Vec<struct>`: cần `derive`
```rust
struct Person { name: String, age: u32 }
vec1 == vec2
// ⛔ error[E0369]: binary operation `==` cannot be applied to type `Vec<Person>`
//    help: consider annotating `Person` with `#[derive(PartialEq)]`
```
```rust
#[derive(Debug, PartialEq, PartialOrd)]
struct Person { name: String, age: u32 }
// vec![Alice 40] == vec![Bob 20] → false
// vec![Alice 40] <  vec![Bob 20] → true  ("Alice" < "Bob": so field name TRƯỚC)
```
⚠️ **`derive(PartialOrd)` so sánh field theo THỨ TỰ KHAI BÁO:**
```rust
#[derive(PartialEq, PartialOrd)]
struct PersonByAge { age: u32, name: String }   // age khai báo trước
// PersonByAge{40, "Alice"} < PersonByAge{20, "Bob"} → false (40 > 20)
```
Đổi thứ tự field thì đổi luôn cách sắp xếp.

### 3. `Vec<f64>` không `sort()` được (bổ sung)
```rust
f.sort();
// ⛔ error[E0277]: the trait bound `{float}: Ord` is not satisfied
```
Số thực chỉ có `PartialOrd`, vì **NaN** không so sánh được với gì (Bài 36). Cách làm:
- `f.sort_by(|a, b| a.partial_cmp(b).unwrap())`: panic nếu gặp NaN.
- `f.sort_by(|a, b| a.total_cmp(b))`: có thứ tự cho cả NaN, không panic. Code mẫu ra `[-1.0, 2.5, NaN]`.

### 4. ⭐ Prepend: `insert(0, x)` là O(n)
`Vec` chỉ lớn lên **ở cuối**. Chèn vào đầu phải **dịch tất cả** phần tử sang phải:
```
insert(0, 1):   [2][3][4][ ]          bước 1: dịch hết sang phải   [ ][2][3][4]
                                      bước 2: ghi vào vị trí 0     [1][2][3][4]
→ n phần tử thì n lần dịch: O(n)
```
- Chèn ở vị trí `i` thì phải dịch `len - i` phần tử. Chèn ở cuối (`insert(len, x)`) **không dịch gì**, giống `push`.

**Prepend cả một Vec**: `splice` với khoảng **rỗng** ở đầu:
```rust
data.splice(0..0, header);    // [4, 5, 6] → [1, 2, 3, 4, 5, 6]
```

> 💡 Prepend thường xuyên (hàng đợi) thì `Vec` **không phải** công cụ đúng. Dùng **`VecDeque`** ([Bài 85](#bài-85-vecdeque)), có `push_front` O(1).

### 5. 💻 Code đầy đủ
📄 [projects/s14_84_vec_compare_prepend/src/main.rs](../projects/s14_84_vec_compare_prepend/src/main.rs) · chạy: `cargo run -q -p s14_84_vec_compare_prepend`
```rust
//! Section 14 - Bài 84: Vector comparison & prepend (insert / splice)
//! Chạy: cargo run -q -p s14_84_vec_compare_prepend
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug, PartialEq, PartialOrd)]
struct Person {
    name: String,
    age: u32,
}

/// Cùng dữ liệu nhưng ĐỔI THỨ TỰ field → thứ tự so sánh đổi theo
#[derive(Debug, PartialEq, PartialOrd)]
struct PersonByAge {
    age: u32,
    name: String,
}

fn main() {
    // ── 1. So sánh Vec: thứ tự từ điển ──────────────────────────────
    println!("[1] [1, 2] == [1, 2] ? {}", vec![1, 2] == vec![1, 2]);
    println!(
        "[1] [1, 2] <  [1, 2, 3] ? {} (tiền tố ngắn hơn → nhỏ hơn)",
        vec![1, 2] < vec![1, 2, 3]
    );
    println!(
        "[1] [4, 0] >  [1, 9, 9] ? {} (quyết định ở phần tử 0)",
        vec![4, 0] > vec![1, 9, 9]
    );

    // ── 2. Vec<struct>: cần derive PartialEq / PartialOrd ────────────
    // (không derive) vec1 == vec2
    //     ⛔ error[E0369]: binary operation `==` cannot be applied to type `Vec<Person>`
    //        help: consider annotating `Person` with `#[derive(PartialEq)]`
    let vec1 = vec![Person {
        name: "Alice".into(),
        age: 40,
    }];
    let vec2 = vec![Person {
        name: "Bob".into(),
        age: 20,
    }];
    println!("[2] vec1 == vec2 ? {}", vec1 == vec2);
    println!(
        "[2] vec1 <  vec2 ? {} (so name trước: \"Alice\" < \"Bob\")",
        vec1 < vec2
    );

    let p1 = PersonByAge {
        age: 40,
        name: "Alice".into(),
    };
    let p2 = PersonByAge {
        age: 20,
        name: "Bob".into(),
    };
    println!(
        "[2] đổi thứ tự field (age trước): p1 < p2 ? {} (40 > 20)",
        p1 < p2
    );

    // ── 3. f64 chỉ có PartialOrd (NaN) → sort() không dùng được ──────
    let mut f = vec![2.5, -1.0, 9.75, 0.5];
    // f.sort();
    //     ⛔ error[E0277]: the trait bound `{float}: Ord` is not satisfied
    f.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("[3] sort_by(partial_cmp) → {f:?}");
    let mut g = vec![2.5, f64::NAN, -1.0];
    g.sort_by(|a, b| a.total_cmp(b)); // NaN cũng có chỗ, không panic
    println!("[3] sort_by(total_cmp) với NaN → {g:?}");

    // ── 4. Prepend: insert(0, x) dịch TẤT CẢ phần tử → O(n) ─────────
    let mut v = vec![2, 3, 4];
    v.insert(0, 1);
    println!("[4] insert(0, 1) → {v:?}");
    let len = v.len();
    v.insert(len, 5); // chèn cuối → không phải dịch gì (giống push)
    println!("[4] insert(len, 5) → {v:?}");

    // ── 5. Prepend cả một Vec: splice(0..0, ...) ────────────────────
    let mut data = vec![4, 5, 6];
    let header = vec![1, 2, 3];
    data.splice(0..0, header); // khoảng rỗng ở đầu = chèn trước tất cả
    println!("[5] splice(0..0, header) → {data:?}");
}
```
**Output:**
```
[1] [1, 2] == [1, 2] ? true
[1] [1, 2] <  [1, 2, 3] ? true (tiền tố ngắn hơn → nhỏ hơn)
[1] [4, 0] >  [1, 9, 9] ? true (quyết định ở phần tử 0)
[2] vec1 == vec2 ? false
[2] vec1 <  vec2 ? true (so name trước: "Alice" < "Bob")
[2] đổi thứ tự field (age trước): p1 < p2 ? false (40 > 20)
[3] sort_by(partial_cmp) → [-1.0, 0.5, 2.5, 9.75]
[3] sort_by(total_cmp) với NaN → [-1.0, 2.5, NaN]
[4] insert(0, 1) → [1, 2, 3, 4]
[4] insert(len, 5) → [1, 2, 3, 4, 5]
[5] splice(0..0, header) → [1, 2, 3, 4, 5, 6]
```

### 🏋️ Bài tập
**Bài 1:** sắp xếp `Vec<(String, u32)>` (tên, điểm) theo **điểm giảm dần**.
- **Lời giải:** `v.sort_by(|a, b| b.1.cmp(&a.1));`. Đảo `a`/`b` để ra thứ tự giảm dần. Hoặc `v.sort_by_key(|x| std::cmp::Reverse(x.1));`.

**Bài 2:** thêm header `[0xAA, 0x55]` vào **đầu** một gói `Vec<u8>`.
- **Lời giải:** `packet.splice(0..0, [0xAA, 0x55]);`.

### ❓ Quiz
**Câu 1.** `vec![1, 2] < vec![1, 2, 0]`?  A. true  B. false
**Câu 2.** So sánh `Vec<Person>` mà Person không derive gì?  A. OK  B. `E0369`
**Câu 3.** `derive(PartialOrd)` so field theo thứ tự nào?  A. Chữ cái tên field  B. Thứ tự khai báo
**Câu 4.** `vec![1.5, 0.5].sort()`?  A. OK  B. `E0277` (`f64` không có `Ord`)
**Câu 5.** `insert(0, x)` trên Vec 1 triệu phần tử?  A. O(1)  B. O(n): dịch 1 triệu phần tử

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Tiền tố ngắn hơn |
| 2 | **B** | Cần `#[derive(PartialEq)]` |
| 3 | **B** | Đã chạy thử với `PersonByAge` |
| 4 | **B** | Vì NaN |
| 5 | **B** | Dùng `VecDeque` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| So sánh | Thứ tự từ điển · cần `T: PartialEq` / `PartialOrd` |
| Struct | `#[derive(PartialEq, PartialOrd)]` · so field theo **thứ tự khai báo** |
| Float | Không `sort()` được → `sort_by(partial_cmp/total_cmp)` |
| Prepend | `insert(0, x)` O(n) · `splice(0..0, v)` · thường xuyên thì dùng `VecDeque` |

> 🔑 **Ý quan trọng nhất:** `Vec` tối ưu cho thao tác **ở cuối**. Thao tác ở đầu thì dùng `VecDeque`.

---

## Bài 85: VecDeque

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết `VecDeque` là **ring buffer** tự lớn lên, thêm/lấy ở **cả hai đầu** O(1)
- Hiểu `as_slices()` và `make_contiguous()`
- Dùng `VecDeque` cho FIFO, cửa sổ trượt

### 1. VecDeque là gì?
- **Double-ended queue** (hàng đợi hai đầu), cài đặt bằng **ring buffer** (bộ đệm vòng) **tự lớn lên**.
- Không có sẵn trong prelude, phải `use std::collections::VecDeque;`.

### 2. ⭐ push_back / push_front trên vòng
```rust
let mut vd = VecDeque::with_capacity(6);
vd.push_back(1); vd.push_back(2); vd.push_back(3);
vd.push_front(4); vd.push_front(5);
println!("{vd:?}");   // [5, 4, 1, 2, 3]  ← luôn in theo thứ tự LOGIC
```
Bên trong (capacity 6):
```
push_back 1,2,3:         index:  0   1   2   3   4   5
                                [1] [2] [3] [ ] [ ] [ ]
                                 ▲head        ▲tail
                         as_slices = ([1, 2, 3], [])

push_front 4, 5:         head lùi lại và VÒNG về cuối buffer (không dịch phần tử nào!)
                                [1] [2] [3] [ ] [5] [4]
                                             ▲head ─────► vòng tiếp từ index 0
                         as_slices = ([5, 4], [1, 2, 3])   ← dữ liệu nằm thành 2 đoạn
```
- `push_front` chỉ **dời chỉ số head**, nên O(1). So với `Vec::insert(0, x)` là O(n).
- `as_slices()` trả **2 slice** `(đoạn trước, đoạn sau)`. Nếu chỉ dùng `push_back` thì mọi thứ nằm ở đoạn đầu, đoạn sau rỗng.

### 3. Index được, slice theo range thì không
```rust
vd[3]               // 2: index theo thứ tự LOGIC
let s = &vd[0..2];
// ⛔ error[E0308]: mismatched types — expected `usize`, found `Range<{integer}>`
```
Dữ liệu có thể **bị chia làm 2 đoạn** trong bộ nhớ, nên không tạo được một `&[T]` liên tục. Thay vào đó:
- `vd.range(1..3)` → iterator `[4, 1]`
- `vd.get(10)` → `None`. Còn `vd[10]` vượt biên thì **panic** (giảng viên gặp đúng lỗi này khi demo).

> 📝 Lỗi thật là **`E0308`** (index phải là `usize`), không phải `E0277` như ở `Vec`. Vì `VecDeque` chỉ cài đặt `Index<usize>`.

### 4. Lớn lên, pop, make_contiguous
- Vượt capacity thì **tự lớn lên**: push thêm 4 phần tử → len 9, cap 12.
- `pop_front()` / `pop_back()` → `Option`.
- **`make_contiguous()`**: dồn dữ liệu về **một đoạn liên tục**, trả `&mut [T]`:
  ```
  trước: [2, 3, 4, 5] · as_slices = ([2, 3, 4], [5])
  make_contiguous() → [2, 3, 4, 5]
  sau:   as_slices = ([2, 3, 4, 5], [])
  ```
- Bổ sung: `rotate_left(2)` (`ABCDE` → `CDEAB`), `drain(..2)`, `iter()` (theo thứ tự logic).

### 5. ⭐ Vec vs VecDeque
| Thao tác | `Vec` | `VecDeque` |
|---|---|---|
| Thêm / lấy ở **cuối** | O(1) | O(1) |
| Thêm / lấy ở **đầu** | **O(n)** | **O(1)** |
| Index `v[i]` | O(1) | O(1) |
| Chèn / xóa ở giữa | O(n) | O(n) (dịch phía gần hơn) |
| Slice liên tục `&v[a..b]` | ✅ | ❌ (`as_slices` / `make_contiguous`) |

🆚 **So với C:** `VecDeque` chính là ring buffer mà dân embedded tự viết:
```c
uint8_t buf[SIZE]; size_t head, tail;
buf[tail] = x; tail = (tail + 1) % SIZE;     // push_back (Bài 19)
x = buf[head]; head = (head + 1) % SIZE;     // pop_front
```
Khác ở chỗ `VecDeque` **tự lớn lên** khi đầy, không ghi đè dữ liệu cũ, và không thể đọc khi rỗng (trả `None`).

> 💡 **Embedded:**
> - **UART RX FIFO / hàng đợi sự kiện:** "ISR" `push_back`, vòng lặp chính `pop_front` (code mẫu: `AT\r\n` ra đúng thứ tự `0x41 0x54 0x0D 0x0A`).
> - **Cửa sổ trượt N mẫu gần nhất:** `push_back` mẫu mới, nếu `len > N` thì `pop_front` mẫu cũ nhất, rồi tính trung bình.
> - `no_std`: dùng **`heapless::Deque<T, N>`** (capacity cố định), không cần heap.
> - Chia sẻ giữa ISR và main loop thật sự cần đồng bộ (critical section) hoặc `heapless::spsc::Queue`. Sẽ học ở phần concurrency.

### 6. 💻 Code đầy đủ
📄 [projects/s14_85_vecdeque/src/main.rs](../projects/s14_85_vecdeque/src/main.rs) · chạy: `cargo run -q -p s14_85_vecdeque`
```rust
//! Section 14 - Bài 85: VecDeque
//! Chạy: cargo run -q -p s14_85_vecdeque
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::collections::VecDeque; // không có sẵn trong prelude

fn main() {
    // ── 1. push_back / push_front ───────────────────────────────────
    let mut vd: VecDeque<i32> = VecDeque::with_capacity(6);
    vd.push_back(1);
    vd.push_back(2);
    vd.push_back(3);
    println!(
        "[1] push_back 1,2,3 → {vd:?} · as_slices = {:?}",
        vd.as_slices()
    );
    vd.push_front(4);
    vd.push_front(5);
    println!(
        "[1] push_front 4,5   → {vd:?} · as_slices = {:?} · cap = {}",
        vd.as_slices(),
        vd.capacity()
    );

    // ── 2. Index được, slice theo range thì không ───────────────────
    println!("[2] vd[3] = {} (index LOGIC)", vd[3]);
    // let s = &vd[0..2];
    //     ⛔ error[E0308]: mismatched types — expected `usize`, found `Range<{integer}>`
    // vd[10] → panic (index out of bounds)
    println!("[2] vd.get(10) = {:?} (an toàn)", vd.get(10));
    println!("[2] range(1..3) = {:?}", vd.range(1..3).collect::<Vec<_>>());

    // ── 3. Vượt capacity → tự lớn lên ───────────────────────────────
    for x in 6..=9 {
        vd.push_back(x);
    }
    println!(
        "[3] sau 4 push_back nữa: {vd:?} · len {} · cap {}",
        vd.len(),
        vd.capacity()
    );

    // ── 4. pop_front / pop_back → Option ────────────────────────────
    println!(
        "[4] pop_front = {:?}, pop_back = {:?} → {vd:?}",
        vd.pop_front(),
        vd.pop_back()
    );

    // ── 5. make_contiguous: dồn về 1 slice liên tục ─────────────────
    let mut ring: VecDeque<i32> = VecDeque::with_capacity(4);
    ring.extend([1, 2, 3]);
    ring.pop_front();
    ring.push_back(4);
    ring.push_back(5); // vòng qua đầu buffer
    println!("[5] trước: {ring:?} · as_slices = {:?}", ring.as_slices());
    let s = ring.make_contiguous();
    println!("[5] make_contiguous() → {s:?}");
    println!("[5] sau:   as_slices = {:?}", ring.as_slices());

    // ── 6. Bổ sung: rotate, iter, drain ─────────────────────────────
    let mut r: VecDeque<char> = "ABCDE".chars().collect();
    r.rotate_left(2);
    println!("[6] rotate_left(2) → {r:?}");
    let drained: Vec<char> = r.drain(..2).collect();
    println!("[6] drain(..2) = {drained:?}, còn {r:?}");

    // ── 7. Embedded ─────────────────────────────────────────────────
    // UART RX FIFO: ISR push_back, main loop pop_front
    let mut rx_fifo: VecDeque<u8> = VecDeque::with_capacity(16);
    for &b in b"AT\r\n" {
        rx_fifo.push_back(b); // "ISR"
    }
    print!("[7] main loop đọc FIFO:");
    while let Some(b) = rx_fifo.pop_front() {
        print!(" {b:#04X}");
    }
    println!();

    // Cửa sổ trượt N = 3 mẫu gần nhất
    let mut window: VecDeque<u16> = VecDeque::with_capacity(3);
    for sample in [100, 110, 120, 200, 210] {
        window.push_back(sample);
        if window.len() > 3 {
            window.pop_front();
        }
        let avg = window.iter().sum::<u16>() / window.len() as u16;
        println!("[7] mẫu {sample:3} → window {window:?}, trung bình {avg}");
    }
}
```
**Output:**
```
[1] push_back 1,2,3 → [1, 2, 3] · as_slices = ([1, 2, 3], [])
[1] push_front 4,5   → [5, 4, 1, 2, 3] · as_slices = ([5, 4], [1, 2, 3]) · cap = 6
[2] vd[3] = 2 (index LOGIC)
[2] vd.get(10) = None (an toàn)
[2] range(1..3) = [4, 1]
[3] sau 4 push_back nữa: [5, 4, 1, 2, 3, 6, 7, 8, 9] · len 9 · cap 12
[4] pop_front = Some(5), pop_back = Some(9) → [4, 1, 2, 3, 6, 7, 8]
[5] trước: [2, 3, 4, 5] · as_slices = ([2, 3, 4], [5])
[5] make_contiguous() → [2, 3, 4, 5]
[5] sau:   as_slices = ([2, 3, 4, 5], [])
[6] rotate_left(2) → ['C', 'D', 'E', 'A', 'B']
[6] drain(..2) = ['C', 'D'], còn ['E', 'A', 'B']
[7] main loop đọc FIFO: 0x41 0x54 0x0D 0x0A
[7] mẫu 100 → window [100], trung bình 100
[7] mẫu 110 → window [100, 110], trung bình 105
[7] mẫu 120 → window [100, 110, 120], trung bình 110
[7] mẫu 200 → window [110, 120, 200], trung bình 143
[7] mẫu 210 → window [120, 200, 210], trung bình 176
```

### 🏋️ Bài tập
**Bài 1:** lưu **5 lệnh gần nhất** người dùng gõ (lịch sử). Lệnh mới vào cuối, đầy thì bỏ lệnh cũ nhất.
- **Lời giải:**
  ```rust
  fn remember(history: &mut VecDeque<String>, cmd: &str) {
      if history.len() == 5 { history.pop_front(); }
      history.push_back(cmd.to_string());
  }
  ```

**Bài 2:** dùng `VecDeque` mô phỏng hàng đợi round-robin: lấy task ở đầu, "chạy", rồi đưa về cuối, lặp 6 lần với 3 task.
- **Lời giải:** `for _ in 0..6 { let t = q.pop_front().unwrap(); println!("run {t}"); q.push_back(t); }` → `A B C A B C`. Hoặc dùng `q.rotate_left(1)`.

### ❓ Quiz
**Câu 1.** `push_front` của VecDeque có độ phức tạp?  A. O(1)  B. O(n)
**Câu 2.** `&vd[0..2]` được không?  A. Có  B. Không (`E0308`), dùng `range()` / `as_slices()`
**Câu 3.** Sau `push_back(1..=3)` rồi `push_front(4, 5)`, `as_slices()`?  A. `([5, 4, 1, 2, 3], [])`  B. `([5, 4], [1, 2, 3])`
**Câu 4.** `make_contiguous()` làm gì?  A. Dồn về 1 slice liên tục  B. Xóa hết
**Câu 5.** Cần `use` gì?  A. Không cần  B. `use std::collections::VecDeque;`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Chỉ dời head |
| 2 | **B** | Dữ liệu có thể bị chia 2 đoạn |
| 3 | **B** | Đã chạy |
| 4 | **A** | Trả `&mut [T]` |
| 5 | **B** | Không có trong prelude |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| VecDeque | Ring buffer tự lớn lên · `use std::collections::VecDeque` |
| Hai đầu | `push_front/back`, `pop_front/back`: O(1) |
| Index | `vd[i]` theo thứ tự logic · không slice theo range |
| Bộ nhớ | Có thể 2 đoạn: `as_slices()` · `make_contiguous()` dồn lại |
| Dùng khi | FIFO, hàng đợi, cửa sổ trượt, round-robin |

> 🔑 **Ý quan trọng nhất:** `VecDeque` = **ring buffer của dân embedded**, tự lớn lên và an toàn.

---

## 🏁 Tổng kết phần Vectors (Bài 74–85)

| Chủ đề | Nhớ gì |
|---|---|
| `Vec<T>` | Mảng động trên heap · stack chỉ có `{ptr, len, cap}` (24 byte) · phần tử cùng kiểu |
| Tạo | `Vec::new()` (chưa cấp phát) · `vec![..]` · `vec![x; n]` · `Vec::from(arr)` · `to_vec()` · `with_capacity(n)` |
| Tăng trưởng | Đầy thì cấp phát lớn hơn + copy (có thể đổi địa chỉ) · push O(1) khấu hao · `reserve` / `shrink_to_fit` |
| An toàn | Không giữ được `&v[i]` / slice qua `push` (`E0502`) → không có use-after-free như `realloc` trong C |
| Ownership | `Vec` move, không Copy · `clone()` deep copy · `push(x)` move `x` vào · `let s = v[0]` với `String` → `E0507` |
| Truy cập | `v[i]` (panic nếu sai) · `get` / `get_mut` / `first` / `last` → `Option` · `mem::take`/`replace`, `remove`, `swap_remove` |
| Slice | `&v[a..b]` → `&[T]` · hàm nhận `&[T]` (clippy `ptr_arg`) · `split_at`, `split_at_mut`, `chunks`, `windows` |
| Thêm / bớt | `push`/`pop` (cuối) · `insert`/`remove` (O(n)) · `truncate`/`clear` (giữ cap) · `extend`, `append`, `extend_from_slice`, `splice` |
| Lọc | `retain` / `retain_mut` (tại chỗ) · `extract_if(range, f)` (stable 1.87, **2 tham số**) · `drain(range)` · `filter().collect()` (Vec mới) |
| Tách | `split` / `splitn` / `rsplit` (có thể ra slice rỗng) · `split_off` (Vec mới) |
| So sánh | Thứ tự từ điển · struct cần `derive(PartialEq, PartialOrd)` (so field theo thứ tự khai báo) · `f64` dùng `sort_by(total_cmp)` |
| VecDeque | Ring buffer, 2 đầu O(1) · `as_slices` / `make_contiguous` · FIFO, cửa sổ trượt |
| Embedded | Cần allocator → `no_std` dùng array / `heapless::Vec` / `heapless::Deque` · `with_capacity` lúc khởi động, tránh cấp phát lại trong real-time |

> 🔑 **Chốt phần Vectors:** `Vec` = mảng động `{ptr, len, cap}` an toàn. Nó làm đúng những gì dân C tự viết bằng `malloc`/`realloc`, nhưng compiler **cấm** mọi cách dùng sai: con trỏ treo sau realloc, tràn biên, double free, quên free.

---

## Bài 86: HashMap and its methods part-1

> Slide: `rust-part-2-...pdf` trang 66–81.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu `HashMap<K, V>`: tập hợp cặp **key → value**, tra cứu trung bình **O(1)**
- Tạo, thêm (`insert`), đọc (`get`, `[]`), xóa (`remove`), duyệt HashMap
- Biết vì sao **thứ tự duyệt không xác định**, và cách có thứ tự ổn định (sort, `BTreeMap`)
- Dùng **nested HashMap** (map trong map)
- Thành thạo **entry API**: `entry().or_insert()`, `or_insert_with()`, và hiểu khác biệt **eager vs lazy**

### 1. HashMap là gì?
- Lưu **cặp key–value**. Đưa vào một **key** thì lấy được **value** tương ứng trong thời gian **hằng số** (trung bình O(1)), không phải duyệt cả danh sách.
- Mỗi key là **duy nhất**: insert cùng key lần 2 thì **ghi đè** value.

```
            hash("apple") % N → ô 2
                    │
  buckets:  ┌────┬────┬──────────────┬────┬───────────────┐
            │    │    │ "apple" 1.20 │    │ "cherry" 2.50 │ ...
            └────┴────┴──────────────┴────┴───────────────┘
              0    1          2        3          4
```
Bên trong: tính **hash** của key → ra vị trí ô (bucket) → đến thẳng ô đó. Đây là lý do tra cứu nhanh, và cũng là lý do **thứ tự không theo thứ tự insert** (mục 4).

🆚 **So với C:** thư viện chuẩn C **không có hash table**. Muốn dùng phải tự viết (hàm hash, mảng bucket, xử lý va chạm, `malloc`), hoặc dùng thư viện ngoài (uthash, `hsearch` của POSIX). Trong embedded C thường thay bằng **mảng tra cứu** (lookup table) hoặc `switch`.

### 2. Tạo HashMap và insert
```rust
use std::collections::HashMap;        // ① bắt buộc: HashMap KHÔNG có trong prelude

let mut fruit_prices = HashMap::new(); // ② map rỗng, `mut` vì sẽ thêm phần tử
fruit_prices.insert("apple", 1.20);    // ③ key: &str, value: f64
fruit_prices.insert("banana", 0.50);
fruit_prices.insert("cherry", 2.50);
// kiểu suy ra: HashMap<&str, f64>
```
- **Prelude** = những thứ Rust tự `use` sẵn (`Vec`, `String`, `Option`...). `HashMap` thì **không**: quên `use` → ⛔ `error[E0433]: cannot find type 'HashMap' in this scope`.
- Kiểu `K`, `V` được **suy ra từ lần insert đầu tiên**. Các lần sau phải **cùng kiểu**:
  | Code | Lỗi |
  |---|---|
  | `fruit_prices.insert("kiwi", 3);` | ⛔ `E0308: expected floating-point number, found integer` (phải `3.0`) |
  | `fruit_prices.insert(5, 2.0);` | ⛔ `E0308: expected '&str', found integer` |

**`insert` trả về `Option<V>`**: giá trị **cũ** nếu key đã có (bổ sung):
```rust
fruit_prices.insert("apple", 1.30)   // Some(1.2)  ← bị ghi đè, trả lại giá trị cũ
fruit_prices.insert("kiwi", 3.00)    // None       ← key mới
```

### 3. Đọc value: `get()` an toàn vs `[]` có thể panic
```rust
let apple_price = fruit_prices.get("apple").unwrap_or(&0.0);   // slide
let orange = fruit_prices.get("orange").copied().unwrap_or(0.0);
```
| Cách | Trả về | Key không có |
|---|---|---|
| `map.get("apple")` | `Option<&V>` (reference tới value) | `None` |
| `map["apple"]` | `V` | ⛔ **panic**: `no entry found for key` (đã chạy thử) |
| `map.contains_key("apple")` | `bool` | `false` |

- `get` trả **`Option<&f64>`**. Nên `unwrap_or` phải nhận `&0.0` (slide), hoặc dùng `.copied()` để đổi thành `Option<f64>` rồi `unwrap_or(0.0)`.
- Dùng `match` để xử lý rõ ràng 2 trường hợp (slide trang 70):
  ```rust
  match fruit_prices.get("orange") {
      Some(price) => println!("Price of an orange: ${price}"),
      None => println!("Orange price doesnt exist"),
  }
  ```

> 💡 Quy tắc: chỉ dùng `map[key]` khi **chắc chắn** key có (vd vừa insert). Còn lại dùng `get`. Giống `Vec`: `v[i]` có thể panic, `v.get(i)` thì không (Bài 17).

### 4. ⭐ Duyệt HashMap: thứ tự KHÔNG xác định
```rust
for (fruit, price) in &fruit_prices {   // & = MƯỢN, map vẫn dùng được sau vòng lặp
    println!("{fruit}: ${price}");
}
```
- Mỗi vòng lấy ra một **tuple** `(&K, &V)` và **destructure** (tách) thành `(fruit, price)`.
- Duyệt bằng `&fruit_prices` = duyệt **bằng reference**, không chuyển quyền sở hữu.
- `.keys()` / `.values()` duyệt riêng key / value (cũng bằng reference).

**Chạy 2 lần liên tiếp cùng một chương trình** (output thật):
```
Lần 1:                       Lần 2:
[3] apple: $1.3              [3] apple: $1.3
[3] cherry: $2.5             [3] banana: $0.5
[3] banana: $0.5             [3] kiwi: $3
[3] kiwi: $3                 [3] cherry: $2.5
```
**Vì sao khác nhau?** `HashMap` của `std` dùng hàm hash **có khóa ngẫu nhiên** (RandomState, khởi tạo mới mỗi lần chạy) để chống tấn công **HashDoS** (kẻ xấu cố tình gửi nhiều key va chạm làm server chậm lại). Vị trí bucket thay đổi mỗi lần chạy, nên thứ tự duyệt cũng thay đổi.

**Muốn thứ tự ổn định:**
| Cách | Code |
|---|---|
| Sort key trước khi in | `let mut keys: Vec<_> = map.keys().collect(); keys.sort();` |
| Dùng **`BTreeMap`** (xem trước): luôn sắp theo key | `let sorted: BTreeMap<_, _> = map.iter().collect();` |

### 5. `remove`, `len`, `is_empty`
```rust
fruit_prices.remove("kiwi")   // Some(3.0): trả giá trị vừa xóa
fruit_prices.remove("kiwi")   // None: không còn
fruit_prices.len()            // số cặp key-value
```
Bảng method (slide trang 74):
| Method | Tác dụng |
|---|---|
| `new()` | Tạo map rỗng |
| `insert(k, v)` | Thêm/ghi đè → `Option<V>` cũ |
| `get(&k)` | `Option<&V>` |
| `get_mut(&k)` | `Option<&mut V>` (để sửa) |
| `contains_key(&k)` | `bool` |
| `remove(&k)` | `Option<V>` |
| `len()` / `is_empty()` / `clear()` | Số phần tử / rỗng? / xóa hết |
| `entry(k)` | Lấy "ô" của key để sửa hoặc chèn (mục 7) |

### 6. Nested HashMap: value là một HashMap khác
Đề bài (slide trang 73): lưu và in **bảng điểm** học sinh theo từng môn.
```
students_scores
 ├──► "Alice" ──┬──► "Math"    ──► 90
 │              └──► "English" ──► 85
 └──► "Bob"   ──┬──► "Math"    ──► 78
                └──► "English" ──► 93
```
Kiểu: `HashMap<&str, HashMap<&str, u32>>` (slide dùng `HashMap<String, HashMap<String, i32>>`).

**Lời giải** (đầy đủ trong code mẫu, hàm `print_score_table`):
```rust
let mut students_scores: HashMap<&str, HashMap<&str, u32>> = HashMap::new();
let mut alice = HashMap::new();
alice.insert("Math", 90);
alice.insert("English", 85);
students_scores.insert("Alice", alice);   // `alice` bị MOVE vào map ngoài
// ... tương tự cho Bob

// In: sort key ở cả 2 tầng để bảng luôn cùng thứ tự
let mut students: Vec<_> = scores.keys().collect();
students.sort();
for student in students {
    let subjects = &scores[student];          // chắc chắn có key → dùng [] được
    let mut names: Vec<_> = subjects.keys().collect();
    names.sort();
    for subject in names {
        println!("{:<10}{:<10}{}", student, subject, subjects[subject]);
    }
}
```
`{:<10}` = căn trái, rộng 10 ký tự (Bài 9), tạo thành cột.

### 7. ⭐ Entry API: "có rồi thì sửa, chưa có thì thêm"
**Bài toán:** đếm số lần xuất hiện: nếu `"apple"` chưa có thì thêm với giá trị 1, có rồi thì +1.

**Cách dài** (slide trang 76): **tra cứu 2 lần** (`contains_key` rồi `get_mut` hoặc `insert`):
```rust
if fruits.contains_key("apple") {
    let count = fruits.get_mut("apple").unwrap();   // &mut u32
    *count += 1;
} else {
    fruits.insert("apple", 1);
}
```

**Cách ngắn** (slide trang 77): **tra cứu 1 lần**:
```rust
*counts.entry("apple").or_insert(0) += 1;
```
Đọc từng bước:
```
counts.entry("apple")   → Entry (ô của key "apple"): Occupied(có) hoặc Vacant(trống)
      .or_insert(0)     → Vacant: chèn 0. Occupied: giữ nguyên. Cả 2 đều trả &mut u32
*  ...  += 1            → deref &mut rồi cộng 1 TẠI CHỖ
```
| Lần chạy | Trước | Sau |
|---|---|---|
| 1 | `{}` (Vacant) | `{"apple": 1}` |
| 2 | `{"apple": 1}` (Occupied) | `{"apple": 2}` |

**`Entry` là một enum** gồm 2 biến thể (match được trực tiếp):
```rust
use std::collections::hash_map::Entry;
match counts.entry(key) {
    Entry::Occupied(e) => println!("Occupied, giá trị = {}", e.get()),
    Entry::Vacant(_)   => println!("Vacant"),
}
```
Method của `Entry` (slide trang 78): `or_insert()`, `or_insert_with()`, `and_modify()` (Bài 87).

### 8. ⭐ `or_insert` (eager) vs `or_insert_with` (lazy)
```rust
fn expensive_computation() -> i32 {
    println!("expensive_computation called!");
    42
}
data.insert("key", 10);
data.entry("key").or_insert(expensive_computation());          // ① key ĐÃ CÓ
data.entry("key").or_insert_with(|| expensive_computation());  // ② key ĐÃ CÓ
data.entry("new_key").or_insert_with(expensive_computation);   // ③ key MỚI
```
Output thật:
```
[7] or_insert(expensive_computation()) với key ĐÃ CÓ:
      → expensive_computation called!
[7] or_insert_with(|| ...) với key ĐÃ CÓ:
[7] or_insert_with(|| ...) với key MỚI:
      → expensive_computation called!
[7] HashMap contents: [("key", 10), ("new_key", 42)]
```
| | `or_insert(f())` | `or_insert_with(\|\| f())` |
|---|---|---|
| Đối số | **Giá trị**: `f()` được tính **TRƯỚC** khi gọi `or_insert` | **Closure**: chỉ là "công thức", chưa chạy |
| Key đã có | `f()` **vẫn chạy** (phí công), kết quả bị bỏ | **Không chạy** |
| Key chưa có | Chèn kết quả | Gọi closure, chèn kết quả |
| Dùng khi | Giá trị rẻ (`0`, `1`) | Giá trị **đắt**: cấp phát `Vec::new()`, đọc cảm biến, tính toán nặng |

- `|| expensive_computation()` là **closure** (hàm ẩn danh, học sau).
- Clippy khuyên viết gọn `or_insert_with(expensive_computation)` (truyền thẳng tên hàm), lint `redundant_closure`. Code mẫu giữ cả hai kiểu.

🆚 **So với C:** C đánh giá đối số **trước** khi gọi hàm, giống `or_insert`. Muốn "chỉ tính khi cần" thì phải truyền **con trỏ hàm**: `get_or_insert(map, key, compute_fn)`. `or_insert_with` chính là ý tưởng đó, nhưng an toàn kiểu.

### 9. Ownership và key là struct (bổ sung)
**Insert `String` thì quyền sở hữu MOVE vào map:**
```rust
let name = String::from("ESP32");
boards.insert(name, 240);
println!("{name}");
// ⛔ error[E0382]: borrow of moved value: `name`
```
Map **sở hữu** key và value của nó. Với kiểu `Copy` (`i32`, `&str`...) thì chỉ là copy.

**Key phải có `Eq + Hash`** (so sánh bằng được và tính hash được). Struct tự viết thì phải `derive`:
```rust
#[derive(PartialEq, Eq, Hash)]      // bỏ dòng này:
struct I2cAddr { bus: u8, addr: u8 }
//   ⛔ error[E0277]: the trait bound `I2cAddr: Eq` is not satisfied
//   ⛔ error[E0277]: the trait bound `I2cAddr: Hash` is not satisfied

devices.insert(I2cAddr { bus: 0, addr: 0x76 }, "BME280");
devices.get(&I2cAddr { bus: 0, addr: 0x76 })   // Some("BME280")
```
> `f64` **không** làm key được, vì không có `Eq`: `NaN != NaN`.

### 10. ⚠️ Nâng cao: HashMap trong embedded
| Môi trường | Dùng gì | Lý do |
|---|---|---|
| **ESP32 + `std`** (esp-idf, có heap, có RTOS) | `std::collections::HashMap` dùng được | Vd: registry thiết bị theo địa chỉ, cache cấu hình |
| **MCU `no_std`** (Cortex-M, bare-metal) | ❌ **Không có** `std::HashMap` | Cần **heap** (cấp phát động) và **nguồn ngẫu nhiên** cho hasher |
| → thay bằng | Mảng tra cứu `[T; N]` theo index · `match` · `heapless::FnvIndexMap<K, V, N>` (dung lượng cố định, không heap) | Bộ nhớ biết trước lúc compile |

```rust
// no_std: mã lỗi 0..=3 → đếm bằng mảng, không cần HashMap (xem Bài tập 3)
let mut counts = [0u32; 4];
counts[code as usize] += 1;
```

### 11. 💻 Code đầy đủ
📄 [projects/s14_86_hashmap/src/main.rs](../projects/s14_86_hashmap/src/main.rs) · chạy: `cargo run -q -p s14_86_hashmap`

```rust
//! Section 14 - Bài 86: HashMap and its methods part-1
//! Chạy: cargo run -q -p s14_86_hashmap
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::collections::{BTreeMap, HashMap}; // HashMap KHÔNG có sẵn trong prelude → phải `use`

fn main() {
    // ── 1. Tạo HashMap và insert ────────────────────────────────────
    let mut fruit_prices = HashMap::new(); // kiểu chưa biết...
    fruit_prices.insert("apple", 1.20); // ...tới đây: HashMap<&str, f64>
    fruit_prices.insert("banana", 0.50);
    fruit_prices.insert("cherry", 2.50);
    println!(
        "[1] {} phần tử, kiểu: {}",
        fruit_prices.len(),
        type_of(&fruit_prices)
    );
    // fruit_prices.insert("kiwi", 3);
    //     ⛔ error[E0308]: mismatched types — expected floating-point number, found integer
    // fruit_prices.insert(5, 2.0);
    //     ⛔ error[E0308]: mismatched types — expected `&str`, found integer

    // insert trả về Option<giá trị CŨ>
    let old = fruit_prices.insert("apple", 1.30); // ghi đè
    let none = fruit_prices.insert("kiwi", 3.00); // key mới
    println!("[1] insert(apple, 1.30) → {old:?}, insert(kiwi, 3.00) → {none:?}");

    // ── 2. Truy cập: get() an toàn vs [] có thể panic ───────────────
    let apple_price = fruit_prices.get("apple").unwrap_or(&0.0); // get → Option<&f64>
    println!("[2] get(\"apple\")  = {apple_price}");
    let orange = fruit_prices.get("orange").copied().unwrap_or(0.0); // copied(): Option<&f64> → Option<f64>
    println!("[2] get(\"orange\") → None → unwrap_or(0.0) = {orange}");
    match fruit_prices.get("orange") {
        Some(price) => println!("[2] Price of an orange: ${price}"),
        None => println!("[2] Orange price doesnt exist"),
    }
    println!("[2] fruit_prices[\"banana\"] = {}", fruit_prices["banana"]);
    // fruit_prices["orange"] → panic: "no entry found for key"
    println!(
        "[2] contains_key(\"cherry\") = {}",
        fruit_prices.contains_key("cherry")
    );

    // ── 3. Duyệt: thứ tự KHÔNG xác định ─────────────────────────────
    for (fruit, price) in &fruit_prices {
        // mượn (&) → map vẫn dùng được sau vòng lặp
        println!("[3] {fruit}: ${price}");
    }
    print!("[3] keys():");
    for k in fruit_prices.keys() {
        print!(" {k}");
    }
    print!(" | values():");
    for v in fruit_prices.values() {
        print!(" {v}");
    }
    println!();

    // Muốn thứ tự ổn định → sort keys, hoặc dùng BTreeMap (luôn sắp xếp theo key)
    let mut keys: Vec<_> = fruit_prices.keys().collect();
    keys.sort();
    println!("[3] keys đã sort: {keys:?}");
    let sorted: BTreeMap<_, _> = fruit_prices.iter().collect();
    println!("[3] BTreeMap: {sorted:?}");

    // ── 4. remove / len / is_empty ──────────────────────────────────
    let removed = fruit_prices.remove("kiwi"); // Option<giá trị bị xóa>
    println!(
        "[4] remove(\"kiwi\") → {removed:?}, len = {}, remove lần 2 → {:?}",
        fruit_prices.len(),
        fruit_prices.remove("kiwi")
    );

    // ── 5. Nested HashMap: học sinh → (môn → điểm) ──────────────────
    let mut students_scores: HashMap<&str, HashMap<&str, u32>> = HashMap::new();
    let mut alice = HashMap::new();
    alice.insert("Math", 90);
    alice.insert("English", 85);
    students_scores.insert("Alice", alice);
    let mut bob = HashMap::new();
    bob.insert("Math", 78);
    bob.insert("English", 93);
    students_scores.insert("Bob", bob);
    print_score_table(&students_scores);

    // ── 6. entry API: đếm số lần ────────────────────────────────────
    // Cách dài: contains_key + get_mut / insert (tra cứu 2 lần)
    let mut fruits: HashMap<&str, u32> = HashMap::new();
    for _ in 0..2 {
        if fruits.contains_key("apple") {
            let count = fruits.get_mut("apple").unwrap();
            *count += 1;
        } else {
            fruits.insert("apple", 1);
        }
    }
    println!("[6] cách dài, 2 lần: {fruits:?}");

    // Cách ngắn: entry().or_insert() (tra cứu 1 lần)
    let mut counts: HashMap<&str, u32> = HashMap::new();
    *counts.entry("apple").or_insert(0) += 1; // Vacant → chèn 0, rồi +1 → 1
    println!("[6] entry lần 1: {counts:?}");
    *counts.entry("apple").or_insert(0) += 1; // Occupied → giữ 1, rồi +1 → 2
    println!("[6] entry lần 2: {counts:?}");

    // Entry là enum: Occupied hoặc Vacant
    use std::collections::hash_map::Entry;
    for key in ["apple", "mango"] {
        match counts.entry(key) {
            Entry::Occupied(e) => println!("[6] {key}: Occupied, giá trị = {}", e.get()),
            Entry::Vacant(_) => println!("[6] {key}: Vacant"),
        }
    }

    // ── 7. or_insert (eager) vs or_insert_with (lazy) ───────────────
    let mut data = HashMap::new();
    data.insert("key", 10);
    println!("[7] or_insert(expensive_computation()) với key ĐÃ CÓ:");
    data.entry("key").or_insert(expensive_computation()); // hàm VẪN bị gọi
    println!("[7] or_insert_with(|| ...) với key ĐÃ CÓ:");
    #[allow(clippy::redundant_closure)]
    // giữ `|| f()` như slide; clippy khuyên viết gọn: or_insert_with(expensive_computation)
    data.entry("key").or_insert_with(|| expensive_computation()); // KHÔNG gọi
    println!("[7] or_insert_with(|| ...) với key MỚI:");
    data.entry("new_key").or_insert_with(expensive_computation); // gọi (truyền tên hàm = closure)
    let mut sorted: Vec<_> = data.iter().collect();
    sorted.sort();
    println!("[7] HashMap contents: {sorted:?}");

    // ── 8. Ownership: key/value kiểu String bị MOVE vào map ──────────
    let name = String::from("ESP32");
    let mut boards: HashMap<String, u32> = HashMap::new();
    boards.insert(name, 240); // `name` đã bị move
    // println!("{name}");
    //     ⛔ error[E0382]: borrow of moved value: `name`
    println!("[8] boards = {boards:?}");

    // ── 9. Key là struct: cần Eq + Hash ─────────────────────────────
    let mut devices: HashMap<I2cAddr, &str> = HashMap::new();
    devices.insert(I2cAddr { bus: 0, addr: 0x68 }, "MPU6050");
    devices.insert(I2cAddr { bus: 0, addr: 0x76 }, "BME280");
    devices.insert(I2cAddr { bus: 1, addr: 0x3C }, "SSD1306");
    let query = I2cAddr { bus: 0, addr: 0x76 };
    println!(
        "[9] thiết bị tại bus {} addr {:#04X}: {:?}",
        query.bus,
        query.addr,
        devices.get(&query)
    );
}

/// Bỏ #[derive(PartialEq, Eq, Hash)]:
///   ⛔ error[E0277]: the trait bound `I2cAddr: Eq` is not satisfied
///   ⛔ error[E0277]: the trait bound `I2cAddr: Hash` is not satisfied
#[derive(PartialEq, Eq, Hash)]
struct I2cAddr {
    bus: u8,
    addr: u8,
}

fn expensive_computation() -> i32 {
    println!("      → expensive_computation called!");
    42
}

/// In bảng điểm. Sort key để thứ tự in ra luôn giống nhau.
fn print_score_table(scores: &HashMap<&str, HashMap<&str, u32>>) {
    println!("[5] Student   Subject   Score");
    println!("[5] {}", "-".repeat(25));
    let mut students: Vec<_> = scores.keys().collect();
    students.sort();
    for student in students {
        let subjects = &scores[student];
        let mut names: Vec<_> = subjects.keys().collect();
        names.sort();
        for subject in names {
            println!("[5] {:<10}{:<10}{}", student, subject, subjects[subject]);
        }
    }
}

fn type_of<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}
```

**Output** (thứ tự các dòng `[3]` có thể khác trên máy bạn):
```
[1] 3 phần tử, kiểu: std::collections::hash::map::HashMap<&str, f64>
[1] insert(apple, 1.30) → Some(1.2), insert(kiwi, 3.00) → None
[2] get("apple")  = 1.3
[2] get("orange") → None → unwrap_or(0.0) = 0
[2] Orange price doesnt exist
[2] fruit_prices["banana"] = 0.5
[2] contains_key("cherry") = true
[3] apple: $1.3
[3] cherry: $2.5
[3] banana: $0.5
[3] kiwi: $3
[3] keys(): apple cherry banana kiwi | values(): 1.3 2.5 0.5 3
[3] keys đã sort: ["apple", "banana", "cherry", "kiwi"]
[3] BTreeMap: {"apple": 1.3, "banana": 0.5, "cherry": 2.5, "kiwi": 3.0}
[4] remove("kiwi") → Some(3.0), len = 3, remove lần 2 → None
[5] Student   Subject   Score
[5] -------------------------
[5] Alice     English   85
[5] Alice     Math      90
[5] Bob       English   93
[5] Bob       Math      78
[6] cách dài, 2 lần: {"apple": 2}
[6] entry lần 1: {"apple": 1}
[6] entry lần 2: {"apple": 2}
[6] apple: Occupied, giá trị = 2
[6] mango: Vacant
[7] or_insert(expensive_computation()) với key ĐÃ CÓ:
      → expensive_computation called!
[7] or_insert_with(|| ...) với key ĐÃ CÓ:
[7] or_insert_with(|| ...) với key MỚI:
      → expensive_computation called!
[7] HashMap contents: [("key", 10), ("new_key", 42)]
[8] boards = {"ESP32": 240}
[9] thiết bị tại bus 0 addr 0x76: Some("BME280")
```

### 🏋️ Bài tập
**Bài 1 (embedded):** tạo **register map** của cảm biến MPU6050: `"PWR_MGMT_1" → 0x6B`, `"WHO_AM_I" → 0x75`, `"ACCEL_XOUT_H" → 0x3B`. Viết `fn reg_addr(map: &HashMap<&str, u8>, name: &str) -> Option<u8>`, tra `"WHO_AM_I"` và `"GYRO_CONFIG"` (không có).

**Bài 2:** đếm số lần mỗi sự kiện trong log `["TIMEOUT", "CRC_ERR", "OK", "TIMEOUT", "OK", "OK"]` bằng `entry`. In ra theo **thứ tự tên**.

**Bài 3 (`no_std`):** làm lại Bài 2 **không dùng HashMap**: mã lỗi là số `0..=3` (OK, TIMEOUT, CRC_ERR, NACK), đếm bằng mảng `[u32; 4]`. Mã lạ (vd `9`) thì bỏ qua.

**Lời giải** (đã chạy):
```rust
use std::collections::HashMap;

/// Bài 1: bảng thanh ghi tên → địa chỉ (giống register map trong datasheet)
fn reg_addr(map: &HashMap<&str, u8>, name: &str) -> Option<u8> {
    map.get(name).copied()
}

/// Bài 3: phiên bản KHÔNG heap cho MCU: mã lỗi 0..=3 → đếm bằng mảng cố định
fn histogram_no_heap(codes: &[u8]) -> [u32; 4] {
    let mut counts = [0u32; 4];
    for &c in codes {
        if let Some(slot) = counts.get_mut(c as usize) {
            *slot += 1;
        }
    }
    counts
}

fn main() {
    // Bài 1
    let mut mpu6050 = HashMap::new();
    mpu6050.insert("PWR_MGMT_1", 0x6B);
    mpu6050.insert("WHO_AM_I", 0x75);
    mpu6050.insert("ACCEL_XOUT_H", 0x3B);
    for name in ["WHO_AM_I", "GYRO_CONFIG"] {
        match reg_addr(&mpu6050, name) {
            Some(a) => println!("[B1] {name} = {a:#04X}"),
            None => println!("[B1] {name}: không có trong bảng"),
        }
    }

    // Bài 2: đếm sự kiện bằng entry, in theo thứ tự tên
    let events = ["TIMEOUT", "CRC_ERR", "OK", "TIMEOUT", "OK", "OK"];
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for e in events {
        *counts.entry(e).or_insert(0) += 1;
    }
    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort();
    for (event, n) in sorted {
        println!("[B2] {event:<8} {n}");
    }

    // Bài 3
    let codes = [0, 2, 2, 1, 3, 2, 9];
    let names = ["OK", "TIMEOUT", "CRC_ERR", "NACK"];
    let h = histogram_no_heap(&codes);
    for (i, n) in h.iter().enumerate() {
        println!("[B3] {:<8} {n}", names[i]);
    }
}
```
Output:
```
[B1] WHO_AM_I = 0x75
[B1] GYRO_CONFIG: không có trong bảng
[B2] CRC_ERR  1
[B2] OK       3
[B2] TIMEOUT  2
[B3] OK       1
[B3] TIMEOUT  1
[B3] CRC_ERR  3
[B3] NACK     1
```
- Bài 1: `.copied()` đổi `Option<&u8>` thành `Option<u8>`, vì `u8` là `Copy` nên trả về giá trị cho gọn.
- Bài 2: `counts.into_iter().collect()` chuyển map thành `Vec<(&str, u32)>` để sort. `into_iter` **tiêu thụ** map (không dùng lại được nữa).
- Bài 3: `counts.get_mut(c as usize)` trả `None` với mã `9`, nên **không panic** vì tràn mảng. Không heap, không hash, chạy được trên mọi MCU.

### ❓ Quiz
**Câu 1.** Thiếu `use std::collections::HashMap;` thì sao?
A. Vẫn chạy vì có trong prelude  B. ⛔ `E0433: cannot find type 'HashMap'`

**Câu 2.** `map.get("x")` trả về kiểu gì (map là `HashMap<&str, f64>`)?
A. `f64`  B. `&f64`  C. `Option<&f64>`

**Câu 3.** `map["orange"]` khi không có key `"orange"`?
A. Trả `0.0`  B. Trả `None`  C. Panic: `no entry found for key`

**Câu 4.** Duyệt `for (k, v) in &map` hai lần chạy chương trình có cùng thứ tự không?
A. Luôn giống  B. Không đảm bảo (hasher ngẫu nhiên), muốn ổn định thì sort hoặc dùng `BTreeMap`

**Câu 5.** Sau `*m.entry("a").or_insert(0) += 1;` hai lần, `m["a"]` = ?
A. 0  B. 1  C. 2

**Câu 6.** Với key **đã có**, `or_insert(f())` có gọi `f()` không?
A. Có (đối số được tính trước)  B. Không

**Câu 7.** `m.insert("apple", 1.3)` khi `"apple"` đang là `1.2` trả về gì?
A. `None`  B. `Some(1.2)`  C. `Some(1.3)`

**Câu 8.** Struct làm key cần derive gì?
A. `Debug`  B. `Clone`  C. `PartialEq, Eq, Hash`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | HashMap không có trong prelude |
| 2 | **C** | Có thể không có key, nên là `Option`, và là reference vào trong map |
| 3 | **C** | Đã chạy thử |
| 4 | **B** | Output 2 lần chạy ở mục 4 khác nhau |
| 5 | **C** | Lần 1: chèn 0 rồi +1. Lần 2: +1 |
| 6 | **A** | Eager. Dùng `or_insert_with` để lazy |
| 7 | **B** | `insert` trả về giá trị cũ |
| 8 | **C** | Thiếu sẽ báo `E0277` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| HashMap | `HashMap<K, V>`, key duy nhất, tra cứu O(1) trung bình · `use std::collections::HashMap;` |
| Thêm/sửa | `insert(k, v)` → `Option<V>` cũ · kiểu K, V suy ra từ lần insert đầu |
| Đọc | `get(&k)` → `Option<&V>` (an toàn) · `map[&k]` (panic nếu thiếu) · `contains_key` |
| Xóa | `remove(&k)` → `Option<V>` · `len()`, `is_empty()`, `clear()` |
| Duyệt | `for (k, v) in &map` · `keys()`, `values()` · **thứ tự không xác định** → sort / `BTreeMap` |
| Nested | `HashMap<K1, HashMap<K2, V>>` |
| Entry | `*map.entry(k).or_insert(0) += 1` · `Entry` = `Occupied` / `Vacant` |
| Eager vs lazy | `or_insert(f())` luôn gọi `f` · `or_insert_with(f)` chỉ gọi khi Vacant |
| Key | Cần `Eq + Hash` (`#[derive(PartialEq, Eq, Hash)]`) · insert `String` sẽ move |
| Embedded | Cần heap + std. `no_std`: mảng tra cứu, `match`, `heapless::FnvIndexMap` |

> 🔑 **Ý quan trọng nhất:** `HashMap` = tra cứu theo key **nhanh**, nhưng **không có thứ tự**. Còn `entry()` là cách chuẩn để "có thì sửa, chưa có thì thêm" chỉ với **một lần tra cứu**.

---

## Bài 87: HashMap and its methods part-2

> Slide: `rust-part-2-...pdf` trang 83–85.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng `Entry::and_modify()` kết hợp `or_insert()` để "có thì sửa, chưa có thì thêm"
- Viết chương trình **đếm từ** (word count) kinh điển với `HashMap<String, u32>`
- Hiểu vì sao phải `word.to_string()` (lỗi `E0308` giảng viên gặp)
- Lọc dấu câu bằng `chars().filter(...).collect()`, và tránh bug **mất khoảng trắng**
- Biết các cách viết tương đương: `or_insert(0) += 1`, `or_default()`, và sắp xếp kết quả

### 1. `and_modify()`: sửa tại chỗ khi key ĐÃ CÓ
- `and_modify(closure)`: nếu entry **Occupied** thì gọi closure với **`&mut V`** để sửa **tại chỗ** (không cần xóa rồi insert lại). Nếu **Vacant** thì không làm gì.
- Thường **nối tiếp** với `or_insert()` để xử lý trường hợp key chưa có.

```rust
fruits.insert("apple", 1);
fruits.entry("apple")
      .and_modify(|value| *value += 1)   // Occupied → value: &mut i32 → +1
      .or_insert(1);                     // Vacant → chèn 1
```
```
entry("apple") ──► Occupied? ──có──► and_modify: *value += 1 ──► or_insert: bỏ qua
                       │
                       └──không──► and_modify: bỏ qua ──────────► or_insert: chèn 1
```
Chạy thật: `apple` 1 → 2 → 3 (sau 2 lần), `banana` chưa có nên được chèn 1:
```
[1] [("apple", 3), ("banana", 1)]
```

**`|value| *value += 1` là closure** (hàm ẩn danh, học sau): `value` là tham số, kiểu `&mut i32`, nên phải `*value` để sửa giá trị.

⚠️ **Lỗi trong bài giảng:** lỡ đặt `;` **trước** `.or_insert`:
```rust
fruits.entry("apple").and_modify(|value| *value += 1);
    .or_insert(1);
// ⛔ error: expected expression, found `.`
```
`;` kết thúc câu lệnh, nên dòng sau bắt đầu bằng `.` là cú pháp sai. Còn nếu **xóa hẳn** dòng `.or_insert(1);` thì code **compile được, không cảnh báo**, nhưng key chưa có sẽ **không bao giờ được thêm** (đã chạy thử). Đây là bug logic âm thầm.

### 2. Bài toán đếm từ (word count)
```rust
fn count_word(text: &str) -> HashMap<String, u32> {
    let mut word_count = HashMap::new();
    for word in text.split_whitespace() {
        word_count
            .entry(word.to_string())
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }
    word_count
}
```
- **`split_whitespace()`** trả về **iterator** qua các **`&str`**, mỗi cái là một **đoạn con** (subslice) của `text`, tách theo khoảng trắng, tab, xuống dòng. Không copy chuỗi (Bài 30: slice).
- In kết quả: `for (word, count) in &word_count { println!("{word}: {count}"); }` (thứ tự không xác định, Bài 86).

**Lỗi giảng viên gặp: quên `to_string()`**
```rust
word_count.entry(word).and_modify(|count| *count += 1).or_insert(1);
// ⛔ error[E0308]: mismatched types
//    expected `HashMap<String, u32>`, found `HashMap<&str, {integer}>`
```
Kiểu trả về đã ghi `HashMap<String, u32>`, nhưng `word` là `&str`, nên compiler suy ra map là `HashMap<&str, ...>`, không khớp. Sửa: `word.to_string()` tạo `String` **sở hữu riêng**.

| | `HashMap<String, u32>` (bài giảng) | `HashMap<&str, u32>` (slide trang 85) |
|---|---|---|
| Key | Bản copy, map **sở hữu** | Mượn từ `text` |
| Cấp phát | Mỗi từ mới: 1 lần cấp phát | Không |
| Ràng buộc | Map sống độc lập với `text` | Map **không được sống lâu hơn `text`** (lifetime, học sau) |

Cả hai đều compile (bản slide đã chạy thử được nhờ **lifetime elision**: `&str` trả về được hiểu là mượn từ `text`).

### 3. Vấn đề dấu câu → lọc bằng `filter` + `collect`
```
"Hello, world! Hello Rust. Rust is fun"
       ↑              ↑
  "Hello," ≠ "Hello"   "Rust." ≠ "Rust"   → bị đếm thành từ KHÁC nhau
```
Output thô (chưa lọc):
```
[2] text = "Hello, world! Hello Rust. Rust is fun, isn't it? rust"
[2] count_word (thô): [("Hello", 1), ("Hello,", 1), ("Rust", 1), ("Rust.", 1), ("fun,", 1), ("is", 1), ("isn't", 1), ("it?", 1), ("rust", 1), ("world!", 1)]
```

**Lọc ký tự:** giữ lại chữ/số, bỏ dấu câu:
```rust
let processed_text: String = text
    .chars()                              // iterator qua từng char
    .filter(|c| c.is_alphanumeric())      // closure trả bool: true → GIỮ
    .collect();                           // gom các char còn lại thành String
```
⚠️ **Bug** (giảng viên gặp lần đầu): `is_alphanumeric()` loại luôn **khoảng trắng**, nên mọi từ dính vào nhau:
```
[3] chỉ is_alphanumeric (BUG: mất khoảng trắng): "HelloworldHelloRustRustisfunisntitrust"
```
✅ **Sửa:** giữ cả khoảng trắng:
```rust
.filter(|c| c.is_alphanumeric() || c.is_whitespace())
```
```
[3] + is_whitespace (đúng): "Hello world Hello Rust Rust is fun isnt it rust"
[3] count_word(clean): [("Hello", 2), ("Rust", 2), ("fun", 1), ("is", 1), ("isnt", 1), ("it", 1), ("rust", 1), ("world", 1)]
```

| Bước | Ý nghĩa |
|---|---|
| `.chars()` | Iterator qua từng ký tự `char` (Bài 15) |
| `.filter(\|c\| điều_kiện)` | Nhận **closure trả `bool`**. Chỉ cho đi qua phần tử mà closure trả `true` |
| `.collect()` | Gom kết quả thành collection. Kiểu đích lấy từ `let processed_text: String` (hoặc viết `collect::<String>()`) |

🆚 **So với C:** phải tự viết vòng `for` + `isalnum()` / `isspace()` từ `<ctype.h>` + chép từng ký tự sang buffer mới + nhớ thêm `'\0'` + lo buffer đủ lớn.

### 4. Bổ sung: không phân biệt hoa/thường và sắp xếp kết quả
`"Rust"`, `"rust"` vẫn là 2 key khác nhau. Chuẩn hóa thêm bằng **`to_lowercase()`**:
```rust
fn count_word_normalized(text: &str) -> HashMap<String, u32> {
    count_word(&clean_text(text).to_lowercase())
}
```
**Sắp xếp** theo số lần giảm dần, bằng nhau thì theo chữ cái (giống sắp xếp tuple ở Bài 59):
```rust
let mut v: Vec<_> = map.iter().collect();                     // Vec<(&String, &u32)>
v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));            // count giảm, rồi word tăng
```
```
[4] top theo số lần (giảm dần, bằng nhau thì theo chữ cái):
[4]   rust   3
[4]   hello  2
[4]   fun    1
[4]   is     1
[4]   isnt   1
[4]   it     1
[4]   world  1
```

### 5. Ba cách viết tương đương
```rust
map.entry(w).and_modify(|n| *n += 1).or_insert(1);   // bài giảng
*map.entry(w).or_insert(0) += 1;                     // Bài 86
*map.entry(w).or_default() += 1;                     // or_default(): chèn V::default() (u32 → 0)
```
Chạy thử trên cùng dữ liệu, 3 map **bằng nhau**: `true`

`and_modify` hữu ích khi giá trị ban đầu **khác** "mặc định + phép cộng", vd lưu `(min, max)` hoặc timestamp lần đầu.

### 6. 💡 Embedded
- **Đếm mã lỗi / loại sự kiện** từ log (ESP32 có `std`): chính là `count_word` với log `"E01 OK E03 E01 ..."`:
  ```
  [6] mã lỗi xuất hiện nhiều nhất:
  [6]   E01 × 3
  [6]   OK × 3
  ```
- **Histogram ADC** trên MCU `no_std`: không dùng HashMap. Bucket là số nhỏ, liên tiếp, nên dùng **mảng** `[u32; N]` theo index (Bài tập 3). Nhanh hơn, không heap, kích thước biết trước.

### 7. 💻 Code đầy đủ
📄 [projects/s14_87_hashmap_word_count/src/main.rs](../projects/s14_87_hashmap_word_count/src/main.rs) · chạy: `cargo run -q -p s14_87_hashmap_word_count` · test: `cargo test -p s14_87_hashmap_word_count`

```rust
//! Section 14 - Bài 87: HashMap and its methods part-2
//!   Entry::and_modify · đếm từ (word count) · lọc ký tự bằng filter + collect
//!
//! Chạy:      cargo run -q -p s14_87_hashmap_word_count
//! Chạy test: cargo test -p s14_87_hashmap_word_count
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::collections::HashMap;

fn main() {
    // ── 1. and_modify + or_insert ───────────────────────────────────
    let mut fruits: HashMap<&str, i32> = HashMap::new();
    fruits.insert("apple", 1);
    fruits
        .entry("apple")
        .and_modify(|value| *value += 1) // key CÓ → sửa tại chỗ (value: &mut i32)
        .or_insert(1); // key KHÔNG có → chèn 1
    fruits
        .entry("apple")
        .and_modify(|value| *value += 1)
        .or_insert(1);
    fruits
        .entry("banana")
        .and_modify(|value| *value += 1)
        .or_insert(1);
    let mut view: Vec<_> = fruits.iter().collect();
    view.sort();
    println!("[1] {view:?}"); // apple: 1 → 2 → 3, banana: chèn 1

    // Lỗi trong bài giảng: lỡ đặt ; trước .or_insert
    // fruits.entry("apple").and_modify(|value| *value += 1);
    //     .or_insert(1);
    //     ⛔ error: expected expression, found `.`

    // ── 2. Đếm từ: phiên bản đầu (chưa lọc dấu câu) ─────────────────
    let text = "Hello, world! Hello Rust. Rust is fun, isn't it? rust";
    println!("[2] text = {text:?}");
    print_sorted("[2] count_word (thô)", &count_word(text));

    // ── 3. Lọc dấu câu bằng filter + collect ────────────────────────
    let buggy: String = text.chars().filter(|c| c.is_alphanumeric()).collect();
    println!("[3] chỉ is_alphanumeric (BUG: mất khoảng trắng): {buggy:?}");
    let processed_text = clean_text(text);
    println!("[3] + is_whitespace (đúng): {processed_text:?}");
    print_sorted("[3] count_word(clean)", &count_word(&processed_text));

    // ── 4. Bổ sung: không phân biệt hoa/thường + sắp xếp theo số lần ─
    let counts = count_word_normalized(text);
    println!("[4] top theo số lần (giảm dần, bằng nhau thì theo chữ cái):");
    for (word, n) in sorted_by_count(&counts) {
        println!("[4]   {word:<6} {n}");
    }

    // ── 5. Bổ sung: 3 cách viết tương đương ─────────────────────────
    let mut a: HashMap<&str, u32> = HashMap::new();
    let mut b: HashMap<&str, u32> = HashMap::new();
    let mut c: HashMap<&str, u32> = HashMap::new();
    for w in ["x", "y", "x"] {
        a.entry(w).and_modify(|n| *n += 1).or_insert(1);
        *b.entry(w).or_insert(0) += 1;
        *c.entry(w).or_default() += 1; // u32::default() = 0
    }
    println!(
        "[5] and_modify+or_insert == or_insert(0)+=1 == or_default()+=1 ? {}",
        a == b && b == c
    );

    // ── 6. Embedded: đếm mã lỗi từ log ──────────────────────────────
    let log = "E01 OK E03 E01 OK OK E07 E01";
    let errors = count_word(log);
    println!("[6] mã lỗi xuất hiện nhiều nhất:");
    for (code, n) in sorted_by_count(&errors).into_iter().take(2) {
        println!("[6]   {code} × {n}");
    }
}

/// Đếm số lần mỗi từ xuất hiện (tách theo khoảng trắng)
fn count_word(text: &str) -> HashMap<String, u32> {
    let mut word_count = HashMap::new();
    for word in text.split_whitespace() {
        // word: &str (một đoạn của text). Map cần String → to_string()
        // word_count.entry(word)...  → ⛔ error[E0308]: mismatched types
        //   expected `HashMap<String, u32>`, found `HashMap<&str, {integer}>`
        word_count
            .entry(word.to_string())
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }
    word_count
}

/// Giữ lại chữ/số và khoảng trắng, bỏ dấu câu
fn clean_text(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect()
}

/// Lọc dấu câu + chuyển chữ thường rồi đếm
fn count_word_normalized(text: &str) -> HashMap<String, u32> {
    count_word(&clean_text(text).to_lowercase())
}

/// Chuyển map → Vec rồi sort: số lần giảm dần, bằng nhau thì theo từ tăng dần
fn sorted_by_count(map: &HashMap<String, u32>) -> Vec<(&String, &u32)> {
    let mut v: Vec<_> = map.iter().collect();
    v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    v
}

fn print_sorted(label: &str, map: &HashMap<String, u32>) {
    let mut v: Vec<_> = map.iter().collect();
    v.sort();
    println!("{label}: {v:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_repeated_words() {
        let m = count_word("this is a sample text this text is just a sample");
        assert_eq!(m["this"], 2);
        assert_eq!(m["just"], 1);
        assert_eq!(m.len(), 6);
    }

    #[test]
    fn punctuation_makes_different_words_without_cleaning() {
        let m = count_word("Rust, Rust.");
        assert_eq!(m.get("Rust"), None); // "Rust," và "Rust." là 2 từ khác nhau
        assert_eq!(m.len(), 2);
    }

    #[test]
    fn cleaning_and_lowercase_merge_words() {
        let m = count_word_normalized("Rust, rust. RUST!");
        assert_eq!(m["rust"], 3);
        assert_eq!(m.len(), 1);
    }

    #[test]
    fn empty_and_whitespace_only_text_gives_empty_map() {
        assert!(count_word("").is_empty());
        assert!(count_word("   \t\n ").is_empty());
    }

    #[test]
    fn clean_text_keeps_spaces() {
        assert_eq!(clean_text("a, b!"), "a b");
    }
}
```

**Output:**
```
[1] [("apple", 3), ("banana", 1)]
[2] text = "Hello, world! Hello Rust. Rust is fun, isn't it? rust"
[2] count_word (thô): [("Hello", 1), ("Hello,", 1), ("Rust", 1), ("Rust.", 1), ("fun,", 1), ("is", 1), ("isn't", 1), ("it?", 1), ("rust", 1), ("world!", 1)]
[3] chỉ is_alphanumeric (BUG: mất khoảng trắng): "HelloworldHelloRustRustisfunisntitrust"
[3] + is_whitespace (đúng): "Hello world Hello Rust Rust is fun isnt it rust"
[3] count_word(clean): [("Hello", 2), ("Rust", 2), ("fun", 1), ("is", 1), ("isnt", 1), ("it", 1), ("rust", 1), ("world", 1)]
[4] top theo số lần (giảm dần, bằng nhau thì theo chữ cái):
[4]   rust   3
[4]   hello  2
[4]   fun    1
[4]   is     1
[4]   isnt   1
[4]   it     1
[4]   world  1
[5] and_modify+or_insert == or_insert(0)+=1 == or_default()+=1 ? true
[6] mã lỗi xuất hiện nhiều nhất:
[6]   E01 × 3
[6]   OK × 3
```

**Output** `cargo test -p s14_87_hashmap_word_count`:
```
running 5 tests
test tests::clean_text_keeps_spaces ... ok
test tests::empty_and_whitespace_only_text_gives_empty_map ... ok
test tests::cleaning_and_lowercase_merge_words ... ok
test tests::punctuation_makes_different_words_without_cleaning ... ok
test tests::counts_repeated_words ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
5 test bao phủ: đếm lặp, dấu câu làm tách từ, chuẩn hóa (lọc + chữ thường), **chuỗi rỗng / chỉ có khoảng trắng**, `clean_text` giữ khoảng trắng (đúng cái bug ở mục 3).

### 🏋️ Bài tập
**Bài 1:** viết `fn char_freq(text: &str) -> HashMap<char, u32>` đếm tần suất **ký tự** (bỏ khoảng trắng) bằng `and_modify` + `or_insert`. Thử với `"hello world"`.

**Bài 2:** viết `fn most_frequent(text: &str) -> Option<(String, u32)>` trả từ xuất hiện nhiều nhất (không phân biệt hoa/thường; bằng nhau thì lấy từ nhỏ hơn theo chữ cái). Chuỗi rỗng trả `None`.

**Bài 3 (embedded):** histogram mẫu ADC 12-bit (0..4095) chia 8 bucket (mỗi bucket 512 giá trị). Làm 2 phiên bản: `HashMap<u16, u32>` và mảng `[u32; 8]`.

**Lời giải** (đã chạy):
```rust
use std::collections::HashMap;

/// Bài 1: tần suất ký tự (bỏ khoảng trắng)
fn char_freq(text: &str) -> HashMap<char, u32> {
    let mut m = HashMap::new();
    for c in text.chars().filter(|c| !c.is_whitespace()) {
        m.entry(c).and_modify(|n| *n += 1).or_insert(1);
    }
    m
}

/// Bài 2: từ xuất hiện nhiều nhất (bằng nhau → từ nhỏ hơn theo chữ cái)
fn most_frequent(text: &str) -> Option<(String, u32)> {
    let mut m: HashMap<String, u32> = HashMap::new();
    for w in text.split_whitespace() {
        *m.entry(w.to_lowercase()).or_insert(0) += 1;
    }
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.into_iter().next()
}

/// Bài 3 (embedded): histogram ADC 12-bit, 8 bucket (mỗi bucket 512 giá trị)
fn adc_histogram_map(samples: &[u16]) -> HashMap<u16, u32> {
    let mut m = HashMap::new();
    for &s in samples {
        *m.entry(s / 512).or_insert(0) += 1;
    }
    m
}
fn adc_histogram_array(samples: &[u16]) -> [u32; 8] {
    let mut h = [0u32; 8];
    for &s in samples {
        h[(s.min(4095) / 512) as usize] += 1;
    }
    h
}

fn main() {
    let mut f: Vec<_> = char_freq("hello world").into_iter().collect();
    f.sort();
    println!("[B1] {f:?}");
    println!("[B2] {:?}", most_frequent("The cat and THE dog and the bird"));
    println!("[B2] {:?}", most_frequent("   "));
    let adc = [100, 600, 2048, 2100, 4095, 520, 2500, 3000];
    let mut hm: Vec<_> = adc_histogram_map(&adc).into_iter().collect();
    hm.sort();
    println!("[B3] HashMap: {hm:?}");
    println!("[B3] [u32; 8]: {:?}", adc_histogram_array(&adc));
}
```
Output:
```
[B1] [('d', 1), ('e', 1), ('h', 1), ('l', 3), ('o', 2), ('r', 1), ('w', 1)]
[B2] Some(("the", 3))
[B2] None
[B3] HashMap: [(0, 1), (1, 2), (4, 3), (5, 1), (7, 1)]
[B3] [u32; 8]: [1, 2, 0, 0, 3, 1, 0, 1]
```
- Bài 2: `v.into_iter().next()` lấy phần tử đầu sau khi sort, map rỗng thì tự ra `None`.
- Bài 3: phiên bản HashMap **không có** bucket rỗng (2, 3, 6). Mảng thì có đủ 8 ô, kể cả ô = 0, đúng thứ cần để vẽ biểu đồ. `s.min(4095)` chống giá trị lỗi làm tràn index.

### ❓ Quiz
**Câu 1.** `entry(k).and_modify(f).or_insert(1)` khi `k` **chưa có**?
A. Gọi `f` rồi chèn 1  B. Không gọi `f`, chèn 1  C. Không làm gì

**Câu 2.** Trong `and_modify(|value| *value += 1)`, `value` có kiểu gì (map `HashMap<&str, i32>`)?
A. `i32`  B. `&i32`  C. `&mut i32`

**Câu 3.** `text.split_whitespace()` cho ra phần tử kiểu gì?
A. `String`  B. `&str`  C. `char`

**Câu 4.** `.filter(|c| c.is_alphanumeric())` trên `"a b"` cho ra?
A. `"a b"`  B. `"ab"`  C. `"a"`

**Câu 5.** Viết `.and_modify(...);` rồi xuống dòng `.or_insert(1);` thì sao?
A. Chạy bình thường  B. ⛔ `expected expression, found '.'`

**Câu 6.** Hàm trả `HashMap<String, u32>` nhưng `entry(word)` với `word: &str`?
A. Tự chuyển  B. ⛔ `E0308 mismatched types`

**Câu 7.** Cách nào **không** tương đương với `and_modify(|n| *n += 1).or_insert(1)` (khi `V = u32`)?
A. `*e.or_insert(0) += 1`  B. `*e.or_default() += 1`  C. `e.or_insert(1)`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `and_modify` chỉ chạy khi Occupied |
| 2 | **C** | Để sửa tại chỗ |
| 3 | **B** | Đoạn con của `text`, không copy |
| 4 | **B** | Đúng cái bug ở mục 3 |
| 5 | **B** | `;` kết thúc câu lệnh |
| 6 | **B** | Phải `word.to_string()` |
| 7 | **C** | `or_insert(1)` không tăng khi key đã có |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `and_modify(f)` | Occupied thì gọi `f(&mut V)` sửa tại chỗ · Vacant thì bỏ qua · nối với `.or_insert(v)` |
| Word count | `for w in text.split_whitespace() { map.entry(w.to_string()).and_modify(\|c\| *c += 1).or_insert(1); }` |
| `&str` vs `String` key | Map `String` thì phải `to_string()` (nếu không: `E0308`) · map `&str` thì mượn từ text |
| Lọc ký tự | `text.chars().filter(\|c\| c.is_alphanumeric() \|\| c.is_whitespace()).collect::<String>()` |
| Chuẩn hóa | `to_lowercase()` · sort `Vec` theo `(count giảm, word tăng)` |
| Tương đương | `and_modify+or_insert(1)` ≡ `*or_insert(0) += 1` ≡ `*or_default() += 1` |
| Embedded | Đếm mã lỗi bằng HashMap (có std) · histogram trên MCU: mảng `[u32; N]` |

> 🔑 **Ý quan trọng nhất:** `entry()` + `and_modify()` / `or_insert()` là mẫu chuẩn để **cập nhật map tại chỗ**. Còn dữ liệu chữ từ bên ngoài thì luôn **chuẩn hóa** (lọc dấu câu, chữ thường) trước khi dùng làm key, và kiểm tra kỹ bộ lọc kẻo mất luôn khoảng trắng.

---

## 🏁 Tổng kết Section 14: Vectors and HashMaps

| Chủ đề | Nhớ gì |
|---|---|
| `Vec<T>` | Mảng động trên heap · stack giữ 3 word (ptr, len, capacity) · tạo: `Vec::new()`, `vec![..]`, `Vec::with_capacity(n)`, `arr.to_vec()` |
| Tăng trưởng | Đầy thì cấp phát lại vùng lớn hơn và chép sang (địa chỉ đổi) · `with_capacity` để tránh · `shrink_to_fit` trả bớt bộ nhớ |
| Truy cập | `v[i]` (panic nếu sai) · `v.get(i)` → `Option` · `v[i]` với phần tử không Copy → phải mượn `&v[i]` |
| An toàn | Giữ `&v[0]` / slice rồi `push` → **lỗi compile `E0502`** (C: con trỏ treo sau `realloc`) |
| Slice | `&v[a..b]` có kiểu `&[T]`, giống slice của mảng · hàm nên nhận `&[T]` thay vì `&Vec<T>` |
| Thêm/bớt | `push`/`pop` (O(1)) · `insert`/`remove` (O(n)) · `drain(range)` · `retain`/`retain_mut` · `extract_if(.., f)` (stable từ 1.87) |
| Cắt/ghép | `split_at` (2 slice mượn) · `split_off` (2 Vec sở hữu) · `split(pred)` · `splice` · `append` (nguồn rỗng, giữ capacity) · `extend` |
| So sánh | `==`, `<` theo thứ tự từng phần tử khi `T: PartialEq/PartialOrd` |
| `VecDeque` | Ring buffer: `push_front`/`push_back`/`pop_front`/`pop_back` đều O(1) · `as_slices()` · `make_contiguous()` |
| `HashMap<K, V>` | `use std::collections::HashMap;` · `insert`, `get` → `Option`, `map[k]` (panic nếu thiếu) · thứ tự duyệt **không cố định** · key cần `Eq + Hash` |
| Entry API | `*map.entry(k).or_insert(0) += 1` · `.and_modify(..).or_insert(..)` · `or_insert_with` chỉ gọi hàm khi key **chưa có** |
| Embedded | `Vec`/`HashMap` cần heap → `no_std` dùng mảng, `heapless::Vec/Deque/FnvIndexMap` · tránh cấp phát lại trong đoạn code thời gian thực |

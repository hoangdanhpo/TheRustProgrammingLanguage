# Section 8: Strings

> ⚠️ Tên section đang **đặt tạm**, bạn xác nhận lại tên trên Udemy giúp nhé.
> Slide: `rust-part-1-...pdf`, trang 171–198.

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 39 | Strings in Rust | [Bài 39](#bài-39-strings-in-rust) | [s08_39_strings](../projects/s08_39_strings/src/main.rs) |
| 40 | Strings and UTF-8 format | [Bài 40](#bài-40-strings-and-utf-8-format) | [s08_40_utf8](../projects/s08_40_utf8/src/main.rs) |
| 41 | Slice of a String | [Bài 41](#bài-41-slice-of-a-string) | [s08_41_string_slice](../projects/s08_41_string_slice/src/main.rs) |
| 42 | Converting String to Slice and vice versa | [Bài 42](#bài-42-converting-string-to-slice-and-vice-versa) | [s08_42_string_slice_conversion](../projects/s08_42_string_slice_conversion/src/main.rs) |
| 43 | String concatenation | [Bài 43](#bài-43-string-concatenation) | [s08_43_string_concat](../projects/s08_43_string_concat/src/main.rs) |
| 44 | String Indexing | [Bài 44](#bài-44-string-indexing) | [s08_44_string_indexing](../projects/s08_44_string_indexing/src/main.rs) |
| 45 | Exercise-diy-7-Part-1 | [Bài 45](#bài-45-exercise-diy-7-part-1-kiểm-tra-mật-khẩu-bằng-tdd) | [s08_45_diy7_password](../exercises/s08_45_diy7_password/src/main.rs) |
| 46 | Exercise-diy-7-Part-2 | [Bài 46](#bài-46-exercise-diy-7-part-2-hoàn-thiện-kiểm-tra-mật-khẩu) | [s08_46_diy7_password_part2](../exercises/s08_46_diy7_password_part2/src/main.rs) |
| 47 | Exercise-diy-7-Part-3 | [Bài 47](#bài-47-exercise-diy-7-part-3-in-trạng-thái) | [s08_47_diy7_password_part3](../exercises/s08_47_diy7_password_part3/src/main.rs) |

➡️ [Tổng kết Section 8](#-tổng-kết-section-8-strings)

---

## Bài 39: Strings in Rust

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Phân biệt **string literal (`&str`)** và **`String`**: nằm ở đâu, sửa được không
- Biết 3–4 cách tạo `String`, và khác nhau giữa `::` với `.`
- Vẽ được **bộ nhớ của `String`**: 3 word trên stack + buffer trên heap
- Hiểu **move** (shallow copy) và **clone** (deep copy), và vì sao `i32` thì **copy**

### 1. Hai cách biểu diễn chuỗi
| | String literal | `String` |
|---|---|---|
| Ví dụ | `let s = "Hello World";` | `let s = String::from("Hello");` |
| Kiểu | `&str` (đầy đủ: `&'static str`) | `String` |
| Dữ liệu nằm ở | **Trong binary**: vùng read-only (`.rodata`) | **Heap** |
| Kích thước | Cố định lúc compile | **Thay đổi được** lúc chạy |
| Sửa được? | ❌ Không bao giờ | ✅ (nếu biến là `mut`) |
| Dùng khi | Chuỗi biết trước: thông báo, tên, lệnh AT... | Chuỗi tạo lúc chạy: input người dùng, ghép chuỗi... |
| C tương đương | `const char *s = "Hello";` | `char *s = malloc(...)` + tự `realloc`/`free` |

```rust
let greeting = "Hello World";      // &str
greeting.push_str("!");
// ⛔ error[E0599]: no method named `push_str` found for reference `&str` in the current scope
```

> 📝 **"Nằm trong ROM"** (theo lời giảng viên): chính xác hơn là nằm trong **vùng dữ liệu chỉ đọc của binary**:
> - **PC:** section `.rodata` của file `.exe`, được nạp vào RAM nhưng đánh dấu **read-only**.
> - **MCU:** nằm thật trong **Flash**, không tốn RAM. Giống `const char msg[] = "...";` trong C embedded.

### 2. Tạo `String`
```rust
let empty = String::new();                    // rỗng: len 0, capacity 0 (chưa cấp phát heap)
let a = String::from("Hello, world!");        // From trait
let b = "Hello, world!".to_string();          // ToString trait
let c: String = "Hello, world!".into();       // Into trait (bổ sung)
let n = 2.5_f64.to_string();                  // "2.5"
```
- `String` là một **struct** trong module `std::string`. Rust **không có class**.
- `from` đến từ trait **`From`** (chuyển đổi giữa các kiểu).
- `to_string` đến từ trait **`ToString`**. Trait này **tự động có** cho mọi kiểu đã implement `Display`, nên số (`f64`, `i32`...) cũng gọi được `.to_string()`.

**`::` vs `.`**
| | `::` | `.` |
|---|---|---|
| Gọi gì | **Associated function** ("static method") của **kiểu** | **Method** của một **giá trị (instance)** |
| Cần instance trước? | Không | Có |
| Ví dụ | `String::new()`, `String::from("..")` | `s.push_str("..")`, `s.len()` |
| C++ tương đương | `std::string::npos`, `Foo::create()` | `s.append("..")` |

### 3. ⭐ Bộ nhớ của `String`
```rust
let msg = String::from("hello");
```
```
    ROM / .rodata                     Stack (msg)                     Heap
  ┌──────────────┐               ┌──────────────────┐          ┌───┬───┬───┬───┬───┐
  │ h e l l o    │ ──copy──┐     │ ptr      = 0x200 │ ───────► │ h │ e │ l │ l │ o │ 0x200
  └──────────────┘         │     │ len      = 5     │          └───┴───┴───┴───┴───┘
  (literal "hello")        └────►│ capacity = 5     │          KHÔNG có '\0' ở cuối
                                 └──────────────────┘
                                   3 word = 24 byte (64-bit)
```
- **ptr**: địa chỉ buffer trên heap.
- **len**: số **byte** đang dùng.
- **capacity**: số byte **đã cấp phát**. Đầy thì `String` tự cấp phát lại, bạn không cần lo.
- **Không có ký tự `'\0'` kết thúc** như C. Độ dài được lưu sẵn trong `len`, nên lấy độ dài là O(1), không cần `strlen()` duyệt cả chuỗi.

Đo thật (máy 64-bit):
| | Kích thước |
|---|---|
| `size_of::<String>()` | **24 byte** (ptr + len + capacity) |
| `size_of::<&str>()` | **16 byte** (ptr + len) |

**Capacity tăng dần khi `push_str`** (đã chạy thử): `0 → 8 → 16 → 32`, tăng gấp đôi để giảm số lần cấp phát. Trên Windows, địa chỉ heap **không đổi** khi tăng 8 → 16 → 32 vì bộ cấp phát mở rộng được tại chỗ. Nhưng **không được giả định** điều này: nếu không đủ chỗ, buffer sẽ bị chuyển sang vùng nhớ khác.

### 4. Hết scope → heap tự giải phóng
```rust
{
    let inner = String::from("tạm thời");
}   // ← compiler tự chèn drop(inner): giải phóng heap
```
- **Không có garbage collector**: việc giải phóng được **quyết định lúc compile** (RAII, Section 1).
- 🆚 C: phải tự `free()`. Quên là **leak**, `free` 2 lần là **double free**.

### 5. ⭐ Move (shallow copy) và Clone (deep copy)
**Move: `let s2 = s1;`**
```
TRƯỚC                                       SAU  let s2 = s1;
s1: [ptr|5|5] ──► heap "hello"              s1: [xx |xx|xx]  ← KHÔNG hợp lệ nữa (compiler cấm dùng)
                                            s2: [ptr|5|5] ──► heap "hello"  (cùng vùng heap cũ)
```
- Chỉ **copy 3 word** trên stack (ptr, len, cap). **Heap không đổi** nên rất nhanh.
- **Quyền sở hữu** (ownership) chuyển từ `s1` sang `s2`. Mỗi giá trị chỉ có **1 chủ**, nên khi hết scope chỉ `s2` drop heap, không bị double free.
- Dùng `s1` sau đó:
  ```
  error[E0382]: borrow of moved value: `s1`
     move occurs because `s1` has type `String`, which does not implement the `Copy` trait
  help: consider cloning the value if the performance cost is acceptable
  ```

**Clone: `let s3 = s2.clone();`**
```
s2: [0x...ec0|5|5] ──► heap "hello" @0x...ec0
s3: [0x...670|5|5] ──► heap "hello" @0x...670   ← vùng heap MỚI, nội dung giống
```
Cả 2 đều dùng được, nhưng **tốn kém**: phải cấp phát và copy toàn bộ nội dung.

**Vì sao `i32` không bị move?**
```rust
let n1 = 10;
let n2 = n1;          // COPY: n1 vẫn dùng được
```
| | `i32`, `f64`, `u8`, `bool`, `char`... | `String`, `Vec`... |
|---|---|---|
| Dữ liệu | Nhỏ, nằm hết trên stack | Có phần trên **heap** |
| Trait `Copy`? | ✅ Có | ❌ Không |
| `let b = a;` | **Copy** (a vẫn dùng được) | **Move** (a mất hiệu lực) |

🆚 **So với C:** `char *s2 = s1;` copy con trỏ, nên **cả hai** cùng trỏ vào một vùng. Sau đó `free(s1); free(s2);` là **double free**. Rust giải quyết bằng move: chỉ một chủ được giải phóng.

> 💡 **Embedded:**
> - Firmware `no_std` thường **không có heap**, nên **không có `String`**. Chỉ dùng `&'static str` (nằm trong Flash) và buffer `[u8; N]`.
> - Muốn chuỗi thay đổi được mà không cần heap: crate **`heapless::String<N>`**, có capacity cố định N byte nằm trên stack hoặc static (chỉ nhắc tên, chưa thêm vào dự án).
> - Log qua UART thì dùng literal: `uart.write(b"Boot OK\r\n")`, `defmt::info!("...")`.

### 6. 💻 Code đầy đủ
📄 [projects/s08_39_strings/src/main.rs](../projects/s08_39_strings/src/main.rs) · chạy: `cargo run -q -p s08_39_strings`

```rust
//! Section 8 - Bài 39: Strings in Rust
//! Chạy: cargo run -q -p s08_39_strings
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. String literal (&str): nằm sẵn trong binary, không sửa được ─
    let greeting = "Hello World"; // kiểu &'static str
    println!("[1] greeting = {greeting}");
    // greeting.push_str("!");
    //     ⛔ error[E0599]: no method named `push_str` found for reference `&str` in the current scope
    println!(
        "[1] size_of::<&str>() = {} byte (con trỏ + độ dài), greeting.len() = {}",
        size_of::<&str>(),
        greeting.len()
    );

    // ── 2. String: nằm trên heap, thay đổi được lúc chạy ────────────
    let mut greeting = String::from("Good morning"); // ví dụ trên slide
    greeting.replace_range(5.., "evening"); // thay từ byte 5 tới hết
    greeting.push_str(", world!"); // nối thêm
    println!("[2] {greeting}");
    // let s = String::from("hi"); s.push_str("!");
    //     ⛔ error[E0596]: cannot borrow `s` as mutable, as it is not declared as mutable

    // ── 3. Các cách tạo String ──────────────────────────────────────
    let empty = String::new(); // :: → associated function ("static method")
    let a = String::from("Hello, world!"); // From trait
    let b = "Hello, world!".to_string(); // ToString trait
    let c: String = "Hello, world!".into(); // Into trait (bổ sung)
    let num = 2.5_f64.to_string(); // mọi kiểu có Display đều có to_string()
    println!(
        "[3] empty = {empty:?} (len {}, capacity {})",
        empty.len(),
        empty.capacity()
    );
    println!("[3] a == b == c ? {}  · num = {num:?}", a == b && b == c);

    // ── 4. Bộ nhớ: String = 3 word trên stack + buffer trên heap ─────
    let msg = String::from("hello");
    println!(
        "[4] size_of::<String>() = {} byte = 3 word × 8",
        size_of::<String>()
    );
    println!(
        "[4] msg: ptr = {:p} (heap), len = {}, capacity = {}",
        msg.as_ptr(),
        msg.len(),
        msg.capacity()
    );
    println!(
        "[4] literal \"hello\" nằm ở {:p} (vùng read-only của binary)",
        "hello".as_ptr()
    );

    // ── 5. String tự lớn lên: capacity tăng → có thể cấp phát lại ────
    let mut grow = String::new();
    let mut last_ptr = grow.as_ptr();
    for word in ["a", "bc", "defg", "hijklmno", "pqrstuvwxyz"] {
        grow.push_str(word);
        let moved = if grow.as_ptr() != last_ptr {
            "← địa chỉ heap đổi"
        } else {
            ""
        };
        last_ptr = grow.as_ptr();
        println!(
            "[5] push_str({word:12?}) len = {:2}, capacity = {:2} {moved}",
            grow.len(),
            grow.capacity()
        );
    }

    // ── 6. Hết scope → heap tự được giải phóng (drop) ───────────────
    {
        let inner = String::from("tạm thời");
        println!("[6] trong scope: {inner}");
    } // ← inner.drop() được compiler chèn vào đây, giải phóng heap
    // println!("{inner}");   ⛔ error[E0425]: cannot find value `inner` in this scope

    // ── 7. Move (shallow copy): s2 = s1 → s1 MẤT quyền sở hữu ────────
    let s1 = String::from("hello");
    let heap_of_s1 = s1.as_ptr();
    let s2 = s1; // chỉ copy 3 word (ptr, len, cap), KHÔNG copy heap
    println!(
        "[7] s2 = {s2}, s2 dùng chung heap cũ? {}",
        s2.as_ptr() == heap_of_s1
    );
    // println!("{s1}");
    //     ⛔ error[E0382]: borrow of moved value: `s1`
    //        move occurs because `s1` has type `String`, which does not implement the `Copy` trait

    // ── 8. Clone (deep copy): cấp phát heap MỚI, cả 2 đều dùng được ──
    let s3 = s2.clone();
    println!(
        "[8] s2 = {s2} @ {:p} · s3 = {s3} @ {:p} → khác vùng heap",
        s2.as_ptr(),
        s3.as_ptr()
    );

    // ── 9. Kiểu đơn giản trên stack: Copy, không phải move ──────────
    let n1 = 10;
    let n2 = n1; // i32 có Copy trait → n1 vẫn dùng được
    println!("[9] n1 = {n1}, n2 = {n2}");
}
```
**Output** (địa chỉ thay đổi mỗi lần chạy):
```
[1] greeting = Hello World
[1] size_of::<&str>() = 16 byte (con trỏ + độ dài), greeting.len() = 11
[2] Good evening, world!
[3] empty = "" (len 0, capacity 0)
[3] a == b == c ? true  · num = "2.5"
[4] size_of::<String>() = 24 byte = 3 word × 8
[4] msg: ptr = 0x1d0176ff470 (heap), len = 5, capacity = 5
[4] literal "hello" nằm ở 0x7ff633f394bb (vùng read-only của binary)
[5] push_str("a") len =  1, capacity =  8 ← địa chỉ heap đổi
[5] push_str("bc") len =  3, capacity =  8 
[5] push_str("defg") len =  7, capacity =  8 
[5] push_str("hijklmno") len = 15, capacity = 16 
[5] push_str("pqrstuvwxyz") len = 26, capacity = 32 
[6] trong scope: tạm thời
[7] s2 = hello, s2 dùng chung heap cũ? true
[8] s2 = hello @ 0x1d0176fca10 · s3 = hello @ 0x1d0176fca30 → khác vùng heap
[9] n1 = 10, n2 = 10
```

### 🏋️ Bài tập
**Bài 1:** đoạn sau có compile không? Sửa thế nào để in được cả hai?
```rust
let a = String::from("UART1");
let b = a;
println!("{a} {b}");
```
- **Lời giải:** không compile (`E0382`: `a` đã bị move). Sửa bằng `let b = a.clone();`, hoặc chỉ mượn: `let b = &a;`. Mượn **không tốn** cấp phát, nên tốt hơn nếu `b` chỉ cần đọc.

**Bài 2 (embedded):** tạo chuỗi log `"[ERR] code=42"` bằng `String::new()` + `push_str`, in `len` và `capacity`. Rồi làm lại bằng `String::with_capacity(16)` và so sánh.
- **Lời giải:**
  ```rust
  let mut log = String::new();
  log.push_str("[ERR] ");
  log.push_str("code=");
  log.push_str(&42.to_string());
  println!("{log} len={} cap={}", log.len(), log.capacity());   // cap có thể > len
  let mut log2 = String::with_capacity(16);                      // cấp phát 1 lần đủ dùng
  log2.push_str("[ERR] code=42");
  ```
  Khi biết trước kích thước tối đa, `with_capacity` tránh cấp phát lại nhiều lần (xem thêm ví dụ NMEA ở Bài 43).

### ❓ Quiz
**Câu 1.** `"Hello"` có kiểu gì?  A. `String`  B. `&str`  C. `char[]`
**Câu 2.** `size_of::<String>()` trên máy 64-bit?  A. 8  B. 16  C. 24
**Câu 3.** Sau `let s2 = s1;` (s1 là `String`), dùng `s1` thì sao?  A. In bình thường  B. Lỗi `E0382`
**Câu 4.** `let b = a;` với `a: i32` thì `a` còn dùng được không?  A. Có, vì `i32` có `Copy`  B. Không
**Câu 5.** `String` có lưu `'\0'` ở cuối không?  A. Có  B. Không, độ dài nằm trong `len`
**Câu 6.** `String::new()` dùng `::` vì?  A. `new` là associated function của kiểu, chưa có instance  B. Bắt buộc với mọi hàm

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `&'static str`, nằm trong binary |
| 2 | **C** | ptr + len + capacity |
| 3 | **B** | Quyền sở hữu đã chuyển sang `s2` |
| 4 | **A** | Kiểu đơn giản trên stack được copy |
| 5 | **B** | Khác C |
| 6 | **A** | `.` dùng cho method của instance |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `&str` (literal) | Trong binary (`.rodata`/Flash), cố định, không sửa được |
| `String` | Heap, thay đổi được · tạo bằng `String::new()` / `String::from()` / `.to_string()` |
| Bộ nhớ | 3 word trên stack (ptr, len, capacity) + buffer heap, **không có `'\0'`** |
| Drop | Hết scope là tự giải phóng heap, không có GC |
| Move | `let s2 = s1;` chỉ copy 3 word, `s1` mất hiệu lực (`E0382`) |
| Clone | `s1.clone()` cấp phát heap mới, tốn kém |
| Copy | `i32`, `f64`, `bool`... được copy, không move |

> 🔑 **Ý quan trọng nhất:** `String` là **người sở hữu duy nhất** vùng heap của nó. Gán cho biến khác là **chuyển quyền**, nhờ vậy Rust không bao giờ double free.

---

## Bài 40: Strings and UTF-8 format

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu `String`/`&str` lưu **byte UTF-8**, còn `char` lưu **USV 4 byte**
- Mã hóa được một ký tự sang UTF-8 bằng tay
- Phân biệt `.len()` (byte) và `.chars().count()` (ký tự)
- Biết vì sao không được viết `s[0]`

### 1. `char` (4 byte) vs chuỗi (UTF-8, 1–4 byte mỗi ký tự)
- `char` = **Unicode Scalar Value** (USV), luôn **4 byte** (Bài 15).
- Nhưng `String` và `&str` **không** lưu mảng `char`. Chúng lưu **byte đã mã hóa UTF-8**.
- **UTF-8** (Unicode Transformation Format, 8-bit) là cách **mã hóa** USV thành **1–4 byte** (độ dài thay đổi). Các cách khác: UTF-16, UTF-32.
- **128 code point đầu = ASCII**, và UTF-8 mã hóa chúng bằng **đúng 1 byte giống ASCII**. Vì vậy **mọi chuỗi ASCII đều là UTF-8 hợp lệ**: `"hello"` chiếm 5 byte, `'h'` = `0x68`.

### 2. ⭐ Quy tắc mã hóa UTF-8
| Phạm vi USV | Số byte | Mẫu bit |
|---|---|---|
| `U+0000`..`U+007F` | 1 | `0xxxxxxx` |
| `U+0080`..`U+07FF` | 2 | `110xxxxx 10xxxxxx` |
| `U+0800`..`U+FFFF` | 3 | `1110xxxx 10xxxxxx 10xxxxxx` |
| `U+10000`..`U+10FFFF` | 4 | `11110xxx 10xxxxxx 10xxxxxx 10xxxxxx` |

- Byte đầu cho biết **ký tự dài mấy byte**. Byte nối tiếp luôn bắt đầu bằng **`10`**.

**Ví dụ: mã hóa `∞` (U+221E) bằng tay:**
```
U+221E = 0010 0010 0001 1110            (nằm trong 0800..FFFF → 3 byte)
chia bit:  0010 | 001000 | 011110
           ────   ──────   ──────
byte 1: 1110 0010  = 0xE2
byte 2: 10 001000  = 0x88
byte 3: 10 011110  = 0x9E               → [E2, 88, 9E] ✅ (code mẫu tự tính khớp với Rust)
```

### 3. Chuỗi trên slide: `"hello+∞+😊+ರ"`
```
 h  e  l  l  o  +  ∞──────  +  😊─────────  +  ರ───────
68 65 6C 6C 6F 2B E2 88 9E 2B F0 9F 98 8A 2B E0 B2 B0
└─ 1 byte/ký tự ─┘ └3 byte┘    └─ 4 byte ─┘    └3 byte┘
```
- `s.len()` = **18 byte**, nhưng `s.chars().count()` = **11 ký tự**.

> ⚠️ **Đính chính slide:** slide ghi emoji là `U+263A`, nhưng 4 byte `F0 9F 98 8A` trên slide thực ra là **😊 `U+1F60A`**. Còn **☺ `U+263A`** chỉ chiếm **3 byte** (`E2 98 BA`), vì nó nằm trong vùng `0800..FFFF`. Đã chạy thử để kiểm tra.

### 4. Không được viết `s[0]`
```rust
let c = s[0];
// ⛔ error[E0277]: the type `str` cannot be indexed by `{integer}`
//    note: you can use `.chars().nth()` or `.bytes().nth()`
```
Nếu cho phép, `s[6]` trả về byte `0xE2`, chỉ là **một mảnh** của `∞` chứ không phải ký tự, nên vô nghĩa. Chi tiết ở Bài 44.

🆚 **So với C:**
| | C | Rust |
|---|---|---|
| Chuỗi | `char*`: mảng byte, thường là UTF-8 nhưng C **không biết** | `&str`/`String`: **luôn** là UTF-8 hợp lệ (được đảm bảo) |
| `strlen("∞")` / `"∞".len()` | 3 (byte) | 3 (byte) |
| Đếm ký tự | Tự viết | `.chars().count()` |
| `s[0]` | Trả 1 byte (có thể là mảnh ký tự) | ⛔ không cho |
| Ký tự rộng | `wchar_t` (2 byte Windows, 4 byte Linux) | `char` (luôn 4 byte) |

> 💡 **Embedded:**
> - **Tiếng Việt:** `"Xin chào Việt Nam"` có **17 ký tự** nhưng **20 byte**. Khi tính kích thước buffer UART/LCD, phải tính theo **byte**.
> - **LCD** (HD44780, font 5x7) chỉ có ASCII cùng vài ký tự riêng. Gửi byte UTF-8 của `"à"` (`C3 A0`) sẽ hiện ra 2 ký tự rác. Firmware nên giữ chuỗi **ASCII**, hoặc tự đổi UTF-8 sang mã font của màn hình.
> - Gửi chuỗi qua UART: `uart.write(s.as_bytes())`, gửi đúng các byte UTF-8.

### 5. 💻 Code đầy đủ
📄 [projects/s08_40_utf8/src/main.rs](../projects/s08_40_utf8/src/main.rs) · chạy: `cargo run -q -p s08_40_utf8`
```rust
//! Section 8 - Bài 40: Strings and UTF-8 format
//! Chạy: cargo run -q -p s08_40_utf8
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. ASCII: mỗi ký tự 1 byte trong UTF-8 ──────────────────────
    let s1 = String::from("hello");
    println!(
        "[1] {s1:?}: len = {} byte, {} ký tự, bytes = {:02X?}",
        s1.len(),
        s1.chars().count(),
        s1.as_bytes()
    );

    // ── 2. Chuỗi trên slide: ASCII + ∞ + emoji + chữ Kannada ─────────
    let s = String::from("hello+∞+😊+ರ");
    println!(
        "[2] {s:?}: len = {} byte nhưng chỉ {} ký tự",
        s.len(),
        s.chars().count()
    );
    println!("[2] bytes = {:02X?}", s.as_bytes());

    // ── 3. Từng ký tự: USV (4 byte trong char) → 1..4 byte UTF-8 ────
    for c in s.chars() {
        let mut buf = [0u8; 4];
        let encoded = c.encode_utf8(&mut buf);
        println!(
            "[3] '{c}' U+{:04X} → {} byte UTF-8: {:02X?}",
            c as u32,
            c.len_utf8(),
            encoded.as_bytes()
        );
    }

    // ── 4. Slide ghi emoji là U+263A — kiểm tra lại ─────────────────
    for c in ['☺', '😊'] {
        println!("[4] '{c}' U+{:04X} → {} byte", c as u32, c.len_utf8());
    }

    // ── 5. Mã hóa ∞ (U+221E) bằng tay theo quy tắc UTF-8 ────────────
    let cp = '∞' as u32; // 0x221E = 0010 0010 0001 1110
    let b0 = 0b1110_0000 | ((cp >> 12) & 0x0F) as u8; // 1110xxxx ← 4 bit cao
    let b1 = 0b1000_0000 | ((cp >> 6) & 0x3F) as u8; // 10xxxxxx ← 6 bit giữa
    let b2 = 0b1000_0000 | (cp & 0x3F) as u8; // 10xxxxxx ← 6 bit thấp
    println!(
        "[5] ∞ tự mã hóa = [{b0:02X}, {b1:02X}, {b2:02X}]  (Rust: {:02X?})",
        "∞".as_bytes()
    );

    // ── 6. Không index được s[0] ─────────────────────────────────────
    // let c = s[0];
    //     ⛔ error[E0277]: the type `str` cannot be indexed by `{integer}`
    //        note: you can use `.chars().nth()` or `.bytes().nth()`
    println!(
        "[6] s.chars().nth(6) = {:?}, s.as_bytes().get(6) = {:?}, &s[0..5] = {:?}",
        s.chars().nth(6),
        s.as_bytes().get(6).map(|b| format!("{b:#04X}")),
        &s[0..5]
    );
    // &s[7..8] → panic: start byte index 7 is not a char boundary; it is inside '∞' (bytes 6..9 of string)
    println!(
        "[6] s.is_char_boundary(6) = {}, (7) = {}",
        s.is_char_boundary(6),
        s.is_char_boundary(7)
    );
    println!("[6] s.get(7..8) = {:?} (không panic)", s.get(7..8));

    // ── 7. Tiếng Việt ───────────────────────────────────────────────
    let vn = "Xin chào Việt Nam";
    println!(
        "[7] {vn:?}: {} ký tự nhưng {} byte",
        vn.chars().count(),
        vn.len()
    );
}
```
**Output:**
```
[1] "hello": len = 5 byte, 5 ký tự, bytes = [68, 65, 6C, 6C, 6F]
[2] "hello+∞+😊+ರ": len = 18 byte nhưng chỉ 11 ký tự
[2] bytes = [68, 65, 6C, 6C, 6F, 2B, E2, 88, 9E, 2B, F0, 9F, 98, 8A, 2B, E0, B2, B0]
[3] 'h' U+0068 → 1 byte UTF-8: [68]
[3] 'e' U+0065 → 1 byte UTF-8: [65]
[3] 'l' U+006C → 1 byte UTF-8: [6C]
[3] 'l' U+006C → 1 byte UTF-8: [6C]
[3] 'o' U+006F → 1 byte UTF-8: [6F]
[3] '+' U+002B → 1 byte UTF-8: [2B]
[3] '∞' U+221E → 3 byte UTF-8: [E2, 88, 9E]
[3] '+' U+002B → 1 byte UTF-8: [2B]
[3] '😊' U+1F60A → 4 byte UTF-8: [F0, 9F, 98, 8A]
[3] '+' U+002B → 1 byte UTF-8: [2B]
[3] 'ರ' U+0CB0 → 3 byte UTF-8: [E0, B2, B0]
[4] '☺' U+263A → 3 byte
[4] '😊' U+1F60A → 4 byte
[5] ∞ tự mã hóa = [E2, 88, 9E]  (Rust: [E2, 88, 9E])
[6] s.chars().nth(6) = Some('∞'), s.as_bytes().get(6) = Some("0xE2"), &s[0..5] = "hello"
[6] s.is_char_boundary(6) = true, (7) = false
[6] s.get(7..8) = None (không panic)
[7] "Xin chào Việt Nam": 17 ký tự nhưng 20 byte
```

### 🏋️ Bài tập
**Bài 1:** chữ `é` (U+00E9) chiếm mấy byte UTF-8? Mã hóa bằng tay.
- **Lời giải:** `U+00E9` nằm trong `0080..07FF`, nên **2 byte**. `0xE9 = 000 1110 1001`, chia thành `00011 | 101001`:
  - byte 1 = `110 00011` = **`0xC3`**
  - byte 2 = `10 101001` = **`0xA9`**

  Kiểm tra: `"é".as_bytes()` → `[C3, A9]`.

**Bài 2 (embedded):** viết hàm `fn fits_lcd_line(s: &str) -> bool` trả `true` nếu chuỗi **chỉ có ASCII** và **≤ 16 ký tự** (1 dòng LCD 16x2).
- **Lời giải:**
  ```rust
  fn fits_lcd_line(s: &str) -> bool {
      s.is_ascii() && s.len() <= 16      // ASCII → len (byte) == số ký tự
  }
  // fits_lcd_line("Temp: 25C") == true · fits_lcd_line("Nhiệt độ") == false
  ```

### ❓ Quiz
**Câu 1.** `"hello+∞".len()` = ?  A. 7  B. 9  C. 28
**Câu 2.** Byte nối tiếp trong UTF-8 luôn bắt đầu bằng?  A. `0`  B. `10`  C. `11`
**Câu 3.** ☺ (U+263A) chiếm mấy byte?  A. 2  B. 3  C. 4
**Câu 4.** Chuỗi ASCII có luôn là UTF-8 hợp lệ không?  A. Có  B. Không
**Câu 5.** Muốn đếm **ký tự** dùng?  A. `.len()`  B. `.chars().count()`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | 6 ký tự ASCII (6 byte) + `∞` (3 byte) |
| 2 | **B** | `10xxxxxx` |
| 3 | **B** | Nằm trong `0800..FFFF` (slide ghi nhầm 4 byte) |
| 4 | **A** | 128 code point đầu trùng ASCII |
| 5 | **B** | `.len()` đếm byte |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `char` | USV, luôn 4 byte |
| `String` / `&str` | Byte **UTF-8**: 1–4 byte mỗi ký tự, luôn hợp lệ |
| ASCII | 1 byte, trùng mã ASCII |
| `.len()` / `.chars().count()` | Số **byte** / số **ký tự** |
| `s[0]` | ⛔ `E0277`. Dùng `.chars().nth()`, `.as_bytes()` |

> 🔑 **Ý quan trọng nhất:** trong Rust, **độ dài chuỗi luôn tính bằng byte**. Với text không phải ASCII (tiếng Việt, emoji...), số byte **lớn hơn** số ký tự.

---

## Bài 41: Slice of a String

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Tạo **string slice** `&s[a..b]` và hiểu nó là `&str`
- Phân biệt 2 kiểu nguyên thủy **`str`** và **`[T]`**
- Biết vì sao `&mut str` **không** cho gán ký tự theo index, còn `&mut [T]` thì cho

### 1. Nhắc lại: slice của mảng
```rust
let arr = [10, 20, 30, 40, 50, 60];
let arr_slice = &arr[1..5];         // &[i32] = [20, 30, 40, 50], 16 byte (ptr + len)
```

### 2. Slice của `String` = `&str`
```rust
let s1 = String::from("hello");
let s2 = &s1[0..=3];                // "hell" : &str
```
```
Stack                          Heap (của s1)
s1: [ptr|len 5|cap 5] ───────► ┌───┬───┬───┬───┬───┐
s2: [ptr|len 4] ──────────────►│ h │ e │ l │ l │ o │
                               └───┴───┴───┴───┴───┘
                               s2 trỏ VÀO heap của s1 (không copy), chỉ "nhìn" 4 byte đầu
```
- Chỉ số là **byte**, không phải ký tự (xem Bài 44).
- **String literal cũng là `&str`**: 2 word trên stack (ptr trỏ vào `.rodata`/Flash, len).

### 3. Hai kiểu nguyên thủy khác nhau: `str` và `[T]`
| | `str` (string slice) | `[T]` (slice) |
|---|---|---|
| Là gì | Dãy byte **UTF-8 hợp lệ** | Dãy phần tử kiểu `T` |
| Dùng qua | `&str`, `&mut str` | `&[T]`, `&mut [T]` |
| Method | `len`, `chars`, `to_uppercase`, `trim`... | `len`, `sort`, `reverse`, `contains`... |
| Tài liệu | [primitive `str`](https://doc.rust-lang.org/std/primitive.str.html) | [primitive `slice`](https://doc.rust-lang.org/std/primitive.slice.html) |

Method của kiểu này **không dùng được** cho kiểu kia.

### 4. ⭐ `&mut [T]` sửa được theo index, `&mut str` thì không
```rust
let mut nums = [1, 2, 3, 4, 5];     // ① mảng phải `mut`
let part = &mut nums[1..3];         // ② VÀ phải mượn `&mut`
part[0] = 99;                       // ✅ nums = [1, 99, 3, 4, 5]
```
Giảng viên quên lần lượt từng chỗ và gặp đúng 2 lỗi:
| Quên | Lỗi |
|---|---|
| `&` thay vì `&mut` | ⛔ `error[E0594]: cannot assign to 'part[_]', which is behind a '&' reference` |
| Mảng không `mut` | ⛔ `error[E0596]: cannot borrow 'nums' as mutable, as it is not declared as mutable` |

Với chuỗi:
```rust
let mut hello = String::from("hello");
let h: &mut str = hello.as_mut_str();
h[0] = 'H';
// ⛔ error[E0277]: the type `str` cannot be indexed by `{integer}`
```
**Vì sao?** UTF-8 có độ dài thay đổi, nên **không có ranh giới ký tự cố định**:
```
"h∞llo":  h  [E2 88 9E]  l  l  o      5 ký tự, 7 byte
index:    0   1  2  3    4  5  6      → byte 1..4 là '∞', không phải 'h' cũng không phải 'l'
```
Ngay cả với chuỗi toàn ASCII, Rust cũng không cho, vì chỉ cần thêm một `∞` là quy tắc vỡ. Thay vào đó, `&mut str` có các method **giữ đúng UTF-8**, như `make_ascii_uppercase()`: `"hello"` → `"HELLO"`.

### 5. 💻 Code đầy đủ
📄 [projects/s08_41_string_slice/src/main.rs](../projects/s08_41_string_slice/src/main.rs) · chạy: `cargo run -q -p s08_41_string_slice`
```rust
//! Section 8 - Bài 41: Slice of a String
//! Chạy: cargo run -q -p s08_41_string_slice
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Nhắc lại: slice của mảng = &[T] (2 word: ptr + len) ──────
    let arr = [10, 20, 30, 40, 50, 60];
    let arr_slice = &arr[1..5];
    println!(
        "[1] &arr[1..5] = {arr_slice:?} : {} ({} byte)",
        std::any::type_name_of_val(&arr_slice),
        size_of::<&[i32]>()
    );

    // ── 2. Slice của String = &str ──────────────────────────────────
    let s1 = String::from("hello");
    let s2 = &s1[0..=3]; // byte 0..=3 → "hell"
    println!(
        "[2] &s1[0..=3] = {s2:?} : {} ({} byte)",
        std::any::type_name_of_val(&s2),
        size_of::<&str>()
    );
    println!("[2] s2 trỏ vào heap của s1? {}", s2.as_ptr() == s1.as_ptr());

    // ── 3. String literal cũng là &str: ptr vào vùng read-only + len ─
    let lit = "hello!";
    println!(
        "[3] \"hello!\" : {} — ptr = {:p}, len = {}",
        std::any::type_name_of_val(&lit),
        lit.as_ptr(),
        lit.len()
    );

    // ── 4. &mut [i32]: sửa phần tử qua slice được ───────────────────
    let mut nums = [1, 2, 3, 4, 5]; // mảng phải `mut`
    let part = &mut nums[1..3]; // VÀ phải mượn `&mut`
    part[0] = 99;
    println!("[4] sau khi part[0] = 99: nums = {nums:?}");
    // let part = &nums[1..3]; part[0] = 99;
    //     ⛔ error[E0594]: cannot assign to `part[_]`, which is behind a `&` reference
    // (nums không có mut) let part = &mut nums[1..3];
    //     ⛔ error[E0596]: cannot borrow `nums` as mutable, as it is not declared as mutable

    // ── 5. &mut str: KHÔNG index để gán ký tự được ──────────────────
    let mut hello = String::from("hello");
    let h: &mut str = hello.as_mut_str();
    // h[0] = 'H';
    //     ⛔ error[E0277]: the type `str` cannot be indexed by `{integer}`
    h.make_ascii_uppercase(); // &mut str chỉ cho phép các thao tác GIỮ ĐÚNG UTF-8
    println!("[5] sau make_ascii_uppercase(): {hello}");

    // Vì sao? Ranh giới ký tự UTF-8 không đều nhau:
    let mixed = "h∞llo";
    println!(
        "[5] {mixed:?}: {} ký tự, {} byte → byte 1..4 là '∞', không phải 'h' cũng không phải 'l'",
        mixed.chars().count(),
        mixed.len()
    );
}
```
**Output:**
```
[1] &arr[1..5] = [20, 30, 40, 50] : &[i32] (16 byte)
[2] &s1[0..=3] = "hell" : &str (16 byte)
[2] s2 trỏ vào heap của s1? true
[3] "hello!" : &str — ptr = 0x7ff6ea1054f3, len = 6
[4] sau khi part[0] = 99: nums = [1, 99, 3, 4, 5]
[5] sau make_ascii_uppercase(): HELLO
[5] "h∞llo": 5 ký tự, 7 byte → byte 1..4 là '∞', không phải 'h' cũng không phải 'l'
```

### 🏋️ Bài tập
**Bài 1:** từ `let cmd = String::from("AT+BAUD=115200");` lấy ra `"AT"` và `"115200"` bằng slice.
- **Lời giải:** `let prefix = &cmd[0..2]; let value = &cmd[8..];`. Chuỗi toàn ASCII nên mỗi ký tự là 1 byte. Cách tốt hơn, không cần đếm tay: `cmd.split_once('=')` → `Some(("AT+BAUD", "115200"))`.

**Bài 2:** đổi `[3, 1, 2, 5, 4]` thành `[3, 1, 2, 4, 5]` bằng cách chỉ sắp xếp **2 phần tử cuối** qua một `&mut` slice.
- **Lời giải:** `let mut a = [3, 1, 2, 5, 4]; a[3..].sort(); // [3, 1, 2, 4, 5]`. `sort` nhận `&mut self` (Bài 31), Rust tự mượn `&mut a[3..]`.

### ❓ Quiz
**Câu 1.** `&s1[0..=3]` (s1: String) có kiểu?  A. `String`  B. `&str`  C. `&[u8]`
**Câu 2.** `&mut str` có cho `h[0] = 'H'` không?  A. Có  B. Không (`E0277`)
**Câu 3.** Để sửa phần tử qua `&mut arr[1..3]`, mảng có cần `mut` không?  A. Có  B. Không
**Câu 4.** String slice có copy dữ liệu không?  A. Có  B. Không, chỉ trỏ vào dữ liệu gốc

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Slice của chuỗi luôn là `&str` |
| 2 | **B** | Không có ranh giới ký tự cố định trong UTF-8 |
| 3 | **A** | Không thì `E0596` |
| 4 | **B** | Chỉ có ptr + len |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| String slice | `&s[a..b]` → `&str`, trỏ vào dữ liệu gốc, index tính bằng **byte** |
| Literal | Cũng là `&str` (2 word, trỏ vào `.rodata`/Flash) |
| `str` vs `[T]` | 2 kiểu nguyên thủy khác nhau, method riêng |
| Sửa qua slice | `&mut [T]`: được (`x[i] = v`) · `&mut str`: không index được, chỉ dùng method giữ UTF-8 |

> 🔑 **Ý quan trọng nhất:** `&str` là **một cái nhìn** (view) vào byte UTF-8 có sẵn: không sở hữu, không copy.

---

## Bài 42: Converting String to Slice and vice versa

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Đổi `String` → `&str` (4 cách) và `&str` → `String` (4 cách)
- Hiểu **deref coercion** ở mức cơ bản
- Biết vì sao tham số hàm nên là **`&str`**

### 1. `String` → `&str`: chỉ **mượn**, không copy
| Cách | Kiểu nhận được |
|---|---|
| `&s[..]` | `&str` |
| `s.as_str()` | `&str` |
| `&s` | `&String`, tự đổi thành `&str` khi cần (deref coercion) |
| `s.as_mut_str()` | `&mut str` (cần `let mut s`) |

**Deref coercion** (tự động "giải tham chiếu" để khớp kiểu): `String` "biết cách" cho mượn nội dung bên trong dưới dạng `str`. Khi bạn đưa `&String` vào chỗ cần `&str`, compiler **tự chuyển**:
```rust
fn print_string(s: &str) { ... }

print_string(&s);          // &String → &str  ✅ (tự động)
print_string(s.as_str());  // &str
print_string("literal");   // &'static str
```

### 2. `&str` → `String`: **cấp phát heap mới và copy**
```rust
let lit = "embedded";
let s1 = lit.to_string();
let s2 = String::from(lit);
let s3 = lit.to_owned();        // bổ sung
let s4: String = lit.into();    // bổ sung
```
Đã chạy thử: `lit` nằm ở vùng read-only, còn `s1` nằm trên **heap**: hai địa chỉ khác nhau, tức là **đã copy**.

### 3. ⭐ Quy tắc vàng: tham số hàm nhận `&str`
| Tham số | Nhận được | Chi phí |
|---|---|---|
| `fn f(s: String)` | Chỉ `String` (lấy luôn quyền sở hữu). Literal phải `.to_string()` | Có thể phải cấp phát |
| `fn f(s: &String)` | Chỉ `&String` | Không nhận literal |
| **`fn f(s: &str)`** ✅ | `&String`, `&str`, literal: **tất cả** | Không cấp phát |

(Đây là lý do ở Bài 26 hàm `parse_string_as_u32(input: String)` buộc test phải viết `.to_string()`.)

🆚 C++: giống `void f(std::string_view s)` thay cho `const std::string&`. C: `void f(const char *s)`.

> 💡 **Embedded:** hàm log/parse trong firmware nên nhận `&str` hoặc `&[u8]`, vì vậy chạy được cả với literal trong Flash lẫn buffer nhận từ UART mà **không cần heap**.

### 4. 💻 Code đầy đủ
📄 [projects/s08_42_string_slice_conversion/src/main.rs](../projects/s08_42_string_slice_conversion/src/main.rs) · chạy: `cargo run -q -p s08_42_string_slice_conversion`
```rust
//! Section 8 - Bài 42: Converting String to Slice and vice versa
//! Chạy: cargo run -q -p s08_42_string_slice_conversion

/// Hàm nhận &str: dùng được cho CẢ String lẫn string literal
fn print_string(s: &str) {
    println!("    print_string nhận: {s:?}");
}

fn main() {
    // ── 1. String → &str ────────────────────────────────────────────
    let mut s = String::from("Hello Rust");

    let a: &str = &s[..]; // cách 1: slice toàn bộ
    let b: &str = s.as_str(); // cách 2: as_str()
    let c: &String = &s; // cách 3: &String (chưa phải &str!)
    println!("[1] &s[..] = {a:?}, s.as_str() = {b:?}, &s = {c:?}");
    println!(
        "[1] kiểu: {} | {} | {}",
        std::any::type_name_of_val(&a),
        std::any::type_name_of_val(&b),
        std::any::type_name_of_val(&c)
    );

    // Deref coercion: truyền &String vào chỗ cần &str → tự chuyển
    print_string(&s); // &String → &str
    print_string(s.as_str());
    print_string("literal"); // &'static str

    // &mut str: cần s là `mut`
    let m: &mut str = s.as_mut_str();
    m.make_ascii_uppercase();
    println!("[1] sau as_mut_str().make_ascii_uppercase(): {s}");

    // ── 2. &str → String (cấp phát heap MỚI, copy nội dung) ─────────
    let lit = "embedded";
    let s1 = lit.to_string();
    let s2 = String::from(lit);
    let s3 = lit.to_owned(); // bổ sung
    let s4: String = lit.into(); // bổ sung
    println!("[2] to_string / from / to_owned / into → {s1}, {s2}, {s3}, {s4}");
    println!(
        "[2] lit @ {:p} (read-only) · s1 @ {:p} (heap) → khác nhau, đã COPY",
        lit.as_ptr(),
        s1.as_ptr()
    );
}
```
**Output:**
```
[1] &s[..] = "Hello Rust", s.as_str() = "Hello Rust", &s = "Hello Rust"
[1] kiểu: &str | &str | &alloc::string::String
    print_string nhận: "Hello Rust"
    print_string nhận: "Hello Rust"
    print_string nhận: "literal"
[1] sau as_mut_str().make_ascii_uppercase(): HELLO RUST
[2] to_string / from / to_owned / into → embedded, embedded, embedded, embedded
[2] lit @ 0x7ff6f1894398 (read-only) · s1 @ 0x1e7d6d72fa0 (heap) → khác nhau, đã COPY
```

### 🏋️ Bài tập
**Bài 1:** sửa hàm sau để gọi được cả `count_vowels("hello")` lẫn `count_vowels(&my_string)`:
```rust
fn count_vowels(s: String) -> usize { s.chars().filter(|c| "aeiou".contains(*c)).count() }
```
- **Lời giải:** đổi tham số thành `s: &str`, thân hàm giữ nguyên. Gọi `count_vowels("hello")` → 2, `count_vowels(&my_string)` → deref coercion.

**Bài 2:** hàm `fn make_greeting(name: &str) -> String` trả `"Hello, <name>!"`.
- **Lời giải:** `fn make_greeting(name: &str) -> String { format!("Hello, {name}!") }`. Nhận `&str` (mượn), trả `String` (dữ liệu mới, người gọi sở hữu).

### ❓ Quiz
**Câu 1.** `s.as_str()` có cấp phát heap không?  A. Có  B. Không
**Câu 2.** `"abc".to_string()` có cấp phát heap không?  A. Có  B. Không
**Câu 3.** Hàm `fn f(s: &str)` có nhận được `&my_string` không?  A. Có (deref coercion)  B. Không
**Câu 4.** `s.as_mut_str()` cần gì?  A. `s` là `mut`  B. Không cần gì

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Chỉ mượn |
| 2 | **A** | Copy literal lên heap |
| 3 | **A** | `&String` → `&str` tự động |
| 4 | **A** | Mượn `&mut` thì biến gốc phải `mut` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `String` → `&str` | `&s[..]`, `s.as_str()`, `&s` (deref coercion): **mượn**, không copy |
| `&str` → `String` | `.to_string()`, `String::from()`, `.to_owned()`, `.into()`: **copy lên heap** |
| Tham số hàm | Nhận **`&str`** để dùng được với mọi loại chuỗi |

> 🔑 **Ý quan trọng nhất:** **nhận `&str`, trả `String`.** Mượn khi chỉ đọc, sở hữu khi tạo dữ liệu mới.

---

## Bài 43: String concatenation

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Nối chuỗi bằng `push_str`, `push`, `+=`, `+`, `format!`
- Hiểu vì sao `s1 + s2` lỗi còn `s1 + &s2` thì được
- Hiểu vì sao sau `s1 + &s2` thì **`s1` bị move**

### 1. `push_str`: nối vào chính `String` đó
```rust
let mut s = String::new();
s.push_str("Good");     // &str
s.push(' ');            // 1 char
s += "morning";         // += &str (bổ sung)
```
Quên `mut` → ⛔ `error[E0596]: cannot borrow 's' as mutable, as it is not declared as mutable`.

### 2. ⭐ Toán tử `+`
```rust
let s1 = String::from("Good ");     // không cần mut
let s2 = String::from("morning");

let s3 = s1 + s2;
// ⛔ error[E0308]: mismatched types — expected `&str`, found `String`
//    help: consider borrowing here: `&s2`

let s3 = s1 + &s2;                  // ✅ "Good morning"
```
**Vì sao?** Phép `+` của `String` được định nghĩa bằng trait:
```rust
impl Add<&str> for String {
    fn add(mut self, other: &str) -> String { self.push_str(other); self }
}
```
| | Vế trái | Vế phải |
|---|---|---|
| Kiểu | **`String`** (lấy luôn quyền sở hữu: `self`) | **`&str`** (chỉ mượn) |
| Sau phép `+` | **Bị move**, nên không dùng lại được | Vẫn dùng được |

`&s2` có kiểu `&String`, được **deref coercion** đổi thành `&str` (Bài 42).

```
s1: [ptr→"Good "]  ──(move vào add)──►  push_str("morning") trên CHÍNH buffer của s1
                                         │
s3: ◄────────────── trả về ──────────────┘  s3 dùng lại heap của s1 (đã chạy thử: cùng địa chỉ)
```
Nhờ dùng lại buffer nên **nhanh**, không cấp phát chuỗi mới (nếu capacity đủ).

```rust
println!("{s1}");
// ⛔ error[E0382]: borrow of moved value: `s1`
//    move occurs because `s1` has type `String`, which does not implement the `Copy` trait
```

**`&str + &str`: không được**
```rust
let x = "Good " + "morning";
// ⛔ error[E0369]: cannot add `&str` to `&str`
//    help: create an owned `String` from a string reference
let x = "Good ".to_owned() + "morning";   // ✅
```
Vế trái phải là `String` (có buffer để nối vào). Hai literal không có heap nào để nối.

### 3. `format!`: tạo String mới, không move ai
```rust
let c = format!("{a}, {b}!");   // a, b vẫn dùng được
```
| Cách | Vế trái bị move? | Cấp phát | Dùng khi |
|---|---|---|---|
| `s.push_str(x)` / `s += x` | Không (cần `mut`) | Dùng lại buffer | Nối dần vào một chuỗi |
| `s1 + &s2` | **Có** | Dùng lại buffer của `s1` | Nối nhanh, không cần `s1` nữa |
| `format!(...)` | Không | **Mới** | Ghép nhiều phần, có định dạng, giữ nguyên bản gốc |

🆚 **So với C:** `strcat(dst, src)`: **bạn** phải chắc `dst` đủ chỗ, sai là **buffer overflow**. Rust: `String` tự lớn lên, không bao giờ tràn.

> 💡 **Embedded:** ghép frame NMEA hoặc lệnh AT: dùng `String::with_capacity(32)` để cấp phát **một lần**. Code mẫu cho thấy capacity giữ nguyên 32/32 sau khi nối 4 phần. Trong `no_std` thì dùng `heapless::String<N>` (`push_str` trả `Err` khi đầy, thay vì tràn như `strcat`).

### 4. 💻 Code đầy đủ
📄 [projects/s08_43_string_concat/src/main.rs](../projects/s08_43_string_concat/src/main.rs) · chạy: `cargo run -q -p s08_43_string_concat`
```rust
//! Section 8 - Bài 43: String concatenation
//! Chạy: cargo run -q -p s08_43_string_concat
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. push_str / push: nối vào CHÍNH String đó (cần mut) ────────
    let mut s = String::new();
    s.push_str("Good");
    s.push(' '); // push 1 char
    s += "morning"; // += &str (bổ sung)
    println!("[1] {s:?}");
    // let s = String::new(); s.push_str("Good");
    //     ⛔ error[E0596]: cannot borrow `s` as mutable, as it is not declared as mutable

    // ── 2. Toán tử +: String + &str ─────────────────────────────────
    let s1 = String::from("Good "); // KHÔNG cần mut
    let s2 = String::from("morning");
    // let s3 = s1 + s2;
    //     ⛔ error[E0308]: mismatched types — expected `&str`, found `String`
    //        help: consider borrowing here: `&s2`
    let heap_s1 = s1.as_ptr();
    let s3 = s1 + &s2; // &String → &str (deref coercion)
    println!("[2] s1 + &s2 = {s3:?}");
    println!(
        "[2] s3 dùng lại buffer heap của s1? {}",
        s3.as_ptr() == heap_s1
    );
    // println!("{s1}");
    //     ⛔ error[E0382]: borrow of moved value: `s1`  (s1 đã bị move vào phép +)
    println!("[2] s2 vẫn dùng được: {s2:?}");

    let s4 = s3 + ", " + "have a nice day" + "!"; // chuỗi nhiều phép +
    println!("[2] {s4:?}");

    // ── 3. &str + &str: không được ──────────────────────────────────
    // let x = "Good " + "morning";
    //     ⛔ error[E0369]: cannot add `&str` to `&str`
    //        help: create an owned `String` from a string reference
    let x = "Good ".to_owned() + "morning";
    println!("[3] \"Good \".to_owned() + \"morning\" = {x:?}");

    // ── 4. format!: tạo String MỚI, không move ai ───────────────────
    let a = String::from("Hello");
    let b = String::from("Rust");
    let c = format!("{a}, {b}!");
    println!("[4] format! = {c:?} · a = {a:?}, b = {b:?} vẫn dùng được");

    // ── 5. Embedded: nối sẵn capacity để tránh cấp phát nhiều lần ───
    let mut frame = String::with_capacity(32);
    let cap_before = frame.capacity();
    for part in ["$GPGGA", ",123519", ",4807.038", ",N"] {
        frame.push_str(part);
    }
    println!(
        "[5] {frame:?} len = {}, capacity trước/sau = {cap_before}/{}",
        frame.len(),
        frame.capacity()
    );
}
```
**Output:**
```
[1] "Good morning"
[2] s1 + &s2 = "Good morning"
[2] s3 dùng lại buffer heap của s1? true
[2] s2 vẫn dùng được: "morning"
[2] "Good morning, have a nice day!"
[3] "Good ".to_owned() + "morning" = "Good morning"
[4] format! = "Hello, Rust!" · a = "Hello", b = "Rust" vẫn dùng được
[5] "$GPGGA,123519,4807.038,N" len = 24, capacity trước/sau = 32/32
```

### 🏋️ Bài tập
**Bài 1:** có `let dev = String::from("sensor"); let id = 7;`. Tạo `"sensor_7.log"` mà **vẫn dùng được `dev`** sau đó.
- **Lời giải:** `let name = format!("{dev}_{id}.log");`. Không dùng `dev + ...` vì sẽ move `dev`.

**Bài 2 (embedded):** ghép lệnh `"AT+CWJAP=\"<ssid>\",\"<pass>\"\r\n"` từ `ssid: &str`, `pass: &str`.
- **Lời giải:**
  ```rust
  fn wifi_cmd(ssid: &str, pass: &str) -> String {
      let mut cmd = String::with_capacity(16 + ssid.len() + pass.len());
      cmd.push_str("AT+CWJAP=\"");
      cmd.push_str(ssid);
      cmd.push_str("\",\"");
      cmd.push_str(pass);
      cmd.push_str("\"\r\n");
      cmd
  }
  ```
  Hoặc một dòng: `format!("AT+CWJAP=\"{ssid}\",\"{pass}\"\r\n")`.

### ❓ Quiz
**Câu 1.** `s1 + s2` (cả hai là `String`) có compile không?  A. Có  B. Không, cần `&s2`
**Câu 2.** Sau `let s3 = s1 + &s2;`, dùng được biến nào?  A. `s1`, `s2`, `s3`  B. `s2`, `s3`
**Câu 3.** `"a" + "b"`?  A. `"ab"`  B. `E0369`
**Câu 4.** Cách nào **không** move chuỗi nào cả?  A. `s1 + &s2`  B. `format!("{s1}{s2}")`
**Câu 5.** `s1` có cần `mut` để làm `s1 + &s2` không?  A. Có  B. Không

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `Add<&str>`: vế phải phải là `&str` |
| 2 | **B** | `s1` bị move vào `add(self, ...)` |
| 3 | **B** | Vế trái phải là `String` |
| 4 | **B** | `format!` chỉ mượn |
| 5 | **B** | `add` nhận `self` theo giá trị, tự sửa bên trong |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `push_str` / `push` / `+=` | Nối vào chính chuỗi (cần `mut`) |
| `String + &str` | Vế trái bị **move** và dùng lại buffer, vế phải chỉ mượn |
| `String + String` | ⛔ `E0308`, viết `&s2` |
| `&str + &str` | ⛔ `E0369`, dùng `.to_owned() + ...` |
| `format!` | Chuỗi mới, không move ai |

> 🔑 **Ý quan trọng nhất:** `+` **lấy luôn** chuỗi bên trái. Muốn giữ nguyên các chuỗi gốc thì dùng `format!`.

---

## Bài 44: String Indexing

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết vì sao `s[0]` không được, và 3 cách thay thế: `chars()`, `as_bytes()`, `into_bytes()`
- Lấy ký tự thứ n an toàn bằng `chars().nth(n)` + `Option`
- Slice chuỗi đúng ranh giới ký tự, tránh panic

### 1. `s[0]`: không được
```rust
let s = String::from("hello");
let c = s[0];
// ⛔ error[E0277]: the type `str` cannot be indexed by `{integer}`
```
Lý do (slide trang 198): UTF-8 có độ dài thay đổi, nên muốn lấy **ký tự thứ N** phải **duyệt từ đầu** (O(n), không phải O(1) như mảng). Còn nếu trả về **byte thứ N** thì có thể chỉ là một mảnh ký tự (`0xE2`), vô nghĩa. Rust chọn **không cho**, buộc bạn nói rõ mình muốn **ký tự** hay **byte**.

### 2. `chars()`: duyệt từng ký tự
```rust
let mut it = s.chars();       // Chars: struct có implement trait Iterator
it.next();                    // Some('h')
it.next();                    // Some('e')
s.chars().nth(1)              // Some('e')
s.chars().nth(100)            // None, KHÔNG panic
```
- **Iterator** giống một "hộp" phát ra từng phần tử mỗi lần gọi `next()`. Hết thì trả `None`.
- `nth(n)` trả **`Option<char>`**: lấy ra bằng `if let`:
  ```rust
  if let Some(c) = s.chars().nth(1) {
      println!("ký tự thứ 1 = '{c}'");
  } else {
      println!("no character");
  }
  ```

### 3. `as_bytes()`: nhìn chuỗi dưới dạng `&[u8]`
```rust
let bytes: &[u8] = s1.as_bytes();   // "hello+∞" → 68 65 6C 6C 6F 2B E2 88 9E
```
- Chỉ là **cái nhìn** (view) chỉ đọc vào cùng vùng nhớ, **không copy, không chuyển đổi**.
- `'+'` = `0x2B`, `'∞'` = 3 byte.

### 4. `into_bytes()`: `String` → `Vec<u8>`, `String` bị move
```rust
let v: Vec<u8> = owned.into_bytes();
println!("{owned}");
// ⛔ error[E0382]: borrow of moved value: `owned`   (`owned` moved due to this method call)
```
| | `as_bytes()` | `into_bytes()` |
|---|---|---|
| Trả về | `&[u8]` (mượn) | `Vec<u8>` (sở hữu) |
| Chuỗi gốc | Vẫn dùng được | **Bị move** |

### 5. Ví dụ chữ Hindi `"कंप्यूटर"` (computer)
```
byte 0:  'क' U+0915   byte 12: 'य' U+092F
byte 3:  'ं' U+0902   byte 15: 'ू' U+0942   ← dấu (combining mark), không phải chữ đứng riêng
byte 6:  'प' U+092A   byte 18: 'ट' U+091F
byte 9:  '्' U+094D   byte 21: 'र' U+0930
→ chars().count() = 8, len() = 24 byte (mỗi char 3 byte)
```
Người đọc chỉ thấy **khoảng 4 "chữ"**, nhưng Rust đếm **8 `char`**, vì một số `char` là **dấu** ghép vào chữ trước. Đơn vị "chữ người thấy" gọi là **grapheme cluster**. Muốn tách grapheme thì dùng crate ngoài `unicode-segmentation` (chỉ nhắc tên).

> Tiếng Việt cũng vậy nếu viết ở dạng tách dấu: `"e" + U+0301` hiện ra `é` (2 `char`).

### 6. Slice: phải đúng **ranh giới ký tự**
```rust
let s1 = String::from("hello+∞");     // ∞ ở byte 6..9
&s1[6..=8]                            // "∞" ✅
&s1[6..8]                             // 💥 panic: end byte index 8 is not a char boundary;
                                      //    it is inside '∞' (bytes 6..9 of string)
s1.is_char_boundary(7)                // false: kiểm tra trước khi cắt
s1.get(6..8)                          // None: cách an toàn, không panic
```
- Chuỗi **toàn ASCII** thì slice ở đâu cũng an toàn (mỗi ký tự 1 byte).
- `char_indices()` cho biết **byte index của từng ký tự** (như bảng Hindi ở trên).

🆚 **So với C:** `s[7]` trong C trả **byte thứ 7**, còn `strncpy(dst, s, 8)` có thể **cắt đôi một ký tự UTF-8**, tạo chuỗi hỏng mà không ai báo. Rust: lỗi compile hoặc panic có thông báo rõ.

> 💡 **Embedded:**
> - Gửi chuỗi ra UART: `as_bytes()`, gửi đúng byte, không copy.
> - Hiển thị lên LCD theo vị trí: **đừng** index text UTF-8 theo byte. Dùng `chars()`, hoặc giữ text ở dạng ASCII.
> - Cắt chuỗi cho vừa màn hình: dùng `char_indices()` để tìm vị trí cắt hợp lệ, hoặc `s.get(..n)` để không panic.

### 7. 💻 Code đầy đủ
📄 [projects/s08_44_string_indexing/src/main.rs](../projects/s08_44_string_indexing/src/main.rs) · chạy: `cargo run -q -p s08_44_string_indexing`
```rust
//! Section 8 - Bài 44: String Indexing
//! Chạy: cargo run -q -p s08_44_string_indexing
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    let s = String::from("hello");

    // ── 1. s[0]: không được ─────────────────────────────────────────
    // let c = s[0];
    //     ⛔ error[E0277]: the type `str` cannot be indexed by `{integer}`

    // ── 2. chars(): iterator lấy từng ký tự ─────────────────────────
    let mut it = s.chars(); // Chars: struct có implement Iterator
    println!(
        "[2] next() = {:?}, {:?}, {:?} ...",
        it.next(),
        it.next(),
        it.next()
    );
    println!("[2] s.chars().nth(1) = {:?}", s.chars().nth(1)); // Some('e')
    if let Some(c) = s.chars().nth(1) {
        println!("[2] ký tự thứ 1 = '{c}'");
    } else {
        println!("[2] no character");
    }
    match s.chars().nth(100) {
        Some(c) => println!("[2] nth(100) = {c}"),
        None => println!("[2] nth(100) = None → không panic"),
    }

    // ── 3. as_bytes(): nhìn chuỗi dưới dạng &[u8] (không copy) ──────
    let s1 = String::from("hello+∞");
    let bytes: &[u8] = s1.as_bytes();
    print!("[3] as_bytes() =");
    for b in bytes {
        print!(" {b:#04X}");
    }
    println!("  ('+' = 0x2B, '∞' = 3 byte)");

    // ── 4. into_bytes(): String → Vec<u8>, String bị move ───────────
    let owned = String::from("abc");
    let v: Vec<u8> = owned.into_bytes();
    println!("[4] into_bytes() = {v:?}");
    // println!("{owned}");
    //     ⛔ error[E0382]: borrow of moved value: `owned`  (`owned` moved due to this method call)

    // ── 5. Chữ Hindi "कंप्यूटर" (computer) ─────────────────────────
    let hindi = "कंप्यूटर";
    println!(
        "[5] {hindi}: {} char, {} byte",
        hindi.chars().count(),
        hindi.len()
    );
    for (i, c) in hindi.char_indices() {
        println!(
            "[5]   byte {i:2}: '{c}' U+{:04X} ({} byte)",
            c as u32,
            c.len_utf8()
        );
    }

    // ── 6. Slice theo byte: phải đúng ranh giới ký tự ───────────────
    println!("[6] &s1[6..=8] = {:?}", &s1[6..=8]); // đúng 3 byte của '∞'
    println!(
        "[6] is_char_boundary(6) = {}, (7) = {}",
        s1.is_char_boundary(6),
        s1.is_char_boundary(7)
    );
    // &s1[6..8] → panic: end byte index 8 is not a char boundary; it is inside '∞' (bytes 6..9 of string)
    println!("[6] s1.get(6..8) = {:?} (an toàn, trả None)", s1.get(6..8));

    let ascii = "FIRMWARE";
    println!(
        "[6] chuỗi ASCII: &ascii[0..4] = {:?} (luôn an toàn)",
        &ascii[0..4]
    );
}
```
**Output:**
```
[2] next() = Some('h'), Some('e'), Some('l') ...
[2] s.chars().nth(1) = Some('e')
[2] ký tự thứ 1 = 'e'
[2] nth(100) = None → không panic
[3] as_bytes() = 0x68 0x65 0x6C 0x6C 0x6F 0x2B 0xE2 0x88 0x9E  ('+' = 0x2B, '∞' = 3 byte)
[4] into_bytes() = [97, 98, 99]
[5] कंप्यूटर: 8 char, 24 byte
[5]   byte  0: 'क' U+0915 (3 byte)
[5]   byte  3: 'ं' U+0902 (3 byte)
[5]   byte  6: 'प' U+092A (3 byte)
[5]   byte  9: '्' U+094D (3 byte)
[5]   byte 12: 'य' U+092F (3 byte)
[5]   byte 15: 'ू' U+0942 (3 byte)
[5]   byte 18: 'ट' U+091F (3 byte)
[5]   byte 21: 'र' U+0930 (3 byte)
[6] &s1[6..=8] = "∞"
[6] is_char_boundary(6) = true, (7) = false
[6] s1.get(6..8) = None (an toàn, trả None)
[6] chuỗi ASCII: &ascii[0..4] = "FIRM" (luôn an toàn)
```

### 🏋️ Bài tập
**Bài 1:** in ký tự **cuối cùng** của `"Việt Nam ∞"`, và **không panic** với chuỗi rỗng.
- **Lời giải:** `match s.chars().last() { Some(c) => println!("{c}"), None => println!("chuỗi rỗng") }` → `'∞'`.

**Bài 2 (embedded):** viết `fn truncate_for_lcd(s: &str, max_bytes: usize) -> &str`, cắt chuỗi sao cho **≤ `max_bytes` byte** mà **không cắt đôi ký tự**.
- **Lời giải:**
  ```rust
  fn truncate_for_lcd(s: &str, max_bytes: usize) -> &str {
      if s.len() <= max_bytes {
          return s;
      }
      let mut end = max_bytes;
      while !s.is_char_boundary(end) {
          end -= 1;                      // lùi về ranh giới ký tự gần nhất
      }
      &s[..end]
  }
  // truncate_for_lcd("hello+∞", 8) == "hello+"   (byte 8 nằm giữa '∞' → lùi về 6)
  ```

### ❓ Quiz
**Câu 1.** `s.chars().nth(100)` với `s = "hello"`?  A. Panic  B. `None`
**Câu 2.** `as_bytes()` có copy dữ liệu không?  A. Có  B. Không
**Câu 3.** Sau `let v = s.into_bytes();`, `s` còn dùng được không?  A. Có  B. Không (`E0382`)
**Câu 4.** `"कंप्यूटर".chars().count()`?  A. 4  B. 8  C. 24
**Câu 5.** `&"hello+∞"[6..8]`?  A. `"∞"`  B. Panic: không phải char boundary
**Câu 6.** Chuỗi toàn ASCII slice ở vị trí bất kỳ có an toàn không?  A. Có  B. Không

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `nth` trả `Option` |
| 2 | **B** | Chỉ là view `&[u8]` |
| 3 | **B** | `into_bytes(self)` lấy luôn quyền sở hữu |
| 4 | **B** | 8 `char` (gồm các dấu). Người đọc thấy ~4 chữ |
| 5 | **B** | Byte 8 nằm giữa `∞` (6..9) |
| 6 | **A** | Mỗi ký tự 1 byte |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `s[i]` | ⛔ `E0277`: phải nói rõ muốn ký tự hay byte |
| Ký tự | `chars()` (iterator) · `chars().nth(i)` → `Option<char>` · `char_indices()` |
| Byte | `as_bytes()` → `&[u8]` (mượn) · `into_bytes()` → `Vec<u8>` (move) |
| Slice | `&s[a..b]` phải đúng ranh giới ký tự, sai thì panic · `is_char_boundary`, `get(a..b)` an toàn |
| Grapheme | 1 "chữ" có thể gồm nhiều `char` → crate `unicode-segmentation` |

> 🔑 **Ý quan trọng nhất:** chuỗi Rust là **byte UTF-8**. Muốn **ký tự** thì dùng `chars()`, muốn **byte** thì dùng `as_bytes()`, và chỉ slice ở **ranh giới ký tự**.

---

## Bài 45: Exercise-diy-7 (Part 1): Kiểm tra mật khẩu bằng TDD

> 📝 Code (trạng thái cuối Part 1): [exercises/s08_45_diy7_password/src/main.rs](../exercises/s08_45_diy7_password/src/main.rs) · Lời giải của khóa: `niekiran-Rust/solutions/exercise-diy-7`
>
> Slide: không tìm thấy trong 3 PDF. Đề lấy từ phần comment ở đầu file lời giải của khóa.

### 🎯 Mục tiêu
- Áp dụng **TDD** (Bài 23) vào một bài thật: liệt kê task → viết test fail → code vừa đủ → refactor
- Dùng `use crate::*;` trong module test
- Nhận ra **cái bẫy** của TDD: test pass nhưng vì lý do sai

### 1. Đề bài
Viết chương trình kiểm tra mật khẩu người dùng nhập. Mật khẩu **mạnh** khi:
1. Có ít nhất 1 chữ thường `[a-z]`
2. Có ít nhất 1 chữ số `[0-9]`
3. Có ít nhất 1 chữ hoa `[A-Z]`
4. Có ít nhất 1 ký tự trong `[$#@]`
5. Dài tối thiểu 6
6. Dài tối đa 12

Output mong muốn:
```
###### Set New Password ######
1. At least 1 letter between [a-z]
...
6. Maximum length of transaction password: 12

Enter New Password: <nhập mật khẩu>
Re-enter New Password: <nhập lại>
Password is Weak/Strong/Do not match
Password change successful/unsuccessful
```

### 2. Bước 0: liệt kê task (chưa phải test case)
```rust
// Tasks to be completed
// 1. take user input
// 2. check the password strength
// 3. match the passwords
// 4. output the status
```
Trong lúc code mà phát hiện thêm task thì bổ sung vào danh sách. Ý tưởng của TDD: **mỗi lần đi một bước nhỏ** và kiểm chứng ngay bằng test, không cần nghĩ trước toàn bộ cấu trúc chương trình.

Bắt đầu bằng task **dễ nhất**: *3. match the passwords*.

### 3. 🔴 RED: test trước, chưa có hàm
```rust
#[cfg(test)]
mod tests {
    #[test]
    fn test_when_both_the_passwords_are_same_function_returns_true() {
        assert_eq!(true, is_password_match());
    }
}
```
`cargo test` (đã chạy thử):
```
error[E0425]: cannot find function `is_password_match` in this scope
error: could not compile `pw` (bin "pw" test) due to 1 previous error
```
Đúng như mong đợi: hàm chưa tồn tại thì không compile được. Đây chính là trạng thái RED.

> 💡 Đặt tên hàm trả về `bool` bắt đầu bằng **`is_`** (`is_password_match`), đọc là hiểu ngay hàm trả lời câu hỏi có/không.

### 4. 🟢 GREEN: code vừa đủ, rồi thêm test buộc phải sửa
Định nghĩa hàm **bên ngoài** `mod tests`, nhận 2 `&str` (chỉ đọc nên mượn là đủ), tạm thời **luôn trả `true`**. Trong module test, thêm `use crate::*;` để thấy được hàm:

```rust
fn is_password_match(passwd_1: &str, passwd_2: &str) -> bool {
    true
}

mod tests {
    use crate::*;     // ⭐ lấy MỌI item ở gốc crate vào scope (thay cho super::super::)
    ...
    #[test]
    fn test_when_both_the_passwords_are_not_same_function_returns_false() {
        assert_eq!(false, is_password_match("abc", "abcd"));
    }
}
```
`cargo test` → test mới **FAIL**, đúng như ý đồ (đã chạy thử):
```
warning: unused variable: `passwd_1`
 --> src\main.rs:3:22
  |
3 | fn is_password_match(passwd_1: &str, passwd_2: &str) -> bool {
  |                      ^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_passwd_1`
  |
warning: unused variable: `passwd_2`
 --> src\main.rs:3:38
  |
3 | fn is_password_match(passwd_1: &str, passwd_2: &str) -> bool {
  |                                      ^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_passwd_2`
running 2 tests
test tests::test_when_both_the_passwords_are_same_function_returns_true ... ok
test tests::test_when_both_the_passwords_are_not_same_function_returns_false ... FAILED
failures:
---- tests::test_when_both_the_passwords_are_not_same_function_returns_false stdout ----
thread 'tests::test_when_both_the_passwords_are_not_same_function_returns_false' (21516) panicked at src\main.rs:18:9:
assertion `left == right` failed
  left: false
 right: true
failures:
    tests::test_when_both_the_passwords_are_not_same_function_returns_false
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
(Có thêm cảnh báo `unused variable: passwd_1`, vì stub chưa dùng tham số.)

| Cú pháp | Nghĩa |
|---|---|
| `use crate::*;` | `crate` = gốc crate hiện tại, `*` = **wildcard** (mọi item). Mỗi module con cần **một dòng riêng** |
| `use super::super::f;` | Đường dẫn tương đối, phải đếm số cấp (Bài 25) |

### 5. 🟢 Code thật, rồi 🔵 Refactor
```rust
// Bản đầu (verbose): pass cả 2 test
fn is_password_match(passwd_1: &str, passwd_2: &str) -> bool {
    if passwd_1 == passwd_2 { true } else { false }
}

// Refactor: phép so sánh bản thân đã là bool. Dòng cuối là expression nên không cần return
fn is_password_match(passwd_1: &str, passwd_2: &str) -> bool {
    passwd_1 == passwd_2
}
```
Giảng viên **comment bản cũ** lại (không xóa ngay), refactor, **chạy lại test**, pass rồi mới dọn code. Task 3 ✅.

### 6. Task 2: `check_password_strength`: bắt đầu bằng các test "weak"
Quy ước: **weak = 0, strong = 1** (sau này sẽ dùng `enum`). Test đầu tiên là trường hợp đơn giản nhất, chuỗi rỗng:
```rust
mod password_strength {
    use crate::*;                       // module mới → lại cần dòng use

    #[test]
    fn test_when_password_is_empty_string_function_returns_weak() {
        assert_eq!(0, check_password_strength(""));
    }
}

fn check_password_strength(password: &str) -> i32 {
    0          // code vừa đủ để pass
}
```
Thêm các test weak khác: chỉ có `a-z`, chỉ có `A-Z`, chỉ có chữ số, độ dài < 6, độ dài > 12.

> 💡 Mẹo TDD của giảng viên: **thiết kế hàm có giá trị trả về** thì mới so được bằng `assert_eq!`.

### 7. ⚠️ Cái bẫy: tất cả test đều PASS, nhưng code chưa làm gì
```
running 8 tests
test tests::password_match::test_when_both_the_passwords_are_not_same_function_returns_false ... ok
test tests::password_match::test_when_both_the_passwords_are_same_function_returns_true ... ok
test tests::password_strength::test_when_password_contains_only_a_to_z_letters_function_returns_weak ... ok
test tests::password_strength::test_when_password_contains_only_digits_function_returns_weak ... ok
test tests::password_strength::test_when_password_is_empty_string_function_returns_weak ... ok
test tests::password_strength::test_when_password_length_is_less_than_6_function_returns_weak ... ok
test tests::password_strength::test_when_password_contains_only_uppercase_letters_function_returns_weak ... ok
test tests::password_strength::test_when_password_length_is_greater_than_12_function_returns_weak ... ok
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
Cả 8 test đều xanh, trong khi `check_password_strength` **luôn trả 0**. Các test chỉ kiểm tra trường hợp "weak", nên một stub trả 0 cũng pass hết. **Test pass vì lý do sai.**

→ Bài học TDD: phải có **ít nhất một test cho chiều ngược lại** (một mật khẩu **mạnh** phải trả `1`), thì mới buộc phải viết logic thật. Đó là việc của Part 2.

### 8. ⚠️ Hai cảnh báo hay gặp (bổ sung, đã chạy thử)
| Code | Cảnh báo |
|---|---|
| `assert_eq!(true, f(..))` | Clippy: `used assert_eq! with a literal bool` → `help: replace it with assert!(..)`. Code trong crate giữ cách viết của bài giảng và thêm `#[allow(clippy::bool_assert_comparison)]` |
| Test tên `..._only_A_to_Z_letters` (như lời giải của khóa) | `function ... should have a snake case name` → đổi thành `a_to_z` hoặc `uppercase` |

### 9. 💻 Code cuối Part 1
```rust
//! Bài 45: Exercise-diy-7 (Part 1) — Kiểm tra mật khẩu bằng TDD
//!
//! Trạng thái code ở CUỐI Part 1:
//!   - is_password_match: xong (đã refactor)
//!   - check_password_strength: mới là stub trả về WEAK (0) — Part 2 sẽ viết logic thật
//!
//! Chạy test: cargo test -p s08_45_diy7_password

// Tasks to be completed
// 1. take user input
// 2. check the password strength      ← Part 1: mới có test "weak"
// 3. match the passwords               ← Part 1: COMPLETED
// 4. output the status

fn main() {
    println!("Part 1 chỉ có logic + test. Chạy: cargo test -p s08_45_diy7_password");
    println!(
        "is_password_match(\"abc\", \"abc\") = {}",
        is_password_match("abc", "abc")
    );
    println!(
        "check_password_strength(\"abc\") = {} (weak = 0, strong = 1)",
        check_password_strength("abc")
    );
}

fn is_password_match(passwd_1: &str, passwd_2: &str) -> bool {
    // Bản đầu (verbose):
    // if passwd_1 == passwd_2 {
    //     true
    // } else {
    //     false
    // }
    passwd_1 == passwd_2 // refactor: phép so sánh đã là bool
}

/// weak = 0, strong = 1
fn check_password_strength(password: &str) -> i32 {
    let _ = password; // Part 1: chưa dùng tới (tránh warning unused variable)
    0 // stub: "code vừa đủ để test pass"
}

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)] // giữ assert_eq!(true/false, ...) như bài giảng
mod tests {
    mod password_match {
        use crate::*; // lấy MỌI item ở gốc crate vào scope (thay cho super::super::)

        #[test]
        fn test_when_both_the_passwords_are_same_function_returns_true() {
            assert_eq!(true, is_password_match("abc", "abc"));
        }

        #[test]
        fn test_when_both_the_passwords_are_not_same_function_returns_false() {
            assert_eq!(false, is_password_match("abc", "abcd"));
        }
    }

    mod password_strength {
        use crate::*;

        // weak = 0, strong = 1
        #[test]
        fn test_when_password_is_empty_string_function_returns_weak() {
            assert_eq!(0, check_password_strength(""));
        }

        #[test]
        fn test_when_password_contains_only_a_to_z_letters_function_returns_weak() {
            assert_eq!(0, check_password_strength("abc"));
        }

        #[test]
        fn test_when_password_contains_only_uppercase_letters_function_returns_weak() {
            assert_eq!(0, check_password_strength("ABC"));
        }

        #[test]
        fn test_when_password_contains_only_digits_function_returns_weak() {
            assert_eq!(0, check_password_strength("123"));
        }

        #[test]
        fn test_when_password_length_is_less_than_6_function_returns_weak() {
            assert_eq!(0, check_password_strength("aB1$"));
        }

        #[test]
        fn test_when_password_length_is_greater_than_12_function_returns_weak() {
            assert_eq!(0, check_password_strength("abcdEF@123456789"));
        }
    }
}
```
Output `cargo run -q -p s08_45_diy7_password`:
```
Part 1 chỉ có logic + test. Chạy: cargo test -p s08_45_diy7_password
is_password_match("abc", "abc") = true
check_password_strength("abc") = 0 (weak = 0, strong = 1)
```

### ❓ Quiz
**Câu 1.** Trong TDD, vì sao viết test cho hàm **chưa tồn tại**?
A. Lỗi đánh máy  B. Đó là bước RED: test fail trước, rồi mới viết code

**Câu 2.** `use crate::*;` đặt trong `mod tests` có tác dụng gì với `mod tests::password_strength`?
A. Có, module con tự thừa hưởng  B. Không: module con phải tự viết `use crate::*;` của riêng nó

**Câu 3.** 6 test "weak" đều pass với `fn check_password_strength(..) -> i32 { 0 }`. Điều đó chứng minh gì?
A. Hàm đúng  B. Chưa chứng minh gì: cần thêm test "strong"

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Lỗi `E0425: cannot find function` chính là RED |
| 2 | **B** | Phạm vi của `use` là module chứa nó, nên giảng viên thêm `use crate::*;` vào module mới |
| 3 | **B** | Test chỉ kiểm tra một chiều thì stub cũng pass |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Quy trình | Liệt kê task → chọn task dễ nhất → 🔴 test → 🟢 code vừa đủ → thêm test buộc phải sửa → 🔵 refactor (chạy lại test) |
| `use crate::*;` | Import mọi item từ gốc crate, mỗi module test cần một dòng riêng |
| Tên hàm | Hàm trả `bool` nên bắt đầu bằng `is_` · tham số chỉ đọc thì nhận `&str` |
| Bẫy | Tất cả test cùng một chiều (toàn weak) → stub vẫn pass → luôn thêm test chiều ngược lại |

---

## Bài 46: Exercise-diy-7 (Part 2): Hoàn thiện kiểm tra mật khẩu

> 📝 Code: [exercises/s08_46_diy7_password_part2/src/main.rs](../exercises/s08_46_diy7_password_part2/src/main.rs) · chạy: `cargo test -p s08_46_diy7_password_part2`

### 🎯 Mục tiêu
- Viết logic thật cho `check_password_strength` bằng cách **tách thành các hàm nhỏ**, mỗi hàm có test riêng
- Duyệt từng ký tự bằng `for ch in password.chars()`, thoát sớm bằng `return`
- Biết các method của `char`: `is_ascii_lowercase`, `is_ascii_uppercase`, `is_ascii_digit`, `is_ascii_alphanumeric`

### 1. Tiêu chí đầy đủ
Mạnh (strong) khi **tất cả** đều đúng:
| # | Điều kiện | Hàm helper |
|---|---|---|
| 1 | Có chữ thường | `is_password_contain_lower_case_letters` |
| 2 | Có chữ hoa | `is_password_contain_upper_case_letters` |
| 3 | Có chữ số | `is_password_contains_digits` |
| 4 | Có ít nhất 1 trong `$#@` | `is_password_contains_allowed_special_chars` |
| 5 | **Không** có ký tự đặc biệt nào khác | `!is_password_contains_not_allowed_special_chars` |
| 6 | Độ dài 6..=12 | `is_password_length_valid` |

### 2. Refactor trung gian: biến "trường hợp xấu nhất"
Giảng viên viết khung logic trước bằng biến, giả định trường hợp tệ nhất:
```rust
fn check_password_strength(password: &str) -> i32 {
    let contains_lower_case_letters = false;
    let contains_upper_case_letters = false;
    let contains_digits = false;
    let contains_allowed_special_chars = false;
    let contains_not_allowed_special_chars = true;   // xấu nhất

    if contains_lower_case_letters && contains_upper_case_letters && contains_digits
        && contains_allowed_special_chars && !contains_not_allowed_special_chars {
        1
    } else {
        0
    }
}
```
Test cũ (toàn weak) **vẫn pass**. Sau đó **lần lượt thay từng biến** bằng một hàm helper được viết theo TDD.

### 3. TDD helper đầu tiên: có chữ thường không?
**🔴 → 🟢 stub:** test `"abc"` → `true`, viết stub `{ true }` → pass.

**🔴 test buộc phải sửa:** `"ABC123"` phải trả `false` → stub fail (đã chạy thử):
```
running 2 tests
test tests::test_when_password_contains_lower_case_letters_function_returns_true ... ok
test tests::test_when_password_does_not_contain_lower_case_letters_function_returns_false ... FAILED
failures:
---- tests::test_when_password_does_not_contain_lower_case_letters_function_returns_false stdout ----
thread 'tests::test_when_password_does_not_contain_lower_case_letters_function_returns_false' (21896) panicked at src\main.rs:19:9:
assertion failed: !is_password_contain_lower_case_letters("ABC123")
failures:
    tests::test_when_password_does_not_contain_lower_case_letters_function_returns_false
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
(Ở đây dùng `assert!(!...)` nên thông báo chỉ in ra biểu thức. Với `assert_eq!(false, ...)` như giảng viên thì sẽ thấy `left`/`right`.)

**🟢 Code thật:**
```rust
fn is_password_contain_lower_case_letters(password: &str) -> bool {
    for ch in password.chars() {      // chars(): "hộp" chứa các ký tự; for lấy lần lượt từng cái
        if ch.is_ascii_lowercase() {
            return true;              // thấy 1 chữ thường là đủ → thoát sớm
        }
    }
    false                             // duyệt hết mà không thấy
}
```
```
"aBC1"   a ──► is_ascii_lowercase? ✅ → return true (không xét B, C, 1)
"ABC123" A ✗  B ✗  C ✗  1 ✗  2 ✗  3 ✗ → hết vòng → false
```

**🔵 Refactor:** thay `let contains_lower_case_letters = false;` bằng lời gọi hàm. Chạy lại test.

> 💡 Bản gọn (dùng closure, học sau): `password.chars().any(|c| c.is_ascii_lowercase())`.

🆚 **So với C:**
```c
bool has_lower(const char *s) {
    for (; *s; s++) if (islower((unsigned char)*s)) return true;   // phải ép unsigned char
    return false;
}
```
Rust không cần ký tự `'\0'` kết thúc chuỗi, và không có bẫy `islower` với `char` âm.

### 4. Chữ hoa: làm y hệt
Test: `"12345A"` → `true`, `"12345abc###"` → `false`. Hàm dùng `is_ascii_uppercase()`.

### 5. Bài tập về nhà của giảng viên: lời giải
Viết **test trước** cho từng hàm, rồi mới viết code:
```rust
fn is_password_contains_digits(password: &str) -> bool {
    for ch in password.chars() {
        if ch.is_ascii_digit() { return true; }
    }
    false
}

fn is_allowed_special_char(ch: char) -> bool {
    ch == '$' || ch == '#' || ch == '@'
}

fn is_password_contains_allowed_special_chars(password: &str) -> bool { /* for + is_allowed_special_char */ }

fn is_password_contains_not_allowed_special_chars(password: &str) -> bool {
    for ch in password.chars() {
        if !ch.is_ascii_alphanumeric() && !is_allowed_special_char(ch) {
            return true;      // vd '_', '!', ' ', 'é'
        }
    }
    false
}

fn is_password_length_valid(password: &str) -> bool {
    (6..=12).contains(&password.len())   // = len >= 6 && len <= 12
}
```
> ⚠️ `.len()` đếm **byte**, không phải số ký tự (Bài 40). Ở đây không sao, vì mật khẩu hợp lệ chỉ gồm ký tự ASCII (1 byte). Mật khẩu có `é` thì đã bị loại ở điều kiện 5.

### 6. Test STRONG: phá cái bẫy của Part 1
```rust
#[test]
fn test_when_password_meets_all_criteria_function_returns_strong() {
    assert_eq!(1, check_password_strength("Abc12$"));
    assert_eq!(1, check_password_strength("Zz9#Zz9@Zz9$"));   // đúng 12 ký tự (biên trên)
}
```
Với stub `{ 0 }` của Part 1, test này **fail ngay**. Giờ thì pass vì đã có logic thật.

### 7. 💻 Code đầy đủ
```rust
//! Bài 46: Exercise-diy-7 (Part 2) — Hoàn thiện check_password_strength bằng TDD
//!
//! Tiêu chí mật khẩu (theo đề):
//!   1. Ít nhất 1 chữ thường [a-z]
//!   2. Ít nhất 1 chữ số [0-9]
//!   3. Ít nhất 1 chữ hoa [A-Z]
//!   4. Ít nhất 1 ký tự trong [$#@]
//!   5. Dài tối thiểu 6
//!   6. Dài tối đa 12
//!
//! Thêm: không chứa ký tự đặc biệt nào KHÁC $#@.
//!
//! Chạy:      cargo run -q -p s08_46_diy7_password_part2
//! Chạy test: cargo test -p s08_46_diy7_password_part2

fn main() {
    // weak = 0, strong = 1
    for pw in ["abc", "Abc123", "Abc12$", "Abc12$_x", "Abcdef12$xyz9"] {
        println!(
            "{pw:<15} → {}",
            if check_password_strength(pw) == 1 {
                "STRONG"
            } else {
                "weak"
            }
        );
    }
    println!(
        "match(\"Abc12$\", \"Abc12$\") = {}",
        is_password_match("Abc12$", "Abc12$")
    );
}

fn is_password_match(passwd_1: &str, passwd_2: &str) -> bool {
    passwd_1 == passwd_2
}

// ── Giảng viên làm trong bài ────────────────────────────────────────

fn is_password_contain_lower_case_letters(password: &str) -> bool {
    for ch in password.chars() {
        // chars(): "hộp" chứa từng ký tự; for lấy lần lượt ra
        if ch.is_ascii_lowercase() {
            return true; // gặp 1 chữ thường là đủ → thoát sớm
        }
    }
    false
    // Cách gọn (closure — học sau): password.chars().any(|c| c.is_ascii_lowercase())
}

fn is_password_contain_upper_case_letters(password: &str) -> bool {
    for ch in password.chars() {
        if ch.is_ascii_uppercase() {
            return true;
        }
    }
    false
}

// ── Bài tập về nhà của giảng viên — lời giải ────────────────────────

fn is_password_contains_digits(password: &str) -> bool {
    for ch in password.chars() {
        if ch.is_ascii_digit() {
            return true;
        }
    }
    false
}

/// Ký tự đặc biệt được phép: $ # @
fn is_allowed_special_char(ch: char) -> bool {
    ch == '$' || ch == '#' || ch == '@'
}

fn is_password_contains_allowed_special_chars(password: &str) -> bool {
    for ch in password.chars() {
        if is_allowed_special_char(ch) {
            return true;
        }
    }
    false
}

/// Có ký tự nào KHÔNG phải chữ/số và cũng KHÔNG phải $#@ không? (vd '_', '!', ' ', 'é')
fn is_password_contains_not_allowed_special_chars(password: &str) -> bool {
    for ch in password.chars() {
        if !ch.is_ascii_alphanumeric() && !is_allowed_special_char(ch) {
            return true;
        }
    }
    false
}

fn is_password_length_valid(password: &str) -> bool {
    // .len() = số BYTE; mọi ký tự hợp lệ ở đây đều là ASCII (1 byte) nên = số ký tự
    (6..=12).contains(&password.len())
}

/// weak = 0, strong = 1
fn check_password_strength(password: &str) -> i32 {
    // Bước refactor trung gian trong bài giảng (dùng biến, giả định trường hợp xấu nhất):
    // let contains_lower_case_letters = false;
    // let contains_upper_case_letters = false;
    // let contains_digits = false;
    // let contains_allowed_special_chars = false;
    // let contains_not_allowed_special_chars = true;
    // → lần lượt thay từng biến bằng lời gọi hàm helper (mỗi hàm có test riêng)
    if is_password_contain_lower_case_letters(password)
        && is_password_contain_upper_case_letters(password)
        && is_password_contains_digits(password)
        && is_password_contains_allowed_special_chars(password)
        && !is_password_contains_not_allowed_special_chars(password)
        && is_password_length_valid(password)
    {
        1
    } else {
        0
    }
}

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)] // giữ assert_eq!(true/false, ...) như bài giảng
mod tests {
    mod password_match {
        use crate::*;

        #[test]
        fn test_when_both_the_passwords_are_same_function_returns_true() {
            assert_eq!(true, is_password_match("abc", "abc"));
        }

        #[test]
        fn test_when_both_the_passwords_are_not_same_function_returns_false() {
            assert_eq!(false, is_password_match("abc", "abcd"));
        }
    }

    mod password_strength {
        use crate::*;

        // ── Part 1: các trường hợp weak ──
        #[test]
        fn test_when_password_is_empty_string_function_returns_weak() {
            assert_eq!(0, check_password_strength(""));
        }

        #[test]
        fn test_when_password_contains_only_a_to_z_letters_function_returns_weak() {
            assert_eq!(0, check_password_strength("abc"));
        }

        #[test]
        fn test_when_password_contains_only_uppercase_letters_function_returns_weak() {
            assert_eq!(0, check_password_strength("ABC"));
        }

        #[test]
        fn test_when_password_contains_only_digits_function_returns_weak() {
            assert_eq!(0, check_password_strength("123"));
        }

        #[test]
        fn test_when_password_length_is_less_than_6_function_returns_weak() {
            assert_eq!(0, check_password_strength("aB1$"));
        }

        #[test]
        fn test_when_password_length_is_greater_than_12_function_returns_weak() {
            assert_eq!(0, check_password_strength("abcdEF@123456789"));
        }

        // ── Part 2: test STRONG — buộc phải có logic thật ──
        #[test]
        fn test_when_password_meets_all_criteria_function_returns_strong() {
            assert_eq!(1, check_password_strength("Abc12$"));
            assert_eq!(1, check_password_strength("Zz9#Zz9@Zz9$")); // đúng 12 ký tự
        }

        #[test]
        fn test_when_password_has_not_allowed_special_char_function_returns_weak() {
            assert_eq!(0, check_password_strength("Abc12$_x"));
        }

        // ── Part 2: helper chữ thường / chữ hoa (giảng viên) ──
        #[test]
        fn test_when_password_contains_lower_case_letters_function_returns_true() {
            assert_eq!(true, is_password_contain_lower_case_letters("abc"));
        }

        #[test]
        fn test_when_password_does_not_contain_lower_case_letters_function_returns_false() {
            assert_eq!(false, is_password_contain_lower_case_letters("ABC123"));
        }

        #[test]
        fn test_when_password_contains_upper_case_letters_function_returns_true() {
            assert_eq!(true, is_password_contain_upper_case_letters("12345A"));
        }

        #[test]
        fn test_when_password_does_not_contain_upper_case_letters_function_returns_false() {
            assert_eq!(false, is_password_contain_upper_case_letters("12345abc###"));
        }

        // ── Bài tập về nhà — lời giải ──
        #[test]
        fn test_digits() {
            assert_eq!(true, is_password_contains_digits("abc1"));
            assert_eq!(false, is_password_contains_digits("abc$"));
        }

        #[test]
        fn test_allowed_special_chars() {
            assert_eq!(true, is_password_contains_allowed_special_chars("ab@c"));
            assert_eq!(false, is_password_contains_allowed_special_chars("abc_1"));
        }

        #[test]
        fn test_not_allowed_special_chars() {
            assert_eq!(
                true,
                is_password_contains_not_allowed_special_chars("12345abc###_")
            );
            assert_eq!(
                false,
                is_password_contains_not_allowed_special_chars("12345abc###")
            );
            assert_eq!(true, is_password_contains_not_allowed_special_chars("ab c")); // dấu cách
        }

        #[test]
        fn test_length() {
            assert_eq!(false, is_password_length_valid("12345")); // 5
            assert_eq!(true, is_password_length_valid("123456")); // 6 (biên dưới)
            assert_eq!(true, is_password_length_valid("123456789012")); // 12 (biên trên)
            assert_eq!(false, is_password_length_valid("1234567890123")); // 13
        }
    }
}
```
Output `cargo run -q -p s08_46_diy7_password_part2`:
```
abc             → weak
Abc123          → weak
Abc12$          → STRONG
Abc12$_x        → weak
Abcdef12$xyz9   → weak
match("Abc12$", "Abc12$") = true
```
Output `cargo test -p s08_46_diy7_password_part2`:
```
running 18 tests
test tests::password_match::test_when_both_the_passwords_are_not_same_function_returns_false ... ok
test tests::password_strength::test_digits ... ok
test tests::password_match::test_when_both_the_passwords_are_same_function_returns_true ... ok
test tests::password_strength::test_not_allowed_special_chars ... ok
test tests::password_strength::test_allowed_special_chars ... ok
test tests::password_strength::test_when_password_contains_lower_case_letters_function_returns_true ... ok
test tests::password_strength::test_when_password_contains_only_a_to_z_letters_function_returns_weak ... ok
test tests::password_strength::test_when_password_contains_only_digits_function_returns_weak ... ok
test tests::password_strength::test_when_password_contains_only_uppercase_letters_function_returns_weak ... ok
test tests::password_strength::test_when_password_contains_upper_case_letters_function_returns_true ... ok
test tests::password_strength::test_length ... ok
test tests::password_strength::test_when_password_does_not_contain_lower_case_letters_function_returns_false ... ok
test tests::password_strength::test_when_password_does_not_contain_upper_case_letters_function_returns_false ... ok
test tests::password_strength::test_when_password_has_not_allowed_special_char_function_returns_weak ... ok
test tests::password_strength::test_when_password_is_empty_string_function_returns_weak ... ok
test tests::password_strength::test_when_password_length_is_greater_than_12_function_returns_weak ... ok
test tests::password_strength::test_when_password_length_is_less_than_6_function_returns_weak ... ok
test tests::password_strength::test_when_password_meets_all_criteria_function_returns_strong ... ok
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### ❓ Quiz
**Câu 1.** `"ABC123".chars().any(|c| c.is_ascii_lowercase())` trả về?
A. `true`  B. `false`

**Câu 2.** Trong `is_password_contain_lower_case_letters`, vì sao `return true` nằm **trong** vòng `for`?
A. Thoát sớm: thấy một chữ thường là đủ kết luận  B. Bắt buộc theo cú pháp

**Câu 3.** `"Abc12$_x"` là strong hay weak?
A. Strong  B. Weak, vì `_` không được phép

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Không có chữ thường |
| 2 | **A** | Không cần xét tiếp các ký tự còn lại |
| 3 | **B** | Đã có trong test `..._not_allowed_special_char_...` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Thiết kế | Một hàm lớn → nhiều helper `is_...` nhỏ, **mỗi helper một nhóm test** |
| Duyệt ký tự | `for ch in s.chars() { if ... { return true; } } false` |
| Method của `char` | `is_ascii_lowercase` / `is_ascii_uppercase` / `is_ascii_digit` / `is_ascii_alphanumeric` |
| Độ dài | `(6..=12).contains(&s.len())`, nhớ `len()` là số **byte** |
| TDD | Phải có test **strong** thì mới buộc viết logic thật |

---

## Bài 47: Exercise-diy-7 (Part 3): In trạng thái

> 📝 Code (chương trình hoàn chỉnh): [exercises/s08_47_diy7_password_part3/src/main.rs](../exercises/s08_47_diy7_password_part3/src/main.rs)

### 🎯 Mục tiêu
- Dùng `continue` để bỏ qua phần còn lại của vòng lặp
- Refactor code lặp lại thành hàm `is_allowed_special_chars(c: char)`
- TDD hàm `print_status`, gặp lỗi `E0106` rồi sửa bằng `&'static str`
- Đọc thông báo `assert_eq!` khi 2 chuỗi khác nhau
- Ghép hoàn chỉnh chương trình: nhập → kiểm tra → in kết quả

### 1. `continue`: bỏ qua, sang vòng kế tiếp
Giảng viên viết hàm kiểm tra ký tự cấm như sau:
```rust
fn is_password_contains_illegal_special_chars(password: &str) -> bool {
    for ch in password.chars() {
        if ch.is_ascii_alphanumeric() || is_allowed_special_chars(ch) {
            continue;          // ký tự hợp lệ → bỏ qua phần dưới, sang ký tự kế tiếp
        }
        return true;           // tới được đây = ký tự không hợp lệ
    }
    false
}
```
| Từ khóa | Rust | C |
|---|---|---|
| `continue` | Sang vòng lặp kế tiếp | Giống hệt |
| `break` | Thoát vòng lặp | Giống hệt |

**Refactor:** điều kiện `ch == '$' || ch == '@' || ch == '#'` xuất hiện ở 2 hàm, nên gom thành `fn is_allowed_special_chars(ch: char) -> bool`. Code lặp lại một lần thì khi sửa dễ sót một chỗ.

Thêm test kiểm tra độ dài, và đánh dấu task *2. check the password strength* ✅.

### 2. Task 4 *output the status*: test trước
```rust
#[test]
fn test_when_passwords_match_and_it_is_strong_print_strong_and_successful() {
    assert_eq!("Password is strong and password change was successful", print_status(1, true));
}
```
Viết hàm trả về chuỗi:
```rust
fn print_status(weak_or_strong: i32, match_status: bool) -> &str { ... }
```
Lỗi (đã chạy thử):
```
error[E0106]: missing lifetime specifier
 --> src\main.rs:3:61
  |
3 | fn print_status(weak_or_strong: i32, match_status: bool) -> &str {
  |                                                             ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from
help: consider using the `'static` lifetime, but this is uncommon unless you're returning a borrowed value from a `const` or a `static`
  |
3 | fn print_status(weak_or_strong: i32, match_status: bool) -> &'static str {
  |                                                              +++++++
help: instead, you are more likely to want to change one of the arguments to be borrowed...
  |
3 | fn print_status(weak_or_strong: &i32, match_status: &bool) -> &str {
```
**Vì sao?** Hàm trả về một **tham chiếu** (`&str`), nhưng compiler hỏi: tham chiếu này **mượn từ đâu, sống bao lâu?** Không có tham số nào là tham chiếu để "mượn theo".

Chuỗi trả về là **string literal**, nằm trong `.rodata` (trên MCU là **flash**) suốt cả chương trình. Vì vậy ghi rõ lifetime **`'static`**:
```rust
fn print_status(weak_or_strong: i32, match_status: bool) -> &'static str {
```
(Lifetime học kỹ sau. Ở đây chỉ cần nhớ: literal thì có lifetime `'static`.)

🆚 **So với C:** `const char *print_status(...) { return "..."; }` hợp lệ vì literal là static. Nhưng C **không phân biệt** được với `return buf;` khi `buf` là mảng local, tức trả về con trỏ treo. Rust **bắt buộc** bạn nói rõ.

### 3. ⚠️ Khi `assert_eq!` so 2 chuỗi khác nhau
Giảng viên gặp lỗi do **viết hoa khác nhau** ("Strong" và "strong"). Chạy lại tình huống này:
```
running 1 test
test tests::test_when_passwords_match_and_it_is_strong_print_strong_and_successful ... FAILED
failures:
---- tests::test_when_passwords_match_and_it_is_strong_print_strong_and_successful stdout ----
thread 'tests::test_when_passwords_match_and_it_is_strong_print_strong_and_successful' (16984) panicked at src\main.rs:14:9:
assertion `left == right` failed
  left: "Password is Strong and password change was successful"
 right: "Password is strong and password change was successful"
failures:
    tests::test_when_passwords_match_and_it_is_strong_print_strong_and_successful
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
`assert_eq!` in **nguyên văn cả hai chuỗi**, nên so từng ký tự là thấy ngay `S` / `s`. Chuỗi so sánh phải **khớp từng ký tự**, kể cả hoa/thường và dấu cách.

### 4. Test weak + match, rồi bài tập: mật khẩu không khớp
**🔴** Thêm test weak, trong khi hàm vẫn luôn trả chuỗi "strong":
```
running 2 tests
test tests::test_when_passwords_match_and_it_is_strong_print_strong_and_successful ... ok
test tests::test_when_weak_passwords_match_print_weak_and_unsuccessful ... FAILED
---- tests::test_when_weak_passwords_match_print_weak_and_unsuccessful stdout ----
thread 'tests::test_when_weak_passwords_match_print_weak_and_unsuccessful' (20092) panicked at src\main.rs:19:9:
assertion `left == right` failed
  left: "Password is weak and password change was unsuccessful"
 right: "Password is strong and password change was successful"
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
**🟢** Thêm `if weak_or_strong == 1 { ... } else { ... }`.

**Bài tập về nhà của giảng viên:** mật khẩu **không khớp** (dù mạnh) thì phải báo *do not match*. **🔴** Với phiên bản if/else ở trên:
```
running 3 tests
test tests::test_when_passwords_match_and_it_is_strong_print_strong_and_successful ... ok
test tests::test_when_weak_passwords_match_print_weak_and_unsuccessful ... ok
test tests::test_when_passwords_do_not_match_print_do_not_match_and_unsuccessful ... FAILED
---- tests::test_when_passwords_do_not_match_print_do_not_match_and_unsuccessful stdout ----
thread 'tests::test_when_passwords_do_not_match_print_do_not_match_and_unsuccessful' (19288) panicked at src\main.rs:29:9:
assertion `left == right` failed
  left: "Passwords do not match and password change was unsuccessful"
 right: "Password is strong and password change was successful"
test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
**🟢 Lời giải:** phải kiểm tra `match_status` **trước**:
```rust
fn print_status(weak_or_strong: i32, match_status: bool) -> &'static str {
    if !match_status {
        "Passwords do not match and password change was unsuccessful"
    } else if weak_or_strong == STRONG {
        "Password is strong and password change was successful"
    } else {
        "Password is weak and password change was unsuccessful"
    }
}
```
```
           match_status?
          ┌─── false ──► "Passwords do not match ... unsuccessful"
  ────────┤
          └─── true ───► weak_or_strong == STRONG?
                          ├─ yes ─► "... strong ... successful"
                          └─ no ──► "... weak ... unsuccessful"
```

### 5. Task 1: nhập liệu, rồi ghép thành chương trình (lời giải)
```rust
fn main() {
    let (passwd, re_entered_passwd) = prompt_passwd_change_message();   // trả về tuple (học sau)
    println!("{}", print_status(
        check_password_strength(&passwd),                     // &String → &str (deref coercion)
        is_password_match(&passwd, &re_entered_passwd),
    ));
}
```
Phần I/O (`prompt_passwd_change_message`, `read_line_trimmed`) giữ **mỏng**, không unit test. Phần logic đã được test kỹ (Bài 26).

> 💡 Tôi đổi số `0`/`1` thành hằng `WEAK`/`STRONG` (refactor bổ sung). Hằng có tên giúp test dễ đọc hơn: `print_status(STRONG, false)`. Khi học `enum` sẽ thay bằng `enum Strength { Weak, Strong }`.

### 6. 💻 Code đầy đủ
```rust
//! Bài 47: Exercise-diy-7 (Part 3) — In trạng thái + chương trình hoàn chỉnh
//!
//! Chạy (nhập 2 dòng: mật khẩu mới, nhập lại):
//!   printf 'Abc12$\nAbc12$\n' | cargo run -q -p s08_47_diy7_password_part3   (bash)
//!   "Abc12`$`nAbc12`$" | cargo run -q -p s08_47_diy7_password_part3          (PowerShell)
//! Chạy test:
//!   cargo test -p s08_47_diy7_password_part3

// Tasks to be completed
// 1. take user input             ← COMPLETED (lời giải, phần cuối bài)
// 2. check the password strength ← COMPLETED
// 3. match the passwords         ← COMPLETED
// 4. output the status           ← COMPLETED

use std::io;

const WEAK: i32 = 0;
const STRONG: i32 = 1;

fn main() {
    let (passwd, re_entered_passwd) = prompt_passwd_change_message();
    println!(
        "{}",
        print_status(
            check_password_strength(&passwd),
            is_password_match(&passwd, &re_entered_passwd)
        )
    );
}

// ── Task 1: nhập liệu (I/O mỏng, không unit test) ───────────────────
fn prompt_passwd_change_message() -> (String, String) {
    println!(
        r"###### Set New Password ######
1. At least 1 letter between [a-z]
2. At least 1 number between [0-9]
3. At least 1 letter between [A-Z]
4. At least 1 character from [$#@]
5. Minimum length of transaction password: 6
6. Maximum length of transaction password: 12
"
    );
    println!("Enter New Password:");
    let passwd = read_line_trimmed();
    println!("Re-enter New Password:");
    let re_entered = read_line_trimmed();
    (passwd, re_entered) // tuple: trả về 2 giá trị (học sau)
}

fn read_line_trimmed() -> String {
    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .expect("Error while reading from stdin");
    line.trim().to_string()
}

// ── Task 3: so khớp ─────────────────────────────────────────────────
fn is_password_match(passwd_1: &str, passwd_2: &str) -> bool {
    passwd_1 == passwd_2
}

// ── Task 2: độ mạnh ─────────────────────────────────────────────────
fn is_password_contain_lower_case_letters(password: &str) -> bool {
    for ch in password.chars() {
        if ch.is_ascii_lowercase() {
            return true;
        }
    }
    false
}

fn is_password_contain_upper_case_letters(password: &str) -> bool {
    for ch in password.chars() {
        if ch.is_ascii_uppercase() {
            return true;
        }
    }
    false
}

fn is_password_contains_digits(password: &str) -> bool {
    for ch in password.chars() {
        if ch.is_ascii_digit() {
            return true;
        }
    }
    false
}

/// Refactor của giảng viên: gom phép so sánh lặp lại vào 1 hàm
fn is_allowed_special_chars(ch: char) -> bool {
    ch == '$' || ch == '@' || ch == '#'
}

fn is_password_contains_allowed_special_chars(password: &str) -> bool {
    for ch in password.chars() {
        if is_allowed_special_chars(ch) {
            return true;
        }
    }
    false
}

fn is_password_contains_illegal_special_chars(password: &str) -> bool {
    for ch in password.chars() {
        if ch.is_ascii_alphanumeric() || is_allowed_special_chars(ch) {
            continue; // ký tự hợp lệ → bỏ qua phần còn lại, sang ký tự kế tiếp
        }
        return true; // tới được đây = ký tự không hợp lệ
    }
    false
}

fn is_password_length_valid(password: &str) -> bool {
    (6..=12).contains(&password.len())
}

fn check_password_strength(password: &str) -> i32 {
    if is_password_contain_lower_case_letters(password)
        && is_password_contain_upper_case_letters(password)
        && is_password_contains_digits(password)
        && is_password_contains_allowed_special_chars(password)
        && !is_password_contains_illegal_special_chars(password)
        && is_password_length_valid(password)
    {
        STRONG
    } else {
        WEAK
    }
}

// ── Task 4: trạng thái ──────────────────────────────────────────────
// fn print_status(weak_or_strong: i32, match_status: bool) -> &str
//   ⛔ error[E0106]: missing lifetime specifier — expected named lifetime parameter
/// Chuỗi trả về là literal → nằm trong .rodata/flash suốt chương trình → &'static str
fn print_status(weak_or_strong: i32, match_status: bool) -> &'static str {
    if !match_status {
        // phải kiểm tra KHỚP trước (bài tập về nhà)
        "Passwords do not match and password change was unsuccessful"
    } else if weak_or_strong == STRONG {
        "Password is strong and password change was successful"
    } else {
        "Password is weak and password change was unsuccessful"
    }
}

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)] // giữ assert_eq!(true/false, ...) như bài giảng
mod tests {
    mod password_match {
        use crate::*;

        #[test]
        fn test_when_both_the_passwords_are_same_function_returns_true() {
            assert_eq!(true, is_password_match("abc", "abc"));
        }

        #[test]
        fn test_when_both_the_passwords_are_not_same_function_returns_false() {
            assert_eq!(false, is_password_match("abc", "abcd"));
        }
    }

    mod password_strength {
        use crate::*;

        #[test]
        fn weak_cases() {
            for pw in [
                "",
                "abc",
                "ABC",
                "123",
                "aB1$",
                "abcdEF@123456789",
                "Abc12$_x",
            ] {
                assert_eq!(WEAK, check_password_strength(pw), "password = {pw:?}");
            }
        }

        #[test]
        fn strong_cases() {
            for pw in ["Abc12$", "Zz9#Zz9@Zz9$"] {
                assert_eq!(STRONG, check_password_strength(pw), "password = {pw:?}");
            }
        }

        #[test]
        fn test_digits() {
            assert_eq!(true, is_password_contains_digits("abc1"));
            assert_eq!(false, is_password_contains_digits("abc$"));
        }

        #[test]
        fn test_allowed_special_chars() {
            assert_eq!(true, is_password_contains_allowed_special_chars("ab@c"));
            assert_eq!(false, is_password_contains_allowed_special_chars("abc_1"));
        }

        #[test]
        fn test_when_password_contains_illegal_special_chars_function_returns_true() {
            assert_eq!(
                true,
                is_password_contains_illegal_special_chars("12345abc###_")
            );
        }

        #[test]
        fn test_when_password_does_not_contain_illegal_special_chars_function_returns_false() {
            assert_eq!(
                false,
                is_password_contains_illegal_special_chars("12345abc###")
            );
        }

        #[test]
        fn test_length() {
            assert_eq!(false, is_password_length_valid("12345"));
            assert_eq!(true, is_password_length_valid("123456"));
            assert_eq!(true, is_password_length_valid("123456789012"));
            assert_eq!(false, is_password_length_valid("1234567890123"));
        }
    }

    mod output_status {
        use crate::*;

        #[test]
        fn test_when_passwords_match_and_it_is_strong_print_strong_and_successful() {
            assert_eq!(
                "Password is strong and password change was successful",
                print_status(STRONG, true)
            );
        }

        #[test]
        fn test_when_weak_passwords_match_print_weak_and_unsuccessful() {
            assert_eq!(
                "Password is weak and password change was unsuccessful",
                print_status(WEAK, true)
            );
        }

        // Bài tập về nhà — lời giải
        #[test]
        fn test_when_passwords_do_not_match_print_do_not_match_and_unsuccessful() {
            assert_eq!(
                "Passwords do not match and password change was unsuccessful",
                print_status(STRONG, false)
            );
            assert_eq!(
                "Passwords do not match and password change was unsuccessful",
                print_status(WEAK, false)
            );
        }
    }
}
```

**Output:** mật khẩu mạnh, nhập lại khớp: `printf 'Abc12$\nAbc12$\n' | cargo run -q -p s08_47_diy7_password_part3`
```
###### Set New Password ######
1. At least 1 letter between [a-z]
2. At least 1 number between [0-9]
3. At least 1 letter between [A-Z]
4. At least 1 character from [$#@]
5. Minimum length of transaction password: 6
6. Maximum length of transaction password: 12

Enter New Password:
Re-enter New Password:
Password is strong and password change was successful
```
Mật khẩu yếu `abc` / `abc` (dòng cuối):
```
Password is weak and password change was unsuccessful
```
Mạnh nhưng nhập lại sai `Abc12$` / `Abc12#` (dòng cuối):
```
Passwords do not match and password change was unsuccessful
```
`cargo test -p s08_47_diy7_password_part3`:
```
running 12 tests
test tests::output_status::test_when_passwords_do_not_match_print_do_not_match_and_unsuccessful ... ok
test tests::output_status::test_when_passwords_match_and_it_is_strong_print_strong_and_successful ... ok
test tests::output_status::test_when_weak_passwords_match_print_weak_and_unsuccessful ... ok
test tests::password_strength::weak_cases ... ok
test tests::password_match::test_when_both_the_passwords_are_same_function_returns_true ... ok
test tests::password_strength::strong_cases ... ok
test tests::password_strength::test_length ... ok
test tests::password_strength::test_allowed_special_chars ... ok
test tests::password_strength::test_when_password_contains_illegal_special_chars_function_returns_true ... ok
test tests::password_match::test_when_both_the_passwords_are_not_same_function_returns_false ... ok
test tests::password_strength::test_digits ... ok
test tests::password_strength::test_when_password_does_not_contain_illegal_special_chars_function_returns_false ... ok
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### ❓ Quiz
**Câu 1.** `fn f() -> &str { "hi" }` có compile không?
A. Có  B. Không: `E0106 missing lifetime specifier`, phải viết `&'static str`

**Câu 2.** Trong `print_status`, vì sao kiểm tra `match_status` trước `weak_or_strong`?
A. Nhanh hơn  B. Không khớp thì phải báo "do not match" bất kể mật khẩu mạnh hay yếu

**Câu 3.** `continue` trong vòng `for` làm gì?
A. Thoát vòng lặp  B. Bỏ qua phần còn lại của vòng hiện tại, sang vòng kế tiếp

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Không có tham số tham chiếu để "mượn theo" (đã chạy thử ở mục 2) |
| 2 | **B** | Đó là test của bài tập về nhà |
| 3 | **B** | Giống C. `break` mới là thoát vòng lặp |

### 📌 Tóm tắt Exercise-diy-7
| Chủ đề | Nhớ gì |
|---|---|
| TDD trọn vòng | Task list → test fail → code vừa đủ → test buộc phải sửa → refactor, lặp lại cho đến khi mọi task ✅ |
| Tách hàm | Mỗi điều kiện là một helper `is_...` có test riêng. Code lặp lại thì gom thành hàm (`is_allowed_special_chars`) |
| `continue` | Bỏ qua phần còn lại của vòng, giống C |
| Trả về literal | `-> &'static str`. Thiếu `'static` thì lỗi `E0106` |
| `assert_eq!` với chuỗi | In nguyên văn hai vế, so được từng ký tự (hoa/thường) |
| Thứ tự điều kiện | Điều kiện "chặn" (không khớp) phải kiểm tra trước |
| Kiến trúc | I/O mỏng ở `main`, logic thuần được test kỹ |

---

## 🏁 Tổng kết Section 8: Strings

| Chủ đề | Nhớ gì |
|---|---|
| 2 loại chuỗi | `&str` (string slice / literal: bất biến, literal nằm trong `.rodata`/flash) · `String` (sở hữu, trên heap, thay đổi được) |
| Bộ nhớ | `String` = 3 word trên stack (ptr, len, capacity) + buffer trên heap · `&str` = 2 word (ptr, len) · **không có ký tự `\0`** kết thúc |
| Tạo | `String::new()` · `String::from("..")` · `"..".to_string()` · `::` gọi associated function, `.` gọi method |
| Move / Clone | `let s2 = s1;` là **move** (s1 vô hiệu) · `.clone()` là deep copy · `i32` thì **copy** |
| UTF-8 | Mỗi ký tự 1–4 byte · `.len()` = số **byte** · `.chars().count()` = số ký tự · ASCII luôn 1 byte |
| Slice chuỗi | `&s[a..b]` theo **byte** · cắt giữa ký tự → panic "not a char boundary" · `str` ≠ `[T]` |
| Chuyển đổi | `String` → `&str`: `&s`, `&s[..]`, `s.as_str()` · `&str` → `String`: `to_string()`, `String::from()` · tham số hàm nên nhận `&str` |
| Nối chuỗi | `s1 + &s2` (s1 bị move, `&s2` là `&str`) · `format!("{s1}{s2}")` (không move) · `push_str`, `push` · `&str + &str` lỗi |
| Indexing | `s[0]` **không được** · dùng `.chars().nth(i)` (→ `Option`), `.as_bytes()` (→ `&[u8]`), `.into_bytes()` (→ `Vec<u8>`, tiêu thụ String) |
| Exercise-diy-7 | TDD từng bước: test → stub → logic · helper `is_password_contain_...` với `chars()` + `is_ascii_*` · `&'static str` khi trả về literal |
| Embedded | Literal `&'static str` nằm trong flash · `no_std` thường không có heap (dùng `heapless::String<N>`) · gửi UART bằng `.as_bytes()` · đừng index text UTF-8 theo byte |

# Section 17: Lifetimes

> ⚠️ Tên section là **tạm đặt** (slide PDF ghi "17) Lifetimes", Bài 115 thuộc phần "18) Const. and Static" trong PDF). Kiểm tra lại tên trên Udemy để sửa cho đúng.
>
> Slide: `rust-part-2-...pdf`, trang 142–171.
>
> Các bài trước đã "chạm" vào lifetime: [Bài 20 `find_biggest_string` (E0106)](section03-variables-datatypes.md#bài-20-writing-a-function-in-rust), Bài 47 (`&'static str`), Bài 73 (`find_biggest_item`). Section này giải thích **tại sao**.

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 109 | Lifetimes | [Bài 109](#bài-109-lifetimes) | [s17_109_lifetime_scope](../projects/s17_109_lifetime_scope/src/main.rs) |
| 110 | Lifetime annotations example | [Bài 110](#bài-110-lifetime-annotations-example) | [s17_110_lifetime_annotations](../projects/s17_110_lifetime_annotations/src/main.rs) |
| 111 | Lifetime elision rules | [Bài 111](#bài-111-lifetime-elision-rules) | [s17_111_lifetime_elision](../projects/s17_111_lifetime_elision/src/main.rs) |
| 112 | Lifetime annotations with structs | [Bài 112](#bài-112-lifetime-annotations-with-structs) | [s17_112_struct_lifetimes](../projects/s17_112_struct_lifetimes/src/main.rs) |
| 113 | Lifetime annotations with structs contd. | [Bài 113](#bài-113-lifetime-annotations-with-structs-contd) | [s17_113_struct_lifetimes_fn](../projects/s17_113_struct_lifetimes_fn/src/main.rs) |
| 114 | Lifetime annotations with struct methods | [Bài 114](#bài-114-lifetime-annotations-with-struct-methods) | [s17_114_struct_method_lifetimes](../projects/s17_114_struct_method_lifetimes/src/main.rs) |
| 115 | Const. and Static variables | [Bài 115](#bài-115-const-and-static-variables) | [s17_115_const_static](../projects/s17_115_const_static/src/main.rs) |

➡️ [Tổng kết Section 17](#-tổng-kết-section-17-lifetimes)

---

## Bài 109: Lifetimes

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Phân biệt **scope** (phạm vi của biến) và **lifetime** (thời gian một reference còn hợp lệ)
- Hiểu lỗi `E0597 ... does not live long enough` và vì sao Rust chặn nó
- Thấy đúng **bug dangling pointer** của C mà lifetime ngăn chặn
- Biết khi nào compiler **cần bạn giúp** (lỗi `E0106`) và cú pháp `'a`

### 1. Scope vs Lifetime
| | Scope | Lifetime |
|---|---|---|
| Áp dụng cho | Mọi **biến** | **Reference** |
| Nghĩa | Vùng code (thường là một khối `{ }`) mà biến **truy cập được** | Khoảng thời gian reference **còn trỏ vào dữ liệu hợp lệ** |
| Với biến thường | Scope = lifetime (sinh ra → chết ở cuối block) | |
| Với reference | Scope có thể **dài hơn**, nhưng lifetime **không được vượt quá** lifetime của referent | |

Ví dụ trong bài giảng (slide trang 143):
```rust
let reference;                 // scope của reference: cả main
{
    let value = 5;             // scope (= lifetime) của value: chỉ trong block
    reference = &value;
}                              // value CHẾT ở đây
println!("{reference}");       // ...nhưng reference vẫn được dùng
// ⛔ error[E0597]: `value` does not live long enough
```
```
dòng                         main ─────────────────────────────────────────►
let reference;               reference (scope)  ████████████████████████████
{ let value = 5;             value              ████████████
  reference = &value;        lifetime(reference)      █████ ← phải nằm TRONG value
}                                                          ✝ value chết
println!("{reference}");                                    ⛔ dùng ở đây = vượt quá
```
- `value`: scope **=** lifetime = block bên trong.
- `reference`: scope là cả `main`, nhưng **lifetime** (thời gian nó được phép dùng) bị **giới hạn bởi `value`**.
- Dùng `reference` sau khi `value` chết → **reference không được sống lâu hơn referent** → lỗi.

**Borrow checker** phân tích việc này **lúc compile**: không tốn gì lúc chạy, không cần **garbage collector** (slide trang 145).

**Các cách sửa** (trong code mẫu): dùng reference **trong** block · cho `value` sống ở ngoài · **copy giá trị** ra thay vì giữ reference.

### 2. 🆚 C: cùng code đó compile được và là UNDEFINED BEHAVIOR
```c
int *reference;
{
    int value = 5;
    reference = &value;
}                              // value hết scope, ô nhớ stack có thể bị tái sử dụng
printf("%d\n", *reference);    // ❌ UB: có thể in 5, in rác, hoặc crash
```
```c
int *make(void) {
    int y = 50;
    return &y;                 // ❌ trả địa chỉ biến local; GCC: "function returns address of local variable" (chỉ warning)
}
```
**Vì sao nguy hiểm:** stack frame của hàm/block được **tái sử dụng** cho lần gọi hàm tiếp theo. Con trỏ vẫn trỏ vào ô nhớ cũ, giờ chứa dữ liệu **của người khác**. Chạy debug thì "có vẻ đúng", bật `-O2` hoặc thêm một lần gọi hàm là sai.

Rust: `fn foo(x: &i32) -> &i32 { let y = 50; &y }` → ⛔ `error[E0515]: cannot return reference to local variable 'y'`.

### 3. NLL: lifetime kết thúc ở lần dùng CUỐI (nhắc lại Bài 29)
```rust
let mut n = 10;
let r = &n;
println!("{r}");   // lần dùng cuối của r → lifetime của r kết thúc
n += 1;            // ✅ không xung đột
```
Lifetime **không** nhất thiết kéo dài tới cuối `{ }`. Nó kéo dài tới **lần dùng cuối** của reference.

### 4. Khi compiler cần bạn giúp: hàm trả về reference
```rust
fn extend_string(original: &mut String, data: &str) -> &str {
    original.push_str(data);
    original
}
// ⛔ error[E0106]: missing lifetime specifier
//    help: this function's return type contains a borrowed value, but the signature
//          does not say whether it is borrowed from `original` or `data`
```
**Lý luận của compiler:**
1. Hàm trả về một **reference**, tức là "mượn" dữ liệu của ai đó.
2. Mượn từ **biến local**? Không được: biến local chết khi hàm kết thúc (`E0515`).
3. Vậy chỉ có thể mượn từ **tham số đầu vào**. Nhưng có **2** tham số reference: `original` hay `data`?
4. Compiler **không đoán** (không đọc thân hàm để đoán), nên **bạn phải ghi rõ** quan hệ giữa lifetime của input và output.

Không có input nào để mượn thì sao? `fn make() -> &i32 { ... }` → `E0106` với gợi ý *"there is no value for it to be borrowed from... return an owned value"*. Tức là nên **trả giá trị sở hữu** (`String`, `i32`) thay vì reference.

### 5. Cú pháp lifetime annotation
- Dấu nháy đơn + tên chữ thường: **`'a`**, `'b`, `'c`... (quy ước), hoặc tên có nghĩa: `'buf`, `'input` (slide trang 144, 151).
- Đặc biệt: **`'static`** = sống suốt chương trình (string literal, `static`, Bài 115) · **`'_`** = lifetime vô danh.

Teaser (đầy đủ ở Bài 110):
```rust
fn extend_string<'a>(original: &'a mut String, data: &str) -> &'a str
//                ↑ "kết quả mượn từ original, sống không lâu hơn original"
```

### 6. 💡 Embedded: DMA trỏ vào buffer trên stack
**Bug kinh điển trong firmware C:**
```c
void send_frame(void) {
    uint8_t tx_buf[64];                 // buffer trên STACK
    fill(tx_buf);
    HAL_UART_Transmit_DMA(&huart1, tx_buf, 64);   // DMA chạy NỀN, giữ con trỏ tới tx_buf
}                                       // ❌ hàm return → tx_buf chết, DMA vẫn đang đọc!
                                        //    → gửi rác, hoặc đè lên stack của hàm khác
```
Rust: nếu driver DMA giữ `&'buf [u8]` (xem Bài tập 2), compiler **từ chối** khi DMA sống lâu hơn buffer:
```
error[E0597]: `tx_buf` does not live long enough
```
Buffer phải sống lâu hơn DMA. Buffer **sống suốt chương trình** thì dùng `'static` (vd `static` hoặc `Box::leak`, Bài 115). Các HAL embedded của Rust thường đòi `&'static mut [u8]` cho DMA chính vì lý do này.

### 7. 💻 Code đầy đủ
📄 [projects/s17_109_lifetime_scope/src/main.rs](../projects/s17_109_lifetime_scope/src/main.rs) · chạy: `cargo run -q -p s17_109_lifetime_scope`

```rust
//! Section 17 - Bài 109: Lifetimes — scope vs lifetime
//! Chạy: cargo run -q -p s17_109_lifetime_scope
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Scope vs lifetime: reference không được sống lâu hơn referent ─
    // let reference;
    // {
    //     let value = 5;
    //     reference = &value;
    // }                          // value chết ở đây
    // println!("{reference}");   // ...nhưng reference vẫn được dùng
    //     ⛔ error[E0597]: `value` does not live long enough

    // ✅ Sửa 1: dùng reference TRONG lúc value còn sống
    let reference;
    {
        let value = 5;
        reference = &value;
        println!("[1] trong block: reference = {reference}");
    }

    // ✅ Sửa 2: cho value sống lâu hơn (đưa ra ngoài block)
    let value = 5;
    let reference = &value;
    {
        println!("[1] value sống ở main: reference = {reference}");
    }

    // ✅ Sửa 3: copy GIÁ TRỊ ra (không giữ reference)
    let copied;
    {
        let value = 5;
        copied = value; // i32 là Copy
    }
    println!("[1] copy giá trị ra ngoài: {copied}");

    // ── 2. NLL: lifetime của reference kết thúc ở lần dùng cuối (Bài 29) ─
    let mut n = 10;
    let r = &n;
    println!("[2] r = {r}"); // lần dùng cuối của r
    n += 1; // ✅ OK: r đã "hết hạn"
    println!("[2] n = {n}");

    // ── 3. Hàm trả về reference: phải "mượn" từ tham số ─────────────
    // fn extend_string(original: &mut String, data: &str) -> &str
    //     ⛔ error[E0106]: missing lifetime specifier
    //        help: this function's return type contains a borrowed value, but the
    //        signature does not say whether it is borrowed from `original` or `data`
    // (sửa ở Bài 110)

    // fn make() -> &i32 { let y = 50; &y }
    //     ⛔ error[E0106]: missing lifetime specifier
    //        help: ... but there is no value for it to be borrowed from
    // fn foo(x: &i32) -> &i32 { let y = 50; &y }
    //     ⛔ error[E0515]: cannot return reference to local variable `y`
    println!(
        "[3] first_byte(&[0xAA, 0xBB]) = {:#04X}",
        first_byte(&[0xAA, 0xBB])
    );

    // ── 4. Trả về giá trị SỞ HỮU thay vì reference ──────────────────
    println!("[4] make_owned() = {}", make_owned());
}

/// Một input reference → output mượn từ nó (compiler tự hiểu, Bài 111)
fn first_byte(buf: &[u8]) -> &u8 {
    &buf[0]
}

/// Không có gì để mượn → trả giá trị sở hữu (String), không trả &str
fn make_owned() -> String {
    String::from("owned")
}
```

**Output:**
```
[1] trong block: reference = 5
[1] value sống ở main: reference = 5
[1] copy giá trị ra ngoài: 5
[2] r = 10
[2] n = 11
[3] first_byte(&[0xAA, 0xBB]) = 0xAA
[4] make_owned() = owned
```

### 🏋️ Bài tập
**Bài 1:** sửa đoạn sau để compile, **không** đưa `a` ra ngoài block, mà vẫn dùng được kết quả (độ dài chuỗi) ở ngoài:
```rust
let r;
{
    let a = String::from("sensor");
    r = &a;
}
println!("{}", r.len());
```

**Bài 2 (embedded):** viết `struct Dma<'buf> { buf: &'buf [u8] }` với `fn start(buf: &'buf [u8]) -> Self` và `fn transferred(&self) -> usize`. Cho DMA "chạy" với buffer khai báo ở scope ngoài.

**Lời giải** (đã chạy):
```rust
/// Bài 2 (embedded): "DMA" giữ reference tới buffer trong suốt quá trình truyền
struct Dma<'buf> {
    buf: &'buf [u8],
}
impl<'buf> Dma<'buf> {
    fn start(buf: &'buf [u8]) -> Self {
        Dma { buf }
    }
    fn transferred(&self) -> usize {
        self.buf.len()
    }
}

fn main() {
    // Bài 1: bản đã sửa — dùng reference trong lúc referent còn sống
    let longest_len;
    {
        let a = String::from("sensor");
        let r = &a;
        longest_len = r.len(); // lấy GIÁ TRỊ (usize) ra, không giữ reference
    }
    println!("[B1] longest_len = {longest_len}");

    // Bài 2: buffer phải sống lâu hơn DMA
    let tx_buf = [0x01_u8, 0x02, 0x03, 0x04];
    let dma;
    {
        dma = Dma::start(&tx_buf); // tx_buf ở scope ngoài → OK
    }
    println!("[B2] DMA đã truyền {} byte", dma.transferred());
}
```
Output:
```
[B1] longest_len = 6
[B2] DMA đã truyền 4 byte
```
- Bài 1: lấy **giá trị** `usize` ra (Copy) thay vì giữ reference.
- Bài 2: nếu đưa `tx_buf` vào trong block còn `dma` dùng ở ngoài → ⛔ `error[E0597]: 'tx_buf' does not live long enough` (đã chạy thử). Đúng là bug DMA của C ở mục 6, nhưng bị bắt **lúc compile**.

### ❓ Quiz
**Câu 1.** Lifetime là khái niệm áp dụng chủ yếu cho?
A. Mọi biến  B. Reference

**Câu 2.** Đoạn ở mục 1 lỗi gì?
A. `E0106`  B. `E0597 'value' does not live long enough`  C. `E0515`

**Câu 3.** Code C tương đương (dùng con trỏ sau khi block kết thúc)?
A. Lỗi compile  B. Compile được, là undefined behavior

**Câu 4.** Kiểm tra lifetime tốn chi phí lúc chạy không?
A. Có  B. Không, kiểm tra lúc compile

**Câu 5.** Vì sao `extend_string` (không annotation) lỗi `E0106`?
A. Thiếu `mut`  B. Có 2 input reference, compiler không biết output mượn từ cái nào

**Câu 6.** `fn f(x: &i32) -> &i32 { let y = 1; &y }` lỗi gì?
A. `E0515: cannot return reference to local variable`  B. Không lỗi

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Lifetime = thời gian reference còn hợp lệ |
| 2 | **B** | Referent chết trước reference |
| 3 | **B** | Đây chính là dangling pointer |
| 4 | **B** | Borrow checker chạy lúc compile |
| 5 | **B** | Phải ghi rõ quan hệ lifetime |
| 6 | **A** | Biến local chết khi hàm return |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Scope | Vùng code biến truy cập được |
| Lifetime | Thời gian reference hợp lệ: **không vượt quá referent** |
| `E0597` | Referent chết trước khi reference được dùng xong |
| `E0515` | Trả reference tới biến local |
| `E0106` | Hàm trả reference nhưng compiler không biết mượn từ input nào |
| Cú pháp | `'a`, `'buf`, `'static`, `'_` |
| Chi phí | 0 lúc chạy, không GC |

> 🔑 **Ý quan trọng nhất:** **reference không bao giờ được sống lâu hơn dữ liệu nó trỏ tới**. C để bạn tự nhớ quy tắc này (và trả giá bằng UB). Rust kiểm tra nó lúc compile.

---

## Bài 110: Lifetime annotations example

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Viết lifetime annotation trong chữ ký hàm: `fn f<'a>(x: &'a T) -> &'a T`
- Hiểu annotation **mô tả quan hệ**, không **thay đổi** lifetime thật
- Biết lifetime chung `'a` = **phần giao** (cái ngắn hơn) của các đối số
- Đọc được các lỗi `E0106`, `E0621`, `E0515`, "lifetime may not live long enough", `E0597`
- Sửa xong `extend_string` của Bài 109

### 1. Cú pháp
| Viết | Nghĩa |
|---|---|
| `'a`, `'b`, `'xyz` | Lifetime có tên |
| `'_` | Lifetime vô danh (để compiler tự gán) |
| `'static` | Suốt chương trình |
| `&'a T` / `&'a mut T` | Reference có lifetime `'a` (annotation đặt **ngay sau `&`**) |
| `fn f<'a, 'b>(...)` | **Khai báo** lifetime trong danh sách generic `< >`, giống `<T>` |

Dùng trong: chữ ký hàm, định nghĩa struct có field là reference (Bài 112), `impl` (Bài 114)...

> Annotation **không làm dữ liệu sống lâu hơn**. Nó chỉ là **hợp đồng** cho compiler kiểm tra: "kết quả mượn từ tham số này".

### 2. Một input reference → không cần annotation
```rust
fn foo(x: &i32) -> &i32 { x }       // ✅ chỉ có 1 nguồn để mượn → không mơ hồ
```
Compiler tự hiểu output mượn từ `x` (**elision rule 2**, chi tiết ở Bài 111).

| Thân hàm | Kết quả |
|---|---|
| `x` | ✅ |
| `let y = 50; &y` | ⛔ `error[E0515]: cannot return reference to local variable 'y'` |
| `&50` | ✅ literal được "nâng" thành **`'static`** (nằm trong vùng read-only của binary): `fn literal() -> &'static i32 { &50 }` |

### 3. Hai input → phải ghi rõ
```rust
fn bar(x: &i32, y: &i32) -> &i32 { x }
// ⛔ error[E0106]: missing lifetime specifier
//    help: ... the signature does not say whether it is borrowed from `x` or `y`
```
**Vì sao không tự đọc thân hàm** (thấy trả `x`)? Vì **chữ ký là hợp đồng API**:
- Người gọi chỉ cần đọc **chữ ký** là biết cách dùng kết quả an toàn, không phải đọc code bên trong.
- Sửa thân hàm (vd đổi sang trả `y`) **không được âm thầm** làm hỏng code của người gọi.

**Sửa:**
```rust
fn bar<'a>(x: &'a i32, y: &i32) -> &'a i32 { x }
//     ①    ②                     ③
// ① khai báo 'a  ② x có lifetime 'a  ③ kết quả có lifetime 'a
// → "kết quả không sống lâu hơn x"
```
Trả `y` với chữ ký đó: ⛔ `error[E0621]: explicit lifetime required in the type of 'y'` (help: add explicit lifetime `'a` to the type of `y`). Nếu hàm luôn trả `y` thì chuyển annotation sang `y`.

### 4. ⭐ Có thể trả x HOẶC y → lifetime CHUNG
```rust
fn find_smallest_number<'a>(x: &'a i32, y: &'a i32) -> &'a i32 {
    if x < y { x } else { y }
}
```
Thử dùng 2 lifetime khác nhau:
```rust
fn find_smallest_number<'a, 'b>(x: &'a i32, y: &'b i32) -> &'a i32 { if x < y { x } else { y } }
// ⛔ error: lifetime may not live long enough
//    function was supposed to return data with lifetime `'a` but it is returning data with lifetime `'b`
```
Và **một reference không có 2 lifetime**: `&'a 'b i32` → ⛔ `error: expected type, found lifetime`.

**`'a` chung nghĩa là gì?** Khi gọi hàm, compiler chọn `'a` = **phần GIAO** của lifetime các đối số, tức là **cái ngắn hơn**:
```
main:       ───────────────────────────────────────────────►
i           ██████████████████████████████████████████████   (cả main)
{  j        ░░░░░░░░░███████████░░░░░░░░░░░░░░░░░░░░░░░░░░   (chỉ trong block)
   'a                ███████████  ← phần giao = lifetime của j
}
result dùng ở đây:                       ⛔ vượt quá 'a
```
```rust
let i = 10;
let result;
{
    let j = 20;
    result = find_smallest_number(&i, &j);
}
println!("{result}");
// ⛔ error[E0597]: `j` does not live long enough
```
Dù **thực tế** kết quả là `&i` (10 < 20), compiler chỉ dựa vào **chữ ký**: kết quả có thể là `&j`, nên coi như sống bằng `j`.

**Bảng: chữ ký → kết quả mượn từ đâu**
| Chữ ký | Kết quả gắn với | `result` dùng ngoài block (j trong block)? |
|---|---|---|
| `<'a>(x: &'a, y: &'a) -> &'a` | Cả hai (cái ngắn hơn) | ⛔ `E0597` |
| `<'a, 'b>(x: &'a, y: &'b) -> &'a` (luôn trả x) | Chỉ `x` (= `i`) | ✅ |
| `<'a, 'b>(x: &'a, y: &'b) -> &'b` (luôn trả y) | Chỉ `y` (= `j`) | ⛔ `E0597` (đã chạy thử) |

### 5. Sửa `extend_string` (Bài 109)
```rust
fn extend_string<'a>(original: &'a mut String, data: &str) -> &'a str {
    original.push_str(data);
    original           // &'a mut String → &'a str (mượn lại ở dạng chỉ đọc)
}
// main: let result = extend_string(&mut s1, &s2); println!("{result}");  → helloworld
```
- Kết quả mượn từ `original`, nên chỉ `original` cần `'a`. `data` không liên quan.
- Slide trang 149 ghi `data: &'a str`: cũng chạy, nhưng **chặt hơn cần thiết** (bắt `data` sống lâu bằng kết quả).
- Có thể trả `&'a String` thay vì `&'a str`.

> 📖 `rustc --explain E0106` có giải thích kèm các **quy tắc elision**: nếu có đúng một input lifetime thì nó được gán cho output (Bài 111).

### 6. 🆚 C và 💡 Embedded
C không có cách diễn đạt "kết quả trỏ vào tham số nào", chỉ có comment:
```c
/* Returns pointer into `frame`. Valid while frame is valid. Do NOT free frame before use. */
const uint8_t *get_frame_payload(const uint8_t *frame, size_t len);
```
Rust biến comment đó thành **chữ ký được kiểm tra**:
```rust
fn get_frame_payload<'a>(frame: &'a [u8]) -> &'a [u8] {
    &frame[2..frame.len() - 1]     // zero-copy: payload là slice NẰM TRONG buffer RX
}
```
Parse frame UART/CAN/BLE **không copy**, và compiler đảm bảo **không dùng payload sau khi buffer RX bị ghi đè hay giải phóng**. Ví dụ: buffer là `&mut` của DMA, đang bị mượn đọc thì không ai ghi vào được (Bài 29).

### 7. 💻 Code đầy đủ
📄 [projects/s17_110_lifetime_annotations/src/main.rs](../projects/s17_110_lifetime_annotations/src/main.rs) · chạy: `cargo run -q -p s17_110_lifetime_annotations`

```rust
//! Section 17 - Bài 110: Lifetime annotations example
//! Chạy: cargo run -q -p s17_110_lifetime_annotations
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── 1. Một input reference → không cần annotation ───────────────────
fn foo(x: &i32) -> &i32 {
    x
    // let y = 50; &y
    //     ⛔ error[E0515]: cannot return reference to local variable `y`
}

/// Literal được "nâng" thành 'static (nằm trong vùng read-only của binary)
fn literal() -> &'static i32 {
    &50
}

// ── 2. Hai input → phải chỉ rõ output mượn từ ai ────────────────────
// fn bar(x: &i32, y: &i32) -> &i32 { x }
//     ⛔ error[E0106]: missing lifetime specifier
//        help: ... the signature does not say whether it is borrowed from `x` or `y`
fn bar<'a>(x: &'a i32, _y: &i32) -> &'a i32 {
    x
    // y
    //     ⛔ error[E0621]: explicit lifetime required in the type of `y`
}

// ── 3. Có thể trả x HOẶC y → cần lifetime CHUNG ─────────────────────
fn find_smallest_number<'a>(x: &'a i32, y: &'a i32) -> &'a i32 {
    if x < y { x } else { y }
}
// fn find_smallest_number<'a, 'b>(x: &'a i32, y: &'b i32) -> &'a i32 { if x < y { x } else { y } }
//     ⛔ error: lifetime may not live long enough
//        function was supposed to return data with lifetime `'a` but it is returning data with lifetime `'b`
// fn f<'a, 'b>(x: &'a 'b i32)
//     ⛔ error: expected type, found lifetime   (một reference chỉ có MỘT lifetime)

/// Luôn trả x → output chỉ gắn với 'a
#[allow(clippy::needless_lifetimes)] // ghi rõ 'a, 'b để minh họa (clippy: 'b có thể bỏ)
fn first<'a, 'b>(x: &'a i32, _y: &'b i32) -> &'a i32 {
    x
}

// ── 4. Sửa extend_string (Bài 109) ──────────────────────────────────
fn extend_string<'a>(original: &'a mut String, data: &str) -> &'a str {
    original.push_str(data);
    original // &'a mut String → &'a str (reborrow, chỉ đọc)
}

// ── 5. Embedded: zero-copy — payload là slice NẰM TRONG buffer RX ───
/// frame = [header 2 byte | payload ... | checksum 1 byte]
#[allow(clippy::needless_lifetimes)] // ghi rõ để thấy payload gắn với frame (elision cũng tự hiểu)
fn get_frame_payload<'a>(frame: &'a [u8]) -> &'a [u8] {
    &frame[2..frame.len() - 1]
}

fn main() {
    println!("[1] foo(&7) = {}, literal() = {}", foo(&7), literal());
    println!("[2] bar(&1, &2) = {}", bar(&1, &2));

    // ── 3. 'a chung = phần GIAO của 2 lifetime (cái ngắn hơn) ───────
    let i = 10;
    {
        let j = 20;
        let result = find_smallest_number(&i, &j); // dùng TRONG block: OK
        println!("[3] find_smallest_number(10, 20) = {result} (dùng trong block)");
    }
    // let result;
    // {
    //     let j = 20;
    //     result = find_smallest_number(&i, &j);
    // }
    // println!("{result}");
    //     ⛔ error[E0597]: `j` does not live long enough

    let result;
    {
        let j = 20;
        result = first(&i, &j); // output chỉ gắn với i → được dùng ngoài block
    }
    println!("[3] first(&i, &j) dùng ngoài block = {result}");

    // ── 4 ──
    let mut s1 = String::from("hello");
    let s2 = String::from("world");
    let result = extend_string(&mut s1, &s2);
    println!("[4] extend_string = {result}");

    // ── 5 ──
    let rx_buf = [0xAA, 0x55, 0x01, 0x02, 0x03, 0x00];
    let payload = get_frame_payload(&rx_buf);
    println!("[5] payload = {payload:02X?} (trỏ vào rx_buf, không copy)");
}
```

**Output:**
```
[1] foo(&7) = 7, literal() = 50
[2] bar(&1, &2) = 1
[3] find_smallest_number(10, 20) = 10 (dùng trong block)
[3] first(&i, &j) dùng ngoài block = 10
[4] extend_string = helloworld
[5] payload = [01, 02, 03] (trỏ vào rx_buf, không copy)
```

### 🏋️ Bài tập
**Bài 1:** viết `longest(a: &str, b: &str) -> &str` trả chuỗi dài hơn.

**Bài 2:** viết `pick(primary: &str, fallback: &str) -> &str` **luôn** trả `primary`. Chứng minh kết quả dùng được dù `fallback` đã chết.

**Bài 3 (embedded):** `split_header(frame: &[u8]) -> (&[u8], &[u8])` tách 2 byte header. Có cần annotation không?

**Lời giải** (đã chạy):
```rust
/// Bài 1: chuỗi dài hơn — có thể trả 1 trong 2 → lifetime chung
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}
/// Bài 2: luôn trả `primary` → chỉ gắn với primary
fn pick<'a>(primary: &'a str, _fallback: &str) -> &'a str {
    primary
}
/// Bài 3 (embedded): tách header/payload — cả 2 đều mượn từ frame
fn split_header(frame: &[u8]) -> (&[u8], &[u8]) {
    frame.split_at(2)
}

fn main() {
    println!("[B1] {}", longest("ESP32", "nRF52840"));
    let p;
    {
        let fallback = String::from("default");
        p = pick("user.cfg", &fallback);
    }
    println!("[B2] {p} (dùng được dù fallback đã chết)");
    let frame = [0xAA, 0x55, 0x10, 0x20];
    let (h, d) = split_header(&frame);
    println!("[B3] header = {h:02X?}, data = {d:02X?}");
}
```
Output:
```
[B1] nRF52840
[B2] user.cfg (dùng được dù fallback đã chết)
[B3] header = [AA, 55], data = [10, 20]
```
- Bài 1: trả 1 trong 2, nên cần `'a` chung.
- Bài 2: chỉ `primary` có `'a`, nên `fallback` chết không ảnh hưởng.
- Bài 3: **không cần**: 1 input lifetime → gán cho **cả 2** output trong tuple (rule 2).

### ❓ Quiz
**Câu 1.** `fn f(x: &i32) -> &i32` cần annotation không?
A. Cần  B. Không (1 input)

**Câu 2.** Annotation `'a` có làm dữ liệu sống lâu hơn không?
A. Có  B. Không, chỉ mô tả quan hệ để compiler kiểm tra

**Câu 3.** `fn bar<'a>(x: &'a i32, y: &i32) -> &'a i32 { y }` lỗi gì?
A. `E0106`  B. `E0621 explicit lifetime required in the type of 'y'`

**Câu 4.** Với `<'a>(x: &'a, y: &'a) -> &'a`, `'a` khi gọi là?
A. Lifetime dài hơn  B. Lifetime ngắn hơn (phần giao)

**Câu 5.** `&'a 'b i32` có hợp lệ không?
A. Có  B. Không: `expected type, found lifetime`

**Câu 6.** Vì sao Rust không suy ra lifetime từ thân hàm?
A. Không đủ thông minh  B. Chữ ký là hợp đồng API, người gọi chỉ cần đọc chữ ký

**Câu 7.** `fn f() -> &'static i32 { &50 }` có compile không?
A. Có (literal được promote thành `'static`)  B. Không

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Elision rule 2 |
| 2 | **B** | Annotation là mô tả, không phải lệnh |
| 3 | **B** | `y` không được hứa sống bằng `'a` |
| 4 | **B** | Thí nghiệm ở mục 4: `E0597` với `j` |
| 5 | **B** | Mỗi reference đúng một lifetime |
| 6 | **B** | Sửa thân hàm không được âm thầm phá code của người gọi |
| 7 | **A** | Đã chạy: in `50` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Cú pháp | `fn f<'a>(x: &'a T) -> &'a T` · `&'a mut T` · `'static` · `'_` |
| Ý nghĩa | "Kết quả không sống lâu hơn tham số mang `'a`", là hợp đồng, không đổi lifetime thật |
| 1 input | Không cần annotation |
| ≥ 2 input | Ghi rõ output gắn với ai · trả 1 trong 2 → `'a` chung = cái ngắn hơn |
| Lỗi | `E0106` thiếu · `E0621` trả nhầm tham số · "may not live long enough" · `E0597` dùng quá hạn |
| Embedded | `fn payload<'a>(frame: &'a [u8]) -> &'a [u8]`: parse zero-copy an toàn |

> 🔑 **Ý quan trọng nhất:** lifetime annotation **không làm gì lúc chạy**. Nó là **lời hứa trong chữ ký**: "kết quả trỏ vào dữ liệu của tham số này", và compiler kiểm tra lời hứa đó ở cả **bên trong hàm** lẫn **chỗ gọi**.

---

## Bài 111: Lifetime elision rules

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu **elision** là gì: bộ quy tắc **compiler** dùng để tự điền lifetime
- Phân biệt **input lifetime** và **output lifetime**
- Thuộc **3 quy tắc elision** và áp dụng được cho từng chữ ký
- Hiểu vì sao `find_biggest_item(&[&str])` (Bài 73) lỗi dù "chỉ có 1 tham số"
- Biết khác biệt giữa **gắn kết quả với mảng** và **gắn với phần tử**

### 1. Elision là gì?
- **Lifetime elision** = các quy tắc mà **compiler** áp dụng để **bỏ qua** (tự điền) annotation trong những trường hợp phổ biến, giúp code gọn (slide trang 159).
- Đây là quy tắc **của compiler**, không phải quy tắc bạn phải tuân theo (slide trang 160). Nếu áp dụng hết quy tắc mà output **vẫn chưa xác định** → `E0106`, bạn phải ghi tay.

| Khái niệm | Nghĩa |
|---|---|
| **Input lifetime** | Lifetime của reference là **tham số** |
| **Output lifetime** | Lifetime của reference **trả về** (có thể nhiều, vd tuple `(&str, &str)`) |

### 2. Ba quy tắc
| # | Áp dụng cho | Quy tắc |
|---|---|---|
| **1** | Input | **Mỗi** reference tham số được gán **một lifetime riêng** |
| **2** | Output | Nếu có **đúng MỘT input lifetime** → gán nó cho **mọi** output |
| **3** | Output (method) | Nhiều input, nhưng có `&self` / `&mut self` → lifetime của **self** gán cho mọi output |

**Rule 1** (slide trang 162):
```rust
fn extend_string(original: &mut String, data: &str) -> &str
// compiler hiểu thành:
fn extend_string<'a, 'b>(original: &'a mut String, data: &'b str) -> &??? str
// → rule 2 không áp dụng (2 input lifetime), không có self → output chưa xác định → E0106
```

**Rule 2** (slide trang 163):
```rust
fn process_input(input: &str) -> (&str, &str) { (input, input) }
// ≡ fn process_input<'a>(input: &'a str) -> (&'a str, &'a str)   ✅ (đã chạy: ("hi", "hi"))
```

**Rule 3:**
```rust
impl Sensor {
    fn label(&self, prefix: &str) -> &str { &self.name }
    // ≡ fn label<'s, 'p>(&'s self, prefix: &'p str) -> &'s str
}
```

### 3. Bảng: dạng rút gọn → dạng đầy đủ
| Viết (elided) | Compiler hiểu | Rule |
|---|---|---|
| `fn f(x: &i32)` | `fn f<'a>(x: &'a i32)` | 1 |
| `fn f(x: &i32) -> &i32` | `fn f<'a>(x: &'a i32) -> &'a i32` | 1, 2 |
| `fn f(x: &str) -> (&str, &str)` | `... -> (&'a str, &'a str)` | 1, 2 |
| `fn f(x: &i32, y: &i32) -> &i32` | `fn f<'a, 'b>(...) -> &?` | ⛔ `E0106` |
| `fn f(s: &[&str]) -> Option<&str>` | `fn f<'a, 'b>(s: &'a [&'b str]) -> Option<&?>` | ⛔ `E0106` (**2** input lifetime!) |
| `fn m(&self, s: &str) -> &str` | `fn m<'s, 'x>(&'s self, s: &'x str) -> &'s str` | 1, 3 |
| `fn m(&mut self) -> &mut T` | `fn m<'s>(&'s mut self) -> &'s mut T` | 1, 2 |
| `fn f() -> &str` | Không có input → ⛔ `E0106` (gợi ý `'static` hoặc trả giá trị sở hữu) | |

### 4. ⭐ `find_biggest_item` (Bài 73): "một tham số" nhưng HAI lifetime
```rust
fn find_biggest_item(strings: &[&str]) -> Option<&str>
// ⛔ error[E0106]: missing lifetime specifier
//    help: ... the signature does not say which one of `strings`'s 2 lifetimes it is borrowed from
```
```
strings: &'a [ &'b str ]
         └─┬┘   └─┬──┘
   reference tới  mỗi phần tử là reference
   MẢNG ('a)      tới CHUỖI ('b)
```
Rule 2 nói "một **input lifetime**", không phải "một **tham số**". `&[&str]` có **2** lifetime, nên rule 2 không áp dụng.

**Hai cách sửa:**
```rust
// A: kết quả gắn với MẢNG
fn find_biggest_item<'a>(strings: &'a [&str]) -> Option<&'a str>
// B: kết quả gắn với PHẦN TỬ
fn find_biggest_item<'a, 'b>(strings: &'a [&'b str]) -> Option<&'b str>
```
Cách A compile được: kiểu `&'a [&'x str]` chỉ hợp lệ khi phần tử sống ít nhất bằng mảng (`'x: 'a`). Vì vậy trả một phần tử `&'x str` dưới dạng `&'a str` (ngắn hơn) là an toàn.

**Thí nghiệm scope:**
```rust
let result;
{
    let strings = ["Apple", "Banana", "Kiwi"];   // mảng sống trong block
    result = find_biggest_item(&strings);
}
println!("{:?}", result);
```
| Phiên bản | Kết quả | Vì sao |
|---|---|---|
| A (`-> Option<&'a str>`) | ⛔ `E0597: 'strings' does not live long enough` | Kết quả bị gắn với **mảng** (chết trong block) |
| B (`-> Option<&'b str>`) | ✅ `Some("Banana")` | Phần tử là **string literal** → `&'static str` (nằm trong binary) → `'b = 'static` |
| B nhưng phần tử mượn từ `Vec<String>` trong block | ⛔ `E0597: 'owned' does not live long enough` | `'b` giờ là lifetime của `owned`, không còn `'static` |

```
                         block ───────────┐
strings (mảng)    ░░░░░░░██████████████████░░░░░░░   'a
"Banana" (literal)████████████████████████████████   'b = 'static (cả chương trình)
result dùng ở đây:                              ↑  A: ⛔  B: ✅
```

### 5. Xem compiler đã điền gì: inlay hints trong VS Code
Thêm vào `settings.json` (rust-analyzer):
```jsonc
"rust-analyzer.inlayHints.lifetimeElisionHints.enable": "always"
```
VS Code sẽ hiện mờ `<'0>`, `&'0 str`... ngay trong chữ ký, cho thấy elision đã điền gì. Ngoài ra: `rustc --explain E0106`.

### 6. 💡 Embedded: hằng trong flash là `'static`
```rust
fn error_name(code: u8) -> &'static str {
    match code { 0 => "OK", 1 => "TIMEOUT", 2 => "CRC_ERR", _ => "UNKNOWN" }
}
```
String literal nằm trong **flash** (vùng read-only của binary), nên sống **suốt chương trình**. Kết quả **không gắn với input nào**, dùng mãi được. 🆚 C: `const char *error_name(uint8_t code)` trả về con trỏ tới chuỗi trong `.rodata`, giống hệt, nhưng C không phân biệt được với con trỏ tới buffer tạm.

### 7. 💻 Code đầy đủ
📄 [projects/s17_111_lifetime_elision/src/main.rs](../projects/s17_111_lifetime_elision/src/main.rs) · chạy: `cargo run -q -p s17_111_lifetime_elision`

```rust
//! Section 17 - Bài 111: Lifetime elision rules
//! Chạy: cargo run -q -p s17_111_lifetime_elision
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── Rule 2: đúng MỘT input lifetime → gán cho MỌI output ───────────
fn process_input(input: &str) -> (&str, &str) {
    (input, input) // ≡ fn process_input<'a>(input: &'a str) -> (&'a str, &'a str)
}

// ── &[&str] = HAI input lifetime → rule 2 không áp dụng ────────────
// fn find_biggest_item(strings: &[&str]) -> Option<&str> { ... }
//     ⛔ error[E0106]: missing lifetime specifier
//        help: ... the signature does not say which one of `strings`'s 2 lifetimes it is borrowed from

/// Cách A: output gắn với MẢNG (lifetime của & bên ngoài)
fn find_biggest_item_a<'a>(strings: &'a [&str]) -> Option<&'a str> {
    let mut biggest: Option<&str> = None;
    for &s in strings {
        if biggest.is_none_or(|b| s.len() > b.len()) {
            biggest = Some(s);
        }
    }
    biggest
}

/// Cách B: output gắn với PHẦN TỬ (lifetime của &str bên trong)
fn find_biggest_item_b<'a, 'b>(strings: &'a [&'b str]) -> Option<&'b str> {
    let mut biggest: Option<&'b str> = None;
    for &s in strings {
        if biggest.is_none_or(|b| s.len() > b.len()) {
            biggest = Some(s);
        }
    }
    biggest
}

// ── Rule 3: method có &self → output gắn với self ──────────────────
struct Sensor {
    name: String,
}

impl Sensor {
    fn label(&self, _prefix: &str) -> &str {
        &self.name // ≡ fn label<'s, 'p>(&'s self, _prefix: &'p str) -> &'s str
    }
}

// ── Embedded: bảng hằng trong flash → &'static str ────────────────
fn error_name(code: u8) -> &'static str {
    match code {
        0 => "OK",
        1 => "TIMEOUT",
        2 => "CRC_ERR",
        _ => "UNKNOWN",
    }
}

fn main() {
    println!("[1] process_input(\"hi\") = {:?}", process_input("hi"));

    // ── Thí nghiệm scope với chuỗi LITERAL (&'static str) ───────────
    // Cách A: kết quả gắn với `strings` (mảng trong block)
    // let result;
    // {
    //     let strings = ["Apple", "Banana", "Kiwi"];
    //     result = find_biggest_item_a(&strings);
    // }
    // println!("{:?}", result);
    //     ⛔ error[E0597]: `strings` does not live long enough
    let strings = ["Apple", "Banana", "Kiwi"];
    println!(
        "[2] A (dùng khi mảng còn sống) = {:?}",
        find_biggest_item_a(&strings)
    );

    // Cách B: kết quả gắn với phần tử ("Apple"... là &'static str) → sống tiếp
    let result;
    {
        let strings = ["Apple", "Banana", "Kiwi"];
        result = find_biggest_item_b(&strings);
    }
    println!("[2] B (dùng ngoài block)       = {result:?}");

    // Cách B với phần tử MƯỢN từ String trong block → 'b không còn là 'static
    // let result;
    // {
    //     let owned: Vec<String> = vec!["Apple".to_string(), "Banana".to_string()];
    //     let strings: Vec<&str> = owned.iter().map(|s| s.as_str()).collect();
    //     result = find_biggest_item_b(&strings);
    // }
    // println!("{:?}", result);
    //     ⛔ error[E0597]: `owned` does not live long enough

    // ── Rule 3 ──
    let s = Sensor {
        name: String::from("BME280"),
    };
    println!("[3] Sensor.label = {}", s.label("dev"));

    // ── Embedded ──
    let name;
    {
        let code = 2; // biến tạm
        name = error_name(code); // &'static: không phụ thuộc `code`
    }
    println!("[4] error_name(2) = {name}");
}
```

**Output:**
```
[1] process_input("hi") = ("hi", "hi")
[2] A (dùng khi mảng còn sống) = Some("Banana")
[2] B (dùng ngoài block)       = Some("Banana")
[3] Sensor.label = BME280
[4] error_name(2) = CRC_ERR
```

### 🏋️ Bài tập
**Bài 1:** viết dạng đầy đủ (expanded) của: (a) `fn a(x: &u8, y: u8) -> &u8` · (b) `fn b(&self, k: &str) -> Option<&V>` · (c) `fn c(x: &mut Vec<u8>) -> &mut u8`.

**Bài 2:** viết `fn first_word(s: &str) -> &str` (không annotation). Vì sao chạy được?

**Bài 3:** viết `fn label_or(label: &str, unit: &str) -> &str`: trả `label`, rỗng thì trả `"N/A"`. Cần annotation gì?

**Lời giải:**

Bài 1:
| | Dạng đầy đủ | Rule |
|---|---|---|
| (a) | `fn a<'a>(x: &'a u8, y: u8) -> &'a u8` (`y` không phải reference → chỉ 1 input lifetime) | 1, 2 |
| (b) | `fn b<'s, 'k>(&'s self, k: &'k str) -> Option<&'s V>` | 1, 3 |
| (c) | `fn c<'a>(x: &'a mut Vec<u8>) -> &'a mut u8` | 1, 2 |

Bài 2–3 (đã chạy):
```rust
/// Bài 2: rule 2 — một input → không cần annotation
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}
/// Bài 3: hai input → phải chỉ rõ
fn label_or<'a>(label: &'a str, _unit: &str) -> &'a str {
    if label.is_empty() { "N/A" } else { label }
}
fn main() {
    println!("[B2] first_word = {:?}", first_word("AT+RST now"));
    println!("[B3] label_or = {:?} / {:?}", label_or("temp", "C"), label_or("", "C"));
}
```
Output:
```
[B2] first_word = "AT+RST"
[B3] label_or = "temp" / "N/A"
```
- Bài 2: 1 input lifetime → rule 2.
- Bài 3: 2 input → phải ghi `'a` cho `label`. `"N/A"` là `&'static str`, gán được cho `&'a str` vì `'static` sống lâu hơn mọi `'a`.

### ❓ Quiz
**Câu 1.** Elision rules dành cho ai?
A. Lập trình viên phải tuân theo  B. Compiler dùng để tự điền lifetime

**Câu 2.** `fn f(x: &str, y: &str) -> &str`: rule nào thất bại?
A. Rule 1  B. Rule 2 (có 2 input lifetime) và không có self cho rule 3

**Câu 3.** `&[&str]` có bao nhiêu input lifetime?
A. 1  B. 2

**Câu 4.** Method `fn get(&self, key: &str) -> &str`: output gắn với?
A. `key`  B. `self` (rule 3)

**Câu 5.** Phiên bản B của `find_biggest_item` dùng được ngoài block vì?
A. Mảng sống lâu  B. Phần tử là literal `&'static str`

**Câu 6.** `fn f(x: &str) -> (&str, &str)` cần annotation không?
A. Cần  B. Không (rule 2 gán cho mọi output)

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Slide trang 160 |
| 2 | **B** | `E0106` |
| 3 | **B** | Lỗi ghi rõ "`strings`'s 2 lifetimes" |
| 4 | **B** | Đã chạy với `Sensor::label` |
| 5 | **B** | Với `Vec<String>` thì lỗi `E0597` |
| 6 | **B** | Đã chạy: `("hi", "hi")` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Elision | Compiler tự điền lifetime theo 3 quy tắc. Không đủ → `E0106` |
| Rule 1 | Mỗi reference tham số một lifetime riêng |
| Rule 2 | Đúng **một input lifetime** → gán cho mọi output |
| Rule 3 | Có `&self` / `&mut self` → output lấy lifetime của self |
| `&[&str]` | **2** lifetime: gắn kết quả với mảng (`'a`) hay phần tử (`'b`) là lựa chọn thiết kế |
| Literal | `&'static str`: sống suốt chương trình (flash/rodata) |
| Công cụ | rust-analyzer `lifetimeElisionHints` · `rustc --explain E0106` |

> 🔑 **Ý quan trọng nhất:** đếm **số lifetime** (số dấu `&` trong kiểu tham số), không phải số tham số. Một lifetime thì elision lo. Nhiều lifetime thì bạn quyết định kết quả mượn từ đâu.

---

## Bài 112: Lifetime annotations with structs

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết khi nào struct **cần** lifetime annotation (khi có field là reference)
- Khai báo `struct S<'a, 'b> { x: &'a T, y: &'b U }`
- Hiểu "instance không được sống lâu hơn dữ liệu nó trỏ tới"
- Thấy lợi ích của **lifetime riêng cho từng field**
- Viết **parser zero-copy** giữ slice của buffer

### 1. Khi nào struct cần lifetime?
**Chỉ khi** struct có field là **reference** (slide trang 164). Struct chỉ chứa kiểu sở hữu (`String`, `u32`, `Vec`) thì không cần.
```rust
struct S { data: &str }
// ⛔ error[E0106]: missing lifetime specifier
//    help: consider introducing a named lifetime parameter
```

### 2. Cú pháp
```rust
struct MyStruct<'a, 'b> {     // khai báo lifetime như generic <T, U>
    data1: &'a str,
    data2: &'b str,
}
```
- `data1` và `data2` có lifetime **riêng, độc lập** (slide trang 165).
- Nếu cả hai luôn cùng lifetime thì chỉ cần `<'a>`: `struct S<'a> { x: &'a str, y: &'a str }`.

Ví dụ slide:
```rust
let data1 = "Hello";
let data2 = "World";
let my_struct = MyStruct { data1: &data1, data2: &data2 };
println!("Data 1: {}", my_struct.data1);
```
> 🔧 Clippy: `&data1` với `data1: &str` là `needless_borrow` (tự deref). Code mẫu giữ như slide, có `#[allow]`.

### 3. Instance không được sống lâu hơn dữ liệu của nó
```rust
let s;
{
    let text = String::from("x");
    s = MyStruct { data1: &text, data2: "lit" };
}
println!("{}", s.data1);
// ⛔ error[E0597]: `text` does not live long enough
```
```
text        ░░░░████████░░░░░░░░░░░    (block)
s (struct)  ████████████████████████   (cả main) ← nhưng chỉ HỢP LỆ khi text còn sống
dùng s.data1 ở đây:            ↑ ⛔
```

**Lợi ích của lifetime riêng:** field `data2` là `"lit"` (`'static`) không bị "kéo chết" theo `text`:
```rust
let d2;
{
    let text = String::from("tạm");
    let s = MyStruct { data1: &text, data2: "literal" };
    d2 = s.data2;            // &'b str với 'b = 'static
}
println!("{d2}");            // ✅ "literal" (đã chạy thử)
```
Nếu struct khai báo `<'a>` cho cả 2 field thì `data2` cũng bị ép về lifetime của `text`, và dòng cuối sẽ lỗi.

### 4. 🆚 C: struct chứa con trỏ tới buffer có thể bị giải phóng
```c
typedef struct { const char *name; } device_t;
device_t dev;
{
    char buf[16];
    read_name(buf);
    dev.name = buf;          // dev trỏ vào buffer trên stack
}
printf("%s", dev.name);      // ❌ dangling: buf đã chết
```
Rust gắn **tính hợp lệ của struct** với **tính hợp lệ của buffer**: `Device<'a> { name: &'a str }` không thể sống lâu hơn `buf`.

### 5. 💡 Embedded: parser zero-copy
```rust
struct Parser<'a> {
    input: &'a [u8],
    pos: usize,
}
impl<'a> Parser<'a> {
    fn next_token(&mut self) -> Option<&'a [u8]> { ... }   // token gắn với BUFFER ('a)
}
```
- Tách câu **NMEA** (`$GPGGA,123519,...`), lệnh **AT**, frame **UART**... **không cấp phát**: mỗi token là slice trỏ vào buffer RX.
- Kết quả `-> &'a [u8]` gắn với **buffer**, không gắn với `&mut self`, nên token **vẫn dùng được sau khi parser bị hủy** (đã chạy: `first = Some("$GPGGA")`).

**Sở hữu (`String`) hay mượn (`&str`)?**
| | Field sở hữu `String` | Field mượn `&'a str` |
|---|---|---|
| Cấp phát | Có (heap) | Không |
| Lifetime annotation | Không cần | Cần |
| Struct sống độc lập | ✅ | ❌ phụ thuộc dữ liệu gốc |
| Hợp với | Lưu lâu dài, gửi qua thread | Xem/parse tạm thời, zero-copy, MCU ít RAM |

### 6. Will this code compile? (slide trang 166; đáp án ở Bài 113)
```rust
struct MyStruct<'a, 'b> { data1: &'a str, data2: &'b str }

fn main() {
    let data1 = String::from("Hello");
    let data2 = String::from("World");
    let my_struct = MyStruct { data1: &data1, data2: &data2 };
    let ret = fun(&my_struct);
    println!("ret = {}", ret);
}

fn fun(data: &MyStruct) -> &str {
    data.data1
}
```
Gợi ý: đếm **số input lifetime** của `data: &MyStruct` (Bài 111).

### 7. 💻 Code đầy đủ
📄 [projects/s17_112_struct_lifetimes/src/main.rs](../projects/s17_112_struct_lifetimes/src/main.rs) · chạy: `cargo run -q -p s17_112_struct_lifetimes`

```rust
//! Section 17 - Bài 112: Lifetime annotations with structs
//! Chạy: cargo run -q -p s17_112_struct_lifetimes
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// struct S { data: &str }
//     ⛔ error[E0106]: missing lifetime specifier

/// Struct chứa reference → phải khai báo lifetime như generic <'a, 'b>
#[derive(Debug)]
struct MyStruct<'a, 'b> {
    data1: &'a str,
    data2: &'b str,
}

/// Zero-copy tokenizer: giữ slice của buffer, không cấp phát
struct Parser<'a> {
    input: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a [u8]) -> Self {
        Parser { input, pos: 0 }
    }

    /// Trả token tiếp theo (tách bởi ',') — slice gắn với BUFFER ('a), không gắn với parser
    fn next_token(&mut self) -> Option<&'a [u8]> {
        if self.pos >= self.input.len() {
            return None;
        }
        let rest = &self.input[self.pos..];
        let end = rest.iter().position(|&b| b == b',').unwrap_or(rest.len());
        self.pos += end + 1;
        Some(&rest[..end])
    }
}

fn main() {
    // ── 1. Ví dụ slide ──────────────────────────────────────────────
    let data1 = "Hello";
    let data2 = "World";
    #[allow(clippy::needless_borrow)] // giữ y hệt slide: &data1 với data1 đã là &str
    let my_struct = MyStruct {
        data1: &data1,
        data2: &data2,
    };
    println!("[1] Data 1: {}", my_struct.data1);
    println!("[1] Data 2: {}", my_struct.data2);

    // ── 2. Instance không được sống lâu hơn data nó trỏ tới ────────
    // let s;
    // {
    //     let text = String::from("x");
    //     s = MyStruct { data1: &text, data2: "lit" };
    // }
    // println!("{}", s.data1);
    //     ⛔ error[E0597]: `text` does not live long enough

    // Lifetime RIÊNG cho từng field: lấy data2 ('static) ra ngoài vẫn được
    let d2;
    {
        let text = String::from("tạm");
        let s = MyStruct {
            data1: &text,
            data2: "literal",
        };
        println!("[2] trong block: {s:?}");
        d2 = s.data2; // &'b str với 'b = 'static, không dính tới `text`
    }
    println!("[2] ngoài block: d2 = {d2}");

    // ── 3. Embedded: tách câu NMEA không cấp phát ──────────────────
    let rx = b"$GPGGA,123519,4807.038,N";
    let first;
    let mut tokens = Vec::new();
    {
        let mut p = Parser::new(rx);
        first = p.next_token();
        while let Some(t) = p.next_token() {
            tokens.push(String::from_utf8_lossy(t));
        }
    } // parser chết ở đây...
    println!(
        "[3] first = {:?} (vẫn dùng được sau khi parser bị drop), rest = {tokens:?}",
        first.map(String::from_utf8_lossy)
    );

    // ── 4. Will this code compile? (slide trang 166 — đáp án ở Bài 113) ─
    // struct MyStruct<'a, 'b> { data1: &'a str, data2: &'b str }
    // fn main() {
    //     let data1 = String::from("Hello");
    //     let data2 = String::from("World");
    //     let my_struct = MyStruct { data1: &data1, data2: &data2 };
    //     let ret = fun(&my_struct);
    //     println!("ret = {}", ret);
    // }
    // fn fun(data: &MyStruct) -> &str { data.data1 }
}
```

**Output:**
```
[1] Data 1: Hello
[1] Data 2: World
[2] trong block: MyStruct { data1: "tạm", data2: "literal" }
[2] ngoài block: d2 = literal
[3] first = Some("$GPGGA") (vẫn dùng được sau khi parser bị drop), rest = ["123519", "4807.038", "N"]
```

### 🏋️ Bài tập
**Bài 1 (embedded):** viết `struct AtCommand<'a> { name: &'a str, value: &'a str }` và `fn parse_at(line: &str) -> Option<AtCommand<'_>>` cho lệnh dạng `"AT+BAUD=9600"` (**không cấp phát**). Dòng không hợp lệ trả `None`.

**Bài 2:** `AtCommand` nên dùng 1 hay 2 lifetime? Vì sao?

**Lời giải** (đã chạy, file này dùng chung với bài tập Bài 113):
```rust
/// Bài 1+2: lệnh AT dạng "AT+BAUD=9600" → tách KHÔNG cấp phát
#[derive(Debug)]
struct AtCommand<'a> {
    name: &'a str,
    value: &'a str,
}
fn parse_at(line: &str) -> Option<AtCommand<'_>> {
    let body = line.strip_prefix("AT+")?;
    let (name, value) = body.split_once('=')?;
    Some(AtCommand { name, value })
}
/// Bài 3 (bài 113): lấy name ra, gắn với DỮ LIỆU ('a), không gắn với &AtCommand
fn cmd_name<'r, 'a>(cmd: &'r AtCommand<'a>) -> &'a str {
    cmd.name
}
fn main() {
    let rx = String::from("AT+BAUD=9600");
    let cmd = parse_at(&rx);
    println!("[B1] {cmd:?}");
    if let Some(c) = &cmd {
        println!("[B1] name = {}, value = {}", c.name, c.value);
    }
    println!("[B1] parse_at(\"hello\") = {:?}", parse_at("hello"));
    let name;
    {
        let c = parse_at(&rx).unwrap();
        name = cmd_name(&c); // c chết, nhưng rx còn sống
    }
    println!("[B3] name = {name}");
}
```
Output:
```
[B1] Some(AtCommand { name: "BAUD", value: "9600" })
[B1] name = BAUD, value = 9600
[B1] parse_at("hello") = None
[B3] name = BAUD
```
- `strip_prefix("AT+")?` và `split_once('=')?`: `?` trả `None` ngay khi không khớp (học kỹ ở phần Option).
- `AtCommand<'_>`: lifetime vô danh, nghĩa là "mượn từ `line`" (rule 2).
- Bài 2: **1 lifetime** là đủ, vì `name` và `value` luôn mượn từ **cùng một dòng**. Dùng 2 lifetime chỉ khi các field có thể đến từ **nguồn khác nhau** (như `data1`/`data2` ở mục 3).

### ❓ Quiz
**Câu 1.** Struct nào cần lifetime annotation?
A. `struct A { x: String }`  B. `struct B { x: &str }`  C. `struct C { x: u32 }`

**Câu 2.** `struct S { data: &str }` lỗi gì?
A. `E0106 missing lifetime specifier`  B. Không lỗi

**Câu 3.** Instance `MyStruct<'a, 'b>` sống được bao lâu?
A. Tùy ý  B. Không lâu hơn lifetime ngắn hơn trong `'a`, `'b`

**Câu 4.** Ở mục 3, vì sao `d2 = s.data2` dùng được ngoài block?
A. Vì `data2` có lifetime riêng `'b = 'static`  B. May mắn

**Câu 5.** `Parser::next_token` trả `&'a [u8]` thay vì `&[u8]` (elided) để làm gì?
A. Token gắn với buffer, sống được sau khi parser bị hủy  B. Không khác gì

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Có field là reference |
| 2 | **A** | Đã chạy thử |
| 3 | **B** | Struct không sống lâu hơn dữ liệu nó mượn |
| 4 | **A** | Lifetime độc lập với `text` |
| 5 | **A** | Elided `&mut self -> &[u8]` sẽ gắn với `self` (rule 3, xem Bài 114) |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Khi nào cần | Struct có field là reference |
| Cú pháp | `struct S<'a, 'b> { x: &'a T, y: &'b U }` · cùng lifetime thì `<'a>` |
| Quy tắc | Instance **không sống lâu hơn** dữ liệu nó trỏ tới (`E0597`) |
| Lifetime riêng | Field `'static` không bị kéo chết theo field ngắn hạn |
| Embedded | Parser zero-copy `Parser<'a> { input: &'a [u8] }` |
| Chọn | Sở hữu (`String`): độc lập, tốn heap · Mượn (`&str`): zero-copy, phụ thuộc buffer |

> 🔑 **Ý quan trọng nhất:** lifetime trên struct biến lời cảnh báo "đừng giải phóng buffer khi struct còn dùng" (chỉ là comment trong C) thành **quy tắc compiler kiểm tra**.

---

## Bài 113: Lifetime annotations with structs contd.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Trả lời được câu "Will this code compile?" của Bài 112
- Đếm đúng input lifetime khi tham số là **reference tới struct có lifetime**
- Chọn đúng lifetime cho kết quả: gắn với **instance** hay với **dữ liệu**

### 1. Đáp án: KHÔNG compile
```rust
fn fun(data: &MyStruct) -> &str { data.data1 }
// ⛔ error[E0106]: missing lifetime specifier
//    help: this function's return type contains a borrowed value, but the signature
//          does not say which one of `data`'s 3 lifetimes it is borrowed from
```
**Lý luận sai** (dễ mắc): "chỉ 1 tham số reference → rule 1 cho nó `'a` → rule 2 gán output `'a`".
**Đúng:** `&MyStruct` thực chất là
```
data: &'x MyStruct<'y, 'z>
       └┬┘          └─┬──┘
  reference tới   2 lifetime ẨN của struct (data1, data2)
  instance
→ 3 input lifetime → rule 2 không áp dụng → E0106
```
Viết `MyStruct` trơn trong chữ ký **ẩn** mất 2 lifetime. Cách viết rõ ràng hơn: `&MyStruct<'_, '_>` (vẫn lỗi `E0106` y hệt, nhưng nhìn vào là thấy có 3 lifetime). Lint `elided_lifetimes_in_paths` (tắt mặc định) có thể bật để bắt buộc viết `<'_>`.

### 2. Sửa
```rust
fn fun<'a, 'b, 'c>(data: &'a MyStruct<'b, 'c>) -> &'a str {
    data.data1
}
// → in "hello"
```
`data.data1` có kiểu `&'b str`, nhưng trả về dưới dạng `&'a str` vẫn được. Lý do: kiểu `&'a MyStruct<'b, 'c>` chỉ hợp lệ khi **`'b: 'a` và `'c: 'a`** ("dữ liệu sống ít nhất bằng instance", vì struct không sống lâu hơn dữ liệu của nó). Vậy rút ngắn `'b` thành `'a` là an toàn.

### 3. ⭐ Gắn với instance hay với dữ liệu? Thí nghiệm scope
```rust
let s1 = String::from("hello");     // sống cả main
let s2 = String::from("world");     // sống cả main
let ret;
{
    let my_struct = MyStruct { data1: &s1, data2: &s2 };   // instance chỉ sống trong block
    ret = fun(&my_struct);
}
println!("{ret}");
```
```
s1, s2      ██████████████████████████████████   'b, 'c (dữ liệu: cả main)
my_struct   ░░░░░░░░████████░░░░░░░░░░░░░░░░░░   'a (reference tới instance: block)
ret dùng:                              ↑
```
| Chữ ký | Kết quả gắn với | Dùng `ret` ngoài block |
|---|---|---|
| `-> &'a str` (trả `data.data2`) | **Instance** (`my_struct`) | ⛔ `E0597: 'my_struct' does not live long enough` |
| `-> &'c str` (trả `data.data2`) | **Dữ liệu** (`s2`) | ✅ `world` |
| `-> &'b str` (trả `data.data1`) | **Dữ liệu** (`s1`) | ✅ |

Lỗi ở dòng 1 xảy ra **dù `s2` vẫn sống**, vì chữ ký nói kết quả chỉ hợp lệ khi **instance** còn sống. Gắn đúng lifetime giúp kết quả **sống lâu hơn struct tạm**.

### 4. 💡 Embedded: view tạm trên buffer RX
```rust
struct FrameView<'buf> { raw: &'buf [u8] }
impl<'buf> FrameView<'buf> {
    fn payload(&self) -> &'buf [u8] { &self.raw[2..self.raw.len() - 1] }  // gắn với 'buf
}

let rx_buf = [0xAA, 0x55, 0x10, 0x20, 0x30, 0x00];
let payload;
{
    let view = FrameView { raw: &rx_buf };   // view tạm
    payload = view.payload();
}                                            // view chết, rx_buf vẫn sống
println!("{payload:02X?}");                  // ✅ [10, 20, 30]
```
Nếu viết `fn payload(&self) -> &[u8]` (elided), rule 3 gắn kết quả với `&self` (view), và dòng cuối sẽ lỗi.

### 5. 💻 Code đầy đủ
📄 [projects/s17_113_struct_lifetimes_fn/src/main.rs](../projects/s17_113_struct_lifetimes_fn/src/main.rs) · chạy: `cargo run -q -p s17_113_struct_lifetimes_fn`

```rust
//! Section 17 - Bài 113: Lifetime annotations with structs contd.
//! Chạy: cargo run -q -p s17_113_struct_lifetimes_fn
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

struct MyStruct<'a, 'b> {
    data1: &'a str,
    data2: &'b str,
}

// ── Câu hỏi của Bài 112 ─────────────────────────────────────────────
// fn fun(data: &MyStruct) -> &str { data.data1 }
//     ⛔ error[E0106]: missing lifetime specifier
//        help: ... the signature does not say which one of `data`'s 3 lifetimes it is borrowed from
//   (&MyStruct thực chất là &'x MyStruct<'y, 'z> → 3 input lifetime)

/// Sửa (slide): output gắn với 'a = lifetime của reference tới INSTANCE
fn fun<'a, 'b, 'c>(data: &'a MyStruct<'b, 'c>) -> &'a str {
    data.data1
}

/// Output gắn với 'c = lifetime của DỮ LIỆU data2 (không phụ thuộc instance)
fn fun_data2<'a, 'b, 'c>(data: &'a MyStruct<'b, 'c>) -> &'c str {
    data.data2
}

/// Embedded: view tạm trên buffer RX; payload gắn với 'buf, không gắn với view
struct FrameView<'buf> {
    raw: &'buf [u8],
}

impl<'buf> FrameView<'buf> {
    fn payload(&self) -> &'buf [u8] {
        &self.raw[2..self.raw.len() - 1]
    }
}

fn main() {
    let s1 = String::from("hello");
    let s2 = String::from("world");

    // ── 1. Dùng trong cùng scope: OK ────────────────────────────────
    let my_struct = MyStruct {
        data1: &s1,
        data2: &s2,
    };
    println!("[1] fun(&my_struct) = {}", fun(&my_struct));

    // ── 2. Thí nghiệm scope ─────────────────────────────────────────
    // Output gắn 'a (instance) → instance chết trong block → lỗi
    // fn fun<'a, 'b, 'c>(data: &'a MyStruct<'b, 'c>) -> &'a str { data.data2 }
    // let ret;
    // {
    //     let my_struct = MyStruct { data1: &s1, data2: &s2 };
    //     ret = fun(&my_struct);
    // }
    // println!("{ret}");
    //     ⛔ error[E0597]: `my_struct` does not live long enough

    // Output gắn 'c (dữ liệu s2 sống ở main) → OK
    let ret;
    {
        let my_struct = MyStruct {
            data1: &s1,
            data2: &s2,
        };
        ret = fun_data2(&my_struct);
    }
    println!("[2] fun_data2 dùng ngoài block = {ret}");

    // ── 3. Embedded ─────────────────────────────────────────────────
    let rx_buf = [0xAA, 0x55, 0x10, 0x20, 0x30, 0x00];
    let payload;
    {
        let view = FrameView { raw: &rx_buf }; // view tạm
        payload = view.payload();
    } // view chết, rx_buf vẫn sống
    println!("[3] payload = {payload:02X?}");
}
```

**Output:**
```
[1] fun(&my_struct) = hello
[2] fun_data2 dùng ngoài block = world
[3] payload = [10, 20, 30]
```

### 🏋️ Bài tập
**Bài 1:** với `AtCommand<'a>` (Bài tập Bài 112), viết `fn cmd_name(cmd: &AtCommand) -> &str` sao cho kết quả dùng được **sau khi `cmd` bị hủy** (dòng `rx` vẫn sống).

**Bài 2:** với `struct Pair<'a, 'b> { x: &'a str, y: &'b str }`, mỗi chữ ký sau cho phép trả `p.x`, `p.y`, hay cả hai?
(a) `fn f<'r, 'a, 'b>(p: &'r Pair<'a, 'b>) -> &'a str` · (b) `... -> &'b str` · (c) `... -> &'r str`

**Lời giải:**
- Bài 1 (đã chạy, trong file bài tập của Bài 112):
  ```rust
  fn cmd_name<'r, 'a>(cmd: &'r AtCommand<'a>) -> &'a str { cmd.name }
  // let name; { let c = parse_at(&rx).unwrap(); name = cmd_name(&c); } println!("{name}");  → BAUD
  ```
- Bài 2:
  | | Trả được | Vì sao |
  |---|---|---|
  | (a) `-> &'a str` | chỉ `p.x` | `p.y` có `'b`, không liên quan `'a` |
  | (b) `-> &'b str` | chỉ `p.y` | tương tự |
  | (c) `-> &'r str` | **cả hai** | `'a: 'r` và `'b: 'r` (ngầm hiểu), nhưng kết quả bị gắn với instance |

### ❓ Quiz
**Câu 1.** `fn fun(data: &MyStruct) -> &str` có bao nhiêu input lifetime (MyStruct có 2 lifetime)?
A. 1  B. 2  C. 3

**Câu 2.** Viết `&MyStruct<'_, '_>` thay cho `&MyStruct` có hết lỗi không?
A. Có  B. Không, vẫn `E0106` (chỉ rõ ràng hơn)

**Câu 3.** Muốn kết quả sống lâu hơn **instance** tạm thì gắn với?
A. Lifetime của `&` tới instance  B. Lifetime của dữ liệu bên trong struct

**Câu 4.** Vì sao trả `data.data1: &'b str` dưới dạng `&'a str` được?
A. `'b: 'a` được ngầm hiểu từ kiểu `&'a MyStruct<'b, 'c>`  B. Compiler bỏ qua kiểm tra

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **C** | Lỗi ghi rõ "`data`'s 3 lifetimes" |
| 2 | **B** | Đã chạy thử |
| 3 | **B** | Thí nghiệm ở mục 3 |
| 4 | **A** | Struct không sống lâu hơn dữ liệu của nó |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `&MyStruct` | = `&'x MyStruct<'y, 'z>` → **3** input lifetime → `E0106` |
| Viết rõ | `&MyStruct<'_, '_>` để thấy lifetime ẩn |
| Sửa | `fn fun<'a, 'b, 'c>(data: &'a MyStruct<'b, 'c>) -> &'?` |
| Chọn | `-> &'a` gắn instance (ngắn) · `-> &'b`/`&'c` gắn dữ liệu (dài) |
| Ngầm hiểu | `&'a S<'b, 'c>` ⇒ `'b: 'a`, `'c: 'a` |

> 🔑 **Ý quan trọng nhất:** struct chứa reference chỉ là một **"cửa sổ" nhìn vào dữ liệu**. Kết quả nên gắn với **dữ liệu** (lâu dài) chứ không gắn với **cửa sổ** (tạm thời), nếu bạn muốn dùng nó sau khi cửa sổ đóng.

---

## Bài 114: Lifetime annotations with struct methods

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Viết `impl` cho struct có lifetime: `impl<'a, 'b> MyStruct<'a, 'b>`, `impl MyStruct<'_, '_>`
- Áp dụng **rule 3** cho method, và biết khi nào nên **ghi đè** bằng `-> &'a T`
- Sửa lỗi setter (`E0621`) và lỗi "method was supposed to return data with lifetime..."

### 1. Instance chỉ sống bằng lifetime ngắn hơn
```rust
struct MyStruct<'a, 'b> { data1: &'a str, data2: &'b str }
let struct_ins = MyStruct { data1: "Hi", data2: "Hello" };
```
`struct_ins` dùng được khi **cả** `'a` và `'b` còn hợp lệ (ở đây đều `'static`).

### 2. Cú pháp `impl`
| Viết | Nghĩa |
|---|---|
| `impl MyStruct { ... }` | ⛔ `error[E0726]: implicit elided lifetime not allowed here` |
| `impl<'a, 'b> MyStruct<'a, 'b>` | **Tổng quát**: 2 field lifetime bất kỳ |
| `impl<'a> MyStruct<'a, 'a>` | **Trường hợp riêng**: chỉ khi 2 field **cùng** lifetime (slide trang 169) |
| `impl MyStruct<'_, '_>` | Lifetime **vô danh**: dùng khi method không cần nhắc tới `'a`, `'b` |

`impl<'a, 'b>` **khai báo** lifetime (như `impl<T>`), còn `MyStruct<'a, 'b>` **dùng** chúng.

### 3. ⭐ Getter: rule 3 gắn kết quả với `&self`
```rust
impl<'a, 'b> MyStruct<'a, 'b> {
    fn get_data1(&self) -> &str { self.data1 }   // elided: -> &'self str  (rule 3)
}

let ret;
{
    let struct_ins = MyStruct { data1: "Hi", data2: "Hello" };
    ret = struct_ins.get_data1();
}
println!("{ret}");
// ⛔ error[E0597]: `struct_ins` does not live long enough
```
**Dù `data1` là `"Hi"` (`'static`)!** Rule 3 gắn kết quả với **`&self`** (instance), không gắn với `'a`.

```
"Hi" (data1, 'static)  █████████████████████████████████
struct_ins             ░░░░░███████░░░░░░░░░░░░░░░░░░░░░   (block)
ret dùng:                               ↑
   -> &str (= &'self)   ⛔ gắn với struct_ins
   -> &'a str           ✅ gắn với "Hi"
```
**Sửa:** ghi rõ lifetime của **dữ liệu**:
```rust
fn get_data1(&self) -> &'a str { self.data1 }   // ✅ in "Hi"
```

### 4. Setter: tham số phải sống bằng field
```rust
fn set_data(&mut self, s1: &str, s2: &str) { self.data1 = s1; self.data2 = s2; }
// ⛔ error[E0621]: explicit lifetime required in the type of `s1`
// ⛔ error[E0621]: explicit lifetime required in the type of `s2`
```
Rule 1 cho `s1`, `s2` lifetime **mới, không liên quan** `'a`, `'b`. Gán vào field `&'a str` thì có thể làm field **dangling**.
```rust
fn set_data(&mut self, s1: &'a str, s2: &'b str) {   // "s1 phải sống ít nhất bằng data1"
    self.data1 = s1;
    self.data2 = s2;
}
// let mut struct_ins = ...; struct_ins.set_data("bye", "world");   (cần `mut`)
```
(Slide trang 168–170 cùng bài toán với `set_data1`. `impl<'a> MyStruct<'a, 'a>` + `input: &'a str` cũng chạy, nhưng chỉ cho instance có 2 field cùng lifetime.)

### 5. Rule 3 gây lỗi: `get_longest`
```rust
fn get_longest(&self, s: &str) -> &str {
    let longest_self = if self.data1.len() > self.data2.len() { self.data1 } else { self.data2 };
    if longest_self.len() > s.len() { longest_self } else { s }
}
// ⛔ error: lifetime may not live long enough
//    method was supposed to return data with lifetime `'2` but it is returning data with lifetime `'1`
```
Rule 3: output = lifetime của `&self` (`'2`). Nhưng có nhánh trả `s` (lifetime riêng `'1`), nên mâu thuẫn.

**Sửa (bài giảng): lifetime chung ở mức method**
```rust
fn get_longest<'c>(&'c self, s: &'c str) -> &'c str { ... }
```
Trả `self.data1` (`&'a str`) dưới dạng `&'c str` được vì `&'c self` (tức `&'c MyStruct<'a, 'b>`) ngầm hiểu `'a: 'c`, `'b: 'c` (Bài 113).

**Nâng cao (bổ sung): không dính `&self`**
```rust
fn get_longest_data<'c>(&self, s: &'c str) -> &'c str
where
    'a: 'c,      // dữ liệu data1 sống ít nhất bằng 'c
    'b: 'c,
{ ... }
```
Kết quả chỉ gắn với `s` và **dữ liệu**, không gắn với instance, nên dùng được sau khi instance chết (đã chạy: `Hello` ngoài block).

### 6. Bảng: 3 rule áp dụng cho từng method
| Method (viết) | Elision cho ra | OK? | Sửa |
|---|---|---|---|
| `get_data1(&self) -> &str` | `-> &'self str` (rule 3) | ✅ nhưng bị gắn instance | `-> &'a str` |
| `set_data(&mut self, s1: &str, s2: &str)` | `s1: &'x`, `s2: &'y` (rule 1) | ⛔ `E0621` | `s1: &'a str, s2: &'b str` |
| `get_longest(&self, s: &str) -> &str` | `-> &'self str` (rule 3), `s: &'x` | ⛔ trả `s` | `<'c>(&'c self, s: &'c str) -> &'c str` |
| `total_len(&self) -> usize` | không có output reference | ✅ | dùng `impl MyStruct<'_, '_>` |

### 7. 💡 Embedded: Config view trên bảng trong flash
```rust
static CONFIG_TABLE: [(&str, u32); 3] = [("baud", 115_200), ("i2c_hz", 400_000), ("adc_bits", 12)];

struct Config<'a> { table: &'a [(&'a str, u32)] }
impl<'a> Config<'a> {
    fn get(&self, key: &str) -> Option<&'a (&'a str, u32)> { ... }   // gắn 'a, KHÔNG gắn &self
}

let baud;
{
    let cfg = Config { table: &CONFIG_TABLE };   // view tạm
    baud = cfg.get("baud");
}
println!("{baud:?}");    // ✅ Some(("baud", 115200)): cache giá trị sau khi view bị drop
```
Bảng nằm trong **flash** (`'static`), nên getter nên trả `&'a` để giá trị **cache được** sau khi view bị hủy.

### 8. 💻 Code đầy đủ
📄 [projects/s17_114_struct_method_lifetimes/src/main.rs](../projects/s17_114_struct_method_lifetimes/src/main.rs) · chạy: `cargo run -q -p s17_114_struct_method_lifetimes`

```rust
//! Section 17 - Bài 114: Lifetime annotations with struct methods
//! Chạy: cargo run -q -p s17_114_struct_method_lifetimes
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug)]
struct MyStruct<'a, 'b> {
    data1: &'a str,
    data2: &'b str,
}

// impl MyStruct { ... }
//     ⛔ error[E0726]: implicit elided lifetime not allowed here  → phải ghi lifetime

impl<'a, 'b> MyStruct<'a, 'b> {
    /// Rule 3: output gắn với &self (instance)
    fn get_data1_self(&self) -> &str {
        self.data1
    }

    /// Output gắn với 'a (dữ liệu) → sống được lâu hơn instance
    fn get_data1(&self) -> &'a str {
        self.data1
    }

    // fn set_data(&mut self, s1: &str, s2: &str) { self.data1 = s1; self.data2 = s2; }
    //     ⛔ error[E0621]: explicit lifetime required in the type of `s1`
    //     ⛔ error[E0621]: explicit lifetime required in the type of `s2`
    /// s1 phải sống ít nhất bằng data1 ('a), s2 bằng data2 ('b)
    fn set_data(&mut self, s1: &'a str, s2: &'b str) {
        self.data1 = s1;
        self.data2 = s2;
    }

    // fn get_longest(&self, s: &str) -> &str { ... trả self.dataX hoặc s ... }
    //     ⛔ error: lifetime may not live long enough
    //        method was supposed to return data with lifetime `'2` but it is returning data with lifetime `'1`
    /// Sửa: một lifetime chung 'c cho self và s
    fn get_longest<'c>(&'c self, s: &'c str) -> &'c str {
        let longest_self = if self.data1.len() > self.data2.len() {
            self.data1
        } else {
            self.data2
        };
        if longest_self.len() > s.len() {
            longest_self
        } else {
            s
        }
    }

    /// Nâng cao: không dính &self — chỉ cần dữ liệu 'a, 'b sống ít nhất bằng 'c
    fn get_longest_data<'c>(&self, s: &'c str) -> &'c str
    where
        'a: 'c,
        'b: 'c,
    {
        let longest_self = if self.data1.len() > self.data2.len() {
            self.data1
        } else {
            self.data2
        };
        if longest_self.len() > s.len() {
            longest_self
        } else {
            s
        }
    }
}

/// Lifetime không dùng tới → viết vô danh '_
impl MyStruct<'_, '_> {
    fn total_len(&self) -> usize {
        self.data1.len() + self.data2.len()
    }
}

/// Embedded: view trên bảng cấu hình trong flash (&'static)
struct Config<'a> {
    table: &'a [(&'a str, u32)],
}

impl<'a> Config<'a> {
    fn get(&self, key: &str) -> Option<&'a (&'a str, u32)> {
        self.table.iter().find(|(k, _)| *k == key)
    }
}

static CONFIG_TABLE: [(&str, u32); 3] = [("baud", 115_200), ("i2c_hz", 400_000), ("adc_bits", 12)];

fn main() {
    // ── 1. get_data1: gắn &self vs gắn 'a ───────────────────────────
    // let ret;
    // {
    //     let struct_ins = MyStruct { data1: "Hi", data2: "Hello" };
    //     ret = struct_ins.get_data1_self();
    // }
    // println!("{ret}");
    //     ⛔ error[E0597]: `struct_ins` does not live long enough
    let ret;
    {
        let struct_ins = MyStruct {
            data1: "Hi",
            data2: "Hello",
        };
        println!(
            "[1] get_data1_self (trong block) = {}",
            struct_ins.get_data1_self()
        );
        ret = struct_ins.get_data1(); // -> &'a str, 'a = 'static
    }
    println!("[1] get_data1 (ngoài block)       = {ret}");

    // ── 2. set_data ─────────────────────────────────────────────────
    let mut struct_ins = MyStruct {
        data1: "Hi",
        data2: "Hello",
    };
    struct_ins.set_data("bye", "world");
    println!(
        "[2] sau set_data: {struct_ins:?}, total_len = {}",
        struct_ins.total_len()
    );

    // ── 3. get_longest ──────────────────────────────────────────────
    println!(
        "[3] get_longest(\"abc\") = {}",
        struct_ins.get_longest("abc")
    );
    println!(
        "[3] get_longest(\"abcdefgh\") = {}",
        struct_ins.get_longest("abcdefgh")
    );
    let r;
    {
        let tmp = MyStruct {
            data1: "Hi",
            data2: "Hello",
        };
        r = tmp.get_longest_data("abc"); // không bị gắn với `tmp`
    }
    println!("[3] get_longest_data dùng ngoài block = {r}");

    // ── 4. Embedded: Config view ───────────────────────────────────
    let baud;
    {
        let cfg = Config {
            table: &CONFIG_TABLE,
        };
        baud = cfg.get("baud"); // &'static (&str, u32)
    } // view chết
    println!("[4] baud (cache sau khi view bị drop) = {baud:?}");
}
```

**Output:**
```
[1] get_data1_self (trong block) = Hi
[1] get_data1 (ngoài block)       = Hi
[2] sau set_data: MyStruct { data1: "bye", data2: "world" }, total_len = 8
[3] get_longest("abc") = world
[3] get_longest("abcdefgh") = abcdefgh
[3] get_longest_data dùng ngoài block = Hello
[4] baud (cache sau khi view bị drop) = Some(("baud", 115200))
```

### 🏋️ Bài tập
**Bài 1 (embedded):** viết `struct Pin<'a> { label: &'a str }` với getter `label()` trả lifetime của **dữ liệu**, và setter `set_label()`. Chứng minh label dùng được sau khi `Pin` bị hủy.

**Bài 2:** chữ ký nào cần `impl<'a>` thay vì `impl Pin<'_>`? (a) `fn len(&self) -> usize` · (b) `fn label(&self) -> &'a str`

**Lời giải** (đã chạy):
```rust
/// Bài 1: getter trả &'a (dữ liệu), setter nhận &'a
struct Pin<'a> {
    label: &'a str,
}
impl<'a> Pin<'a> {
    fn label(&self) -> &'a str {
        self.label
    }
    fn set_label(&mut self, l: &'a str) {
        self.label = l;
    }
}
fn main() {
    let l;
    {
        let mut p = Pin { label: "LED" };
        p.set_label("LED_STATUS");
        l = p.label();
    }
    println!("[B1] label = {l}");
}
```
Output:
```
[B1] label = LED_STATUS
```
- Bài 2: (a) `impl Pin<'_>` là đủ, vì không nhắc tới `'a`. (b) cần `impl<'a> Pin<'a>`, vì phải **gọi tên** `'a` trong chữ ký.

### ❓ Quiz
**Câu 1.** `impl MyStruct { }` (struct có 2 lifetime) lỗi gì?
A. `E0106`  B. `E0726 implicit elided lifetime not allowed here`

**Câu 2.** `fn get(&self) -> &str` trả `self.data1`: kết quả gắn với?
A. `'a` của data1  B. `&self` (rule 3)

**Câu 3.** Setter `fn set(&mut self, s: &str) { self.data1 = s; }` lỗi gì?
A. `E0621 explicit lifetime required in the type of 's'`  B. Không lỗi

**Câu 4.** `get_longest(&self, s: &str) -> &str` trả `s` lỗi vì?
A. Rule 3 gán output = lifetime của self, còn `s` có lifetime khác  B. Thiếu `mut`

**Câu 5.** `impl<'a> MyStruct<'a, 'a>` áp dụng cho instance nào?
A. Mọi instance  B. Chỉ instance có 2 field cùng lifetime

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Đã chạy thử |
| 2 | **B** | Vì vậy lỗi `E0597` ở thí nghiệm mục 3 |
| 3 | **A** | Đã chạy thử |
| 4 | **A** | "supposed to return data with lifetime `'2`..." |
| 5 | **B** | Slide trang 169 |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `impl` | `impl<'a, 'b> S<'a, 'b>` (tổng quát) · `impl<'a> S<'a, 'a>` (riêng) · `impl S<'_, '_>` (không dùng tên) |
| Getter | Rule 3 gắn với `&self` · muốn sống lâu hơn instance thì `-> &'a T` |
| Setter | Tham số phải có lifetime của field: `s1: &'a str` (nếu không: `E0621`) |
| Trả self hoặc tham số | Lifetime chung `<'c>(&'c self, s: &'c str) -> &'c str` · hoặc `where 'a: 'c` |
| Embedded | View trên dữ liệu `'static`: getter trả `&'a` để cache được |

> 🔑 **Ý quan trọng nhất:** rule 3 là mặc định **an toàn nhưng chặt** (gắn mọi thứ với `self`). Khi bạn biết dữ liệu sống lâu hơn instance, hãy **nói rõ** bằng `&'a` để kết quả không bị trói vào `self`.

---

## Bài 115: Const. and Static variables

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Phân biệt **`const`** và **`static`**: bộ nhớ, địa chỉ, lifetime
- Hiểu vì sao `static mut` cần `unsafe`, và lỗi mới của **edition 2024** khi tạo reference tới `static mut`
- Dùng cách hiện đại, an toàn: `Atomic*`, `Mutex`, `LazyLock`
- Áp dụng cho embedded: địa chỉ thanh ghi, bảng tra trong flash, cờ chia sẻ với ISR

### 1. `const`: hằng số lúc compile
```rust
const MAX_VALUE: u32 = 100;
const GREETING: &str = "Hello";            // &'static str
const GPIOA_BASE: usize = 0x4002_0000;     // embedded: địa chỉ thanh ghi
```
| Đặc điểm (slide trang 152–153) | |
|---|---|
| **Bất biến** | Không bao giờ đổi |
| **Biết lúc compile** | Không tính từ biến lúc chạy: `let n = 5; const M: i32 = n * 2;` → ⛔ `E0435: attempt to use a non-constant value in a constant` |
| **Bắt buộc ghi kiểu** | `const MAX_VALUE = 100;` → ⛔ `error: missing type for 'const' item` |
| **Thường ở global** | Dùng được ở mọi nơi trong module |
| **Tên** | `UPPER_SNAKE_CASE` (quy ước) |
| **Được "dán" (inline)** | Mỗi chỗ dùng được **thay bằng giá trị**, **không có** địa chỉ cố định riêng |

`&MAX_VALUE` tương đương `&100`: một reference **`'static`** tới giá trị trong vùng read-only của binary (slide trang 154).

**`const fn`** (xem trước): hàm chạy được **lúc compile**:
```rust
const fn kib(n: usize) -> usize { n * 1024 }
const BUF_SIZE: usize = kib(4);   // 4096, tính lúc compile
```

### 2. `static`: một địa chỉ cố định, sống suốt chương trình
```rust
static GLOBAL_VALUE: i32 = 42;
static SINE_TABLE: [u8; 8] = [128, 218, 255, 218, 128, 37, 0, 37];
```
- **Một** vị trí bộ nhớ **cố định**, lifetime **`'static`**, truy cập toàn cục (slide trang 156).
- `static` bất biến thường nằm ở `.rodata` (**flash** trên MCU). `static` có nội dung thay đổi được (`static mut`, Atomic, Mutex) nằm trong **RAM** (`.data` / `.bss`).
- **`let` không dùng được ở global:** `let x = 5;` ngoài hàm → ⛔ `error: expected item, found keyword 'let'`.

**const vs static:**
| | `const` | `static` |
|---|---|---|
| Bộ nhớ | **Không** có vị trí riêng, inline vào chỗ dùng | **Một** vị trí cố định |
| Địa chỉ `&X` hai lần | **Không đảm bảo** giống nhau | **Luôn** giống nhau |
| Lifetime | Giá trị `'static` | `'static` |
| Thay đổi được? | Không | Chỉ `static mut` (unsafe), hoặc qua Atomic/Mutex |
| Dùng khi | Số, cấu hình, địa chỉ thanh ghi | Bảng lớn (không muốn copy mỗi chỗ dùng), trạng thái toàn cục |

Chạy thử trên máy này: `std::ptr::eq(&MAX_VALUE, &MAX_VALUE)` ra `true` (cả debug lẫn release), vì compiler gộp 2 hằng giống nhau. Nhưng đây là **tối ưu hóa, không phải đảm bảo** của ngôn ngữ. Với `static` thì **luôn** `true`.

🆚 **C:**
| C | Rust |
|---|---|
| `#define MAX_VALUE 100` (thay text, không kiểu) | `const MAX_VALUE: u32 = 100;` (có kiểu, có kiểm tra) |
| `static const uint8_t table[] = {...};` (flash) | `static TABLE: [u8; N] = [...];` |
| `int counter;` (biến toàn cục đọc/ghi thoải mái) | `static mut COUNTER: i32` (bắt buộc `unsafe`) hoặc Atomic |
| `volatile` cho biến chia sẻ với ISR | Atomic (đảm bảo cả thứ tự lẫn tính nguyên tử) |

### 3. `static mut`: phải `unsafe`
Rust **không có** biến toàn cục đọc/ghi tự do, vì lý do an toàn.
```rust
static mut COUNTER: i32 = 0;

COUNTER += 1;
// ⛔ error[E0133]: use of mutable static is unsafe and requires unsafe block

unsafe { COUNTER += 1; }    // ✅ "tôi chịu trách nhiệm"
```
- **`unsafe`** = bạn, chứ không phải compiler, đảm bảo đúng: không có 2 thread/ISR cùng ghi (data race, Section 4).
- `unsafe` cũng dùng khi gọi code C/C++ (FFI), học sau.

**⚠️ Edition 2024: code trong bài giảng KHÔNG còn compile**
```rust
unsafe {
    COUNTER += 1;
    println!("COUNTER = {}", COUNTER);   // println! tạo REFERENCE tới COUNTER
}
// ⛔ error: creating a shared reference to mutable static
//    = note: shared references to mutable statics are dangerous; it's undefined behavior
//            if the static is mutated or if a mutable reference is created for it while
//            the shared reference lives
```
Lint `static_mut_refs` là **lỗi** ở edition 2024 (khóa học quay ở edition cũ hơn, khi đó chỉ là warning). **Đọc theo giá trị** (copy) thì được:
```rust
let v = unsafe { COUNTER };   // copy i32 ra, không tạo reference
println!("COUNTER = {v}");
```
(Hoặc lấy con trỏ thô `&raw const COUNTER`, học ở phần unsafe.)

### 4. ✅ Cách hiện đại: không cần `unsafe`
| Nhu cầu | Dùng | Ví dụ |
|---|---|---|
| Bộ đếm / cờ đơn giản | `AtomicU32`, `AtomicBool`... | `static TICKS: AtomicU32 = AtomicU32::new(0);` → `TICKS.fetch_add(1, Ordering::Relaxed)` |
| Dữ liệu phức tạp | `Mutex<T>` trong `static` | `static LOG: Mutex<Vec<&str>> = Mutex::new(Vec::new());` |
| Khởi tạo lúc chạy (lần đầu dùng) | `LazyLock` / `OnceLock` | `static BOOT_MSG: LazyLock<String> = LazyLock::new(\|\| ...);` |

Chạy thật: 4 thread × 1000 lần `fetch_add` → **luôn đúng 4000**. `LazyLock` chỉ khởi tạo **một lần**, ở lần dùng đầu tiên (xem output).

### 5. 💡 Embedded
| Mẫu C | Rust |
|---|---|
| `#define GPIOA_BASE 0x40020000` | `const GPIOA_BASE: usize = 0x4002_0000;` |
| `static const uint16_t sine[256]` (flash) | `static SINE_TABLE: [u16; 256] = [...];` |
| `volatile uint8_t data_ready;` set trong ISR | `static DATA_READY: AtomicBool` (Bài tập 1) |
| `static` struct chia sẻ ISR ↔ main + `__disable_irq()` | `critical_section::Mutex<RefCell<T>>` (crate embedded, chỉ nhắc tên) |
| DMA buffer toàn cục | `static mut BUF` + unsafe, hoặc `&'static mut` lấy một lần (Bài 109) |

> ⚠️ `static mut` dùng chung giữa ISR và main loop là **mẫu kinh điển của C**, nhưng chính là data race (ISR có thể chen ngang giữa đọc và ghi). Trong Rust, dùng Atomic hoặc critical-section mutex.

### 6. 💻 Code đầy đủ
📄 [projects/s17_115_const_static/src/main.rs](../projects/s17_115_const_static/src/main.rs) · chạy: `cargo run -q -p s17_115_const_static`

```rust
//! Section 17 - Bài 115: Const. and Static variables
//! Chạy: cargo run -q -p s17_115_const_static
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex};

// ── 1. const: giá trị biết lúc compile, được "dán" vào chỗ dùng ─────
const MAX_VALUE: u32 = 100;
const GREETING: &str = "Hello"; // &'static str
// const NO_TYPE = 100;
//     ⛔ error: missing type for `const` item
const GPIOA_BASE: usize = 0x4002_0000; // embedded: địa chỉ thanh ghi
const fn kib(n: usize) -> usize {
    n * 1024 // const fn: chạy được lúc compile
}
const BUF_SIZE: usize = kib(4);

// let x = 5;
//     ⛔ error: expected item, found keyword `let`  (let không dùng ở global)

// ── 2. static: MỘT địa chỉ cố định, sống suốt chương trình ('static) ─
static GLOBAL_VALUE: i32 = 42;
static SINE_TABLE: [u8; 8] = [128, 218, 255, 218, 128, 37, 0, 37]; // bảng tra trong flash

// ── 3. static mut: phải unsafe ──────────────────────────────────────
static mut COUNTER: i32 = 0;

// ── 4. Cách an toàn (không unsafe) ─────────────────────────────────
static ATOMIC_COUNTER: AtomicU32 = AtomicU32::new(0);
static LOG: Mutex<Vec<&str>> = Mutex::new(Vec::new());
static BOOT_MSG: LazyLock<String> = LazyLock::new(|| {
    println!("      (LazyLock: khởi tạo lần đầu dùng)");
    format!("boot #{}", MAX_VALUE)
});

fn main() {
    println!("[1] MAX_VALUE = {MAX_VALUE}, GREETING = {GREETING}, BUF_SIZE = {BUF_SIZE}");
    println!("[1] GPIOA_BASE = {GPIOA_BASE:#010X}");
    // let n = 5; const M: i32 = n * 2;
    //     ⛔ error[E0435]: attempt to use a non-constant value in a constant

    // Địa chỉ
    println!(
        "[2] &GLOBAL_VALUE: {:p} {:p} → ptr::eq = {}",
        &GLOBAL_VALUE,
        &GLOBAL_VALUE,
        std::ptr::eq(&GLOBAL_VALUE, &GLOBAL_VALUE)
    );
    println!(
        "[2] &MAX_VALUE:    {:p} {:p} → ptr::eq = {} (const: KHÔNG đảm bảo)",
        &MAX_VALUE,
        &MAX_VALUE,
        std::ptr::eq(&MAX_VALUE, &MAX_VALUE)
    );
    println!("[2] SINE_TABLE[2] = {}", SINE_TABLE[2]);

    // ── 3. static mut ──
    // COUNTER += 1;
    //     ⛔ error[E0133]: use of mutable static is unsafe and requires unsafe block
    // unsafe { COUNTER += 1; println!("{}", COUNTER); }
    //     ⛔ error: creating a shared reference to mutable static   (edition 2024)
    unsafe {
        COUNTER += 1;
    }
    let v = unsafe { COUNTER }; // đọc theo GIÁ TRỊ (copy), không tạo reference
    println!("[3] COUNTER = {v}");

    // ── 4. An toàn: Atomic / Mutex / LazyLock ──
    let handles: Vec<_> = (0..4)
        .map(|_| {
            std::thread::spawn(|| {
                for _ in 0..1000 {
                    ATOMIC_COUNTER.fetch_add(1, Ordering::Relaxed);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    println!(
        "[4] ATOMIC_COUNTER (4 thread × 1000) = {}",
        ATOMIC_COUNTER.load(Ordering::Relaxed)
    );
    LOG.lock().unwrap().push("init");
    LOG.lock().unwrap().push("run");
    println!("[4] LOG = {:?}", LOG.lock().unwrap());
    println!("[4] trước khi dùng BOOT_MSG");
    println!("[4] BOOT_MSG = {}", *BOOT_MSG);
    println!("[4] BOOT_MSG lần 2 = {}", *BOOT_MSG);
}
```

**Output** (địa chỉ sẽ khác trên máy bạn):
```
[1] MAX_VALUE = 100, GREETING = Hello, BUF_SIZE = 4096
[1] GPIOA_BASE = 0x40020000
[2] &GLOBAL_VALUE: 0x7ff64a42ca90 0x7ff64a42ca90 → ptr::eq = true
[2] &MAX_VALUE:    0x7ff64a42ca94 0x7ff64a42ca94 → ptr::eq = true (const: KHÔNG đảm bảo)
[2] SINE_TABLE[2] = 255
[3] COUNTER = 1
[4] ATOMIC_COUNTER (4 thread × 1000) = 4000
[4] LOG = ["init", "run"]
[4] trước khi dùng BOOT_MSG
      (LazyLock: khởi tạo lần đầu dùng)
[4] BOOT_MSG = boot #100
[4] BOOT_MSG lần 2 = boot #100
```

### 🏋️ Bài tập
**Bài 1 (embedded):** "ISR" bật cờ `DATA_READY` và tăng `TICKS`, main loop kiểm tra rồi xóa cờ. **Không dùng `unsafe`.**

**Bài 2:** khai báo `BAUD_TABLE` (static) và địa chỉ thanh ghi `UART0_DR = UART0_BASE + 0x00` (const tính lúc compile).

**Lời giải** (đã chạy):
```rust
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// Bài 1: cờ "data ready" do "ISR" bật, main loop đọc — không cần unsafe
static DATA_READY: AtomicBool = AtomicBool::new(false);
static TICKS: AtomicU32 = AtomicU32::new(0);

/// Bài 2: bảng tra cứu trong flash + địa chỉ thanh ghi là const
static BAUD_TABLE: [u32; 4] = [9_600, 19_200, 57_600, 115_200];
const UART0_BASE: usize = 0x4000_C000;
const UART_DR_OFFSET: usize = 0x00;
const UART0_DR: usize = UART0_BASE + UART_DR_OFFSET; // tính lúc compile

fn fake_isr() {
    TICKS.fetch_add(1, Ordering::Relaxed);
    DATA_READY.store(true, Ordering::Release);
}

fn main() {
    for _ in 0..3 {
        fake_isr();
    }
    if DATA_READY.swap(false, Ordering::Acquire) {
        println!("[B1] data ready! ticks = {}", TICKS.load(Ordering::Relaxed));
    }
    println!("[B1] DATA_READY sau khi xử lý = {}", DATA_READY.load(Ordering::Relaxed));
    println!("[B2] BAUD_TABLE[3] = {}, UART0_DR = {UART0_DR:#010X}", BAUD_TABLE[3]);
}
```
Output:
```
[B1] data ready! ticks = 3
[B1] DATA_READY sau khi xử lý = false
[B2] BAUD_TABLE[3] = 115200, UART0_DR = 0x4000C000
```
- `swap(false, ...)`: đọc **và** xóa cờ trong **một** thao tác nguyên tử. Không có khe hở để ISR chen vào giữa đọc và xóa (C với `volatile` thì có khe hở này).
- `Ordering::Release` / `Acquire`: đảm bảo dữ liệu ISR ghi **trước** khi bật cờ thì main thấy được **sau** khi đọc cờ. Chi tiết ở phần concurrency.

### ❓ Quiz
**Câu 1.** `const X = 5;` lỗi gì?
A. `missing type for 'const' item`  B. Không lỗi

**Câu 2.** `const` có địa chỉ cố định không?
A. Có  B. Không, được inline. `&X` hai lần không đảm bảo cùng địa chỉ

**Câu 3.** `COUNTER += 1;` với `static mut COUNTER` (ngoài unsafe)?
A. `E0133 use of mutable static is unsafe`  B. OK

**Câu 4.** Edition 2024: `unsafe { println!("{}", COUNTER) }` với `static mut`?
A. OK  B. ⛔ `creating a shared reference to mutable static`

**Câu 5.** Bộ đếm toàn cục an toàn đa luồng **không cần unsafe**?
A. `static mut u32`  B. `static AtomicU32`

**Câu 6.** `let x = 5;` ở ngoài hàm?
A. OK  B. ⛔ `expected item, found keyword 'let'`

**Câu 7.** Bảng sine 256 phần tử nên là?
A. `const` (copy mỗi chỗ dùng)  B. `static` (một bản trong flash)

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Kiểu bắt buộc |
| 2 | **B** | Inline, chỉ có giá trị |
| 3 | **A** | Đã chạy thử |
| 4 | **B** | Lint `static_mut_refs` là lỗi ở edition 2024 |
| 5 | **B** | `fetch_add` nguyên tử |
| 6 | **B** | Global chỉ có item: `fn`, `const`, `static`, `struct`... |
| 7 | **B** | Một địa chỉ, không nhân bản |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `const` | Biết lúc compile, bắt buộc kiểu, `UPPER_SNAKE_CASE`, **inline** (không địa chỉ riêng) |
| `const fn` | Tính lúc compile: `const BUF: usize = kib(4);` |
| `static` | **Một** địa chỉ, `'static`, global · bất biến thì ở flash/rodata |
| `static mut` | Cần `unsafe` (`E0133`) · edition 2024 cấm tạo reference (`static_mut_refs`) → đọc theo giá trị |
| Hiện đại | `Atomic*` · `Mutex` trong static · `LazyLock` / `OnceLock` |
| Embedded | `const` cho địa chỉ thanh ghi · `static` cho bảng trong flash · Atomic thay `volatile` + `static mut` |

> 🔑 **Ý quan trọng nhất:** `const` = **giá trị** (dán vào chỗ dùng), `static` = **vị trí** (một địa chỉ suốt chương trình). Trạng thái toàn cục thay đổi được thì dùng **Atomic / Mutex**, không dùng `static mut`.

---

## 🏁 Tổng kết Section 17: Lifetimes

| Chủ đề | Nhớ gì |
|---|---|
| Lifetime | Thời gian reference hợp lệ · **không vượt quá referent** · kiểm tra lúc compile, 0 chi phí lúc chạy |
| Lỗi chính | `E0597` (dùng quá hạn) · `E0515` (trả ref tới local) · `E0106` (thiếu annotation) · `E0621` (tham số thiếu lifetime) · "lifetime may not live long enough" |
| Annotation | `fn f<'a>(x: &'a T) -> &'a T`: **hợp đồng** "kết quả mượn từ x", không đổi lifetime thật |
| Lifetime chung | `'a` cho nhiều tham số = **phần giao** (cái ngắn hơn) |
| Elision | Rule 1: mỗi `&` một lifetime · Rule 2: 1 input lifetime → output · Rule 3: `&self` → output. Đếm **số `&`**, không đếm số tham số |
| Struct | `struct S<'a> { x: &'a T }` · instance không sống lâu hơn dữ liệu · `&S` ẩn thêm lifetime (`&S<'_>`) |
| Method | `impl<'a> S<'a>` · rule 3 gắn với self · trả `&'a` để kết quả sống lâu hơn instance · setter nhận `&'a` |
| `'static` | Literal, `static`, `const`: sống suốt chương trình |
| const / static | `const` inline · `static` một địa chỉ · `static mut` cần unsafe (2024: cấm reference) · dùng Atomic/Mutex/LazyLock |
| Embedded | Parse zero-copy (`&'a [u8]`) · DMA buffer phải sống lâu hơn DMA (`'static`) · bảng trong flash là `static` · cờ ISR là Atomic |
| Khác C | Mọi quy tắc "đừng dùng con trỏ sau khi buffer chết" (chỉ là comment trong C) thành **chữ ký được compiler kiểm tra** |

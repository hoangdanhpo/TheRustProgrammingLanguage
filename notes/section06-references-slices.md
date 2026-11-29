# Section 6: References and Slices

> ⚠️ Tên section là **tạm đặt** (slide PDF ghi chung là "References"). Kiểm tra lại tên trên Udemy để sửa cho đúng.
>
> Slide: `rust-part-1-...pdf`, trang 117–144.

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 28 | References | [Bài 28](#bài-28-references) | [s06_28_references](../projects/s06_28_references/src/main.rs) |
| 29 | Borrow, Borrower and Referent | [Bài 29](#bài-29-borrow-borrower-and-referent) | [s06_29_borrowing](../projects/s06_29_borrowing/src/main.rs) |
| 30 | slice data type | [Bài 30](#bài-30-slice-data-type) | [s06_30_slices](../projects/s06_30_slices/src/main.rs) |
| 31 | Std. library functions of the slice data type | [Bài 31](#bài-31-std-library-functions-of-the-slice-data-type) | [s06_31_slice_methods](../projects/s06_31_slice_methods/src/main.rs) |

➡️ [Tổng kết Section 6](#-tổng-kết-section-6)

---

## Bài 28: References

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu **reference** là gì, và vì sao phải học reference trước khi học **slice**
- So sánh được reference của Rust với con trỏ C: giống ở đâu, **khác** ở đâu
- Đọc được sơ đồ bộ nhớ **referent ↔ reference**
- Phân biệt dereference **thủ công** (`*r`) và **tự động** (trong `println!`)
- In được địa chỉ bằng `{:p}`

### 1. Vì sao học reference trước slice?
- **Slice** = một **reference** tới **một đoạn liên tiếp** của mảng, chuỗi hoặc vector.
- Nên phải hiểu reference trước thì mới hiểu được slice (Bài 30).

### 2. Reference là gì?
**Reference** (tham chiếu) ≈ **con trỏ C**: nó **lưu địa chỉ** của một giá trị khác.

Nhưng **khác con trỏ C** ở 3 điểm quan trọng (slide trang 119):
| | Con trỏ C | Reference Rust |
|---|---|---|
| Mặc định | Đọc **và ghi** được (`int *p`) | **Chỉ đọc** (immutable). Muốn ghi phải `&mut` (Bài 29) |
| NULL | Có thể `NULL` → crash khi deref | **Không bao giờ null**. "Có thể không có" thì dùng `Option<&T>` |
| Dangling (trỏ vào vùng đã giải phóng) | Có thể | **Không bao giờ**: borrow checker đảm bảo reference **không sống lâu hơn** referent |
| Số học con trỏ (`p++`) | Có | **Không** (safe Rust) |

### 3. Tạo reference: toán tử `&`
```rust
let value: i32 = 42;        // referent: giá trị được trỏ tới
let ref_of_value = &value;  // reference: lưu ĐỊA CHỈ của value
```
| Biến | Kiểu |
|---|---|
| `value` | `i32` |
| `ref_of_value` | **`&i32`** (reference tới i32) |

**Sơ đồ bộ nhớ** (slide trang 121, địa chỉ giả định):
```
                 Stack memory
          ┌──────────────────────┐
  0x200   │          42          │  value          ← REFERENT
          ├──────────────────────┤
          │         ...          │
          ├──────────────────────┤
  0x400   │        0x200         │  ref_of_value   ← REFERENCE (borrower)
          └──────────┬───────────┘
                     │ trỏ tới (chứa địa chỉ 0x200)
                     └──────────────► value
```
- Cả 2 đều là biến local, nên nằm trên **stack**.
- `ref_of_value` **chứa địa chỉ** `0x200` của `value`, nên ta nói nó **trỏ tới** `value`.
- Đây là **immutable reference**: không sửa được `value` qua `ref_of_value`.

🆚 **C tương đương** (slide trang 120):
```c
const int value = 42;
const int *const pointer_to_value = &value;   // const ở CẢ 2 phía
printf("value = %d\n", *pointer_to_value);
```
| C | Ý nghĩa | Rust |
|---|---|---|
| `const int *` | Không sửa **dữ liệu** qua con trỏ | `&i32` (mặc định) |
| `* const` | Không đổi **con trỏ** sang trỏ chỗ khác | `let r` (biến không `mut`) |
| `const int *const p` | Cả hai | `let r: &i32 = &value;` |

Rust "const" **mặc định** cả 2 phía. C phải tự nhớ viết `const` hai lần.

### 4. Dereference: thủ công `*` và tự động
```rust
println!("{}", *ref_of_value);   // 42 ← manual dereferencing (giống C: *p)
println!("{}", ref_of_value);    // 42 ← automatic dereferencing!
```
**Bất ngờ:** dòng 2 **không** in địa chỉ mà vẫn in `42`. Vì sao?
- `println!("{}", ...)` gọi trait **`Display`**.
- `Display` của reference được cài đặt để **in giá trị được trỏ tới**, không in địa chỉ (slide trang 122). Đây là **tự động dereference** cho tiện.

**Nhưng ở chỗ khác thì Rust KHÔNG tự deref** (slide trang 123):
```rust
let tmp: i32 = ref_of_value;
// ⛔ error[E0308]: mismatched types — expected `i32`, found `&i32`
let tmp: i32 = *ref_of_value;     // ✅

fn print_value(val: i32) { ... }
print_value(ref_of_value);        // ⛔ E0308: hàm đòi i32
print_value(*ref_of_value);       // ✅
```
→ `&i32` và `i32` là **2 kiểu khác nhau**. Chỉ một số chỗ "tiện lợi" (in ấn, gọi method, toán tử) mới tự deref.

### 5. In địa chỉ: `{:p}`
```rust
println!("{:p}", ref_of_value);    // địa chỉ của value  (= nội dung của reference)
println!("{:p}", &ref_of_value);   // địa chỉ của CHÍNH biến reference
```
Chạy thật trên máy (64-bit):
```
ref_of_value  = 0xac893ff6c4   ← địa chỉ của value
&value        = 0xac893ff6c4   ← giống hệt
&ref_of_value = 0xac893ff6c8   ← biến reference nằm ngay cạnh trên stack
```
🆚 C: `printf("%p", (void*)p);` và `printf("%p", (void*)&p);`

`&i32` chiếm **8 byte** trên máy 64-bit (= 1 con trỏ). Trên MCU 32-bit như ARM Cortex-M, ESP32 thì là 4 byte.

> 💡 **Embedded:** địa chỉ thay đổi mỗi lần chạy trên PC (do ASLR, cơ chế ngẫu nhiên hóa vùng nhớ). Trên MCU không có hệ điều hành thì địa chỉ stack ổn định hơn, nhưng **không bao giờ nên dựa vào** giá trị địa chỉ cụ thể trong logic.

### 6. ⚠️ Nâng cao: "không null" thì làm sao biểu diễn "không có"? (bổ sung)
```c
sensor_t *find_sensor(int id);    // C: trả NULL nếu không tìm thấy → người gọi hay QUÊN kiểm tra
```
```rust
fn find_sensor(id: u8) -> Option<&Sensor>  // Rust: None / Some(&sensor) → BẮT BUỘC xử lý
```
`Option<&T>` **cùng kích thước** với `&T` (compiler dùng giá trị 0 làm `None`), nên **không tốn thêm byte nào** so với con trỏ C, nhưng an toàn.

### 7. 💻 Code đầy đủ
📄 [projects/s06_28_references/src/main.rs](../projects/s06_28_references/src/main.rs) · chạy: `cargo run -q -p s06_28_references`

```rust
//! Section 6 - Bài 28: References
//! Chạy: cargo run -q -p s06_28_references
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Tạo reference bằng & ─────────────────────────────────────
    let value: i32 = 42; // referent (giá trị được trỏ tới)
    let ref_of_value = &value; // reference: kiểu &i32 (≈ con trỏ C)
    println!(
        "[1] value: {}, ref_of_value: {}",
        type_of(&value),
        type_of(&ref_of_value)
    );

    // ── 2. Dereference: thủ công (*) và tự động ─────────────────────
    println!("[2] *ref_of_value = {}", *ref_of_value); // manual dereferencing
    println!("[2]  ref_of_value = {}", ref_of_value); // automatic: Display in ra GIÁ TRỊ, không in địa chỉ

    // let tmp: i32 = ref_of_value;
    //     ⛔ error[E0308]: mismatched types — expected `i32`, found `&i32`
    let tmp: i32 = *ref_of_value; // ✅ phải * để lấy giá trị
    print_value(tmp);
    print_value(*ref_of_value); // ✅ hàm nhận i32 → truyền *ref

    // ── 3. In địa chỉ bằng {:p} ─────────────────────────────────────
    println!(
        "[3] {{:p}} ref_of_value  = {:p}  ← địa chỉ của value (nội dung của reference)",
        ref_of_value
    );
    println!("[3] {{:p}} &value        = {:p}  ← cùng địa chỉ", &value);
    println!(
        "[3] {{:p}} &ref_of_value = {:p}  ← địa chỉ của CHÍNH biến reference",
        &ref_of_value
    );

    // ── 4. Kích thước: reference = 1 con trỏ ────────────────────────
    println!(
        "[4] size_of::<i32>() = {} byte, size_of::<&i32>() = {} byte (máy 64-bit)",
        size_of::<i32>(),
        size_of::<&i32>()
    );

    // ── 5. Reference immutable mặc định ─────────────────────────────
    // *ref_of_value = 100;
    //     ⛔ error[E0594]: cannot assign to `*ref_of_value`, which is behind a `&` reference

    // ── 6. Reference không bao giờ null: muốn "có thể không có" → Option ─
    let maybe: Option<&i32> = None; // ≈ con trỏ NULL, nhưng BẮT BUỘC kiểm tra
    match maybe {
        Some(r) => println!("[6] có giá trị {r}"),
        None => println!("[6] Option<&i32> = None (Rust không có reference null)"),
    }
}

fn print_value(val: i32) {
    println!("[2] print_value: {val}");
}

fn type_of<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}
```

**Output** (địa chỉ sẽ khác trên máy bạn):
```
[1] value: i32, ref_of_value: &i32
[2] *ref_of_value = 42
[2]  ref_of_value = 42
[2] print_value: 42
[2] print_value: 42
[3] {:p} ref_of_value  = 0xac893ff6c4  ← địa chỉ của value (nội dung của reference)
[3] {:p} &value        = 0xac893ff6c4  ← cùng địa chỉ
[3] {:p} &ref_of_value = 0xac893ff6c8  ← địa chỉ của CHÍNH biến reference
[4] size_of::<i32>() = 4 byte, size_of::<&i32>() = 8 byte (máy 64-bit)
[6] Option<&i32> = None (Rust không có reference null)
```

### 🏋️ Bài tập
**Bài 1:** tạo `let a: u8 = 7; let r = &a; let rr = &r;`. In giá trị qua `r` và `rr`. `rr` có kiểu gì? Kích thước bao nhiêu?

**Bài 2 (embedded):** viết `fn read_mode(reg: &u32) -> u32` trả về trường **MODE** (bit 4..7) của một "thanh ghi" truyền vào bằng reference.

**Lời giải** (đã chạy):
```rust
/// Bài 2: đọc trường MODE (bit 4..=7) của một "thanh ghi" qua reference
fn read_mode(reg: &u32) -> u32 {
    (*reg >> 4) & 0xF
}

fn main() {
    // Bài 1
    let a: u8 = 7;
    let r = &a;
    let rr = &r; // reference tới reference: &&u8
    println!("a = {a}, *r = {}, **rr = {}, rr = {rr}", *r, **rr);
    println!("type: r = &u8 ({} byte), rr = &&u8 ({} byte)", size_of_val(&r), size_of_val(&rr));
    // Bài 2
    let ctrl_reg: u32 = 0b1010_0110_0001;
    println!("ctrl_reg = {ctrl_reg:#014b}, MODE = {:#06b}", read_mode(&ctrl_reg));
}
```
Output:
```
a = 7, *r = 7, **rr = 7, rr = 7
type: r = &u8 (8 byte), rr = &&u8 (8 byte)
ctrl_reg = 0b101001100001, MODE = 0b0110
```
- `rr` có kiểu `&&u8` (reference tới reference). `**rr` = 7, và `println!("{rr}")` vẫn in `7` (tự deref nhiều lớp).
- Mọi reference đều 8 byte trên máy 64-bit, **không phụ thuộc** kiểu được trỏ tới.

### ❓ Quiz
**Câu 1.** `let r = &value;` với `value: i32`. Kiểu của `r` là?
A. `i32`  B. `&i32`  C. `*i32`

**Câu 2.** `println!("{}", r)` in ra gì?
A. Địa chỉ  B. Giá trị của `value` (tự động deref)

**Câu 3.** Muốn in địa chỉ thì dùng gì?
A. `{:x}`  B. `{:p}`  C. `{:?}`

**Câu 4.** `let t: i32 = r;` có compile không?
A. Có  B. Không: `E0308 expected i32, found &i32`

**Câu 5.** Reference Rust có thể null không?
A. Có  B. Không, dùng `Option<&T>` khi cần "có thể không có"

**Câu 6.** `const int *const p = &v;` trong C tương đương Rust nào?
A. `let p = &v;`  B. `let mut p = &mut v;`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `&` tạo reference |
| 2 | **B** | `Display` của reference in giá trị được trỏ tới |
| 3 | **B** | `{:p}` = pointer |
| 4 | **B** | Ngoài vài chỗ tiện lợi, Rust không tự deref. Phải viết `*r` |
| 5 | **B** | Đảm bảo của ngôn ngữ |
| 6 | **A** | Mặc định không sửa dữ liệu (`&`) và không đổi con trỏ (không `mut`) |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Reference | `&x` lưu địa chỉ của `x`. Kiểu `&T`. ≈ con trỏ C nhưng **immutable mặc định, không null, không dangling** |
| Referent / reference | Giá trị được trỏ tới / biến giữ địa chỉ |
| Deref | `*r` thủ công · `println!("{}", r)` tự động in giá trị |
| `&T` ≠ `T` | Gán, truyền tham số: phải `*r` |
| Địa chỉ | `{:p}`: `r` → địa chỉ referent · `&r` → địa chỉ biến reference |
| C tương đương | `&i32` ≈ `const int *const` |

> 🔑 **Ý quan trọng nhất:** reference = con trỏ C **đã được "rào" an toàn**: mặc định chỉ đọc, không bao giờ NULL, không bao giờ trỏ vào vùng nhớ đã chết.

---

## Bài 29: Borrow, Borrower and Referent

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu các thuật ngữ **borrow**, **borrower**, **referent**
- Phân biệt **immutable borrow** (`&`) và **mutable borrow** (`&mut`)
- Thuộc quy tắc **"single write OR multiple read"** và các lỗi `E0594`, `E0596`, `E0499`, `E0502`
- Hiểu **NLL**: vì sao code của giảng viên **compile được** cho tới khi dùng lại `ref1`

### 1. Thuật ngữ
```rust
let num1 = 50;              // REFERENT: giá trị bị mượn
let ref_of_num1 = &num1;    //  ↑ BORROW (phép mượn) · ref_of_num1 = BORROWER (= reference)
```
| Thuật ngữ | Nghĩa |
|---|---|
| **Borrow** | Phép tạo reference bằng `&` / `&mut`: **mượn** để dùng, **không lấy quyền sở hữu** |
| **Borrower** | Biến giữ reference (`ref_of_num1`) |
| **Referent** | Giá trị/biến được trỏ tới (`num1`) |

Truyền `&num` vào hàm `fn print_value(arg: &i32)` **cũng là một borrow**: hàm mượn để đọc.

> 💡 Hình dung: bạn **cho mượn** quyển sách. Người mượn được đọc (hoặc được ghi chú nếu bạn cho phép), nhưng sách **vẫn là của bạn**, và họ phải trả trước khi bạn vứt sách đi.

### 2. Immutable borrow `&`: chỉ đọc
```rust
let mut num1 = 50;          // referent CÓ mut
let r = &num1;              // nhưng borrow KHÔNG mut
*r = 100;
// ⛔ error[E0594]: cannot assign to `*r`, which is behind a `&` reference
```
**Referent `mut` không đủ**: quyền ghi phụ thuộc vào **loại borrow**.

### 3. Mutable borrow `&mut`: đọc và ghi
```rust
let mut num1 = 50;
let r = &mut num1;          // mutable borrow → r: &mut i32 (mutable reference)
*r = 100;                   // ✅ sửa referent qua reference
println!("{num1}");         // 100
```

**Không thể `&mut` một biến immutable** (slide trang 127):
```rust
let num1 = 50;              // KHÔNG mut
let r = &mut num1;
// ⛔ error[E0596]: cannot borrow `num1` as mutable, as it is not declared as mutable
```

**Bảng tổng hợp 4 trường hợp:**
| Referent | Borrow | Kết quả |
|---|---|---|
| `let x` | `&x` | ✅ chỉ đọc |
| `let x` | `&mut x` | ⛔ `E0596` |
| `let mut x` | `&x` | ✅ chỉ đọc (`*r = ..` → `E0594`) |
| `let mut x` | `&mut x` | ✅ đọc và ghi |

**Kiểu:** `&num1` → `&i32` · `&mut num1` → `&mut i32` (`&i32` và `&mut i32` là 2 kiểu khác nhau).

🆚 **C:** `const int *p` ≈ `&i32` · `int *p` ≈ `&mut i32`. Nhưng C cho phép `(int*)p` để **gỡ const** và ghi lén. Rust thì không.

### 4. ⭐ Quy tắc: "single write OR multiple read"
Tại **một thời điểm**, với một referent, bạn chỉ có **MỘT trong HAI**:
- **Nhiều** `&` (nhiều người đọc), **hoặc**
- **Đúng một** `&mut` (một người ghi, và không ai khác được đọc)

```
        ✅ nhiều người đọc               ✅ một người ghi               ⛔ đọc + ghi lẫn lộn
   ┌──────┐                       ┌──────┐                      ┌──────┐
   │ &num │──┐                    │&mut  │──┐                   │ &num │──┐
   └──────┘  │   ┌──────┐         │ num  │  │  ┌──────┐         └──────┘  │  ┌──────┐
   ┌──────┐  ├──►│ num  │         └──────┘  └─►│ num  │         ┌──────┐  ├─►│ num  │ ← đọc thấy giá trị
   │ &num │──┤   └──────┘                      └──────┘         │&mut  │──┘  └──────┘   đang bị sửa dở?
   └──────┘  │                                                  │ num  │
   ┌──────┐  │                                                  └──────┘
   │ &num │──┘
   └──────┘
```
**Vì sao?** Chỉ có người đọc thì không thể có data race. Nguy hiểm chỉ xuất hiện khi **có người ghi** trong lúc người khác đang đọc/ghi (Section 4, Bài 22).

| Code | Lỗi |
|---|---|
| 2 lần `&mut num1` cùng dùng | ⛔ `error[E0499]: cannot borrow 'num1' as mutable more than once at a time` |
| `&mut` rồi `&`, `&mut` còn dùng sau | ⛔ `error[E0502]: cannot borrow 'num1' as immutable because it is also borrowed as mutable` |
| `&` rồi `&mut`, `&` còn dùng sau | ⛔ `error[E0502]: cannot borrow 'num1' as mutable because it is also borrowed as immutable` |

### 5. ⭐ NLL: vì sao code của giảng viên "lúc compile được, lúc không"?
Trong bài giảng:
```rust
let ref1 = &num1;          // immutable borrow
let ref2 = &mut num1;      // mutable borrow
*ref2 = 200;
// → COMPILE ĐƯỢC! (giảng viên ngạc nhiên)

println!("{ref1}");        // thêm dòng này → ⛔ E0502
```
**Lý do: NLL** (Non-Lexical Lifetimes, bổ sung). Một borrow **không kéo dài tới hết `{ }`**, mà **kết thúc ở lần dùng CUỐI CÙNG** của reference.

```
dòng   code                    ref1 còn sống?     ref2 còn sống?
 1     let ref1 = &num1;       ███                                 
 2     let ref2 = &mut num1;      (hết: không dùng nữa)  ███
 3     *ref2 = 200;                                       ███
       → không chồng lấn → ✅

 1     let ref1 = &num1;       ███
 2     let ref2 = &mut num1;   ███  ←────── chồng lấn ──► ███  ⛔
 3     *ref2 = 200;            ███                        ███
 4     println!("{ref1}");     ███ (vẫn dùng ở đây)
```
Vì thế code mẫu dùng `ref1` **xong** rồi mới `&mut`, và compile được:
```rust
let ref1 = &num1;
println!("{ref1}");        // lần dùng cuối của ref1
let ref2 = &mut num1;      // ✅
```

> 💡 **Embedded:** quy tắc này giống **mutex trong RTOS**, nhưng được kiểm tra **lúc compile**, không tốn chu kỳ CPU nào. Trong C với FreeRTOS, việc "task A đang đọc buffer thì ISR không được ghi" phụ thuộc hoàn toàn vào kỷ luật của lập trình viên.

### 6. 💻 Code đầy đủ
📄 [projects/s06_29_borrowing/src/main.rs](../projects/s06_29_borrowing/src/main.rs) · chạy: `cargo run -q -p s06_29_borrowing`

```rust
//! Section 6 - Bài 29: Borrow, Borrower and Referent
//! Chạy: cargo run -q -p s06_29_borrowing
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Immutable borrow ─────────────────────────────────────────
    let num1 = 50; // referent
    let ref_of_num1 = &num1; // borrow operation · ref_of_num1 = borrower
    println!("[1] *ref_of_num1 = {}", *ref_of_num1);

    // ── 2. Referent mut nhưng borrow immutable → vẫn chỉ đọc ────────
    let mut num1 = 50;
    let r_read = &num1;
    // *r_read = 100;
    //     ⛔ error[E0594]: cannot assign to `*r_read`, which is behind a `&` reference
    println!("[2] r_read = {r_read} (chỉ đọc được)");

    // ── 3. Mutable borrow: &mut ─────────────────────────────────────
    let r_write = &mut num1; // kiểu &mut i32
    *r_write = 100; // sửa referent qua reference
    println!("[3] sau *r_write = 100 → num1 = {num1}");

    // ── 4. Không thể &mut một biến immutable ────────────────────────
    let fixed = 32;
    // let r = &mut fixed;
    //     ⛔ error[E0596]: cannot borrow `fixed` as mutable, as it is not declared as mutable
    println!("[4] fixed = {fixed}");

    // ── 5. Nhiều immutable borrow cùng lúc: OK (nhiều người đọc) ─────
    let num = 32;
    let ref1 = &num; // 1st borrow
    let ref2 = &num; // 2nd borrow
    print_value(&num); // 3rd borrow (hàm cũng "mượn")
    println!("[5] ref1 = {}, ref2 = {}", *ref1, *ref2);

    // ── 6. Kiểu của borrow ──────────────────────────────────────────
    let mut n = 10;
    {
        let r1 = &n;
        println!("[6] r1: {}", type_of(&r1));
    }
    let r2 = &mut n;
    println!("[6] r2: {}", type_of(&r2));
    *r2 += 1;

    // ── 7. Quy tắc "single write OR multiple read" ──────────────────
    let mut num1 = 50;
    // (a) 2 mutable borrow:
    // let ref1 = &mut num1;
    // let ref2 = &mut num1;
    // *ref1 += 1; *ref2 = 200;
    //     ⛔ error[E0499]: cannot borrow `num1` as mutable more than once at a time
    //
    // (b) &mut rồi & mà &mut còn dùng sau đó:
    // let ref1 = &mut num1;
    // let ref2 = &num1;
    // *ref1 += 1; println!("{ref2}");
    //     ⛔ error[E0502]: cannot borrow `num1` as immutable because it is also borrowed as mutable
    //
    // (c) & rồi &mut mà & còn dùng sau đó:
    // let ref1 = &num1;
    // let ref2 = &mut num1;
    // *ref2 = 200; println!("{ref1}");
    //     ⛔ error[E0502]: cannot borrow `num1` as mutable because it is also borrowed as immutable

    // ✅ (d) Giống (c) nhưng ref1 KHÔNG dùng lại → compile được (NLL: borrow hết hạn ở lần dùng cuối)
    let ref1 = &num1;
    println!("[7] ref1 = {ref1}  ← lần dùng CUỐI của ref1, borrow kết thúc ở đây");
    let ref2 = &mut num1; // OK: không còn ai đang đọc
    *ref2 = 200;
    println!("[7] num1 = {num1}");

    // ✅ (e) Các &mut nối tiếp nhau (không chồng lấn) → OK
    let a = &mut num1;
    *a += 1;
    let b = &mut num1;
    *b += 1;
    println!("[7] sau 2 lần &mut nối tiếp: num1 = {num1}");
}

/// Hàm cũng "mượn" num dạng chỉ đọc
fn print_value(arg: &i32) {
    println!("[5] print_value: {}", *arg);
}

fn type_of<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}
```

**Output:**
```
[1] *ref_of_num1 = 50
[2] r_read = 50 (chỉ đọc được)
[3] sau *r_write = 100 → num1 = 100
[4] fixed = 32
[5] print_value: 32
[5] ref1 = 32, ref2 = 32
[6] r1: &i32
[6] r2: &mut i32
[7] ref1 = 50  ← lần dùng CUỐI của ref1, borrow kết thúc ở đây
[7] num1 = 200
[7] sau 2 lần &mut nối tiếp: num1 = 202
```

### 🏋️ Bài tập
**Bài 1:** viết `fn increment(counter: &mut u32)` tăng bộ đếm thêm 1. Gọi 3 lần từ `main`.

**Bài 2:** đoạn sau **không compile**. Sửa bằng cách **đổi thứ tự** (không xóa dòng nào):
```rust
let mut x = 10;
let r1 = &x;
let r2 = &mut x;
*r2 += 5;
println!("r1 = {r1}");
println!("x = {x}");
```

**Bài 3 (embedded):** viết `fn toggle(led_on: &mut bool)` đảo trạng thái LED, và `fn report(led_on: &bool) -> &'static str` trả `"ON"` / `"OFF"`. Toggle 3 lần, mỗi lần in trạng thái.

**Lời giải** (đã chạy):
```rust
/// Bài 1: tăng bộ đếm qua &mut (≈ truyền con trỏ trong C)
fn increment(counter: &mut u32) {
    *counter += 1;
}

/// Bài 3: cập nhật trạng thái LED qua &mut, đọc qua &
fn toggle(led_on: &mut bool) {
    *led_on = !*led_on;
}
fn report(led_on: &bool) -> &'static str {
    if *led_on { "ON" } else { "OFF" }
}

fn main() {
    let mut count = 0;
    increment(&mut count);
    increment(&mut count);
    increment(&mut count);
    println!("count = {count}");

    // Bài 2: bản đã sửa — dùng xong r1 rồi mới &mut
    let mut x = 10;
    let r1 = &x;
    println!("r1 = {r1}");
    let r2 = &mut x;
    *r2 += 5;
    println!("x = {x}");

    let mut led = false;
    for _ in 0..3 {
        toggle(&mut led);
        println!("LED: {}", report(&led));
    }
}
```
Output:
```
count = 3
r1 = 10
x = 15
LED: ON
LED: OFF
LED: ON
```
- Bài 2: chuyển `println!("r1 = {r1}")` lên **ngay sau** `let r1`. Khi đó `r1` hết hạn trước `&mut` (NLL).
- 🆚 Bài 1 trong C: `void increment(uint32_t *c) { (*c)++; }` và gọi `increment(&count)`. Rust bắt buộc ghi `&mut` ở **cả nơi gọi**, nên đọc code là biết ngay hàm có sửa biến hay không.

### ❓ Quiz
**Câu 1.** `let x = 5; let r = &mut x;` lỗi gì?
A. `E0594`  B. `E0596`  C. `E0499`

**Câu 2.** `let mut x = 5; let r = &x; *r = 6;` lỗi gì?
A. `E0594`  B. `E0596`  C. Không lỗi

**Câu 3.** Có thể có bao nhiêu `&x` cùng lúc?
A. 1  B. Bao nhiêu cũng được (nếu không có `&mut x` đang sống)

**Câu 4.** Kiểu của `&mut num` (với `num: i32`)?
A. `&i32`  B. `mut &i32`  C. `&mut i32`

**Câu 5.** Đoạn sau có compile không?
```rust
let mut n = 1;
let a = &n;
let b = &mut n;
*b = 2;
```
A. Có (NLL: `a` không dùng sau khi có `b`)  B. Không

**Câu 6.** Quy tắc borrow của Rust tên là gì?
A. Single read or multiple write  B. Single write or multiple read

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Referent không `mut` thì không cho mượn ghi |
| 2 | **A** | Ghi qua `&` reference |
| 3 | **B** | Nhiều người đọc là an toàn |
| 4 | **C** | |
| 5 | **A** | Borrow kết thúc ở lần dùng cuối (đã chạy thử `e6.rs`: chỉ có warning `unused variable`) |
| 6 | **B** | |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Borrow / borrower / referent | Phép mượn `&` / biến giữ reference / giá trị bị mượn |
| `&x` | Immutable borrow → `&T`, chỉ đọc (ghi → `E0594`) |
| `&mut x` | Mutable borrow → `&mut T`, đọc và ghi. `x` phải `mut` (nếu không → `E0596`) |
| Quy tắc | **Single write OR multiple read**: 2 `&mut` → `E0499` · trộn `&` và `&mut` → `E0502` |
| NLL | Borrow kết thúc ở **lần dùng cuối**, không phải ở cuối `{ }` |

> 🔑 **Ý quan trọng nhất:** **nhiều người đọc HOẶC một người ghi**: quy tắc mà mọi hệ thống đa luồng cần, được Rust kiểm tra lúc compile, nên **data race không thể xảy ra** trong safe Rust.

---

## Bài 30: slice data type

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu **slice** là gì: một **borrow** tới một đoạn **liên tiếp** của dữ liệu
- Tạo slice bằng **range expression** `..`, `..=`, `start..`, `..end`
- Hiểu slice là **fat pointer** (con trỏ + độ dài) qua sơ đồ bộ nhớ
- Đọc/ghi qua slice (`&[T]` / `&mut [T]`), và hiểu vì sao index sai thì panic
- Hiểu vì sao trong `for i in slice` thì `i` là `&i32`, còn `for &i in slice` thì `i` là `i32`

### 1. Slice là gì?
- Trong doc: *"a dynamically-sized view into a contiguous sequence"*: một **góc nhìn** vào một **dãy liên tiếp** trong bộ nhớ.
- **Slice luôn là borrow** (`&[T]` hoặc `&mut [T]`): mượn **một phần** của mảng, vector hoặc chuỗi, **không** lấy quyền sở hữu, **không copy**, **không cấp phát**. **Zero-cost**.
- Một phần có thể là 1 phần tử, vài phần tử, hoặc **cả mảng**.

🆚 **C:** truyền "một đoạn của mảng" thì phải truyền **2 thứ rời nhau**: `void process(int *data, size_t len)`. Truyền sai `len` là tràn buffer. Rust gom cả hai vào **một giá trị** `&[i32]`, độ dài **luôn đúng**.

### 2. Tạo slice: `&array[range]`
```rust
let my_array: [i32; 4] = [1, 2, 3, 4];
let s1 = &my_array[1..3];     // [2, 3]       index 1, 2   (end LOẠI TRỪ)
let s1 = &my_array[1..=3];    // [2, 3, 4]    index 1, 2, 3 (end BAO GỒM)
let s2 = &my_array[..];       // [1, 2, 3, 4] cả mảng
let s3 = &my_array[0..=1];    // [1, 2]
```
- Kiểu của slice: **`&[i32]`** (không có số phần tử trong kiểu, khác mảng `[i32; 4]`).
- In bằng `{:?}`. Viết `{}` báo `E0277: '[i32]' doesn't implement 'std::fmt::Display'`.
- **Phải có `&`**: `let s = my_array[0..2];` → ⛔ `E0277: the size for values of type '[i32]' cannot be known at compilation time`. Bản thân `[i32]` không có kích thước cố định, nên luôn phải đứng **sau một con trỏ**.
- Nhiều slice cùng trỏ một mảng được, vì đều là **immutable borrow** (Bài 29).

**Range expression** (slide trang 137):
| Cú pháp | Kiểu | Phạm vi |
|---|---|---|
| `start..end` | `Range` | start ≤ x **<** end |
| `start..` | `RangeFrom` | start ≤ x |
| `..end` | `RangeTo` | x < end |
| `..` | `RangeFull` | tất cả |
| `start..=end` | `RangeInclusive` | start ≤ x **≤** end |
| `..=end` | `RangeToInclusive` | x ≤ end |

Toán tử `..` còn dùng trong vòng `for` (`for i in 0..10`) và trong `match`.

**Hình minh họa** (slide trang 135):
```
let array1 = [10, -67, 88, -5, -2, 99, 132, 42];     // kiểu [i32; 8]
index:         0    1   2   3   4   5    6   7
             ┌────┬────┬────┬────┬────┬────┬────┬────┐
             │ 10 │-67 │ 88 │ -5 │ -2 │ 99 │132 │ 42 │
             └────┴────┴────┴────┴────┴────┴────┴────┘
                       └─────── [2..6] ──────┘          4 phần tử: 6 - 2 = 4
             └──────────────── [0..8] ─────────────────┘ cả mảng
```
Mẹo: số phần tử = `end - start`. Muốn lấy 4 phần tử từ index 2 thì end = **6**, không phải 5.

### 3. ⭐ Slice trong bộ nhớ: FAT POINTER
```rust
let my_array = [10, -67, 88, -5, -2, 99, 132, 42];
let slice1 = &my_array[1..5];    // [-67, 88, -5, -2]
```
```
                     Stack memory
         ┌──────────────────────────────────────────────┐
my_array │ 10 │ -67 │ 88 │ -5 │ -2 │ 99 │ 132 │ 42 │
         └────┴──▲──┴────┴────┴────┴────┴─────┴────┘
        0x200  0x204 0x208 ...
                 │
                 │ (phần "reference": địa chỉ phần tử đầu của slice)
         ┌───────┴───────┬───────────┐
slice1   │    0x204      │     4     │   ← FAT POINTER = 2 phần
         └───────────────┴───────────┘
          0x400 (con trỏ)  0x404 (len: số phần tử)
```
- Slice gồm **2 phần**: **con trỏ** tới phần tử đầu + **độ dài** (số phần tử). Vì vậy gọi là **fat pointer** (con trỏ "béo").
- Kiểm chứng trên máy:
  ```
  size_of::<&i32>()   = 8 byte    ← con trỏ thường
  size_of::<&[i32]>() = 16 byte   ← con trỏ + len
  array1 bắt đầu tại 0x...6f0, slice1 trỏ tới 0x...6f4 (+4 byte = phần tử [1]), len = 4
  ```

🆚 **C:** fat pointer chính là cặp `(int *ptr, size_t len)` mà bạn vẫn tự truyền, giờ được gom thành **một kiểu** và compiler **dùng `len` để kiểm tra biên** mọi lần truy cập.

> 💡 **Embedded:** API DMA/UART trong Rust embedded (embedded-hal) nhận `&[u8]` / `&mut [u8]`, thay cho `(uint8_t *buf, uint16_t len)` của HAL C. Không bao giờ có chuyện truyền `len` lớn hơn buffer thật.

### 4. Truy cập phần tử qua slice
```rust
let arr = [11, 22, 33, 444, 55];
let s = &arr[1..4];        // [22, 33, 444], len = 3
s[0]                       // 22   (index tính từ ĐẦU SLICE, không phải đầu mảng)
s[2]                       // 444
s[5]                       // panic: index out of bounds: the len is 3 but the index is 5
s.get(5)                   // None (an toàn)
```
Slice **biết độ dài** nên kiểm tra được biên (Bài 17, Bài 21).

### 5. Sửa mảng qua slice: `&mut [T]`
```rust
let mut my_array = [10, -67, 88, -5, -2, 99, 132, 42];
let s = &my_array[1..4];
s[2] = 100;
// ⛔ error[E0594]: cannot assign to `s[_]`, which is behind a `&` reference
//    (mảng mut nhưng slice là & → chỉ đọc, giống Bài 29)

let len = my_array.len();
let slice6 = &mut my_array[3..len];   // kiểu &mut [i32]
slice6[0] = 77;                       // sửa phần tử [3] CỦA MẢNG GỐC
// slice6   = [77, -2, 99, 132, 42]
// my_array = [10, -67, 88, 77, -2, 99, 132, 42]
```
Slice **không có dữ liệu riêng**: sửa qua slice tức là sửa mảng gốc. **"Bạn luôn đứng sau một reference"**.

### 6. ⭐ Duyệt slice: `i` là `&i32`
Đề bài (slide trang 141): tạo slice 4 phần tử từ mảng, tính tổng.
```rust
let my_array = [10, -67, 88, -5, -2, 99, 132, 42];
let slice = &my_array[..=3];      // [10, -67, 88, -5]
let mut sum = 0;
for i in slice {                  // i: &i32 (REFERENCE tới từng phần tử, không phải giá trị)
    sum = sum + *i;               // deref → 26
}
```
- Slice là reference, nên duyệt nó sẽ cho ra **từng reference**: vòng 1 `i` trỏ tới `10`, vòng 2 trỏ tới `-67`...
- **Nhưng bỏ `*` vẫn chạy**: `sum = sum + i` (`i32 + &i32`). Vì sao?
  - `+` gọi trait **`Add`** (Bài 13, 19). Trong doc của `i32` → *Trait Implementations* có **`impl Add<&i32> for i32`** (slide trang 143).
  - Cài đặt đó tự deref `&i32` rồi mới cộng, nên hợp lệ.
- **`for &i in slice`**: `&i` ở đây là một **pattern** (mẫu), không phải phép lấy địa chỉ. Mỗi phần tử `&i32` được **khớp** với mẫu `&i`, nên `i` nhận **giá trị** `i32`. Code mẫu in kiểu ra để chứng minh: `i32`.

```
phần tử nhận được:   &10        khớp mẫu   &i     →   i = 10   (i32)
                      └─┬─┘                 └┬┘
                     & + 10                  & + i
```

> 🔧 **Clippy:** `sum = sum + i` bị cảnh báo `assign_op_pattern` (nên viết `+=`). Code mẫu giữ như slide, có `#[allow]`.

### 7. 💻 Code đầy đủ
📄 [projects/s06_30_slices/src/main.rs](../projects/s06_30_slices/src/main.rs) · chạy: `cargo run -q -p s06_30_slices`

```rust
//! Section 6 - Bài 30: slice data type
//! Chạy: cargo run -q -p s06_30_slices
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Tạo slice bằng &array[range] ─────────────────────────────
    let my_array: [i32; 4] = [1, 2, 3, 4];
    let s1 = &my_array[1..3]; // index 1, 2 (end LOẠI TRỪ)
    let s1_incl = &my_array[1..=3]; // index 1, 2, 3 (end BAO GỒM)
    let s2 = &my_array[..]; // toàn bộ mảng
    let s3 = &my_array[0..=1]; // 0, 1
    println!("[1] &my_array[1..3]  = {s1:?}  : {}", type_of(&s1));
    println!("[1] &my_array[1..=3] = {s1_incl:?}");
    println!("[1] &my_array[..]    = {s2:?}");
    println!("[1] &my_array[0..=1] = {s3:?}");
    // let s = my_array[0..2];
    //     ⛔ error[E0277]: the size for values of type `[i32]` cannot be known at compilation time
    //        (slice luôn phải đứng sau reference: &[T])
    // println!("{}", s1);
    //     ⛔ error[E0277]: `[i32]` doesn't implement `std::fmt::Display` → dùng {:?}

    // ── 2. Các dạng range (slide) ───────────────────────────────────
    let array1 = [10, -67, 88, -5, -2, 99, 132, 42];
    println!("[2] [1..5]  = {:?}", &array1[1..5]);
    println!("[2] [..]    = {:?}", &array1[..]);
    println!("[2] [0..]   = {:?}", &array1[0..]);
    println!("[2] [5..]   = {:?}", &array1[5..]);
    println!("[2] [..=2]  = {:?}", &array1[..=2]);
    println!("[2] [2..6]  = {:?}  (4 phần tử: 6 - 2)", &array1[2..6]);

    // ── 3. Fat pointer: con trỏ + độ dài ────────────────────────────
    let slice1 = &array1[1..5];
    println!(
        "[3] size_of::<&i32>() = {} byte, size_of::<&[i32]>() = {} byte (con trỏ + len)",
        size_of::<&i32>(),
        size_of::<&[i32]>()
    );
    println!(
        "[3] array1 bắt đầu tại {:p}, slice1 trỏ tới {:p} (+4 byte = phần tử [1]), len = {}",
        array1.as_ptr(),
        slice1.as_ptr(),
        slice1.len()
    );

    // ── 4. Index vào slice ──────────────────────────────────────────
    let arr = [11, 22, 33, 444, 55];
    let s = &arr[1..4]; // [22, 33, 444]
    println!("[4] s = {s:?}, s[0] = {}, s[2] = {}", s[0], s[2]);
    // s[5] → panic: index out of bounds: the len is 3 but the index is 5
    match s.get(5) {
        Some(x) => println!("[4] s.get(5) = {x}"),
        None => println!("[4] s.get(5) = None (an toàn, không panic)"),
    }

    // ── 5. Slice mutable: &mut array[range] ─────────────────────────
    let mut my_array = [10, -67, 88, -5, -2, 99, 132, 42];
    // let s = &my_array[1..4]; s[2] = 100;
    //     ⛔ error[E0594]: cannot assign to `s[_]`, which is behind a `&` reference
    let len = my_array.len();
    let slice6 = &mut my_array[3..len]; // kiểu &mut [i32]
    slice6[0] = 77; // sửa phần tử [3] của MẢNG GỐC
    println!("[5] slice6 = {slice6:?}  : {}", type_of(&slice6));
    println!("[5] my_array = {my_array:?}  ← mảng gốc đã đổi");

    // ── 6. Duyệt slice: i là &i32 ───────────────────────────────────
    let my_array = [10, -67, 88, -5, -2, 99, 132, 42];
    let slice = &my_array[..=3]; // 4 phần tử đầu
    let mut sum = 0;
    for i in slice {
        // i: &i32 (reference tới từng phần tử)
        sum += *i; // deref thủ công
    }
    println!("[6] sum (dùng *i)  = {sum}");

    let mut sum = 0;
    #[allow(clippy::assign_op_pattern)] // giữ y hệt slide: sum = sum + i
    for i in slice {
        sum = sum + i; // i32 + &i32 → OK nhờ impl Add<&i32> for i32
    }
    println!("[6] sum (i32 + &i32) = {sum}");

    // Pattern &i: bóc reference ra → i là i32
    let mut sum = 0;
    for &i in slice {
        sum += i;
        if sum == 10 {
            println!("[6] trong `for &i in slice`, i có kiểu: {}", type_of(&i));
        }
    }
    println!("[6] sum (for &i)   = {sum}");
}

fn type_of<T: ?Sized>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}
```

**Output** (địa chỉ sẽ khác trên máy bạn):
```
[1] &my_array[1..3]  = [2, 3]  : &[i32]
[1] &my_array[1..=3] = [2, 3, 4]
[1] &my_array[..]    = [1, 2, 3, 4]
[1] &my_array[0..=1] = [1, 2]
[2] [1..5]  = [-67, 88, -5, -2]
[2] [..]    = [10, -67, 88, -5, -2, 99, 132, 42]
[2] [0..]   = [10, -67, 88, -5, -2, 99, 132, 42]
[2] [5..]   = [99, 132, 42]
[2] [..=2]  = [10, -67, 88]
[2] [2..6]  = [88, -5, -2, 99]  (4 phần tử: 6 - 2)
[3] size_of::<&i32>() = 8 byte, size_of::<&[i32]>() = 16 byte (con trỏ + len)
[3] array1 bắt đầu tại 0x21c79ff6f0, slice1 trỏ tới 0x21c79ff6f4 (+4 byte = phần tử [1]), len = 4
[4] s = [22, 33, 444], s[0] = 22, s[2] = 444
[4] s.get(5) = None (an toàn, không panic)
[5] slice6 = [77, -2, 99, 132, 42]  : &mut [i32]
[5] my_array = [10, -67, 88, 77, -2, 99, 132, 42]  ← mảng gốc đã đổi
[6] sum (dùng *i)  = 26
[6] sum (i32 + &i32) = 26
[6] trong `for &i in slice`, i có kiểu: i32
[6] sum (for &i)   = 26
```

### 🏋️ Bài tập
**Bài 1 (embedded):** viết `fn average(samples: &[u16]) -> u16` tính trung bình các mẫu ADC. Gọi được với **cả mảng** và **một phần mảng**.

**Bài 2:** dùng `average` để tính **trung bình trượt** (moving average) cửa sổ 4 mẫu trên toàn bộ mảng.

**Bài 3:** viết `fn clear(region: &mut [u8])` đặt về 0 một vùng của buffer.

**Lời giải** (đã chạy):
```rust
/// Bài 1: trung bình mẫu ADC — nhận slice nên dùng được cho mọi độ dài
fn average(samples: &[u16]) -> u16 {
    let mut sum: u32 = 0;
    for &s in samples {
        sum += u32::from(s);
    }
    (sum / samples.len() as u32) as u16
}

/// Bài 3: đặt 0 cho một vùng của buffer qua &mut slice
fn clear(region: &mut [u8]) {
    for b in region {
        *b = 0;
    }
}

fn main() {
    let adc = [1000_u16, 1020, 980, 1010, 3000, 990, 1005, 995];
    println!("average(&adc)       = {}", average(&adc)); // &[u16; 8] → &[u16]
    println!("average(&adc[..4])  = {}", average(&adc[..4]));
    // Bài 2: trung bình trượt cửa sổ 4 mẫu
    for i in 0..=adc.len() - 4 {
        let window = &adc[i..i + 4];
        println!("window[{i}..{}] = {window:?} → avg {}", i + 4, average(window));
    }
    let mut buf = [0xFF_u8; 6];
    clear(&mut buf[2..4]);
    println!("buf = {buf:02X?}");
}
```
Output:
```
average(&adc)       = 1250
average(&adc[..4])  = 1002
window[0..4] = [1000, 1020, 980, 1010] → avg 1002
window[1..5] = [1020, 980, 1010, 3000] → avg 1502
window[2..6] = [980, 1010, 3000, 990] → avg 1495
window[3..7] = [1010, 3000, 990, 1005] → avg 1501
window[4..8] = [3000, 990, 1005, 995] → avg 1497
buf = [FF, FF, 00, 00, FF, FF]
```
- `average(&adc)`: `&[u16; 8]` **tự động chuyển** (coerce) thành `&[u16]` (slide trang 96). Một hàm dùng được cho mọi độ dài.
- Cộng dồn bằng `u32` để **không tràn** (8 × 3000 > 65535, Bài 19).
- Bài 2 cho thấy giá trị nhiễu `3000` làm lệch trung bình của mọi cửa sổ có chứa nó: lý do lọc nhiễu ADC hay dùng median (Bài 31).

### ❓ Quiz
**Câu 1.** `&a[2..5]` có bao nhiêu phần tử?
A. 2  B. 3  C. 4

**Câu 2.** Kiểu của `&a[1..3]` với `a: [i32; 8]`?
A. `[i32; 2]`  B. `&[i32]`  C. `&[i32; 2]`

**Câu 3.** `size_of::<&[i32]>()` trên máy 64-bit?
A. 8  B. 16 (con trỏ + len)  C. Tùy độ dài slice

**Câu 4.** `let s = &mut a[1..3]; s[0] = 9;` có sửa `a` không?
A. Có, `a[1] = 9`  B. Không, slice là bản copy

**Câu 5.** Trong `for x in &arr[..]`, `x` có kiểu?
A. `i32`  B. `&i32`

**Câu 6.** `let s = a[0..2];` (thiếu `&`) thì sao?
A. Tạo mảng mới  B. ⛔ `E0277`: kích thước `[i32]` không biết lúc compile

**Câu 7.** Vì sao `sum + i` (với `i: &i32`) compile được?
A. Rust tự ép kiểu  B. Có `impl Add<&i32> for i32` trong thư viện chuẩn

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `end - start` = 3 |
| 2 | **B** | Slice không mang số phần tử trong kiểu |
| 3 | **B** | Fat pointer (đã đo bằng code) |
| 4 | **A** | Slice là borrow, không copy |
| 5 | **B** | Duyệt slice cho ra reference |
| 6 | **B** | `[T]` phải đứng sau con trỏ |
| 7 | **B** | Không có ép kiểu ngầm. Đây là một cài đặt trait cụ thể |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Slice | Borrow tới một đoạn liên tiếp: `&[T]` / `&mut [T]`. Không copy, không sở hữu |
| Tạo | `&a[start..end]` (end loại trừ) · `..=` (bao gồm) · `..` cả mảng |
| Bộ nhớ | **Fat pointer** = con trỏ + len (16 byte trên 64-bit) |
| Index | Tính từ đầu slice. Sai thì panic, `get()` trả `Option` |
| Sửa | Phải `&mut a[..]`. Sửa slice là sửa mảng gốc |
| Duyệt | `for i in slice` → `i: &T` · `for &i in slice` → `i: T` (pattern) |
| `i32 + &i32` | Hợp lệ nhờ `impl Add<&i32> for i32` |

> 🔑 **Ý quan trọng nhất:** slice = cặp `(ptr, len)` của C, nhưng **gom thành một kiểu** và **luôn được kiểm tra biên**. Nhờ vậy một hàm nhận `&[T]` dùng được cho mọi mảng, mọi độ dài, một cách an toàn.

---

## Bài 31: Std. library functions of the slice data type

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết tra doc của **primitive type `slice`** để tìm method
- Dùng `reverse`, `sort`, `len`, `concat`, `split_at`, `contains`
- Hiểu vì sao **gọi method trên mảng** được: compiler **tự mượn** (`&self` / `&mut self`)
- Biết method nào cần `mut`, method nào tạo dữ liệu mới, method nào chỉ trả về slice

### 1. Tra cứu method của slice
[doc.rust-lang.org/std/primitive.slice.html](https://doc.rust-lang.org/std/primitive.slice.html). Mọi method ở đây dùng được cho **mảng, `Vec`** (và nhiều cái cho `String`), vì chúng đều có thể nhìn như slice. Slice giúp các method này trở thành **chung** (generic) cho nhiều cấu trúc dữ liệu.

Đề bài (slide trang 144): đảo ngược, sắp xếp, tìm phần tử lớn nhất, nối 2 mảng, tách mảng tại một vị trí, kiểm tra có chứa giá trị không.

### 2. `reverse()`: đảo ngược tại chỗ (cần `&mut`)
Chữ ký trong doc: `pub fn reverse(&mut self)`.
- `&mut self` = cần **mutable borrow**, vì sửa **tại chỗ** (in place).

```rust
let mut my_array = [10, -67, 88, -5, -2, 99, 132, 42];
let s = &mut my_array[..];    // cách 1: tạo slice &mut rồi gọi
s.reverse();
my_array.reverse();           // cách 2 ⭐: gọi thẳng trên mảng
```
Cách 2 hoạt động vì khi gọi method, **compiler tự tạo `&mut my_array`** (auto-borrow) và chuyển thành slice. Bạn **không** phải truyền tham số `self`.

```
my_array.reverse()   ──compiler──►   <[i32]>::reverse(&mut my_array[..])
```
Mảng không `mut` thì lỗi: `let a = [1, 2, 3]; a.reverse();` → ⛔ `error[E0596]: cannot borrow 'a' as mutable, as it is not declared as mutable`.

### 3. `sort()` và tìm phần tử lớn nhất
```rust
my_array.sort();                              // tăng dần, tại chỗ (&mut self)
let len = my_array.len();                     // số phần tử
println!("{}", my_array[len - 1]);            // phần tử cuối = lớn nhất
```
Cách khác (bổ sung), **không cần sort và không cần `mut`**: `data.iter().max()` → `Some(555)` (trả `Option` vì mảng rỗng thì không có max). Hoặc `my_array.last()` sau khi sort.

### 4. `concat()`: nối mảng → dữ liệu MỚI
```rust
let array1 = [1, 2, 3];
let array2 = [4, 5, 6];
let array3 = [array1, array2].concat();   // [1, 2, 3, 4, 5, 6]
```
- Kiểu kết quả: **`Vec<i32>`** (đã in kiểu ra để kiểm chứng). Đây là dữ liệu **mới, cấp phát trên heap**, không phải slice, vì kết quả có độ dài mới.
- Cũng dùng được cho chuỗi: `["ab", "cd"].concat()` → `"abcd"`.

### 5. `split_at(mid)`: chia làm 2 slice (không copy)
Chữ ký: `pub fn split_at(&self, mid: usize) -> (&[T], &[T])`.
- `&self`: chỉ cần **immutable borrow**, nên mảng **không cần `mut`**.
- Trả về **tuple** gồm 2 slice: trái `[0, mid)`, phải `[mid, len)`. Tuple sẽ học sau.

```rust
let my_array = [10, -67, 88, -5, -2, 99];
let (l, r) = my_array.split_at(2);    // tuple destructuring
// l = [10, -67]    r = [88, -5, -2, 99]    kiểu: &[i32]
```
```
index:   0    1  │  2    3    4    5
       [ 10, -67 │ 88,  -5,  -2,  99 ]
        └── l ──┘ └──────── r ──────┘     2 reference vào CÙNG mảng gốc, không copy
```

> 💡 **Embedded:** `split_at` rất hợp để **tách frame**: `let (header, rest) = frame.split_at(2);`. Xem Bài tập 2.

### 6. `contains()`
```rust
my_array.contains(&99)   // true   (tham số là &T: chỉ mượn giá trị để so sánh)
my_array.contains(&7)    // false
```

### 7. Bảng tổng hợp
| Method | Chữ ký (rút gọn) | Cần `mut`? | Trả về |
|---|---|---|---|
| `reverse()` | `&mut self` | ✅ | (sửa tại chỗ) |
| `sort()` | `&mut self` | ✅ | (sửa tại chỗ) |
| `len()` | `&self` | ❌ | `usize` |
| `concat()` | `&self` | ❌ | `Vec<T>` **mới** |
| `split_at(mid)` | `&self` | ❌ | `(&[T], &[T])` |
| `contains(&x)` | `&self` | ❌ | `bool` |

### 8. ⚠️ Nâng cao: method slice hay dùng trong embedded (bổ sung)
| Rust | C tương đương | Ghi chú |
|---|---|---|
| `buf.fill(0xFF)` | `memset(buf, 0xFF, n)` | |
| `buf[2..5].copy_from_slice(&src)` | `memcpy(&buf[2], src, 3)` | **Panic nếu độ dài 2 bên khác nhau**, không ghi tràn |
| `buf.starts_with(&[0xFF, 0xFF])` | `memcmp(buf, hdr, 2) == 0` | Kiểm tra header |
| `buf.iter().position(\|&b\| b == 0xBB)` | vòng `for` tìm | Trả `Option<usize>` |
| `frame.split(\|&b\| b == 0x7E)` | `strtok` cho byte | Tách frame theo byte phân cách |

### 9. 💻 Code đầy đủ
📄 [projects/s06_31_slice_methods/src/main.rs](../projects/s06_31_slice_methods/src/main.rs) · chạy: `cargo run -q -p s06_31_slice_methods`

```rust
//! Section 6 - Bài 31: Std. library functions of the slice data type
//! Chạy: cargo run -q -p s06_31_slice_methods
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. reverse(): đảo ngược TẠI CHỖ → cần &mut ──────────────────
    let mut my_array = [10, -67, 88, -5, -2, 99, 132, 42];
    let s = &mut my_array[..]; // cách 1: tạo slice &mut rồi gọi
    s.reverse();
    println!("[1] reverse (qua slice) : {my_array:?}");

    my_array.reverse(); // cách 2: gọi thẳng — compiler tự truyền &mut my_array
    println!("[1] reverse (gọi thẳng) : {my_array:?}");
    // let a = [1, 2, 3]; a.reverse();
    //     ⛔ error[E0596]: cannot borrow `a` as mutable, as it is not declared as mutable

    // ── 2. sort(): sắp xếp tăng dần tại chỗ ─────────────────────────
    my_array.sort();
    println!("[2] sort               : {my_array:?}");

    // ── 3. Phần tử lớn nhất: sort rồi lấy phần tử cuối ──────────────
    let len = my_array.len();
    println!(
        "[3] biggest (sort)     : {} (len = {len})",
        my_array[len - 1]
    );
    // Cách khác (bổ sung): không cần sort, không cần mut
    let data = [3, 555, -1, 42];
    println!(
        "[3] max() / last()     : {:?} / {:?}",
        data.iter().max(),
        my_array.last()
    );

    // ── 4. concat(): nối nhiều mảng → tạo dữ liệu MỚI (Vec) ─────────
    let array1 = [1, 2, 3];
    let array2 = [4, 5, 6];
    let array3 = [array1, array2].concat();
    println!(
        "[4] concat             : {array3:?}  : {}",
        type_of(&array3)
    );

    // ── 5. split_at(mid): chia làm 2 slice (KHÔNG copy) ─────────────
    let my_array = [10, -67, 88, -5, -2, 99];
    let (l, r) = my_array.split_at(2); // tuple destructuring (học sau)
    println!("[5] split_at(2)        : left = {l:?}, right = {r:?}");
    println!("[5] kiểu của l         : {}", type_of(&l));

    // ── 6. contains(): có chứa giá trị không ────────────────────────
    println!(
        "[6] contains(&99) = {}, contains(&7) = {}",
        my_array.contains(&99),
        my_array.contains(&7)
    );

    // ── 7. Bổ sung: vài method hay dùng trong embedded ──────────────
    let mut buf = [0_u8; 8];
    buf.fill(0xFF); // ≈ memset(buf, 0xFF, 8)
    println!("[7] fill(0xFF)         : {buf:02X?}");
    let src = [0xAA, 0xBB, 0xCC];
    buf[2..5].copy_from_slice(&src); // ≈ memcpy(&buf[2], src, 3) — có kiểm tra độ dài
    println!("[7] copy_from_slice    : {buf:02X?}");
    println!(
        "[7] starts_with([0xFF, 0xFF]) = {}, iter().position(0xBB) = {:?}",
        buf.starts_with(&[0xFF, 0xFF]),
        buf.iter().position(|&b| b == 0xBB)
    );
    let frame = [0x7E, 0x01, 0x02, 0x7E, 0x03];
    for chunk in frame.split(|&b| b == 0x7E) {
        // tách frame theo byte phân cách
        if !chunk.is_empty() {
            println!("[7] split(0x7E) chunk  : {chunk:02X?}");
        }
    }
}

fn type_of<T: ?Sized>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}
```

**Output:**
```
[1] reverse (qua slice) : [42, 132, 99, -2, -5, 88, -67, 10]
[1] reverse (gọi thẳng) : [10, -67, 88, -5, -2, 99, 132, 42]
[2] sort               : [-67, -5, -2, 10, 42, 88, 99, 132]
[3] biggest (sort)     : 132 (len = 8)
[3] max() / last()     : Some(555) / Some(132)
[4] concat             : [1, 2, 3, 4, 5, 6]  : alloc::vec::Vec<i32>
[5] split_at(2)        : left = [10, -67], right = [88, -5, -2, 99]
[5] kiểu của l         : &[i32]
[6] contains(&99) = true, contains(&7) = false
[7] fill(0xFF)         : [FF, FF, FF, FF, FF, FF, FF, FF]
[7] copy_from_slice    : [FF, FF, AA, BB, CC, FF, FF, FF]
[7] starts_with([0xFF, 0xFF]) = true, iter().position(0xBB) = Some(3)
[7] split(0x7E) chunk  : [01, 02]
[7] split(0x7E) chunk  : [03]
```

### 🏋️ Bài tập
**Bài 1:** viết `fn median(data: &[i32]) -> i32` trả trung vị **mà không làm thay đổi** dữ liệu gốc.

**Bài 2 (embedded):** frame UART có dạng `[header 2 byte | payload | checksum 1 byte]`, checksum = XOR các byte payload. Viết `fn check_frame(frame: &[u8]) -> bool` dùng `split_at`.

**Bài 3:** đảo ngược **chỉ** đoạn index 1..5 của mảng `[1, 2, 3, 4, 5, 6]`.

**Lời giải** (đã chạy):
```rust
/// Bài 1: trung vị (median) — sort bản copy, không đụng dữ liệu gốc
fn median(data: &[i32]) -> i32 {
    let mut sorted = data.to_vec();
    sorted.sort();
    sorted[sorted.len() / 2]
}

/// Bài 2: frame = [header(2 byte) | payload | checksum(1 byte)], checksum = XOR các byte payload
fn check_frame(frame: &[u8]) -> bool {
    let (_header, rest) = frame.split_at(2);
    let (payload, checksum) = rest.split_at(rest.len() - 1);
    let mut x = 0u8;
    for &b in payload {
        x ^= b;
    }
    x == checksum[0]
}

fn main() {
    let readings = [42, 7, 99, -3, 15];
    println!("median = {}, readings vẫn = {readings:?}", median(&readings));
    let good = [0xAA, 0x55, 0x01, 0x02, 0x03, 0x00];
    let bad = [0xAA, 0x55, 0x01, 0x02, 0x03, 0x07];
    println!("good frame: {}, bad frame: {}", check_frame(&good), check_frame(&bad));
    // Bài 3: reverse một phần
    let mut bytes = [1, 2, 3, 4, 5, 6];
    bytes[1..5].reverse();
    println!("bytes[1..5].reverse() → {bytes:?}");
}
```
Output:
```
median = 15, readings vẫn = [42, 7, 99, -3, 15]
good frame: true, bad frame: false
bytes[1..5].reverse() → [1, 5, 4, 3, 2, 6]
```
- Bài 1: `data.to_vec()` tạo **bản copy** (`Vec`) để sort. `data` là `&[i32]` nên không sort trực tiếp được (`sort` cần `&mut`).
- Bài 2: `split_at` 2 lần, **không copy byte nào**. Frame tốt: `1 ^ 2 ^ 3 = 0`, khớp checksum `0x00`.
- Bài 3: method gọi trên **slice của slice**: `bytes[1..5].reverse()`, nên chỉ đoạn giữa bị đảo.

### ❓ Quiz
**Câu 1.** `let a = [3, 1, 2]; a.sort();` có compile không?
A. Có  B. Không: `E0596`, `a` phải `mut`

**Câu 2.** `split_at` có cần mảng `mut` không?
A. Có  B. Không, chữ ký là `&self`

**Câu 3.** `[a1, a2].concat()` trả về kiểu gì?
A. `&[i32]`  B. `Vec<i32>` (dữ liệu mới)  C. `[i32; 6]`

**Câu 4.** `my_array.reverse()` truyền `self` thế nào?
A. Phải tự viết `reverse(&mut my_array)`  B. Compiler tự mượn `&mut my_array`

**Câu 5.** `[10, -67, 88, -5].split_at(1)` trả về?
A. `([10], [-67, 88, -5])`  B. `([10, -67], [88, -5])`

**Câu 6.** `buf[0..2].copy_from_slice(&[1, 2, 3])` thì sao?
A. Ghi 2 byte đầu  B. Panic: độ dài không khớp

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `sort(&mut self)` |
| 2 | **B** | Chỉ trả về 2 slice chỉ đọc |
| 3 | **B** | Đã in kiểu: `alloc::vec::Vec<i32>` |
| 4 | **B** | Auto-borrow khi gọi method |
| 5 | **A** | Trái = `[0, mid)` |
| 6 | **B** | `copy_from_slice` yêu cầu 2 bên cùng độ dài, không âm thầm tràn như `memcpy` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Tra cứu | doc `primitive.slice`: dùng chung cho mảng, `Vec`, (`String`) |
| Sửa tại chỗ | `reverse()`, `sort()`: `&mut self` → mảng phải `mut` |
| Chỉ đọc | `len()`, `contains(&x)`, `split_at(mid)` → `(&[T], &[T])` |
| Tạo mới | `concat()` → `Vec<T>` |
| Gọi method | `arr.method()`: compiler tự mượn `&` / `&mut` |
| Embedded | `fill` ≈ memset · `copy_from_slice` ≈ memcpy an toàn · `split_at` tách frame |

> 🔑 **Ý quan trọng nhất:** nhìn **chữ ký** method (`&self` hay `&mut self`) là biết ngay nó **có sửa dữ liệu không** và **có cần `mut` không**.

---

## 🏁 Tổng kết Section 6

| Chủ đề | Nhớ gì |
|---|---|
| Reference `&T` | ≈ con trỏ C, nhưng **immutable mặc định, không null, không dangling** · `{:p}` in địa chỉ · `println!` tự deref |
| Borrow | `&x` (đọc) / `&mut x` (đọc và ghi, `x` phải `mut`) · borrower giữ reference, referent bị mượn |
| Quy tắc | **Single write OR multiple read** · `E0594`, `E0596`, `E0499`, `E0502` · NLL: borrow hết ở lần dùng cuối |
| Slice `&[T]` | Borrow một đoạn liên tiếp · `&a[s..e]`, `..=`, `..` · **fat pointer** (ptr + len) · kiểm tra biên |
| Duyệt slice | `for i in s` → `&T` · `for &i in s` → `T` · `i32 + &i32` nhờ `Add<&i32>` |
| Method | `reverse`/`sort` (`&mut self`) · `len`/`contains`/`split_at` (`&self`) · `concat` → `Vec` |
| Khác C | `(ptr, len)` gom thành `&[T]`, `const` mặc định, quy tắc đọc/ghi được kiểm tra **lúc compile** |

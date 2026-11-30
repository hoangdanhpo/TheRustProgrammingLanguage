# Section 19: Closures and Iterators

> ⚠️ Tên section **tạm đặt**: PDF part-2 có tên "...to-Section-20-Closures", số section trên Udemy có thể khác.
>
> Slide: `rust-part-2-Section-13-Vectors-to-Section-20-Closures.pdf` trang 212–253.

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 125 | Closures (giới thiệu) | [Bài 125](#bài-125-closures-giới-thiệu) | [s19_125_closures_intro](../projects/s19_125_closures_intro/src/main.rs) |
| 126 | Closure capturing environment | [Bài 126](#bài-126-closure-capturing-environment) | [s19_126_closure_capture](../projects/s19_126_closure_capture/src/main.rs) |
| 127 | Traits associated with closures | [Bài 127](#bài-127-traits-associated-with-closures) | [s19_127_closure_traits](../projects/s19_127_closure_traits/src/main.rs) |
| 128 | Behaviour of closure variables | [Bài 128](#bài-128-behaviour-of-closure-variables) | [s19_128_closure_copy_move](../projects/s19_128_closure_copy_move/src/main.rs) |
| 129 | Passing closure as arguments to a function part-1 | [Bài 129](#bài-129-passing-closure-as-arguments-to-a-function-part-1-fn-pointer) | [s19_129_closure_args_fnptr](../projects/s19_129_closure_args_fnptr/src/main.rs) |
| 130 | Passing closure as arguments to a function part-2 | [Bài 130](#bài-130-passing-closure-as-arguments-to-a-function-part-2-generic--trait-bound) | [s19_130_closure_args_generic](../projects/s19_130_closure_args_generic/src/main.rs) |
| 131 | Closures as Struct member fields [Using Trait Object] | [Bài 131](#bài-131-closures-as-struct-member-fields-using-trait-object) | [s19_131_closure_field_dyn](../projects/s19_131_closure_field_dyn/src/main.rs) |
| 132 | Memory layout of the program | [Bài 132](#bài-132-memory-layout-of-the-program) | [s19_132_closure_layout](../projects/s19_132_closure_layout/src/main.rs) |
| 133 | Types of Closures | [Bài 133](#bài-133-types-of-closures) | [s19_133_closure_types](../projects/s19_133_closure_types/src/main.rs) |
| 134 | Exercise on Closure (Tax calculator) | [Bài 134](#bài-134-exercise-on-closure-tax-calculator) | [s19_134_tax_calculator](../exercises/s19_134_tax_calculator/src/main.rs) |
| 135 | Closures as Struct member fields [Using Generics] | [Bài 135](#bài-135-closures-as-struct-member-fields-using-generics) | [s19_135_closure_field_generic](../projects/s19_135_closure_field_generic/src/main.rs) |
| 136 | Closures and event handling | [Bài 136](#bài-136-closures-and-event-handling) | [s19_136_event_handling](../projects/s19_136_event_handling/src/main.rs) |
| 137 | Introduction to Iterators | [Bài 137](#bài-137-introduction-to-iterators) | [s19_137_iterators_intro](../projects/s19_137_iterators_intro/src/main.rs) |
| 138 | Trait 'Iterator' Vs Trait 'IntoIterator' | [Bài 138](#bài-138-trait-iterator-vs-trait-intoiterator) | [s19_138_iterator_vs_intoiterator](../projects/s19_138_iterator_vs_intoiterator/src/main.rs) |
| 139 | About Trait 'Iterator' | [Bài 139](#bài-139-about-trait-iterator) | [s19_139_iterator_trait](../projects/s19_139_iterator_trait/src/main.rs) |
| 140 | Creating a custom iterator | [Bài 140](#bài-140-creating-a-custom-iterator) | [s19_140_custom_iterator](../projects/s19_140_custom_iterator/src/main.rs) |
| 141 | Iterating over custom iterator by value, mutable and immutable borrow | [Bài 141](#bài-141-iterating-over-custom-iterator-by-value-mutable-and-immutable-borrow) | [s19_141_iterate_by_value_ref](../projects/s19_141_iterate_by_value_ref/src/main.rs) |
| 142 | Creating a custom iterator: Refactoring 'next' method | [Bài 142](#bài-142-creating-a-custom-iterator-refactoring-next-method) | [s19_142_refactor_next](../projects/s19_142_refactor_next/src/main.rs) |
| 143 | Exercise: Priority iterator | [Bài 143](#bài-143-exercise-priority-iterator) | [s19_143_priority_iterator](../exercises/s19_143_priority_iterator/src/main.rs) |
| 144 | Solution: Priority iterator (lời giải của giảng viên) | [Bài 144](#bài-144-solution-priority-iterator-lời-giải-của-giảng-viên) | [s19_143_priority_iterator](../exercises/s19_143_priority_iterator/src/main.rs) |
| 145 | Implementing Trait 'IntoIterator' for a custom type Part-1 | [Bài 145](#bài-145-implementing-trait-intoiterator-for-a-custom-type-part-1) | [s19_145_into_iterator_cars](../exercises/s19_145_into_iterator_cars/src/main.rs) |
| 146 | Implementing Trait 'IntoIterator' for a custom type Part-2 | [Bài 146](#bài-146-implementing-trait-intoiterator-for-a-custom-type-part-2) | [s19_145_into_iterator_cars](../exercises/s19_145_into_iterator_cars/src/main.rs) |
| 147 | Implementing Trait 'IntoIterator' for a custom type Part-3 | [Bài 147](#bài-147-implementing-trait-intoiterator-for-a-custom-type-part-3) | [s19_145_into_iterator_cars](../exercises/s19_145_into_iterator_cars/src/main.rs) |
| 148 | Implementing Trait 'IntoIterator' for a custom type Part-4 (lời giải) | [Bài 148](#bài-148-implementing-trait-intoiterator-for-a-custom-type-part-4-lời-giải) | [s19_145_into_iterator_cars](../exercises/s19_145_into_iterator_cars/src/main.rs) |
| 149 | Iterator Methods | [Bài 149](#bài-149-iterator-methods) | [s19_149_iterator_methods](../projects/s19_149_iterator_methods/src/main.rs) |
| 150 | for_each() as an alternate to for loop | [Bài 150](#bài-150-for_each-as-an-alternate-to-for-loop) | [s19_150_for_each_vs_for](../projects/s19_150_for_each_vs_for/src/main.rs) |
| 151 | iter(), iter_mut() and into_iter() explanation | [Bài 151](#bài-151-iter-iter_mut-and-into_iter-explanation) | [s19_151_iter_methods_by_collection](../projects/s19_151_iter_methods_by_collection/src/main.rs) |
| 152 | Commonly used iterator adapters | [Bài 152](#bài-152-commonly-used-iterator-adapters) | [s19_152_iterator_adapters](../projects/s19_152_iterator_adapters/src/main.rs) |
| 153 | map() method explanation with examples | [Bài 153](#bài-153-map-method-explanation-with-examples) | [s19_153_map_examples](../projects/s19_153_map_examples/src/main.rs) |
| 154 | collect() | [Bài 154](#bài-154-collect) | [s19_154_collect](../projects/s19_154_collect/src/main.rs) |
| 155 | Using collect() with custom collection | [Bài 155](#bài-155-using-collect-with-custom-collection) | [s19_155_from_iterator_summary](../exercises/s19_155_from_iterator_summary/src/main.rs) |
| 156 | Implementing Trait 'FromIterator' on a type | [Bài 156](#bài-156-implementing-trait-fromiterator-on-a-type) | [s19_155_from_iterator_summary](../exercises/s19_155_from_iterator_summary/src/main.rs) |
| 157 | filter() | [Bài 157](#bài-157-filter) | [s19_157_filter](../projects/s19_157_filter/src/main.rs) |

➡️ [Tổng kết Section 19](#-tổng-kết-section-19-closures-and-iterators)

**Bạn đã dùng closure từ trước** (chưa gọi tên): `catch_unwind(|| ...)` (Bài 21), `filter`, `retain`, `split`, `extract_if`, `or_insert_with(|| ...)`, `ok_or_else(|| ...)`, `map_err(|e| ...)`... Section này giải thích **chúng là gì và hoạt động thế nào**.

---

## Bài 125: Closures (giới thiệu)

> Slide: trang 212–221.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết closure là gì và dùng vào đâu
- Viết closure từ dạng đầy đủ đến dạng gọn nhất
- Hiểu quy tắc suy luận kiểu của closure: **chốt ở lần gọi đầu tiên**
- Biết mỗi closure có **kiểu riêng không tên**, và closure không capture ép được thành **con trỏ hàm**

### 1. Closure là gì?
**Closure** = **hàm ẩn danh** (anonymous function, không có tên) có khả năng **capture** (bắt giữ) giá trị từ **môi trường xung quanh**.

Dùng để (slide trang 213):
- Truyền hàm làm **đối số** cho hàm khác
- **Trả về** hàm từ một hàm
- **Duyệt / tùy biến** việc xử lý collection (`filter`, `retain`, `sort_by_key`...)
- Viết **event handler** (callback)
- Tạo iterator tùy biến
- **Lưu hàm vào biến**

### 2. Cú pháp
```
|tham_số1, tham_số2| -> KiểuTrảVề {
    // thân
}
```
Tham số đặt trong **hai dấu `|`** (pipe), cách nhau bằng dấu phẩy.

**Rút gọn từng bước** (cùng kết quả `add_one(5) = 6`):
```rust
let add_one = |x: i32| -> i32 { return x + 1; };   // đầy đủ (giống slide)
let add_one = |x: i32| -> i32 { x + 1 };           // bỏ `return` (expression cuối, Bài 20)
let add_one = |x: i32| x + 1;                      // bỏ kiểu trả về + bỏ { } (thân chỉ 1 biểu thức)
let add_one = |x| x + 1;                           // bỏ kiểu tham số (suy ra từ lần gọi)
```
- Thân có **nhiều dòng** thì bắt buộc `{ }`, giá trị trả về là expression cuối.
- Nhiều tham số: `let add = |x, y| x + y; add(2, 3)` → 5.
- 🔧 Có kiểu trả về `-> i32` thì **bắt buộc** có `{ }`.

**So với hàm thường** (slide trang 217):
| | `fn add(x: i32, y: i32) -> i32 { x + y }` | `let add = \|x, y\| x + y;` |
|---|---|---|
| Tên | Có | Không (gán vào biến) |
| Kiểu tham số / trả về | **Bắt buộc** ghi | Thường **tự suy ra** |
| Định nghĩa ở đâu | Cấp module (hoặc lồng trong hàm, nhưng không thấy biến cục bộ) | **Ngay tại chỗ**, trong thân hàm khác |
| Capture biến xung quanh | ❌ | ✅ (Bài 126) |

### 3. ⚠️ Kiểu được CHỐT ở lần gọi đầu
Không ghi kiểu thì compiler suy ra từ **lần dùng đầu tiên**. Sau đó **cố định**:
```rust
let identity = |x| x;
let a = identity(5);       // chốt: x là số nguyên
let b = identity(5.0);
// ⛔ error[E0308]: mismatched types — expected integer, found floating-point number
```
Ví dụ trên slide (trang 220):
```rust
let add = |a, b| a + b;
add(2_u8, 3_u8);    // chốt u8
add(5, 256);        // ⛔ error: literal out of range for `u8`
```

> 📝 **Đính chính slide trang 221:** slide viết `add(2, 3)` rồi `add(5, 7u32)` chạy được *"vì 7u32 được chuyển ngầm sang i32"*. **Không đúng**: Rust **không bao giờ** đổi kiểu ngầm (Bài 13). Thực tế, `add(2, 3)` chỉ cho biết "đây là số nguyên" (`{integer}`, **chưa chốt** là `i32`). Đến `add(5, 7u32)` thì compiler chốt **cả hai lần gọi là `u32`**. Đã kiểm chứng: `r1` và `r2` đều có kiểu `u32` (output `[4]`).

### 4. Mỗi closure có một kiểu riêng, không tên
```rust
type_name_of_val(&add_one)   // "s19_125_closures_intro::main::{{closure}}"
size_of_val(&add_one)        // 0 byte: không capture gì → không có dữ liệu
```
- Compiler sinh ra một **kiểu ẩn danh** cho **từng** closure. Bạn **không viết được** tên kiểu đó (vì vậy cần trait `Fn`, Bài 127).
- Closure không capture gì có kích thước **0 byte**.

**Closure không capture → ép thành con trỏ hàm `fn`:**
```rust
let f: fn(i32) -> i32 = |x| x + 1;     // 8 byte = 1 con trỏ (giống C)
let g: fn(i32) -> i32 = double;        // hàm thường cũng vậy
let table: [fn(i32) -> i32; 3] = [|x| x + 1, double, |x| x * x];   // bảng callback
```

🆚 **So với C/C++:**
| | C | C++ | Rust |
|---|---|---|---|
| Hàm ẩn danh | ❌ không có | Lambda `[](int x){ return x + 1; }` | Closure `\|x\| x + 1` |
| Callback có dữ liệu | Con trỏ hàm + `void *ctx` **tự quản lý** | Lambda có capture list | Closure tự capture (Bài 126) |
| Ví dụ | `qsort(arr, n, sz, cmp)`: `cmp` **không** truy cập được biến cục bộ | `std::sort(v.begin(), v.end(), [&](..){..})` | `v.sort_by_key(\|x\| ..)` |

> 💡 **Embedded:**
> - `xTimerCreate(..., pvTimerID, callback)` của FreeRTOS: callback chỉ là **con trỏ hàm**, dữ liệu phải nhét vào `pvTimerID` (`void*`) rồi tự ép kiểu lại. Closure Rust làm việc đó **tự động và an toàn kiểu** (Bài 126).
> - Sắp xếp mẫu cảm biến theo id hoặc theo nhiệt độ: `readings.sort_by_key(|&(id, _)| id)`.

### 5. 💻 Code đầy đủ
📄 [projects/s19_125_closures_intro/src/main.rs](../projects/s19_125_closures_intro/src/main.rs) · chạy: `cargo run -q -p s19_125_closures_intro`
```rust
//! Section 19 - Bài 125: Closures (giới thiệu)
//! Chạy: cargo run -q -p s19_125_closures_intro
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::any::type_name_of_val;
use std::mem::size_of_val;

/// Hàm thường tương đương — PHẢI ghi kiểu tham số và kiểu trả về
fn add(x: i32, y: i32) -> i32 {
    x + y
}

/// Xem trước: hàm nhận closure làm tham số (generic + trait Fn — học ở bài sau)
fn apply<F: Fn(i32) -> i32>(f: F, v: i32) -> i32 {
    f(v)
}

/// Hàm thường dùng làm "callback" (con trỏ hàm)
fn double(x: i32) -> i32 {
    x * 2
}

fn main() {
    // ── 1. Đầy đủ → rút gọn từng bước ──────────────────────────────
    #[allow(clippy::needless_return)] // giữ `return` như bài giảng
    let add_one_v1 = |x: i32| -> i32 {
        return x + 1;
    };
    let add_one_v2 = |x: i32| -> i32 { x + 1 }; // bỏ `return`
    let add_one_v3 = |x: i32| x + 1; // bỏ kiểu trả về (tự suy ra)
    let add_one = |x| x + 1; // bỏ kiểu tham số (suy ra từ lần gọi đầu)
    println!(
        "[1] v1(5) = {}, v2(5) = {}, v3(5) = {}, add_one(5) = {}",
        add_one_v1(5),
        add_one_v2(5),
        add_one_v3(5),
        add_one(5)
    );

    // ── 2. Thân nhiều dòng → bắt buộc { } ──────────────────────────
    let clamp_and_scale = |raw: u16| {
        let clamped = raw.min(4095); // ADC 12-bit
        u32::from(clamped) * 3300 / 4095 // giá trị cuối → trả về
    };
    println!(
        "[2] clamp_and_scale(2048) = {} mV, clamp_and_scale(5000) = {} mV",
        clamp_and_scale(2048),
        clamp_and_scale(5000)
    );

    // ── 3. Nhiều tham số + so với hàm thường ───────────────────────
    let add_closure = |x, y| x + y;
    println!(
        "[3] add_closure(2, 3) = {}, add(5, 10) = {}",
        add_closure(2, 3),
        add(5, 10)
    );

    // ── 4. Kiểu được CHỐT ở lần gọi đầu tiên ───────────────────────
    let identity = |x| x;
    let a = identity(5);
    // let b = identity(5.0);
    //     ⛔ error[E0308]: mismatched types — expected integer, found floating-point number
    println!("[4] identity(5) = {a}");

    let add2 = |a, b| a + b;
    let r1 = add2(2, 3); // {integer} — CHƯA chốt i32
    let r2 = add2(5, 7u32); // lần này chốt: u32 → r1 cũng là u32
    println!(
        "[4] r1 = {r1} ({}), r2 = {r2} ({})",
        type_name_of_val(&r1),
        type_name_of_val(&r2)
    );

    // ── 5. Mỗi closure có KIỂU RIÊNG, không tên ────────────────────
    println!("[5] type of add_one = {}", type_name_of_val(&add_one));
    println!("[5] type of add_one_v3 = {}", type_name_of_val(&add_one_v3));
    println!(
        "[5] size_of_val(&add_one) = {} byte (không capture gì)",
        size_of_val(&add_one)
    );

    // ── 6. Closure không capture → ép được thành con trỏ hàm `fn` ──
    let f: fn(i32) -> i32 = |x| x + 1;
    let g: fn(i32) -> i32 = double; // hàm thường cũng là fn pointer
    println!(
        "[6] f(5) = {}, g(5) = {}, size_of_val(&f) = {} byte (1 con trỏ)",
        f(5),
        g(5),
        size_of_val(&f)
    );
    let table: [fn(i32) -> i32; 3] = [|x| x + 1, double, |x| x * x]; // bảng callback
    for (i, op) in table.iter().enumerate() {
        println!("[6] table[{i}](7) = {}", op(7));
    }

    // ── 7. Truyền closure làm đối số (xem trước) ───────────────────
    println!(
        "[7] apply(|x| x * 10, 4) = {}, apply(double, 4) = {}",
        apply(|x| x * 10, 4),
        apply(double, 4)
    );

    // ── 8. Embedded: sắp xếp mẫu cảm biến theo khóa ────────────────
    let mut readings = [(3_u8, 27.5_f32), (1, 25.0), (2, 31.2)]; // (sensor_id, temp)
    readings.sort_by_key(|&(id, _)| id); // closure trả về KHÓA để so sánh
    println!("[8] sort by id   : {readings:?}");
    readings.sort_by(|a, b| b.1.total_cmp(&a.1)); // nhiệt độ giảm dần
    println!("[8] sort by temp ↓: {readings:?}");
}
```
**Output:**
```
[1] v1(5) = 6, v2(5) = 6, v3(5) = 6, add_one(5) = 6
[2] clamp_and_scale(2048) = 1650 mV, clamp_and_scale(5000) = 3300 mV
[3] add_closure(2, 3) = 5, add(5, 10) = 15
[4] identity(5) = 5
[4] r1 = 5 (u32), r2 = 12 (u32)
[5] type of add_one = s19_125_closures_intro::main::{{closure}}
[5] type of add_one_v3 = s19_125_closures_intro::main::{{closure}}
[5] size_of_val(&add_one) = 0 byte (không capture gì)
[6] f(5) = 6, g(5) = 10, size_of_val(&f) = 8 byte (1 con trỏ)
[6] table[0](7) = 8
[6] table[1](7) = 14
[6] table[2](7) = 49
[7] apply(|x| x * 10, 4) = 40, apply(double, 4) = 8
[8] sort by id   : [(1, 25.0), (2, 31.2), (3, 27.5)]
[8] sort by temp ↓: [(2, 31.2), (3, 27.5), (1, 25.0)]
```

### 🏋️ Bài tập
**Bài 1:** viết closure `square` dạng gọn nhất. **Lời giải:** `let square = |x: i32| x * x;` → `[125-1] square(7) = 49`

**Bài 2 (embedded):** sắp xếp các mẫu ADC theo **độ lệch so với 2048** (điểm giữa thang đo), gần nhất đứng trước.
- **Lời giải:**
  ```rust
  let mut adc = [100_i32, 2100, 4000, 1990];
  adc.sort_by_key(|v| (v - 2048).abs());
  ```
  ```
  [125-2] gần 2048 nhất trước: [2100, 1990, 100, 4000]
  ```

### ❓ Quiz
**Câu 1.** Dạng gọn nhất của `|x: i32| -> i32 { return x + 1; }`?
A. `|x| x + 1`  B. `fn(x) x + 1`

**Câu 2.** `let c = |x| x; c(5); c(5.0);`?
A. OK  B. ⛔ `E0308 expected integer, found floating-point number`

**Câu 3.** `let add = |a, b| a + b; add(2, 3); add(5, 7u32);`: `add(2, 3)` trả kiểu gì?
A. `i32`  B. `u32` (cả hai lần gọi được chốt là `u32`)

**Câu 4.** `size_of_val(&|x: i32| x + 1)` bằng bao nhiêu?
A. 0  B. 8

**Câu 5.** Closure **có capture** gán được vào `fn(i32) -> i32` không?
A. Có  B. Không (Bài 129)

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Bỏ `return`, kiểu, `{ }` |
| 2 | **B** | Kiểu chốt ở lần gọi đầu |
| 3 | **B** | `{integer}` chưa chốt, `7u32` chốt cho cả hai (slide 221 giải thích sai) |
| 4 | **A** | Không capture thì không có dữ liệu |
| 5 | **B** | Chỉ closure không capture mới ép được |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Closure | Hàm ẩn danh, capture được môi trường |
| Cú pháp | `\|a, b\| -> T { .. }` → gọn: `\|a, b\| a + b` · nhiều dòng phải có `{ }` |
| Suy luận kiểu | Từ lần dùng đầu tiên, sau đó cố định |
| Kiểu | Mỗi closure có kiểu ẩn danh riêng · không capture: 0 byte, ép được thành `fn(..)` |
| So với C | C: con trỏ hàm + `void *ctx` · C++: lambda · Rust: closure |

> 🔑 **Ý quan trọng nhất:** closure = hàm viết ngay tại chỗ, kiểu tự suy ra. Sức mạnh thật nằm ở **capture** (bài sau).

---

## Bài 126: Closure capturing environment

> Slide: trang 222–232.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu "capture môi trường" là gì, vì sao hàm thường không làm được
- Phân biệt 3 cách capture: **mượn đọc**, **mượn sửa**, **lấy quyền sở hữu** (`move`)
- Hiểu closure được biên dịch thành **struct ẩn danh** chứa dữ liệu capture
- Biết khi nào closure chỉ gọi được **một lần** (FnOnce)

### 1. Capture là gì?
"Môi trường xung quanh" = các biến trong **scope** nơi closure được viết (vd thân `main`). Closure **dùng được** các biến đó, còn hàm thường thì không:
```rust
let outer = 10;
fn inner() -> i32 { outer + 1 }
// ⛔ error[E0434]: can't capture dynamic environment in a fn item
//    help: use the `|| { ... }` closure form instead
let inner = || outer + 1;     // ✅
```

### 2. ⭐ Closure = struct ẩn danh + hàm `call`
Compiler biến mỗi closure thành **một struct** chứa các biến được capture, kèm một **hàm gọi**:
```
let x = 10;
let print = || println!("{x}");

     ≈ compiler sinh ra:
     struct __Closure1<'a> { x: &'a i32 }               ← dữ liệu capture
     impl __Closure1 { fn call(&self) { println!("{}", *self.x) } }
     let print = __Closure1 { x: &x };
```
🆚 Trong C bạn tự làm đúng việc này: `struct ctx { int *x; }` + `void cb(void *ctx)`. Rust **tự sinh** và **kiểm tra kiểu**.

### 3. Ba cách capture
Compiler tự chọn cách **nhẹ nhất** mà thân closure cần:

| Cách | Khi nào | Struct ẩn danh chứa | `size_of_val` (đo thật) |
|---|---|---|---|
| ① Mượn đọc `&x` | Chỉ **đọc** x | `&i32` | 8 |
| ② Mượn sửa `&mut x` | **Sửa** x | `&mut i32` | 8 |
| ③ Sở hữu (`move`) | Có `move`, hoặc thân **tiêu thụ** x | `i32` / `String` | 4 / 24 |
| (không capture) | | (rỗng) | 0 |

**① Mượn đọc**: quyền sở hữu vẫn ở scope gốc:
```rust
let x = 10;
let print = || println!("x = {x}");
print(); print();
println!("{x}");          // vẫn đọc được bên ngoài
```
```
STACK:  x = 10  ◄───────────┐
        print { x: &x } ────┘
```

**② Mượn sửa**: **closure phải khai báo `mut`**:
```rust
let mut x = 10;
let mut inc = || { x += 1; println!("x = {x}"); };
inc();   // 11
inc();   // 12
```
| Lỗi | Thông báo |
|---|---|
| Thiếu `mut` ở `inc` | ⛔ `error[E0596]: cannot borrow 'inc' as mutable, as it is not declared as mutable` · *"calling 'inc' requires mutable binding due to mutable borrow of 'x'"* |
| Đọc `x` khi `inc` **còn được dùng sau đó** | ⛔ `error[E0502]: cannot borrow 'x' as immutable because it is also borrowed as mutable` |

Lý do: closure đang giữ `&mut x` nên quy tắc "một người ghi **hoặc** nhiều người đọc" (Bài 29) vẫn áp dụng.
```
STACK:  x = 12  ◄═══════════╗   (độc quyền)
        inc { x: &mut x } ══╝
```

**③ `move`: closure sở hữu dữ liệu**
```rust
let mut print;
{
    let mut x = 10;
    print = || { x += 1; println!("{x}"); };
    // ⛔ error[E0597]: `x` does not live long enough   ← x chết ở cuối block, closure còn sống
}
print();
```
Sửa: **`move ||`**, chuyển dữ liệu **vào trong** closure:
- Với `i32` (`Copy`): closure có **bản sao riêng**. Output thật: `11`, `12`, còn `x` gốc vẫn là `10`.
- Với `String`: `String` bị **move** vào closure, biến gốc không dùng được nữa:
  ```rust
  let mut s = String::from("10");
  let mut append = move || { s.push('1'); println!("{s}"); };
  println!("{s}");
  // ⛔ error[E0382]: borrow of moved value: `s` — value moved into closure here
  ```
```
move i32:     STACK: x = 10 (gốc)        print { x: 10 } → 11 → 12  (bản sao riêng)
move String:  STACK: s (đã move, ✝)      append { s: String ──► HEAP "1011" }   size = 24
```

### 4. Closure chỉ gọi được một lần (FnOnce)
Thân closure **chuyển giá trị đã capture ra ngoài** (vd `return` nó):
```rust
let mut s = String::from("10");
let consume = || { s.push('1'); s };   // trả s ra ngoài
let owned = consume();                 // "101"
consume();
// ⛔ error[E0382]: use of moved value: `consume`
//    note: closure cannot be invoked more than once because it moves the variable `s` out of its environment
//    note: this value implements `FnOnce`, which causes it to be moved when called
```
Compiler tự suy ra closure này chỉ là **`FnOnce`** (Bài 127).

### 5. Disjoint capture: chỉ capture field cần dùng (bổ sung, Rust 2021+)
```rust
let mut p = Point { x: 1, y: 2 };
let mut move_x = || p.x += 10;   // chỉ mượn &mut p.x
let y_ref = &p.y;                // ✅ vẫn mượn p.y được cùng lúc
move_x();
```
Trước Rust 2021, closure capture **cả `p`** nên dòng `&p.y` sẽ lỗi.

🆚 **So với C++ lambda:**
| C++ | Rust |
|---|---|
| `[&]` mượn tất cả | Mặc định: compiler chọn `&` / `&mut` theo cách dùng |
| `[=]` copy tất cả | `move \|\|` |
| `[x, &y]` liệt kê từng biến | Không có danh sách, compiler tự suy ra (dùng `move` + biến tạm nếu cần trộn) |
| Lambda giữ `&` tới biến đã chết → **dangling** (UB) | ⛔ `E0597`, không compile |

> 💡 **Embedded / RTOS:** tạo **thread/task mới** gần như luôn cần `move`, vì task có thể sống lâu hơn hàm tạo ra nó:
> ```rust
> let samples = [120_u16, 130, 128];
> let handle = thread::spawn(move || { /* tính trung bình samples */ });
> ```
> Đây chính là `xTaskCreate(task_fn, ..., (void*)&params, ...)` của FreeRTOS: trong C, nếu `params` nằm trên stack của hàm đã return thì task đọc rác. Rust bắt lỗi này lúc compile (Bài 22).

### 6. 💻 Code đầy đủ
📄 [projects/s19_126_closure_capture/src/main.rs](../projects/s19_126_closure_capture/src/main.rs) · chạy: `cargo run -q -p s19_126_closure_capture`
```rust
//! Section 19 - Bài 126: Closure capturing environment
//! Chạy: cargo run -q -p s19_126_closure_capture
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::mem::size_of_val;
use std::thread;

struct Point {
    x: i32,
    y: i32,
}

fn main() {
    // ── 0. Hàm thường KHÔNG capture được biến bên ngoài ─────────────
    let outer = 10;
    // fn inner() -> i32 { outer + 1 }
    //     ⛔ error[E0434]: can't capture dynamic environment in a fn item
    //        help: use the `|| { ... }` closure form instead
    let inner = || outer + 1; // ✅ closure thì được
    println!("[0] inner() = {}", inner());

    // ── 1. Không capture gì ─────────────────────────────────────────
    let add = |a: i32, b: i32| a + b;
    println!(
        "[1] add(2, 3) = {}, size = {} byte",
        add(2, 3),
        size_of_val(&add)
    );

    // ── 2. Capture CHỈ ĐỌC → mượn &x ────────────────────────────────
    let x = 10;
    let print = || println!("[2] x = {x}");
    print();
    print();
    println!(
        "[2] vẫn đọc x được bên ngoài: {x}, size_of_val(&print) = {} byte (= 1 reference)",
        size_of_val(&print)
    );

    // ── 3. Capture ĐỂ SỬA → mượn &mut x, closure phải là `mut` ──────
    let mut x = 10;
    let mut inc = || {
        // let inc = ...   (thiếu mut)
        //   ⛔ error[E0596]: cannot borrow `inc` as mutable, as it is not declared as mutable
        x += 1;
        println!("[3] x = {x}");
    };
    inc(); // 11
    inc(); // 12
    // println!("{x}");   ← nếu đặt GIỮA hai lần gọi inc():
    //   ⛔ error[E0502]: cannot borrow `x` as immutable because it is also borrowed as mutable
    println!(
        "[3] sau khi closure dùng xong: x = {x}, size = {} byte",
        size_of_val(&inc)
    );

    // ── 4. move: closure SỞ HỮU giá trị (sống lâu hơn scope gốc) ────
    let mut print;
    let x_outer = {
        let mut x = 10;
        // print = || { x += 1; ... };   (không move)
        //   ⛔ error[E0597]: `x` does not live long enough
        print = move || {
            x += 1; // sửa BẢN SAO của closure (i32 là Copy)
            println!("[4] closure's x = {x}");
        };
        x // x gốc vẫn còn vì i32 Copy
    };
    print(); // 11
    print(); // 12
    println!(
        "[4] x gốc = {x_outer}, size_of_val(&print) = {} byte (= 1 i32)",
        size_of_val(&print)
    );

    // ── 5. move với String → biến gốc KHÔNG dùng được nữa ──────────
    let mut s = String::from("10");
    let mut append = move || {
        s.push('1');
        println!("[5] closure's s = {s}");
    };
    append();
    append();
    // println!("{s}");
    //   ⛔ error[E0382]: borrow of moved value: `s` — value moved into closure here
    println!(
        "[5] size_of_val(&append) = {} byte (= 1 String: ptr + len + cap)",
        size_of_val(&append)
    );

    // ── 6. FnOnce: closure "tiêu thụ" biến đã capture → gọi 1 lần ───
    let mut s = String::from("10");
    let consume = || {
        s.push('1');
        s // trả s RA NGOÀI → di chuyển s khỏi closure
    };
    let owned = consume();
    // consume();
    //   ⛔ error[E0382]: use of moved value: `consume`
    //      note: closure cannot be invoked more than once because it moves the variable `s` out of its environment
    println!("[6] consume() trả về {owned:?}");

    // ── 7. Rust 2021+: chỉ capture FIELD được dùng (disjoint capture) ─
    let mut p = Point { x: 1, y: 2 };
    let mut move_x = || p.x += 10; // chỉ mượn &mut p.x, không mượn cả p
    let y_ref = &p.y; // vẫn mượn p.y được cùng lúc
    move_x();
    println!("[7] p.x = {}, p.y (qua y_ref) = {y_ref}", p.x);

    // ── 8. Embedded/RTOS: thread mới BẮT BUỘC move ──────────────────
    let sensor_id = 7_u8;
    let samples = [120_u16, 130, 128];
    let handle = thread::spawn(move || {
        // thread có thể sống lâu hơn main → phải sở hữu dữ liệu
        let sum: u32 = samples.iter().map(|&v| u32::from(v)).sum();
        format!(
            "[8] sensor {sensor_id}: avg = {}",
            sum / samples.len() as u32
        )
    });
    println!("{}", handle.join().unwrap());
}
```
**Output:**
```
[0] inner() = 11
[1] add(2, 3) = 5, size = 0 byte
[2] x = 10
[2] x = 10
[2] vẫn đọc x được bên ngoài: 10, size_of_val(&print) = 8 byte (= 1 reference)
[3] x = 11
[3] x = 12
[3] sau khi closure dùng xong: x = 12, size = 8 byte
[4] closure's x = 11
[4] closure's x = 12
[4] x gốc = 10, size_of_val(&print) = 4 byte (= 1 i32)
[5] closure's s = 101
[5] closure's s = 1011
[5] size_of_val(&append) = 24 byte (= 1 String: ptr + len + cap)
[6] consume() trả về "101"
[7] p.x = 11, p.y (qua y_ref) = 2
[8] sensor 7: avg = 126
```

### 🏋️ Bài tập
**Bài 1 (embedded):** dùng một closure đếm số mẫu ADC **vượt 3000**.
- **Lời giải:**
  ```rust
  let mut over = 0;
  let mut check = |v: u16| { if v > 3000 { over += 1; } };   // capture &mut over
  for v in [100, 3500, 4000, 2000] { check(v); }
  println!("số mẫu > 3000 = {over}");                        // check không còn dùng → đọc được
  ```
  ```
  [126-1] số mẫu > 3000 = 2
  ```

**Bài 2:** tính tổng một `Vec` trong **thread riêng**.
- **Lời giải:** `let h = std::thread::spawn(move || data.iter().sum::<i32>());` → `[126-2] tổng từ thread = 6`. Bỏ `move` thì lỗi vì thread có thể sống lâu hơn `data`.

### ❓ Quiz
**Câu 1.** `fn inner() { outer + 1 }` lồng trong `main` thì sao?
A. OK  B. ⛔ `E0434 can't capture dynamic environment in a fn item`

**Câu 2.** Closure sửa biến capture nhưng khai báo `let inc = ...` (không `mut`)?
A. OK  B. ⛔ `E0596`

**Câu 3.** `size_of_val` của closure `move || s.len()` với `s: String`?
A. 8  B. 24

**Câu 4.** `let x = 10; let mut p = move || { x += 1 ... }` (sau khi đổi x thành `let mut x`), gọi `p()` 2 lần rồi in `x` gốc?
A. 12  B. 10

**Câu 5.** Closure trả về `String` đã capture (`|| { s }`) gọi lần 2?
A. OK  B. ⛔ `E0382`: closure chỉ gọi được một lần

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Hàm thường không capture được |
| 2 | **B** | Gọi closure capture `&mut` thì cần biến `mut` |
| 3 | **B** | Closure chứa trọn `String` (ptr + len + cap) |
| 4 | **B** | `move` với `i32` là copy, closure sửa bản sao |
| 5 | **B** | FnOnce |

### 📌 Tóm tắt
| Cách capture | Khi nào | Ghi nhớ |
|---|---|---|
| `&x` | Chỉ đọc | Gốc vẫn dùng được · closure có thể `Copy` |
| `&mut x` | Sửa | Closure phải `let mut` · không đọc `x` khi closure còn dùng |
| sở hữu (`move`) | `move` hoặc thân tiêu thụ x | Sống lâu hơn scope gốc · `Copy` thì có bản sao · `String` thì gốc bị move |
| Gọi 1 lần | Thân chuyển dữ liệu ra ngoài | FnOnce |
| Bản chất | Struct ẩn danh chứa capture + hàm `call` | = `struct ctx` + `void*` của C, nhưng tự động và an toàn |

> 🔑 **Ý quan trọng nhất:** closure tuân theo **đúng** quy tắc ownership và borrowing như mọi giá trị khác. Compiler chỉ chọn giúp bạn cách mượn nhẹ nhất.

---

## Bài 127: Traits associated with closures

> Slide: trang 233–235.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết 3 trait `Fn`, `FnMut`, `FnOnce` và quan hệ lồng nhau giữa chúng
- Biết compiler chọn trait cho closure dựa vào **cách closure dùng biến capture**
- Hiểu vì sao `Fn` dùng được ở chỗ cần `FnMut`, còn ngược lại thì không
- Chọn trait bound phù hợp khi viết hàm nhận closure

### 1. Vì sao cần trait?
Closure không có tên kiểu (Bài 125), nên chỉ mô tả được bằng **trait** mà nó cài đặt. Cần thiết khi khai báo **tham số hàm**, **field của struct**, **kiểu trả về** nhận closure.

### 2. Ba trait
| Trait | Gọi bằng | Gọi được | Với biến capture |
|---|---|---|---|
| `FnOnce` | `call_once(self)`: **lấy quyền sở hữu** closure | **≥ 1 lần** (chắc chắn được 1 lần) | Có thể **tiêu thụ** |
| `FnMut` | `call_mut(&mut self)` | Nhiều lần | Có thể **sửa** |
| `Fn` | `call(&self)` | Nhiều lần | Chỉ **đọc** |

**Mọi closure đều là `FnOnce`.** Không tiêu thụ capture thì có thêm `FnMut`. Không sửa capture thì có thêm `Fn`.

```
┌──────────────────────── FnOnce (mọi closure) ────────────────────────┐
│   ┌─────────────── FnMut (không tiêu thụ capture) ───────────────┐   │
│   │   ┌──────── Fn (không sửa capture) ────────┐                 │   │
│   │   │  || println!("{x}")                    │  || x += 1      │   │  || drop(s)
│   │   │  hàm thường, fn pointer                │                 │   │  || { s }
│   │   └────────────────────────────────────────┘                 │   │
│   └──────────────────────────────────────────────────────────────┘   │
└──────────────────────────────────────────────────────────────────────┘
```

**Vì sao quan hệ lồng nhau như vậy?** Nhìn chữ ký hàm gọi:
- Có `&self` (Fn) thì tạo được `&mut self` hay `self` → gọi kiểu nào cũng được.
- Có `&mut self` (FnMut) thì gọi được kiểu `self` (FnOnce), nhưng **không** gọi được qua `&self` (không có quyền sửa).
- Chỉ có `self` (FnOnce) thì sau lần gọi đầu, closure đã bị **tiêu thụ** → không gọi lại được.

### 3. Truyền closure vào hàm theo từng bound
```rust
fn call_fn<F: Fn()>(f: F) { f(); f(); }
fn call_fn_mut<F: FnMut()>(mut f: F) { f(); f(); }
fn call_fn_once<F: FnOnce()>(f: F) { f(); }
```
| Closure \ hàm | `call_fn` | `call_fn_mut` | `call_fn_once` |
|---|---|---|---|
| Fn (`\|\| println!("{name}")`) | ✅ | ✅ | ✅ |
| FnMut (`\|\| count += 1`) | ⛔ E0525 | ✅ | ✅ |
| chỉ FnOnce (`\|\| { let o = log; .. }`) | ⛔ | ⛔ E0525 | ✅ |
| Hàm thường `hello` | ✅ | ✅ | ✅ |

Thông báo lỗi thật:
```
error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnMut`
              closure is `FnMut` because it mutates the variable `count` here
error[E0525]: expected a closure that implements the `FnMut` trait, but this closure only implements `FnOnce`
              closure is `FnOnce` because it moves the variable `log` out of its environment
```

**Truyền `&mut f`**: closure FnMut vẫn dùng được sau khi gọi hàm:
```rust
call_fn_mut(&mut tick);   // &mut F cũng implement FnMut
tick();                   // ✅ vẫn dùng tiếp
```

### 4. Chọn bound khi viết hàm (API)
**Chọn bound "rộng" nhất** có thể, để người gọi truyền được nhiều loại closure nhất:
| Hàm của bạn gọi closure... | Chọn bound | Nhận được |
|---|---|---|
| Đúng **1 lần** | `FnOnce` | Mọi closure |
| **Nhiều lần**, không chia sẻ | `FnMut` | Fn + FnMut |
| Nhiều lần, **chia sẻ** (nhiều thread, gọi qua `&`) | `Fn` | Chỉ Fn |

> 💡 **Embedded:**
> - **Scheduler** gọi task định kỳ: task là `FnMut` (mỗi task tự tăng bộ đếm, đổi trạng thái).
> - **Callback khởi tạo một lần** (gửi config cho cảm biến lúc boot): `FnOnce`, được phép tiêu thụ buffer config.
> - **Bộ lọc chỉ đọc** (`retain(|&s| s >= threshold)`): `Fn` hoặc `FnMut`.

### 5. 💻 Code đầy đủ
📄 [projects/s19_127_closure_traits/src/main.rs](../projects/s19_127_closure_traits/src/main.rs) · chạy: `cargo run -q -p s19_127_closure_traits`
```rust
//! Section 19 - Bài 127: Traits associated with closures (Fn, FnMut, FnOnce)
//! Chạy: cargo run -q -p s19_127_closure_traits
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn call_fn<F: Fn()>(f: F) {
    f(); // gọi qua &self → gọi bao nhiêu lần cũng được
    f();
}

fn call_fn_mut<F: FnMut()>(mut f: F) {
    f(); // gọi qua &mut self → cần `mut f`
    f();
}

fn call_fn_once<F: FnOnce()>(f: F) {
    f(); // gọi qua self (move) → chỉ 1 lần
}

fn hello() {
    println!("    hello from fn item");
}

fn main() {
    // ── 1. Closure Fn: chỉ ĐỌC biến capture ─────────────────────────
    let name = String::from("sensor-1");
    let greet = || println!("    reading {name}");
    println!("[1] Fn closure → call_fn / call_fn_mut / call_fn_once:");
    call_fn(greet); // greet chỉ giữ &String → Copy → dùng lại được
    call_fn_mut(greet);
    call_fn_once(greet);

    // ── 2. Closure FnMut: SỬA biến capture ──────────────────────────
    let mut count = 0;
    let mut tick = || {
        count += 1;
        println!("    tick → count = {count}");
    };
    println!("[2] FnMut closure → call_fn_mut(&mut tick):");
    call_fn_mut(&mut tick); // truyền &mut → tick vẫn dùng được sau đó
    tick();
    // call_fn(tick);
    //   ⛔ error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnMut`
    //      closure is `FnMut` because it mutates the variable `count` here
    call_fn_once(tick); // FnMut cũng là FnOnce → OK
    println!("[2] count = {count}");

    // ── 3. Closure chỉ FnOnce: TIÊU THỤ biến capture ────────────────
    let log = String::from("boot ok");
    let flush = || {
        let owned = log; // move log ra khỏi môi trường → chỉ gọi được 1 lần
        println!("    flushed: {owned}");
    };
    println!("[3] FnOnce closure → call_fn_once:");
    // call_fn_mut(flush);
    //   ⛔ error[E0525]: expected a closure that implements the `FnMut` trait, but this closure only implements `FnOnce`
    //      closure is `FnOnce` because it moves the variable `log` out of its environment
    call_fn_once(flush);

    // ── 4. Hàm thường (fn item / fn pointer) có đủ cả 3 trait ───────
    println!("[4] fn item → cả 3:");
    call_fn(hello);
    call_fn_mut(hello);
    call_fn_once(hello);

    // ── 5. Embedded: scheduler giữ các task FnMut ───────────────────
    let mut led_toggles = 0;
    let mut adc_reads = 0;
    {
        let mut led_task = || led_toggles += 1;
        let mut adc_task = || adc_reads += 1;
        for _tick in 0..5 {
            run_every(&mut led_task); // mỗi tick
        }
        for _tick in 0..2 {
            run_every(&mut adc_task);
        }
    }
    println!("[5] led_toggles = {led_toggles}, adc_reads = {adc_reads}");

    // One-shot init: FnOnce
    let config = vec![0x20_u8, 0x07];
    init_once(move || println!("[5] init: write {config:02X?} to sensor (chạy đúng 1 lần)"));

    // Bộ lọc chỉ đọc: Fn (retain gọi predicate nhiều lần)
    let threshold = 100;
    let mut samples = vec![50, 120, 99, 300];
    samples.retain(|&s| s >= threshold);
    println!("[5] retain(|&s| s >= {threshold}) → {samples:?}");
}

fn run_every<F: FnMut()>(task: &mut F) {
    task();
}

fn init_once<F: FnOnce()>(init: F) {
    init();
}
```
**Output:**
```
[1] Fn closure → call_fn / call_fn_mut / call_fn_once:
    reading sensor-1
    reading sensor-1
    reading sensor-1
    reading sensor-1
    reading sensor-1
[2] FnMut closure → call_fn_mut(&mut tick):
    tick → count = 1
    tick → count = 2
    tick → count = 3
    tick → count = 4
[2] count = 4
[3] FnOnce closure → call_fn_once:
    flushed: boot ok
[4] fn item → cả 3:
    hello from fn item
    hello from fn item
    hello from fn item
    hello from fn item
    hello from fn item
[5] led_toggles = 5, adc_reads = 2
[5] init: write [20, 07] to sensor (chạy đúng 1 lần)
[5] retain(|&s| s >= 100) → [120, 300]
```

### 🏋️ Bài tập
**Bài 1:** viết `fn apply_twice<F: Fn(i32) -> i32>(f: F, v: i32) -> i32 { f(f(v)) }` rồi gọi với closure capture `k = 3`.
- **Lời giải:** `apply_twice(|x| x * k, 2)` → `[127-1] apply_twice(|x| x * k, 2) = 18`. Bound `Fn` đủ, vì closure chỉ đọc `k`.

**Bài 2 (embedded):** `fn for_each_sample<F: FnMut(u16)>(buf: &[u16], mut f: F)`, dùng để tìm giá trị lớn nhất.
- **Lời giải:** `for_each_sample(&[12, 900, 450], |s| max = max.max(s));` → `[127-2] max = 900`. Phải dùng `FnMut` vì closure **sửa** `max`.

### ❓ Quiz
**Câu 1.** Closure nào cũng implement trait nào?
A. `Fn`  B. `FnOnce`

**Câu 2.** `|| count += 1` truyền vào `fn f<F: Fn()>(f: F)`?
A. OK  B. ⛔ `E0525`: chỉ là FnMut

**Câu 3.** Hàm thường `fn hello()` truyền được vào bound nào?
A. Chỉ `Fn`  B. Cả `Fn`, `FnMut`, `FnOnce`

**Câu 4.** Hàm của bạn chỉ gọi callback **một lần**, nên chọn bound nào?
A. `Fn`  B. `FnOnce` (nhận được mọi closure)

**Câu 5.** Vì sao `Fn` "mạnh" hơn `FnMut`?
A. `call(&self)` chỉ cần quyền đọc, nên gọi được ở mọi nơi  B. Nhanh hơn

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Gọi được ít nhất một lần |
| 2 | **B** | Sửa capture → không phải Fn |
| 3 | **B** | Hàm thường không có capture |
| 4 | **B** | Bound rộng nhất |
| 5 | **A** | `&self` ⊂ `&mut self` ⊂ `self` |

### 📌 Tóm tắt
| Trait | Gọi qua | Closure làm gì với capture | Bound này nhận |
|---|---|---|---|
| `Fn` | `&self` | Chỉ đọc | Fn |
| `FnMut` | `&mut self` | Sửa | Fn, FnMut |
| `FnOnce` | `self` | Tiêu thụ (move ra ngoài) | Fn, FnMut, FnOnce |
| Quy tắc | Fn ⊂ FnMut ⊂ FnOnce | Compiler tự suy ra từ thân closure | Chọn bound **rộng nhất** có thể |

> 🔑 **Ý quan trọng nhất:** trait của closure không do bạn khai báo. Compiler **đọc thân closure** rồi gắn trait phù hợp. Việc của bạn là chọn **bound** cho hàm.

---

## Bài 128: Behaviour of closure variables

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết gán closure sang biến khác (hoặc truyền vào hàm) là **copy** hay **move**
- Biết khi nào closure là `Copy`, `Clone`, hay không phải cả hai
- Dùng mẹo `assert_copy` / `assert_clone` để kiểm tra lúc compile

### 1. Closure tuân theo quy tắc ownership như mọi giá trị
Closure là **struct ẩn danh** (Bài 126), nên là `Copy`/`Clone` **khi và chỉ khi** **mọi** thứ nó capture là `Copy`/`Clone`.

**Trường hợp 1: chỉ mượn đọc → Copy:**
```rust
let x = 10;
let closure = || println!("x = {x}");   // giữ &i32 (Copy)
let c1 = closure;                        // COPY
let c2 = closure;
c1(); c2(); closure();                   // 10 10 10
```

**Trường hợp 2: mượn sửa → KHÔNG Copy → gán là MOVE:**
```rust
let mut y = 10;
let mut closure = || { y += 1; println!("y = {y}"); };
let mut c1 = closure;    // MOVE
c1();
closure();
// ⛔ error[E0382]: borrow of moved value: `closure`
//    note: closure cannot be moved more than once as it is not `Copy` due to moving the variable `y` out of its environment
```
Giống `let r = &mut y; let r2 = r;`: `&mut` không Copy (nếu copy được thì sẽ có 2 người cùng ghi).

**Trường hợp 3: `move` String → closure sở hữu String → chỉ Clone:**
```rust
let s = "10".to_string();
let own_s = move || println!("{s}");
let c1 = own_s; own_s();
// ⛔ error[E0382]: borrow of moved value: `own_s`
//    help: consider cloning the value if the performance cost is acceptable
let c1 = own_s.clone();   // ✅ closure Clone vì String Clone → 2 String riêng
c1(); own_s();
```

**Trường hợp 4: `move` i32 → closure sở hữu i32 (Copy) → Copy.**

### 2. Bảng tổng hợp (đã kiểm tra bằng `assert_copy` / `assert_clone`)
| Closure capture | Copy? | Clone? | Lỗi khi ép |
|---|---|---|---|
| Không gì | ✅ | ✅ | |
| Chỉ `&T` | ✅ | ✅ | |
| Có `&mut T` | ❌ | ❌ | `the trait bound '&mut i32: Clone' is not satisfied` |
| `move` kiểu Copy (`i32`) | ✅ | ✅ | |
| `move` kiểu Clone (`String`, `Vec`) | ❌ | ✅ | `the trait bound 'String: Copy' is not satisfied in '{closure@..}'` |
| `move` kiểu không Clone | ❌ | ❌ | `the trait bound 'NoClone: Clone' is not satisfied` |

**Mẹo kiểm tra lúc compile:**
```rust
fn assert_copy<T: Copy>(_: &T) {}
fn assert_clone<T: Clone>(_: &T) {}
assert_copy(&closure);    // không phải Copy → lỗi compile ngay tại đây
```

⚠️ **Bẫy disjoint capture** (đã chạy thử): `move || dev2.0` với `dev2: NoClone(u8)` lại là **Copy**, vì Rust 2021 chỉ capture **field `dev2.0` (u8)**, không capture cả struct.

🆚 **So với C:** "callback" trong C là `struct { void (*fn)(void*); void *ctx; }`. **Copy struct đó chỉ copy con trỏ `ctx`**, nên 2 callback cùng trỏ tới một dữ liệu và cùng sửa được (**aliasing**). Rust không cho nhân bản closure đang giữ `&mut`.

> 💡 **Embedded:** callback **sở hữu** một ngoại vi (vd `move || uart.write(..)`) **không được** nhân bản: hai callback cùng ghi một UART là xung đột phần cứng. Trong Rust, peripheral của HAL là **singleton không Clone**, nên closure sở hữu nó cũng không Clone, và compiler chặn việc nhân bản.

### 3. 💻 Code đầy đủ
📄 [projects/s19_128_closure_copy_move/src/main.rs](../projects/s19_128_closure_copy_move/src/main.rs) · chạy: `cargo run -q -p s19_128_closure_copy_move`
```rust
//! Section 19 - Bài 128: Behaviour of closure variables (copy / move / clone)
//! Chạy: cargo run -q -p s19_128_closure_copy_move
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

/// Kiểm tra lúc COMPILE: nếu T không phải Copy → lỗi compile
fn assert_copy<T: Copy>(_: &T) {}
/// Kiểm tra lúc COMPILE: nếu T không phải Clone → lỗi compile
fn assert_clone<T: Clone>(_: &T) {}

#[derive(Debug)]
struct NoClone(u8); // KHÔNG derive Clone

fn main() {
    // ── 1. Closure chỉ MƯỢN (&x) → Copy ─────────────────────────────
    let x = 10;
    let closure = || println!("[1] x = {x}");
    let c1 = closure; // COPY (không move)
    let c2 = closure;
    c1();
    c2();
    closure(); // vẫn dùng được
    assert_copy(&closure);

    // ── 2. Closure mượn &mut → KHÔNG Copy → gán là MOVE ──────────────
    let mut y = 10;
    let mut closure = || {
        y += 1;
        println!("[2] y = {y}");
    };
    closure();
    let mut c1 = closure; // MOVE: closure không dùng được nữa
    c1();
    // closure();
    //   ⛔ error[E0382]: borrow of moved value: `closure`
    //      note: closure cannot be moved more than once as it is not `Copy` due to moving the variable `y` out of its environment
    // (tương tự: let r = &mut y; let r2 = r;  → r bị move, vì &mut không Copy)

    // ── 3. String: mượn → Copy; move → chỉ Clone ────────────────────
    let s = "10".to_string();
    let borrow_s = || println!("[3] borrow: s = {s}");
    let c1 = borrow_s; // closure chỉ giữ &String → Copy
    c1();
    borrow_s();

    let own_s = move || println!("[3] move: s = {s}");
    // let c1 = own_s; own_s();
    //   ⛔ error[E0382]: borrow of moved value: `own_s`
    //      help: consider cloning the value if the performance cost is acceptable
    let c1 = own_s.clone(); // closure sở hữu String (Clone) → closure cũng Clone
    c1();
    own_s();
    assert_clone(&own_s);
    // assert_copy(&own_s);
    //   ⛔ error[E0277]: the trait bound `String: Copy` is not satisfied in `{closure@...}`

    // ── 4. move với i32 → closure sở hữu i32 (Copy) → closure Copy ──
    let n = 5;
    let own_n = move || n * 2;
    let c1 = own_n;
    println!("[4] c1() = {}, own_n() = {}", c1(), own_n());
    assert_copy(&own_n);

    // ── 5. move kiểu không Clone → closure không Clone ──────────────
    let dev = NoClone(0x48);
    let own_dev = move || println!("[5] device = {dev:?}");
    // assert_clone(&own_dev);
    //   ⛔ error[E0277]: the trait bound `NoClone: Clone` is not satisfied in `{closure@...}`
    own_dev();

    // ⚠️ Disjoint capture (Rust 2021+): chỉ dùng FIELD dev2.0 (u8) → closure chỉ capture u8 → Copy!
    let dev2 = NoClone(0x68);
    let only_field = move || dev2.0;
    assert_copy(&only_field);
    println!(
        "[5] only_field() = {:#X} (closure Copy vì chỉ capture u8)",
        only_field()
    );
}
```
**Output:**
```
[1] x = 10
[1] x = 10
[1] x = 10
[2] y = 11
[2] y = 12
[3] borrow: s = 10
[3] borrow: s = 10
[3] move: s = 10
[3] move: s = 10
[4] c1() = 10, own_n() = 10
[5] device = NoClone(72)
[5] only_field() = 0x68 (closure Copy vì chỉ capture u8)
```

### 🏋️ Bài tập
**Bài 1:** closure định dạng giá trị kèm đơn vị (`unit = "mV"`, chỉ đọc). Dùng nó ở hai biến khác nhau.
- **Lời giải:** `let fmt = |v: u16| format!("{v} {unit}"); let a = fmt;` thì cả `a` lẫn `fmt` đều dùng được (Copy) → `[128-1] 1200 mV / 3300 mV`

**Bài 2:** closure ghi log sở hữu `prefix: String` (move). Cần dùng ở hai nơi.
- **Lời giải:** `let log2 = log.clone();` → `[128-2] [LOG] boot | [LOG] ready`

### ❓ Quiz
**Câu 1.** Closure chỉ đọc `x: i32` (không move): `let c1 = closure;` rồi gọi `closure()`?
A. OK (Copy)  B. ⛔ moved

**Câu 2.** Closure `|| y += 1`: `let c1 = closure; closure();`?
A. OK  B. ⛔ `E0382`: closure giữ `&mut`, không Copy

**Câu 3.** `move || s.len()` (`s: String`) có `.clone()` được không?
A. Có  B. Không

**Câu 4.** `move || n.0` với `n: NoClone(u8)` là Copy không?
A. Không  B. Có (chỉ capture field `u8`)

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | `&i32` là Copy |
| 2 | **B** | Không thể có 2 `&mut` |
| 3 | **A** | String là Clone → closure Clone |
| 4 | **B** | Disjoint capture |

### 📌 Tóm tắt
| Closure | Gán / truyền |
|---|---|
| Không capture / chỉ `&` / move kiểu Copy | **Copy**: dùng tiếp được |
| move kiểu Clone | **Move**: muốn 2 bản thì `.clone()` |
| Có `&mut` / move kiểu không Clone | **Move**: chỉ còn 1 bản |

> 🔑 **Ý quan trọng nhất:** closure không có quy tắc riêng: nó **Copy/Clone/Move đúng như dữ liệu nó capture**.

---

## Bài 129: Passing closure as arguments to a function (part 1: fn pointer)

> Slide: trang 236–238.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu vì sao không viết được kiểu closure trong tham số hàm
- Truyền closure **không capture** (và hàm thường) qua **con trỏ hàm** `fn(..) -> ..`
- Hiểu vì sao closure **có capture** không dùng được cách này
- Dùng bảng con trỏ hàm (jump table): kỹ thuật quen thuộc của embedded

### 1. Hai cách nhận closure làm tham số
Mỗi closure có kiểu riêng, không tên, nên **không viết** `fn apply(f: ???, ..)` được. Có 2 cách:
| Cách | Nhận được | Bài |
|---|---|---|
| ① **Con trỏ hàm** `fn(i32) -> i32` | Hàm thường + closure **không capture** | 129 (bài này) |
| ② **Generic + trait bound** `F: Fn(i32) -> i32` | **Mọi** closure | 130 |

### 2. Con trỏ hàm `fn`
`fn(i32) -> i32` là một **kiểu nguyên thủy**: con trỏ tới một hàm nhận `i32` và trả `i32`.
```rust
fn apply(f: fn(i32) -> i32, arg: i32) -> i32 {
    f(arg)
}

let multiply: fn(i32) -> i32 = |x| x * x;   // ghi rõ kiểu cho dễ hiểu
apply(multiply, 4)          // 16
apply(|x| x + 100, 4)       // 104: viết closure ngay tại chỗ
apply(square, 4)            // 16: hàm thường cũng được
```

🆚 **C:** `int (*f)(int)` chính là `fn(i32) -> i32`:
```c
int apply(int (*f)(int), int arg) { return f(arg); }
```
| | C | Rust |
|---|---|---|
| Kiểu | `int (*)(int)` | `fn(i32) -> i32` |
| Có thể NULL? | **Có**: gọi NULL là crash/HardFault | **Không** · callback tùy chọn dùng `Option<fn(..)>` |
| Kích thước | 1 con trỏ | 8 byte · `Option<fn>` cũng **8 byte** (null pointer optimization, Bài 72) |
| Typedef | `typedef int (*op_t)(int);` | `type Op = fn(i32) -> i32;` |

> 📝 Gọi hàm C từ Rust (FFI) dùng `extern "C" fn(..)`: con trỏ hàm theo quy ước gọi của C (học sau).

### 3. Closure có capture: không dùng được
```rust
let y = 2;
let multiply_y = |x| x * y;
apply(multiply_y, 4)
// ⛔ error[E0308]: mismatched types — expected fn pointer, found closure
//    note: closures can only be coerced to `fn` types if they do not capture any variables
```
**Vì sao?** Con trỏ hàm chỉ là **một địa chỉ code** (8 byte). Closure capture `y` còn phải mang theo **dữ liệu** (`&y`), mà con trỏ hàm không có chỗ để chứa. (Trong C bạn phải thêm tham số `void *ctx`.) Cách giải quyết: generic (Bài 130).

### 4. Bảng con trỏ hàm (jump table)
```rust
let ops: [fn(i32, i32) -> i32; 4] = [add, sub, mul, div];
ops[opcode](20, 4)      // opcode 0..3 → 24, 16, 80, 5
```
> 💡 **Embedded:**
> - **Bảng vector ngắt** của Cortex-M chính là **mảng con trỏ hàm** đặt ở đầu flash.
> - **CLI qua UART**: bảng `(ký tự lệnh, hàm xử lý)`:
>   ```rust
>   type CmdHandler = fn(u8) -> String;          // ≈ typedef
>   let commands: [(u8, CmdHandler); 3] = [(b'L', cmd_led), (b'P', cmd_pwm), (b'R', cmd_reset)];
>   ```
>   Không heap, không capture, đặt được trong flash (`static`). Đúng kiểu code firmware C quen thuộc.

### 5. 💻 Code đầy đủ
📄 [projects/s19_129_closure_args_fnptr/src/main.rs](../projects/s19_129_closure_args_fnptr/src/main.rs) · chạy: `cargo run -q -p s19_129_closure_args_fnptr`
```rust
//! Section 19 - Bài 129: Passing closure as arguments to a function (part 1: fn pointer)
//! Chạy: cargo run -q -p s19_129_closure_args_fnptr
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::mem::size_of;

/// Nhận một CON TRỎ HÀM: kiểu nguyên thủy `fn(i32) -> i32`  (≈ C: int (*f)(int))
fn apply(f: fn(i32) -> i32, arg: i32) -> i32 {
    f(arg)
}

fn square(x: i32) -> i32 {
    x * x
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}
fn sub(a: i32, b: i32) -> i32 {
    a - b
}
fn mul(a: i32, b: i32) -> i32 {
    a * b
}
fn div(a: i32, b: i32) -> i32 {
    if b == 0 { 0 } else { a / b }
}

// Embedded: lệnh CLI qua UART
/// Đặt tên cho kiểu con trỏ hàm (≈ typedef trong C) — clippy::type_complexity gợi ý
type CmdHandler = fn(u8) -> String;

fn cmd_led(arg: u8) -> String {
    format!("LED {}", if arg == 0 { "OFF" } else { "ON" })
}
fn cmd_pwm(arg: u8) -> String {
    format!("PWM duty {arg}%")
}
fn cmd_reset(_arg: u8) -> String {
    "RESET".to_string()
}

fn main() {
    // ── 1. Closure KHÔNG capture → ép được thành fn pointer ─────────
    let multiply: fn(i32) -> i32 = |x| x * x; // ghi rõ kiểu cho dễ hiểu
    println!("[1] apply(multiply, 4) = {}", apply(multiply, 4));
    println!("[1] apply(|x| x + 100, 4) = {}", apply(|x| x + 100, 4)); // closure viết tại chỗ
    println!("[1] apply(square, 4) = {}", apply(square, 4)); // hàm thường cũng được

    // ── 2. Closure CÓ capture → KHÔNG ép được ───────────────────────
    let y = 2;
    let multiply_y = |x| x * y;
    // apply(multiply_y, 4)
    //   ⛔ error[E0308]: mismatched types — expected fn pointer, found closure
    //      note: closures can only be coerced to `fn` types if they do not capture any variables
    println!(
        "[2] multiply_y(4) = {} (gọi trực tiếp được, nhưng không truyền vào apply được)",
        multiply_y(4)
    );

    // ── 3. Kích thước: fn pointer = 1 con trỏ; Option<fn> không tốn thêm ─
    println!(
        "[3] size_of::<fn(i32) -> i32>() = {}, size_of::<Option<fn(i32) -> i32>>() = {}",
        size_of::<fn(i32) -> i32>(),
        size_of::<Option<fn(i32) -> i32>>()
    );
    let maybe_cb: Option<fn(i32) -> i32> = None; // callback "có thể chưa đăng ký"
    match maybe_cb {
        Some(cb) => println!("[3] cb(1) = {}", cb(1)),
        None => println!("[3] chưa đăng ký callback → bỏ qua (không có null pointer!)"),
    }

    // ── 4. Bảng nhảy (jump table) theo opcode ───────────────────────
    let ops: [fn(i32, i32) -> i32; 4] = [add, sub, mul, div];
    for (opcode, op) in ops.iter().enumerate() {
        println!("[4] opcode {opcode}: op(20, 4) = {}", op(20, 4));
    }

    // ── 5. Embedded: bảng lệnh CLI (id lệnh → hàm xử lý) ───────────
    let commands: [(u8, CmdHandler); 3] = [(b'L', cmd_led), (b'P', cmd_pwm), (b'R', cmd_reset)];
    for (cmd, arg) in [(b'L', 1), (b'P', 75), (b'X', 0), (b'R', 0)] {
        let handler = commands.iter().find(|(id, _)| *id == cmd).map(|(_, f)| *f);
        match handler {
            Some(f) => println!("[5] '{}' → {}", cmd as char, f(arg)),
            None => println!("[5] '{}' → unknown command", cmd as char),
        }
    }
}
```
**Output:**
```
[1] apply(multiply, 4) = 16
[1] apply(|x| x + 100, 4) = 104
[1] apply(square, 4) = 16
[2] multiply_y(4) = 8 (gọi trực tiếp được, nhưng không truyền vào apply được)
[3] size_of::<fn(i32) -> i32>() = 8, size_of::<Option<fn(i32) -> i32>>() = 8
[3] chưa đăng ký callback → bỏ qua (không có null pointer!)
[4] opcode 0: op(20, 4) = 24
[4] opcode 1: op(20, 4) = 16
[4] opcode 2: op(20, 4) = 80
[4] opcode 3: op(20, 4) = 5
[5] 'L' → LED ON
[5] 'P' → PWM duty 75%
[5] 'X' → unknown command
[5] 'R' → RESET
```

### 🏋️ Bài tập
**Bài 1:** `fn compose(f: fn(i32) -> i32, g: fn(i32) -> i32, x: i32) -> i32 { g(f(x)) }`.
- **Lời giải:** `compose(|x| x + 1, |x| x * 2, 5)` → `[129-1] compose(+1, *2, 5) = 12`

**Bài 2 (embedded):** bảng chuyển đổi đơn vị nhiệt độ `[(&str, fn(f32) -> f32); 2]`.
- **Lời giải:**
  ```rust
  let conv: [(&str, fn(f32) -> f32); 2] = [("C→F", |c| c * 9.0 / 5.0 + 32.0), ("F→C", |f| (f - 32.0) * 5.0 / 9.0)];
  ```
  ```
  [129-2] C→F(100) = 212.0
  [129-2] F→C(100) = 37.8
  ```

### ❓ Quiz
**Câu 1.** Truyền được gì vào tham số `f: fn(i32) -> i32`?
A. Mọi closure  B. Hàm thường + closure không capture

**Câu 2.** `let y = 2; apply(|x| x * y, 4)` báo gì?
A. OK  B. ⛔ `E0308`: *"closures can only be coerced to fn types if they do not capture any variables"*

**Câu 3.** `size_of::<Option<fn(i32) -> i32>>()`?
A. 8  B. 16

**Câu 4.** Bảng vector ngắt của MCU về bản chất là gì?
A. Mảng con trỏ hàm  B. Mảng closure có capture

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Con trỏ hàm không chứa được dữ liệu capture |
| 2 | **B** | Đã chạy thử |
| 3 | **A** | Con trỏ hàm không bao giờ null → `None` dùng giá trị 0 |
| 4 | **A** | Mỗi phần tử là địa chỉ một ISR |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `fn(A) -> B` | Kiểu con trỏ hàm, 8 byte, không null (≈ `B (*)(A)` của C) |
| Nhận được | Hàm thường + closure **không capture** |
| Closure có capture | ⛔ Không ép được, dùng generic (Bài 130) |
| Callback tùy chọn | `Option<fn(..)>`: cùng kích thước, không có NULL |
| Ứng dụng | Jump table, bảng lệnh CLI, vector ngắt |

> 🔑 **Ý quan trọng nhất:** con trỏ hàm chỉ chứa **địa chỉ code**. Closure cần mang **dữ liệu** thì phải dùng cách khác (generic / trait object).

---

## Bài 130: Passing closure as arguments to a function (part 2: generic + trait bound)

> Slide: trang 236–240.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Viết hàm generic nhận **mọi** closure bằng trait bound `Fn` / `FnMut` / `FnOnce`
- Biết tham số phải khai báo thế nào cho từng bound (`f`, `mut f`, `&mut F`)
- Gặp và sửa các lỗi `E0525`, `E0596`, `E0382` thường gặp
- Biết các cú pháp khác: `impl Fn`, `&dyn Fn`, và cách compiler sinh code (monomorphization)

### 1. Generic + trait bound
```rust
fn apply<F>(f: F, arg: i32) -> i32
where
    F: Fn(i32) -> i32,       // F là "một kiểu bất kỳ gọi được như hàm i32 → i32"
{
    f(arg)
}

let y = 2;
let multiply = |x| x * y;   // capture y
apply(multiply, 4)          // 8 ✅ (fn pointer thì không được, Bài 129)
```

### 2. Mỗi bound: closure nào truyền được, bên trong làm được gì
| Bound | Nhận | Bên trong hàm | Khai báo tham số |
|---|---|---|---|
| `F: Fn(..)` | Fn | Gọi **nhiều lần** | `f: F` |
| `F: FnMut(..)` | Fn, FnMut | Gọi **nhiều lần** | **`mut f: F`** (thiếu: `E0596`) |
| `F: FnOnce(..)` | Mọi closure | Gọi **1 lần** (lần 2: `E0382`) | `f: F` |
| `&mut F` với `F: FnMut` | Fn, FnMut | Nhiều lần · người gọi **giữ lại** closure | `f: &mut F` |

**Ví dụ lỗi** (đã chạy thử):
```rust
let mut y = 2;
let multiply = |x| { y += x; y };           // FnMut (sửa y)
apply(multiply, 4);
// ⛔ error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnMut`

fn apply_mut<F: FnMut(i32) -> i32>(f: F, arg: i32) -> i32 { f(arg) }
// ⛔ error[E0596]: cannot borrow `f` as mutable, as it is not declared as mutable   → sửa: `mut f: F`

apply_mut(multiply, 4); apply_mut(multiply, 4);
// ⛔ error[E0382]: use of moved value: `multiply`
//    note: closure cannot be moved more than once as it is not `Copy` due to moving the variable `y` ...
//    help: consider mutably borrowing `multiply`
```
**Sửa lỗi cuối: truyền `&mut`:**
```rust
fn apply_ref<F: FnMut(i32) -> i32>(f: &mut F, arg: i32) -> i32 { f(arg) }
apply_ref(&mut accumulate, 4);   // 4
apply_ref(&mut accumulate, 6);   // 10: accumulate vẫn dùng được
```

**FnOnce chỉ gọi 1 lần trong hàm:**
```rust
fn execute_closure<F: FnOnce()>(f: F) { f(); f(); }
// ⛔ error[E0382]: use of moved value: `f` — `f` moved due to this call
//    note: `FnOnce` closures can only be called once
```

**Closure trả về `String` đã capture → chỉ FnOnce:**
```rust
let finish = move || { s.push('!'); s };
// truyền vào bound FnMut() -> String:
// ⛔ error[E0525]: expected a closure that implements the `FnMut` trait, but this closure only implements `FnOnce`
//    closure is `FnOnce` because it moves the variable `s` out of its environment
```

### 3. Các cách viết khác
```rust
fn apply_impl(f: impl Fn(i32) -> i32, arg: i32) -> i32 { f(arg) }   // = generic, viết gọn
fn apply_dyn(f: &dyn Fn(i32) -> i32, arg: i32) -> i32 { f(arg) }    // trait object: KHÔNG generic
```
| | Generic `F: Fn` / `impl Fn` | `&dyn Fn` |
|---|---|---|
| Dispatch | **Static**: biết hàm nào lúc compile | **Dynamic**: gọi qua vtable |
| Code sinh ra | **Một bản `apply` cho mỗi kiểu closure** (monomorphization) | Một bản duy nhất |
| Inline được? | ✅ (thường bằng gọi trực tiếp) | Khó |
| Kích thước binary | Lớn hơn nếu nhiều kiểu closure | Nhỏ hơn |

```
apply(|x| x * 2, ..)   ─►  compiler sinh  apply::<Closure_A>   (code riêng, inline được)
apply(|x| x + y, ..)   ─►  compiler sinh  apply::<Closure_B>
apply_dyn(&c, ..)      ─►  dùng chung một apply_dyn, gọi c qua vtable
```

### 4. 💡 Embedded: `retry` cho thao tác hay lỗi
```rust
fn retry<T, E: Debug, F: FnMut() -> Result<T, E>>(attempts: u32, mut op: F) -> Result<T, E> { ... }

let result = retry(5, || {
    calls += 1;
    if calls < 3 { Err("NACK") } else { Ok(0x42_u8) }   // giả lập I2C lỗi 2 lần
});
```
- Bound là `FnMut`: gọi **nhiều lần**, và closure được **sửa** bộ đếm `calls`.
- Một mẫu khác hay gặp (crate `critical-section`): `critical_section::with(|cs| { ... })`. Closure `FnOnce` chạy **một lần** trong vùng tắt ngắt. Trong C là cặp `__disable_irq(); ...; __enable_irq();` (dễ quên mở lại).

### 5. 💻 Code đầy đủ
📄 [projects/s19_130_closure_args_generic/src/main.rs](../projects/s19_130_closure_args_generic/src/main.rs) · chạy: `cargo run -q -p s19_130_closure_args_generic`
```rust
//! Section 19 - Bài 130: Passing closure as arguments to a function (part 2: generic + trait bound)
//! Chạy: cargo run -q -p s19_130_closure_args_generic
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── Fn: chỉ đọc môi trường ──────────────────────────────────────────
fn apply<F>(f: F, arg: i32) -> i32
where
    F: Fn(i32) -> i32,
{
    f(arg)
}

// ── FnMut: được sửa môi trường → tham số phải `mut f` ───────────────
fn apply_mut<F: FnMut(i32) -> i32>(mut f: F, arg: i32) -> i32 {
    // (thiếu `mut f`)  ⛔ error[E0596]: cannot borrow `f` as mutable, as it is not declared as mutable
    f(arg);
    f(arg) // gọi nhiều lần được
}

// ── FnMut nhận qua &mut → closure vẫn dùng được sau khi gọi hàm ─────
fn apply_ref<F: FnMut(i32) -> i32>(f: &mut F, arg: i32) -> i32 {
    f(arg)
}

// ── FnOnce: chỉ gọi MỘT lần bên trong ──────────────────────────────
fn execute_closure<F: FnOnce()>(f: F) {
    f();
    // f();
    //   ⛔ error[E0382]: use of moved value: `f` — `f` moved due to this call
    //      note: `FnOnce` closures can only be called once
}

fn execute_fn<F: Fn()>(f: F) {
    f();
    f(); // Fn → bao nhiêu lần cũng được
}

fn execute_once_returning<F: FnOnce() -> String>(f: F) -> String {
    f()
}

// ── Cú pháp rút gọn: impl Trait ở vị trí tham số ───────────────────
fn apply_impl(f: impl Fn(i32) -> i32, arg: i32) -> i32 {
    f(arg)
}

// ── Trait object: không generic, dispatch lúc chạy qua vtable ──────
fn apply_dyn(f: &dyn Fn(i32) -> i32, arg: i32) -> i32 {
    f(arg)
}

// ── Embedded: retry một thao tác có thể lỗi (vd đọc I2C) ────────────
fn retry<T, E: std::fmt::Debug, F: FnMut() -> Result<T, E>>(
    attempts: u32,
    mut op: F,
) -> Result<T, E> {
    let mut last = op();
    for n in 2..=attempts {
        match last {
            Ok(_) => break,
            Err(ref e) => println!("[6]   attempt {} failed: {e:?} → retry", n - 1),
        }
        last = op();
    }
    last
}

fn main() {
    // ── 1. Fn: closure capture y (chỉ đọc) ─────────────────────────
    let y = 2;
    let multiply = |x| x * y;
    println!("[1] apply(multiply, 4) = {}", apply(multiply, 4));
    println!(
        "[1] apply(multiply, 5) = {} (Fn chỉ mượn → Copy → dùng lại được)",
        apply(multiply, 5)
    );

    // ── 2. FnMut: closure sửa y ────────────────────────────────────
    let mut y = 2;
    let multiply = |x| {
        y += x;
        y
    };
    // apply(multiply, 4)
    //   ⛔ error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnMut`
    println!(
        "[2] apply_mut(multiply, 4) = {} (gọi 2 lần bên trong: 2+4+4)",
        apply_mut(multiply, 4)
    );
    // apply_mut(multiply, 4) lần 2
    //   ⛔ error[E0382]: use of moved value: `multiply` (giữ &mut y → không Copy)
    println!("[2] y = {y}");

    // ── 3. Truyền &mut để dùng lại closure FnMut ───────────────────
    let mut total = 0;
    let mut accumulate = |x| {
        total += x;
        total
    };
    println!(
        "[3] apply_ref(&mut accumulate, 4) = {}",
        apply_ref(&mut accumulate, 4)
    );
    println!(
        "[3] apply_ref(&mut accumulate, 6) = {}",
        apply_ref(&mut accumulate, 6)
    );
    println!("[3] total = {total}");

    // ── 4. FnOnce / Fn với closure move String ─────────────────────
    let s = String::from("hello");
    let greet = move || println!("[4] {s}");
    execute_closure(greet); // Fn closure truyền vào FnOnce: OK
    let s = String::from("hello");
    execute_fn(move || println!("[4] (Fn) {s}"));

    let mut s = String::from("hello");
    let finish = move || {
        s.push('!');
        s // trả s ra ngoài → chỉ FnOnce
    };
    // apply FnMut cho `finish`:
    //   ⛔ error[E0525]: expected a closure that implements the `FnMut` trait, but this closure only implements `FnOnce`
    println!(
        "[4] execute_once_returning → {:?}",
        execute_once_returning(finish)
    );

    // ── 5. impl Fn và &dyn Fn ──────────────────────────────────────
    let k = 3;
    println!(
        "[5] apply_impl(|x| x * k, 7) = {}, apply_dyn(&|x| x - k, 7) = {}",
        apply_impl(|x| x * k, 7),
        apply_dyn(&|x| x - k, 7)
    );

    // ── 6. Embedded: retry đọc I2C (giả lập: lỗi 2 lần rồi thành công) ─
    let mut calls = 0;
    let result = retry(5, || {
        calls += 1;
        if calls < 3 { Err("NACK") } else { Ok(0x42_u8) }
    });
    println!("[6] result = {result:?} sau {calls} lần gọi");
    let mut calls = 0;
    let result: Result<u8, &str> = retry(2, || {
        calls += 1;
        Err("bus busy")
    });
    println!("[6] result = {result:?} sau {calls} lần gọi");
}
```
**Output:**
```
[1] apply(multiply, 4) = 8
[1] apply(multiply, 5) = 10 (Fn chỉ mượn → Copy → dùng lại được)
[2] apply_mut(multiply, 4) = 10 (gọi 2 lần bên trong: 2+4+4)
[2] y = 10
[3] apply_ref(&mut accumulate, 4) = 4
[3] apply_ref(&mut accumulate, 6) = 10
[3] total = 10
[4] hello
[4] (Fn) hello
[4] (Fn) hello
[4] execute_once_returning → "hello!"
[5] apply_impl(|x| x * k, 7) = 21, apply_dyn(&|x| x - k, 7) = 4
[6]   attempt 1 failed: "NACK" → retry
[6]   attempt 2 failed: "NACK" → retry
[6] result = Ok(66) sau 3 lần gọi
[6]   attempt 1 failed: "bus busy" → retry
[6] result = Err("bus busy") sau 2 lần gọi
```

### 🏋️ Bài tập
**Bài 1 (embedded):** viết `fn make_threshold(limit: u16) -> impl Fn(u16) -> bool`, **trả về** closure kiểm tra vượt ngưỡng.
- **Lời giải:**
  ```rust
  fn make_threshold(limit: u16) -> impl Fn(u16) -> bool {
      move |v| v > limit          // move: closure sở hữu limit (limit hết scope khi hàm return)
  }
  ```
  `[130-1] is_high(3500) = true, is_high(100) = false`

**Bài 2:** gọi một closure FnMut 3 lần qua hàm `fn run_ref<F: FnMut()>(f: &mut F)`, sau đó đọc bộ đếm.
- **Lời giải:** `for _ in 0..3 { run_ref(&mut counter); }` → `[130-2] calls = 3`

### ❓ Quiz
**Câu 1.** `fn apply<F: FnMut(i32) -> i32>(f: F, ..) { f(1) }` báo gì?
A. OK  B. ⛔ `E0596`: cần `mut f`

**Câu 2.** Bound `FnOnce`: gọi `f()` hai lần trong hàm?
A. OK  B. ⛔ `E0382`

**Câu 3.** Muốn truyền một closure FnMut vào hàm nhiều lần thì sao?
A. Truyền `&mut closure`, hàm nhận `&mut F`  B. Không thể

**Câu 4.** `impl Fn(i32) -> i32` ở tham số khác `F: Fn(i32) -> i32` thế nào?
A. Gần như tương đương (cú pháp gọn)  B. `impl` là dynamic dispatch

**Câu 5.** Generic có nhược điểm gì so với `&dyn Fn`?
A. Chậm hơn  B. Binary lớn hơn (một bản hàm cho mỗi kiểu closure)

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Gọi FnMut cần `&mut f` |
| 2 | **B** | FnOnce bị tiêu thụ khi gọi |
| 3 | **A** | `&mut F` cũng là FnMut |
| 4 | **A** | Đều là static dispatch |
| 5 | **B** | Monomorphization |

### 📌 Tóm tắt
| Muốn | Viết |
|---|---|
| Nhận mọi closure, gọi 1 lần | `fn f<F: FnOnce()>(f: F)` |
| Gọi nhiều lần, cho phép sửa | `fn f<F: FnMut()>(mut f: F)` · giữ lại closure: `f: &mut F` |
| Gọi nhiều lần, chỉ đọc | `fn f<F: Fn()>(f: F)` |
| Viết gọn | `f: impl Fn(..)` |
| Không generic | `f: &dyn Fn(..)` (vtable) |

> 🔑 **Ý quan trọng nhất:** generic + trait bound là cách **chuẩn** để nhận closure: nhận được closure có capture, và (nhờ monomorphization) chạy nhanh như gọi hàm trực tiếp.

---

## Bài 131: Closures as Struct member fields [Using Trait Object]

> Slide: trang 241–245.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết khi nào cần lưu closure trong struct
- Đi từng bước qua các lỗi để hiểu vì sao phải dùng `Box<dyn Fn>`
- Gọi closure lưu trong field: `(s.action)(x)`
- Dùng `Box<dyn FnOnce>`, `Box<dyn FnMut>`, `Vec<Box<dyn Fn>>`, `Option<Box<dyn FnMut>>`

### 1. Vì sao lưu closure trong struct?
Slide trang 241: **xử lý sự kiện** (event handler), **hành vi tùy biến** (strategy), **thực thi trễ** (deferred: lưu lại rồi chạy sau), iterator adapter.

Có **2 cách** (slide trang 242): ① **trait object** (bài này), ② **struct generic** (Bài 135).

### 2. Từng bước đến `Box<dyn Fn>`
Field của struct phải có **kiểu cụ thể, kích thước biết trước**. Closure thì không có tên kiểu:

| Thử | Kết quả (đã chạy thử) |
|---|---|
| `action: Fn(i32) -> i32` | ⛔ `error[E0782]: expected a type, found a trait` · `help: you can add the 'dyn' keyword` |
| `action: dyn Fn(i32) -> i32` | ⛔ `error[E0277]: the size for values of type '(dyn Fn(i32) -> i32 + 'static)' cannot be known at compilation time` |
| `action: &dyn Fn(i32) -> i32` | ⛔ `error[E0106]: missing lifetime specifier` → sửa: `struct MyStruct<'a> { action: &'a dyn Fn(i32) -> i32 }` ✅ |
| **`action: Box<dyn Fn(i32) -> i32>`** | ✅ (giảng viên chọn cách này) |

- **`dyn Trait`** = **trait object**: "một giá trị **bất kỳ** cài đặt trait này". Kích thước không biết trước (closure 0 byte, 8 byte, 24 byte...), nên phải đặt **sau một con trỏ**: `&dyn`, `Box<dyn>`, `Rc<dyn>`... (slide trang 244).
- `Box<dyn Fn>` = closure nằm trên **heap**, struct chỉ giữ con trỏ (Bài 132 phân tích bộ nhớ).

```rust
struct MyStruct {
    val: i32,
    action: Box<dyn Fn(i32) -> i32>,
}

let y = 10;
let s = MyStruct { val: 10, action: Box::new(move |x: i32| x * y) };
```

### 3. Gọi closure trong field: phải có ngoặc
```rust
s.action(10)
// ⛔ error[E0599]: no method named `action` found for struct `MyStruct`
//    help: to call the trait object stored in `action`, surround the field access with parentheses
(s.action)(10)   // ✅ 100
```
`s.action(..)` được hiểu là **gọi method** tên `action`. `(s.action)(..)` mới là "lấy field ra, rồi gọi".

### 4. ⚠️ `Box<dyn Fn>` ngầm là `+ 'static`
```rust
fn make_struct() -> MyStruct {
    let y = 10;
    MyStruct { val: 1, action: Box::new(|x| x * y) }   // mượn y
}
// ⛔ error[E0597]: `y` does not live long enough
//    note: due to object lifetime defaults, `Box<dyn Fn(i32) -> i32>` actually means
//          `Box<(dyn Fn(i32) -> i32 + 'static)>`
```
Closure lưu trong `Box<dyn Fn>` **không được mượn** biến sống ngắn hơn chương trình. Hai cách sửa:
- **`move`**: closure sở hữu dữ liệu (thường dùng).
- Thêm lifetime: `struct MyStruct<'a> { action: Box<dyn Fn(i32) -> i32 + 'a> }` (Bài 132).

### 5. FnOnce, FnMut trong Box
| Field | Gọi | Lưu ý |
|---|---|---|
| `Box<dyn Fn(..)>` | `(s.f)(x)` qua `&self` | Gọi bao nhiêu lần cũng được |
| `Box<dyn FnMut(..)>` | `(self.f)(x)` cần **`&mut self`** | Closure tự giữ trạng thái |
| `Box<dyn FnOnce(..)>` | `(s.f)(x)` **lấy quyền sở hữu** Box | Lần 2: ⛔ `E0382 use of moved value: 's.action'` |

### 6. 💡 Embedded: danh sách callback
```rust
struct ButtonEvents {
    handlers: Vec<Box<dyn Fn(u8)>>,           // nhiều handler KHÁC kiểu closure, chung một Vec
    on_long_press: Option<Box<dyn FnMut()>>,  // callback tùy chọn: chưa đăng ký thì None
}
```
🆚 **C:** `HAL_UART_RegisterCallback(&huart, HAL_UART_RX_COMPLETE_CB_ID, my_cb)` lưu **con trỏ hàm**. Dữ liệu thì phải dùng biến toàn cục hoặc `void *ctx` riêng. `Box<dyn Fn>` gói **cả hàm lẫn dữ liệu** vào một giá trị, tự giải phóng khi hết dùng.

⚠️ `Box` cần **heap** (`alloc`). Trên MCU `no_std` không có allocator thì dùng **struct generic** (Bài 135), `&'static dyn Fn`, hoặc con trỏ hàm.

### 7. 💻 Code đầy đủ
📄 [projects/s19_131_closure_field_dyn/src/main.rs](../projects/s19_131_closure_field_dyn/src/main.rs) · chạy: `cargo run -q -p s19_131_closure_field_dyn`
```rust
//! Section 19 - Bài 131: Closures as Struct member fields [Using Trait Object]
//! Chạy: cargo run -q -p s19_131_closure_field_dyn
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// struct MyStruct { val: i32, action: Fn(i32) -> i32 }
//   ⛔ error[E0782]: expected a type, found a trait — help: you can add the `dyn` keyword
// struct MyStruct { val: i32, action: dyn Fn(i32) -> i32 }
//   ⛔ error[E0277]: the size for values of type `(dyn Fn(i32) -> i32 + 'static)` cannot be known at compilation time
// struct MyStruct { val: i32, action: &dyn Fn(i32) -> i32 }
//   ⛔ error[E0106]: missing lifetime specifier

/// Cách 1: Box<dyn Fn> — closure nằm trên heap, gọi qua vtable
struct MyStruct {
    val: i32,
    action: Box<dyn Fn(i32) -> i32>,
}

/// Cách 1b: &dyn Fn — không cấp phát heap, nhưng struct cần lifetime
struct MyStructRef<'a> {
    val: i32,
    action: &'a dyn Fn(i32) -> i32,
}

/// FnOnce trong Box: gọi được đúng 1 lần (lấy quyền sở hữu Box)
struct OneShot {
    action: Box<dyn FnOnce(i32) -> i32>,
}

/// FnMut: gọi cần &mut self
struct Counter {
    on_tick: Box<dyn FnMut() -> u32>,
}

impl Counter {
    fn tick(&mut self) -> u32 {
        (self.on_tick)()
    }
}

/// Embedded: danh sách callback cho sự kiện nút nhấn
struct ButtonEvents {
    handlers: Vec<Box<dyn Fn(u8)>>, // nhiều handler, KHÁC kiểu closure
    on_long_press: Option<Box<dyn FnMut()>>, // callback tùy chọn
}

fn make_struct() -> MyStruct {
    let y = 10;
    // MyStruct { val: 1, action: Box::new(|x| x * y) }
    //   ⛔ error[E0597]: `y` does not live long enough
    //      note: due to object lifetime defaults, `Box<dyn Fn(i32) -> i32>` actually means
    //            `Box<(dyn Fn(i32) -> i32 + 'static)>`
    MyStruct {
        val: 1,
        action: Box::new(move |x| x * y), // ✅ move → closure sở hữu y
    }
}

fn main() {
    // ── 1. Box<dyn Fn> ─────────────────────────────────────────────
    let y = 10;
    let c = move |x: i32| x * y;
    let s = MyStruct {
        val: 10,
        action: Box::new(c),
    };
    // s.action(10)
    //   ⛔ error[E0599]: no method named `action` found for struct `MyStruct`
    //      help: to call the trait object stored in `action`, surround the field access with parentheses
    println!("[1] (s.action)(s.val) = {}", (s.action)(s.val));
    let s2 = make_struct();
    println!("[1] make_struct → (s2.action)(7) = {}", (s2.action)(7));

    // ── 2. &dyn Fn (không heap) ────────────────────────────────────
    let local_rate = 3;
    let triple = |x: i32| x * local_rate;
    let r = MyStructRef {
        val: 5,
        action: &triple,
    };
    println!("[2] (r.action)(r.val) = {}", (r.action)(r.val));

    // ── 3. Box<dyn FnOnce>: gọi 1 lần ──────────────────────────────
    let once = OneShot {
        action: Box::new(move |x| x * y),
    };
    println!("[3] (once.action)(10) = {}", (once.action)(10));
    // (once.action)(10) lần 2
    //   ⛔ error[E0382]: use of moved value: `once.action`
    //      note: this value implements `FnOnce`, which causes it to be moved when called

    // ── 4. Box<dyn FnMut> + &mut self ──────────────────────────────
    let mut n = 0;
    let mut counter = Counter {
        on_tick: Box::new(move || {
            n += 1;
            n
        }),
    };
    println!(
        "[4] tick → {}, {}, {}",
        counter.tick(),
        counter.tick(),
        counter.tick()
    );

    // ── 5. Embedded: Vec<Box<dyn Fn>> các handler + Option<callback> ─
    let led_pin = 13;
    let mut events = ButtonEvents {
        handlers: vec![
            Box::new(|pin| println!("[5] log: button on pin {pin} pressed")),
            Box::new(move |pin| println!("[5] toggle LED on pin {led_pin} (from button {pin})")),
        ],
        on_long_press: None,
    };
    for h in &events.handlers {
        h(2);
    }
    let mut long_presses = 0;
    events.on_long_press = Some(Box::new(move || {
        long_presses += 1;
        println!("[5] long press #{long_presses} → enter config mode");
    }));
    for _ in 0..2 {
        if let Some(cb) = events.on_long_press.as_mut() {
            cb();
        }
    }
}
```
**Output:**
```
[1] (s.action)(s.val) = 100
[1] make_struct → (s2.action)(7) = 70
[2] (r.action)(r.val) = 15
[3] (once.action)(10) = 100
[4] tick → 1, 2, 3
[5] log: button on pin 2 pressed
[5] toggle LED on pin 13 (from button 2)
[5] long press #1 → enter config mode
[5] long press #2 → enter config mode
```

### 🏋️ Bài tập
**Bài 1 (embedded):** struct `Timer { period_ms, elapsed, callback: Box<dyn FnMut()> }` có method `tick(&mut self, ms)`. Cộng dồn thời gian, đủ chu kỳ thì gọi callback.
- **Lời giải:**
  ```rust
  impl Timer {
      fn tick(&mut self, ms: u32) {
          self.elapsed += ms;
          while self.elapsed >= self.period_ms {
              self.elapsed -= self.period_ms;
              (self.callback)();               // FnMut → cần &mut self
          }
      }
  }
  let mut t = Timer { period_ms: 500, elapsed: 0, callback: Box::new(move || { blinks += 1; println!("blink #{blinks}"); }) };
  for _ in 0..5 { t.tick(250); }   // 1250 ms → 2 lần
  ```
  ```
  [131-1] blink #1
  [131-1] blink #2
  ```

### ❓ Quiz
**Câu 1.** `action: dyn Fn(i32) -> i32` trong struct báo gì?
A. OK  B. ⛔ `E0277`: kích thước không biết lúc compile

**Câu 2.** Gọi closure trong field thế nào?
A. `s.action(10)`  B. `(s.action)(10)`

**Câu 3.** `Box<dyn Fn(i32) -> i32>` ngầm định lifetime gì?
A. `'static`  B. Không có

**Câu 4.** Field `Box<dyn FnMut()>` thì method gọi nó cần gì?
A. `&self`  B. `&mut self`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Trait object phải nằm sau con trỏ |
| 2 | **B** | `s.action(..)` là cú pháp gọi method |
| 3 | **A** | Object lifetime default |
| 4 | **B** | FnMut gọi qua `&mut` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Kiểu field | `Box<dyn Fn(A) -> B>` (heap) · `&'a dyn Fn(..)` (không heap, cần lifetime) |
| Gọi | `(s.field)(args)` |
| Lifetime | `Box<dyn Fn>` = `+ 'static` → closure thường cần `move` |
| Biến thể | `FnMut` cần `&mut self` · `FnOnce` gọi 1 lần |
| Ứng dụng | `Vec<Box<dyn Fn>>` handler · `Option<Box<dyn FnMut>>` callback tùy chọn |
| Embedded | Cần heap → `no_std` thì dùng generic (Bài 135) |

> 🔑 **Ý quan trọng nhất:** `Box<dyn Fn>` cho phép **một kiểu field** chứa **mọi closure** cùng chữ ký, đánh đổi bằng một lần cấp phát heap và một lần gọi qua vtable.

---

## Bài 132: Memory layout of the program

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Vẽ được bố cục bộ nhớ (stack / heap / .rodata) của struct chứa `Box<dyn Fn>`
- Hiểu **fat pointer** (data pointer + vtable pointer)
- Biết heap chứa gì trong 3 trường hợp: mượn, `move`, không capture
- Sửa lại một chi tiết chưa chính xác trong hình của bài giảng

### 1. Chương trình
```rust
struct MyStruct<'a> {
    val: i32,
    action: Box<dyn Fn(i32) -> i32 + 'a>,    // + 'a: cho phép closure MƯỢN biến cục bộ
}

let y = 10;
let closure = Box::new(|x| x * y);           // closure mượn &y
let s = MyStruct { val: 10, action: closure };   // Box bị MOVE vào s.action
(s.action)(10)                               // 100
closure(2);
// ⛔ error[E0382]: borrow of moved value: `closure`
```
> 📝 Bài giảng không ghi `+ 'a`. Nhưng closure **không `move`** mượn `y` thì **bắt buộc** phải có, nếu không sẽ gặp `E0597` (Bài 131, mục 4). Đã kiểm chứng: thiếu `+ 'a` thì không compile.

### 2. Mô hình trong bài giảng
Giảng viên vẽ: `Box` trỏ tới vùng heap chứa **"trait object"** gồm **dữ liệu closure + con trỏ vtable**. Compiler tự `impl Fn` cho kiểu closure. Method `call` chạy code `x * y` nằm ở vùng code. **vtable** chứa con trỏ tới `call()`.

Ý tưởng đúng: gọi qua **vtable** tới code của closure. Chỉ một chi tiết cần sửa: **con trỏ vtable không nằm trong vùng heap**.

### 3. ⭐ Bố cục thật (đã đo bằng code)
`Box<dyn Fn>` là **fat pointer** (con trỏ "béo") **16 byte**: **data pointer + vtable pointer**, nằm **ngay trong `s`** (trên stack). Heap chỉ chứa **dữ liệu capture**.

```
 STACK                                          HEAP                     .rodata (flash/ROM)
┌───────────────────────────┐
│ y = 10            ◄────────────────┐
├───────────────────────────┤        │
│ s: MyStruct  (24 byte)    │        │
│   val = 10       (4)      │        │
│   (padding)      (4)      │        │       ┌─────────────┐
│   action.data_ptr  ───────────────────────►│ &y  (8 byte)│ ── trỏ về y trên stack
│   action.vtable_ptr ──────────┐    │       └─────────────┘
└───────────────────────────┘   │    └────────────────────────────────┘
                                │            ┌──────────────────────────────┐
                                └───────────►│ vtable của kiểu closure:     │
                                             │   drop_in_place              │
                                             │   size = 8, align = 8        │
                                             │   call / call_mut / call_once│──► code `x * y` (.text)
                                             └──────────────────────────────┘
```

Số đo thật (output `[2]`; địa chỉ thay đổi mỗi lần chạy):
| Đại lượng | Giá trị | Ý nghĩa |
|---|---|---|
| `size_of::<MyStruct>()` | **24** | `val` 4 + padding 4 + fat pointer 16 |
| `size_of::<Box<dyn Fn(i32) -> i32>>()` | **16** | data ptr + vtable ptr |
| `size_of::<Box<i32>>()` | 8 | Box thường là thin pointer |
| `&y`, `&s` | `0xb9d5...` | cùng vùng **stack** |
| `data_ptr` | `0x20ed...` | vùng **heap** |
| `vtable_ptr` | `0x7ff6...` | vùng của file chạy (**.rodata**) |
| Nội dung heap | một reference trỏ đúng về `&y`, giá trị 10 | closure capture `&y` |
| size/align trong vtable | 8 / 8 | kích thước dữ liệu closure |

**Heap chứa gì tùy cách capture** (output `[1]`, `[3]`, `[4]`):
| Closure | `size_of_val(&*action)` | Heap chứa |
|---|---|---|
| `\|x\| x * y` (mượn) | **8** | `&y` |
| `move \|x\| x * y` | **4** | bản sao `y: i32` |
| `\|x\| x + 1` (không capture) | **0** | **Không cấp phát gì** (Box của kiểu 0 byte không đụng tới heap) |

**Khi gọi `(s.action)(10)`:**
```
(s.action)(10)
   │
   ├─ lấy vtable_ptr ──► vtable.call ──► code closure
   └─ truyền data_ptr làm "self"  ─────► code đọc *self = &y → y = 10 → trả 10 * 10 = 100
```

🆚 **So với C:** đây chính xác là struct callback C, chỉ được làm tự động:
```c
struct callback {
    int (*call)(void *ctx, int x);   // ≈ vtable (chỉ 1 hàm)
    void *ctx;                       // ≈ data_ptr (trỏ tới dữ liệu)
};
```
Khác biệt: `ctx` trong Rust được **sở hữu** và **tự giải phóng** (`drop_in_place` trong vtable). C++ thì khác: object có virtual **chứa vptr bên trong object**. Rust để vtable pointer **ở con trỏ**, nên kiểu nào cũng làm trait object được mà không đổi bố cục của nó.

> 💡 **Embedded:** mỗi `Box::new(closure)` có capture là **một lần cấp phát heap**. Trên MCU, heap nhỏ và dễ phân mảnh, nên dùng nhiều callback kiểu này là không nên. Cách thay thế: struct **generic** (Bài 135, không heap, không vtable).

### 4. 💻 Code đầy đủ
📄 [projects/s19_132_closure_layout/src/main.rs](../projects/s19_132_closure_layout/src/main.rs) · chạy: `cargo run -q -p s19_132_closure_layout`

Code dùng `unsafe { transmute }` để **tách fat pointer** ra 2 nửa, **chỉ nhằm quan sát**. Code thật không làm vậy.
```rust
//! Section 19 - Bài 132: Memory layout of the program (Box<dyn Fn> trong struct)
//! Chạy: cargo run -q -p s19_132_closure_layout
//!
//! Địa chỉ in ra mỗi lần chạy sẽ KHÁC nhau (ASLR) — chỉ quan tâm vùng nhớ & quan hệ trỏ tới.

use std::mem::{align_of_val, size_of, size_of_val};

/// `+ 'a`: cho phép closure MƯỢN biến cục bộ (không có `+ 'a` thì mặc định là `+ 'static`)
struct MyStruct<'a> {
    val: i32,
    action: Box<dyn Fn(i32) -> i32 + 'a>,
}

fn main() {
    let y = 10;

    // ── 1. Closure mượn y (KHÔNG move) ─────────────────────────────
    // Nếu MyStruct dùng `Box<dyn Fn(i32) -> i32>` (không + 'a):
    //   ⛔ error[E0597]: `y` does not live long enough
    //      note: due to object lifetime defaults, `Box<dyn Fn(i32) -> i32>` actually means `Box<(dyn Fn(i32) -> i32 + 'static)>`
    let closure = Box::new(|x| x * y); // Box<closure> → heap chứa &y
    println!(
        "[1] closure capture &y: size_of_val(&*closure) = {} byte (1 reference)",
        size_of_val(&*closure)
    );
    let s = MyStruct {
        val: 10,
        action: closure, // MOVE Box vào s.action
    };
    // closure(2);
    //   ⛔ error[E0382]: borrow of moved value: `closure`
    println!("[1] (s.action)(10) = {}", (s.action)(10));

    // ── 2. Bố cục bộ nhớ thật ──────────────────────────────────────
    println!(
        "[2] size_of::<MyStruct<'static>>() = {} byte = val (4) + padding (4) + fat pointer (16)",
        size_of::<MyStruct<'static>>()
    );
    println!(
        "[2] size_of::<Box<dyn Fn(i32) -> i32>>() = {} byte (data ptr + vtable ptr)",
        size_of::<Box<dyn Fn(i32) -> i32>>()
    );
    println!(
        "[2] size_of::<Box<i32>>() = {} byte (thin pointer)",
        size_of::<Box<i32>>()
    );

    // Lấy 2 nửa của fat pointer: data_ptr và vtable_ptr
    let fat: *const dyn Fn(i32) -> i32 = &*s.action;
    let (data_ptr, vtable_ptr): (*const u8, *const u8) = unsafe { std::mem::transmute(fat) };
    println!("[2] &y               = {:p}   (STACK)", &y);
    println!(
        "[2] &s               = {:p}   (STACK: s nằm trên stack)",
        &s
    );
    println!("[2] data_ptr         = {data_ptr:p}   (HEAP: nơi lưu &y của closure)");
    println!("[2] vtable_ptr       = {vtable_ptr:p}   (.rodata: bảng hàm của kiểu closure)");
    let stored_ref: &&i32 = unsafe { &*(data_ptr as *const &i32) };
    println!(
        "[2] heap chứa reference trỏ tới {:p} → giá trị {} (chính là y)",
        *stored_ref, **stored_ref
    );
    println!(
        "[2] vtable cho biết: size = {}, align = {}",
        size_of_val(&*s.action),
        align_of_val(&*s.action)
    );

    // ── 3. Có `move`: heap chứa CHÍNH giá trị y (i32) ───────────────
    let s_move = MyStruct {
        val: 10,
        action: Box::new(move |x| x * y),
    };
    println!(
        "[3] closure move y: size_of_val(&*s_move.action) = {} byte (1 i32), (s_move.action)(10) = {}",
        size_of_val(&*s_move.action),
        (s_move.action)(10)
    );

    // ── 4. Closure không capture: KHÔNG cấp phát heap (size 0) ─────
    let s_zero = MyStruct {
        val: 1,
        action: Box::new(|x| x + 1),
    };
    println!(
        "[4] closure không capture: size_of_val(&*s_zero.action) = {} byte → Box không cần heap",
        size_of_val(&*s_zero.action)
    );
    let _ = (s.val, s_move.val, s_zero.val);
}
```
**Output:**
```
[1] closure capture &y: size_of_val(&*closure) = 8 byte (1 reference)
[1] (s.action)(10) = 100
[2] size_of::<MyStruct<'static>>() = 24 byte = val (4) + padding (4) + fat pointer (16)
[2] size_of::<Box<dyn Fn(i32) -> i32>>() = 16 byte (data ptr + vtable ptr)
[2] size_of::<Box<i32>>() = 8 byte (thin pointer)
[2] &y               = 0xb9d59ff72c   (STACK)
[2] &s               = 0xb9d59ff760   (STACK: s nằm trên stack)
[2] data_ptr         = 0x20edcab7c50   (HEAP: nơi lưu &y của closure)
[2] vtable_ptr       = 0x7ff6a9ba4098   (.rodata: bảng hàm của kiểu closure)
[2] heap chứa reference trỏ tới 0xb9d59ff72c → giá trị 10 (chính là y)
[2] vtable cho biết: size = 8, align = 8
[3] closure move y: size_of_val(&*s_move.action) = 4 byte (1 i32), (s_move.action)(10) = 100
[4] closure không capture: size_of_val(&*s_zero.action) = 0 byte → Box không cần heap
```

### ❓ Quiz
**Câu 1.** `size_of::<Box<dyn Fn(i32) -> i32>>()` trên máy 64-bit?
A. 8  B. 16

**Câu 2.** Con trỏ vtable nằm ở đâu?
A. Trong vùng heap cùng dữ liệu closure  B. Trong fat pointer (cùng chỗ với data pointer), vtable thì nằm ở .rodata

**Câu 3.** `Box::new(|x| x + 1)` (không capture) có cấp phát heap không?
A. Có  B. Không (dữ liệu 0 byte)

**Câu 4.** Closure mượn `y` thì heap chứa gì?
A. Giá trị 10  B. Reference `&y` (8 byte)

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Data ptr + vtable ptr |
| 2 | **B** | Rust dùng fat pointer, khác vptr của C++ |
| 3 | **B** | Kiểu 0 byte không cần cấp phát |
| 4 | **B** | `move` thì mới là giá trị (4 byte) |

### 📌 Tóm tắt
| Thành phần | Nằm ở | Chứa |
|---|---|---|
| `s` (struct) | Stack | `val` + fat pointer (16 byte) |
| Dữ liệu closure | Heap | Các biến capture (`&y` / `y` / không có gì) |
| vtable | .rodata | `drop`, size, align, `call*` |
| Code closure | .text | `x * y` |

> 🔑 **Ý quan trọng nhất:** `Box<dyn Fn>` = **(con trỏ dữ liệu, con trỏ vtable)**: đúng mô hình `{ fn_ptr, void *ctx }` của C, nhưng ownership và giải phóng do compiler lo.

---

## Bài 133: Types of Closures

> Slide: trang 248.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu vì sao hai closure **giống hệt nhau** vẫn khác kiểu
- Đưa nhiều closure vào một collection bằng `Box<dyn Fn>` / `&dyn Fn` / con trỏ hàm
- Biết trường hợp đặc biệt: closure không capture tự ép về con trỏ hàm

### 1. Mỗi biểu thức closure là một kiểu duy nhất
```rust
let y = 1;
let c1 = |x: i32| x + y;
let c2 = |x: i32| x + y;      // y hệt c1
let v = vec![c1, c2];
// ⛔ error[E0308]: mismatched types — expected closure, found a different closure
//    note: no two closures, even if identical, have the same type
//    help: consider boxing your closure and/or using it as a trait object
```
`type_name_of_val` in ra cùng một chuỗi `main::{{closure}}` cho cả hai, nhưng compiler coi là **hai kiểu khác nhau**. Lỗi trên chính là bằng chứng.

**Vì sao?** Mỗi closure là một struct ẩn danh riêng (Bài 126), giống như viết hai `struct A { y: &i32 }` và `struct B { y: &i32 }`: cùng nội dung nhưng khác kiểu.

### 2. Các cách gom nhiều closure
| Cách | Code | Heap? | Ghi chú |
|---|---|---|---|
| `Box<dyn Fn>` | `let v: Vec<Box<dyn Fn(i32) -> i32>> = vec![Box::new(..), Box::new(..)];` | Có | Linh hoạt nhất |
| `&dyn Fn` | `let p: [&dyn Fn(i32) -> i32; 2] = [&scale, &offset];` | **Không** | Dùng được trên `no_std` |
| Con trỏ hàm | `let fns = [\|x: i32\| x + 1, \|x: i32\| x + 2];` | Không | Chỉ closure **không capture** |
| Cùng một closure | `[c1, c1]` | Không | Cùng kiểu (c1 là Copy) |

- `v[0](5)`: Rust tự deref `Box` và gọi qua vtable.
- Hai closure **không capture** đặt vào `[...]` / `vec![...]` thì **compile được**: compiler ép cả hai về `fn(i32) -> i32` (đã chạy thử).

🆚 **So với C:** trong C mọi callback cùng chữ ký có **chung một kiểu** (`void (*)(uint8_t)`), vì chúng **không mang dữ liệu**. Rust phân biệt các closure có capture vì **dữ liệu bên trong khác nhau** (kích thước, bố cục).

> 💡 **Embedded:** bảng handler theo command id: `[fn(u8); N]` (không capture) hoặc `[&dyn Fn(u8); N]` (có capture, không heap). Cả hai đều không cần allocator.

### 3. 💻 Code đầy đủ
📄 [projects/s19_133_closure_types/src/main.rs](../projects/s19_133_closure_types/src/main.rs) · chạy: `cargo run -q -p s19_133_closure_types`
```rust
//! Section 19 - Bài 133: Types of Closures
//! Chạy: cargo run -q -p s19_133_closure_types
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::any::type_name_of_val;
use std::mem::size_of_val;

fn on_led(arg: u8) {
    println!("[5]   LED ← {arg}");
}
fn on_pwm(arg: u8) {
    println!("[5]   PWM ← {arg}%");
}

fn main() {
    let y = 1;

    // ── 1. Hai closure GIỐNG HỆT nhau vẫn là 2 KIỂU khác nhau ───────
    let c1 = |x: i32| x + y;
    let c2 = |x: i32| x + y;
    // let v = vec![c1, c2];
    //   ⛔ error[E0308]: mismatched types — expected closure, found a different closure
    //      note: no two closures, even if identical, have the same type
    //      help: consider boxing your closure and/or using it as a trait object
    println!("[1] type c1 = {}", type_name_of_val(&c1));
    println!("[1] type c2 = {}", type_name_of_val(&c2));
    println!(
        "[1] (tên in ra giống nhau, nhưng compiler coi là 2 kiểu khác) size c1 = {}, c2 = {}",
        size_of_val(&c1),
        size_of_val(&c2)
    );

    // ── 2. Sửa: Box<dyn Fn> → cùng một kiểu ─────────────────────────
    let b1: Box<dyn Fn(i32) -> i32> = Box::new(|x| x + y);
    let b2: Box<dyn Fn(i32) -> i32> = Box::new(|x| x * 10 + y);
    let v: Vec<Box<dyn Fn(i32) -> i32>> = vec![b1, b2];
    println!("[2] v[0](5) = {}, v[1](5) = {}", v[0](5), v[1](5));

    // ── 3. Closure KHÔNG capture → cùng ép về fn pointer ────────────
    let n1 = |x: i32| x + 1;
    let n2 = |x: i32| x + 2;
    let fns = [n1, n2]; // ✅ compile: cả hai được ép về fn(i32) -> i32
    println!(
        "[3] fns[0](5) = {}, fns[1](5) = {}, kiểu phần tử = {}",
        fns[0](5),
        fns[1](5),
        std::any::type_name::<fn(i32) -> i32>()
    );
    let explicit: fn(i32) -> i32 = |x| x + 1;
    println!("[3] explicit(5) = {}", explicit(5));

    // ── 4. Cùng MỘT closure nhân bản → cùng kiểu ────────────────────
    let same = [c1, c1]; // c1 chỉ mượn &y → Copy → nhân bản được, cùng kiểu
    // [c2.clone(), c2] cũng được, nhưng clippy::clone_on_copy nhắc: closure này là Copy, không cần .clone()
    println!(
        "[4] same[0](5) = {}, same[1](5) = {}",
        same[0](5),
        same[1](5)
    );
    let _ = c2;

    // ── 5. Không heap: mảng &dyn Fn / fn pointer (embedded) ─────────
    let gain = 2;
    let scale = |x: i32| x * gain;
    let offset = |x: i32| x + 100;
    let pipeline: [&dyn Fn(i32) -> i32; 2] = [&scale, &offset];
    let mut v = 7;
    for stage in pipeline {
        v = stage(v);
    }
    println!("[5] pipeline (scale → offset) 7 → {v}");

    let handlers: [fn(u8); 2] = [on_led, on_pwm]; // bảng handler theo command id
    for (cmd_id, arg) in [(0_usize, 1_u8), (1, 75)] {
        println!("[5] command {cmd_id}:");
        handlers[cmd_id](arg);
    }
}
```
**Output:**
```
[1] type c1 = s19_133_closure_types::main::{{closure}}
[1] type c2 = s19_133_closure_types::main::{{closure}}
[1] (tên in ra giống nhau, nhưng compiler coi là 2 kiểu khác) size c1 = 8, c2 = 8
[2] v[0](5) = 6, v[1](5) = 51
[3] fns[0](5) = 6, fns[1](5) = 7, kiểu phần tử = fn(i32) -> i32
[3] explicit(5) = 6
[4] same[0](5) = 6, same[1](5) = 6
[5] pipeline (scale → offset) 7 → 114
[5] command 0:
[5]   LED ← 1
[5] command 1:
[5]   PWM ← 75%
```

### 🏋️ Bài tập
**Bài 1:** tạo `HashMap<&str, Box<dyn Fn(i32) -> i32>>` ánh xạ tên lệnh → closure (một closure không capture, một closure capture `gain`).
- **Lời giải:**
  ```rust
  let mut cmds: HashMap<&str, Box<dyn Fn(i32) -> i32>> = HashMap::new();
  cmds.insert("double", Box::new(|x| x * 2));
  cmds.insert("gain", Box::new(move |x| x * gain + 1));
  ```
  ```
  [133-1] double(5) = 10, gain(5) = 11
  ```

### ❓ Quiz
**Câu 1.** Hai closure `|x: i32| x + y` giống hệt nhau có cùng kiểu không?
A. Có  B. Không

**Câu 2.** `[|x: i32| x + 1, |x: i32| x + 2]` có compile không?
A. Có (cả hai ép về `fn(i32) -> i32`)  B. Không

**Câu 3.** Gom các closure **có capture** mà **không dùng heap** thì sao?
A. `[&dyn Fn(..); N]`  B. Không được

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | *"no two closures, even if identical, have the same type"* |
| 2 | **A** | Không capture thì ép được về con trỏ hàm |
| 3 | **A** | Trait object sau một reference |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Kiểu closure | Mỗi biểu thức closure một kiểu, kể cả giống hệt nhau |
| Gom nhiều closure | `Box<dyn Fn>` · `&dyn Fn` · `fn(..)` (không capture) · nhân bản cùng một closure |
| Gọi | `v[i](x)`: Box tự deref |

> 🔑 **Ý quan trọng nhất:** muốn chứa **nhiều closure khác nhau** trong một chỗ thì phải "xóa kiểu" bằng **trait object** (`dyn Fn`), hoặc dùng con trỏ hàm nếu chúng không capture.

---

## Bài 134: Exercise on Closure (Tax calculator)

> Slide: trang 249. Code: [exercises/s19_134_tax_calculator/src/main.rs](../exercises/s19_134_tax_calculator/src/main.rs) · chạy: `cargo run -q -p s19_134_tax_calculator` · test: `cargo test -p s19_134_tax_calculator`

### 1. Đề bài
Tính 2 loại thuế cho một số tiền:
- **VAT** = amount × 0.2
- **IncomeTax** = amount × 0.3

Mỗi công thức là **một closure**. Struct `TaxCalculator` **lưu hành vi** được chọn **lúc chạy**: cùng một kiểu struct, nhiều cách tính khác nhau.

### 2. Kiến thức cần dùng
Closure (Bài 125) · `Box<dyn Fn>` làm field (Bài 131) · gọi field `(self.f)(x)` · method `impl` (Bài 70) · unit test (Section 5).

### 3. Lời giải của bài giảng
```rust
struct TaxCalculator {
    calculation: Box<dyn Fn(f32) -> f32>,
}

impl TaxCalculator {
    fn new(calculation: Box<dyn Fn(f32) -> f32>) -> Self {
        Self { calculation }
    }
    fn calculate(&self, amount: f32) -> f32 {
        (self.calculation)(amount)
    }
}

let vat_calculator = TaxCalculator::new(Box::new(|amount| amount * 0.2));
let income_tax_calculator = TaxCalculator::new(Box::new(|amount| amount * 0.3));
vat_calculator.calculate(1000.0)          // 200
income_tax_calculator.calculate(1000.0)   // 300
```
Giảng viên dùng `i32` trước, rồi đổi sang `f32` vì:
```rust
let amount: i32 = 1000; amount * 0.2
// ⛔ error[E0277]: cannot multiply `i32` by `{float}`   (Bài 13)
```
Đây là **strategy pattern**: hành vi (công thức thuế) được **truyền vào** lúc tạo đối tượng.

### 4. Mở rộng (bổ sung)
**API gọn hơn: nhận closure "trần", tự `Box` bên trong:**
```rust
fn from_fn(calculation: impl Fn(f32) -> f32 + 'static) -> Self {
    Self { calculation: Box::new(calculation) }
}
TaxCalculator::from_fn(|a| a * 0.2)            // người gọi không phải viết Box::new
TaxCalculator::from_fn(move |a| a * rate)      // closure capture cấu hình
```
**Nhiều quy tắc trong một `Vec`**: được, vì mọi `TaxCalculator` cùng kiểu (Box xóa kiểu closure):
```
[2] VAT 20%      on 1000 = 200
[2] Income 30%   on 1000 = 300
[2] Local 7%     on 1000 = 70
[2] Progressive  on 1000 = 125
```
Bản generic `TaxCalculator<F>` (không heap) thì **không** làm được điều này: xem [Bài 135](#bài-135-closures-as-struct-member-fields-using-generics).

**⚠️ Tiền tệ và số thực:**
```
[3] 0.1 + 0.2 = 0.30000000000000004 (f64), 0.1_f32 + 0.2_f32 = 0.3
[3] VAT on 1234.56 (f32) = 246.91202
[3] VAT 20%    on 1234.56 = 246.91 (cents chính xác)
[3] Income 30% on 1234.56 = 370.36 (cents chính xác)
```
`f32`/`f64` không biểu diễn chính xác `0.1`, nên tính tiền phải dùng **số nguyên đơn vị nhỏ nhất** (cents):
```rust
calculation: Box::new(|c| c * 20 / 100)   // c: u64 cents → 123_456 → 24_691 = 246.91
```

### 5. Code đầy đủ và output
```rust
//! Section 19 - Bài 134: Exercise on Closure — Tax calculator
//!
//! Đề: VAT = amount * 0.2, IncomeTax = amount * 0.3
//!     Mỗi công thức là một closure, lưu trong struct TaxCalculator, chọn lúc chạy.
//!
//! Chạy:      cargo run -q -p s19_134_tax_calculator
//! Chạy test: cargo test -p s19_134_tax_calculator

/// Lời giải của bài giảng: closure trong Box<dyn Fn>
struct TaxCalculator {
    calculation: Box<dyn Fn(f32) -> f32>,
}

impl TaxCalculator {
    fn new(calculation: Box<dyn Fn(f32) -> f32>) -> Self {
        Self { calculation }
    }

    /// API gọn hơn: nhận closure "trần", tự Box bên trong (bổ sung)
    fn from_fn(calculation: impl Fn(f32) -> f32 + 'static) -> Self {
        Self {
            calculation: Box::new(calculation),
        }
    }

    fn calculate(&self, amount: f32) -> f32 {
        (self.calculation)(amount)
    }
}

/// Bản dùng tiền nguyên (cents) để tránh sai số số thực (bổ sung)
struct TaxCalculatorCents {
    name: &'static str,
    calculation: Box<dyn Fn(u64) -> u64>,
}

/// Embedded: chiến lược hiệu chuẩn cảm biến chọn lúc chạy
struct Sensor {
    name: &'static str,
    calibrate: Box<dyn Fn(u16) -> f32>,
}

fn main() {
    // ── 1. Lời giải của bài giảng ──────────────────────────────────
    let vat_calculator = TaxCalculator::new(Box::new(|amount| amount * 0.2));
    let income_tax_calculator = TaxCalculator::new(Box::new(|amount| amount * 0.3));
    println!(
        "[1] VAT on 1000        = {}",
        vat_calculator.calculate(1000.0)
    );
    println!(
        "[1] Income tax on 1000 = {}",
        income_tax_calculator.calculate(1000.0)
    );
    // Với amount: i32:
    //   let amount: i32 = 1000; amount * 0.2
    //   ⛔ error[E0277]: cannot multiply `i32` by `{float}`

    // ── 2. Closure capture cấu hình + nhiều quy tắc trong 1 Vec ────
    let rate = 0.07_f32;
    let rules: Vec<(&str, TaxCalculator)> = vec![
        ("VAT 20%", TaxCalculator::from_fn(|a| a * 0.2)),
        ("Income 30%", TaxCalculator::from_fn(|a| a * 0.3)),
        ("Local 7%", TaxCalculator::from_fn(move |a| a * rate)),
        (
            "Progressive",
            TaxCalculator::from_fn(|a| if a <= 500.0 { 0.0 } else { (a - 500.0) * 0.25 }),
        ),
    ];
    for (name, calc) in &rules {
        println!("[2] {name:<12} on 1000 = {}", calc.calculate(1000.0));
    }

    // ── 3. ⚠️ Sai số số thực khi tính tiền ──────────────────────────
    println!(
        "[3] 0.1 + 0.2 = {} (f64), 0.1_f32 + 0.2_f32 = {}",
        0.1 + 0.2,
        0.1_f32 + 0.2_f32
    );
    println!(
        "[3] VAT on 1234.56 (f32) = {}",
        vat_calculator.calculate(1234.56)
    );
    let cents_rules = [
        TaxCalculatorCents {
            name: "VAT 20%",
            calculation: Box::new(|c| c * 20 / 100), // tính trên cents, làm tròn xuống
        },
        TaxCalculatorCents {
            name: "Income 30%",
            calculation: Box::new(|c| c * 30 / 100),
        },
    ];
    let amount_cents = 123_456_u64; // 1234.56
    for r in &cents_rules {
        let tax = (r.calculation)(amount_cents);
        println!(
            "[3] {:<10} on 1234.56 = {}.{:02} (cents chính xác)",
            r.name,
            tax / 100,
            tax % 100
        );
    }

    // ── 4. Embedded: chiến lược hiệu chuẩn cảm biến ────────────────
    let offset_mv = 12.0_f32;
    let sensors = [
        Sensor {
            name: "TMP36 (linear)",
            calibrate: Box::new(move |raw| {
                (f32::from(raw) * 3300.0 / 4095.0 - 500.0 - offset_mv) / 10.0
            }),
        },
        Sensor {
            name: "raw percent",
            calibrate: Box::new(|raw| f32::from(raw) * 100.0 / 4095.0),
        },
    ];
    for s in &sensors {
        println!("[4] {:<15} raw 1000 → {:.2}", s.name, (s.calibrate)(1000));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vat_is_20_percent() {
        let vat = TaxCalculator::new(Box::new(|a| a * 0.2));
        assert_eq!(200.0, vat.calculate(1000.0));
    }

    #[test]
    fn income_tax_is_30_percent() {
        let it = TaxCalculator::new(Box::new(|a| a * 0.3));
        assert_eq!(300.0, it.calculate(1000.0));
    }

    #[test]
    fn captured_rate_is_used() {
        let rate = 0.5;
        let c = TaxCalculator::from_fn(move |a| a * rate);
        assert_eq!(50.0, c.calculate(100.0));
    }

    #[test]
    fn cents_version_is_exact() {
        let vat = TaxCalculatorCents {
            name: "VAT",
            calculation: Box::new(|c| c * 20 / 100),
        };
        assert_eq!(24_691, (vat.calculation)(123_456)); // 246.91
        assert_eq!("VAT", vat.name);
    }
}
```
**Output:**
```
[1] VAT on 1000        = 200
[1] Income tax on 1000 = 300
[2] VAT 20%      on 1000 = 200
[2] Income 30%   on 1000 = 300
[2] Local 7%     on 1000 = 70
[2] Progressive  on 1000 = 125
[3] 0.1 + 0.2 = 0.30000000000000004 (f64), 0.1_f32 + 0.2_f32 = 0.3
[3] VAT on 1234.56 (f32) = 246.91202
[3] VAT 20%    on 1234.56 = 246.91 (cents chính xác)
[3] Income 30% on 1234.56 = 370.36 (cents chính xác)
[4] TMP36 (linear)  raw 1000 → 29.39
[4] raw percent     raw 1000 → 24.42
```
**Test:**
```
running 4 tests
test tests::captured_rate_is_used ... ok
test tests::income_tax_is_30_percent ... ok
test tests::vat_is_20_percent ... ok
test tests::cents_version_is_exact ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### 6. 🆚 So với C
```c
typedef struct { float (*calc)(float amount, void *ctx); void *ctx; } tax_calc_t;
float vat(float a, void *ctx) { (void)ctx; return a * 0.2f; }
float local(float a, void *ctx) { return a * *(float *)ctx; }   // ép void* → float*: tự chịu trách nhiệm
```
Rust: closure gói luôn `rate` (`move |a| a * rate`), không cần `void*` hay ép kiểu.

> 💡 **Embedded:** cùng mẫu này cho **chiến lược hiệu chuẩn cảm biến** chọn lúc chạy (theo loại cảm biến đọc được từ EEPROM):
> ```rust
> struct Sensor { name: &'static str, calibrate: Box<dyn Fn(u16) -> f32> }
> ```
> Trên MCU không có heap thì dùng bản generic (Bài 135) hoặc con trỏ hàm.

### ❓ Quiz
**Câu 1.** Vì sao các `TaxCalculator` bỏ chung vào `Vec` được?
A. Vì `Box<dyn Fn>` xóa kiểu closure: mọi instance cùng kiểu  B. Vì closure giống nhau

**Câu 2.** `let amount: i32 = 1000; amount * 0.2`?
A. 200  B. ⛔ `E0277 cannot multiply 'i32' by '{float}'`

**Câu 3.** Vì sao không nên dùng `f32` cho tiền?
A. Chậm  B. Sai số làm tròn (`0.1 + 0.2 ≠ 0.3`)

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Trait object |
| 2 | **B** | Không trộn số nguyên với số thực |
| 3 | **B** | Dùng số nguyên cents |

---

## Bài 135: Closures as Struct member fields [Using Generics]

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Lưu closure trong struct **generic** (static dispatch, không heap)
- Hiểu monomorphization: compiler sinh code riêng cho từng closure
- Biết giới hạn: không gom được vào `Vec`, không gán lại được closure khác
- So sánh 3 cách: `Box<dyn Fn>` · generic `F` · con trỏ hàm `fn`

### 1. Struct generic
```rust
struct TaxCalculator<F: Fn(f32) -> f32> {
    calculation: F,                      // closure lưu TRỰC TIẾP, không Box
}

impl<T: Fn(f32) -> f32> TaxCalculator<T> {     // tên tham số kiểu tùy ý: T, F...
    fn new(calculation: T) -> TaxCalculator<T> {
        TaxCalculator { calculation }
    }
    fn calculate(&self, amount: f32) -> f32 {
        (self.calculation)(amount)               // gọi trực tiếp, không qua vtable
    }
}

let vat_calculator = TaxCalculator::new(|amount| amount * 0.2);          // không cần Box::new
let income_tax_calculator = TaxCalculator::new(|amount| amount * 0.3);
```

### 2. Monomorphization: compiler làm gì?
Mô hình giảng viên mô tả (pseudo-code):
```
struct ClosureType_VAT;      impl Fn(f32) -> f32 for ClosureType_VAT    { call: amount * 0.2 }
struct ClosureType_Income;   impl Fn(f32) -> f32 for ClosureType_Income { call: amount * 0.3 }

struct TaxCalculator_VAT    { calculation: ClosureType_VAT }     impl { calculate → ClosureType_VAT::call }
struct TaxCalculator_Income { calculation: ClosureType_Income }  impl { calculate → ClosureType_Income::call }
```
- Mọi thứ được quyết định **lúc compile**: không vtable, không heap, compiler **inline** được.
- Đổi lại: mỗi closure sinh thêm một bản code (binary lớn hơn).

### 3. Giới hạn (đã chạy thử)
```rust
let v = vec![vat_calculator, income_tax_calculator];
// ⛔ error[E0308]: mismatched types
//    expected `TaxCalculator<{closure@..}>`, found `TaxCalculator<{closure@..}>`
//    note: no two closures, even if identical, have the same type

let mut c = TaxCalculator::new(|a| a * 0.2);
c = TaxCalculator::new(|a| a * 0.3);
// ⛔ error[E0308]: mismatched types — expected closure, found a different closure
```
`TaxCalculator<ClosureA>` và `TaxCalculator<ClosureB>` là **hai kiểu khác nhau** (Bài 133).

### 4. ⭐ So sánh 3 cách
| | `Box<dyn Fn>` (Bài 131/134) | Generic `F: Fn` (bài này) | Con trỏ hàm `fn(..)` |
|---|---|---|---|
| Dispatch | Dynamic (vtable) | **Static** (inline được) | Gián tiếp qua con trỏ |
| Heap | Có (nếu closure capture) | **Không** | Không |
| Closure có capture | ✅ | ✅ | ❌ |
| `size_of` struct (đo thật) | **16** | **0** (không capture) / 4 (capture f32) | **8** |
| Gom vào `Vec` | ✅ | ❌ | ✅ |
| Gán lại closure khác | ✅ | ❌ | ✅ |
| Kích thước binary | Nhỏ | Lớn hơn (mỗi closure một bản) | Nhỏ |
| `no_std` không heap | ❌ | ✅ | ✅ |

> 💡 **Embedded: struct generic là lựa chọn mặc định trên `no_std`**: không heap, không vtable, thường được inline hoàn toàn. Ví dụ **debouncer** gọi callback khi trạng thái nút đổi:
> ```rust
> struct Debouncer<F: FnMut(bool)> { stable: bool, counter: u8, threshold: u8, on_change: F }
> ```
> Nhiều driver HAL trong Rust cũng generic theo cách này. Chỉ dùng `dyn` khi thật sự cần **danh sách nhiều loại handler khác nhau**.

### 5. 💻 Code đầy đủ
📄 [projects/s19_135_closure_field_generic/src/main.rs](../projects/s19_135_closure_field_generic/src/main.rs) · chạy: `cargo run -q -p s19_135_closure_field_generic`
```rust
//! Section 19 - Bài 135: Closures as Struct member fields [Using Generics]
//! Chạy: cargo run -q -p s19_135_closure_field_generic
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::mem::size_of_val;

// ── Cách 2: struct GENERIC — closure lưu trực tiếp, không Box ───────
struct TaxCalculator<F: Fn(f32) -> f32> {
    calculation: F,
}

impl<T: Fn(f32) -> f32> TaxCalculator<T> {
    fn new(calculation: T) -> TaxCalculator<T> {
        TaxCalculator { calculation }
    }

    fn calculate(&self, amount: f32) -> f32 {
        (self.calculation)(amount) // gọi TRỰC TIẾP (static dispatch), không qua vtable
    }
}

// ── So sánh: Box<dyn Fn> (Bài 131/134) ──────────────────────────────
struct DynTaxCalculator {
    calculation: Box<dyn Fn(f32) -> f32>,
}

// ── Cách 3: con trỏ hàm (chỉ closure KHÔNG capture) ─────────────────
struct FnPtrTaxCalculator {
    calculation: fn(f32) -> f32,
}

// ── Embedded: debouncer gọi callback khi trạng thái nút đổi ─────────
struct Debouncer<F: FnMut(bool)> {
    stable: bool,
    counter: u8,
    threshold: u8,
    on_change: F,
}

impl<F: FnMut(bool)> Debouncer<F> {
    fn new(threshold: u8, on_change: F) -> Self {
        Self {
            stable: false,
            counter: 0,
            threshold,
            on_change,
        }
    }

    /// Gọi mỗi 1 ms với mức logic đọc từ GPIO
    fn sample(&mut self, level: bool) {
        if level == self.stable {
            self.counter = 0;
            return;
        }
        self.counter += 1;
        if self.counter >= self.threshold {
            self.stable = level;
            self.counter = 0;
            (self.on_change)(level);
        }
    }
}

fn main() {
    // ── 1. Dùng generic struct ─────────────────────────────────────
    let vat_calculator = TaxCalculator::new(|amount| amount * 0.2);
    let income_tax_calculator = TaxCalculator::new(|amount| amount * 0.3);
    println!(
        "[1] VAT on 1000        = {}",
        vat_calculator.calculate(1000.0)
    );
    println!(
        "[1] Income tax on 1000 = {}",
        income_tax_calculator.calculate(1000.0)
    );

    // ── 2. Hạn chế: mỗi closure một kiểu → TaxCalculator<khác nhau> ─
    // let v = vec![vat_calculator, income_tax_calculator];
    //   ⛔ error[E0308]: mismatched types
    //      expected `TaxCalculator<{closure@..}>`, found `TaxCalculator<{closure@..}>`
    //      note: no two closures, even if identical, have the same type
    // let mut c = TaxCalculator::new(|a| a * 0.2);  c = TaxCalculator::new(|a| a * 0.3);
    //   ⛔ error[E0308]: mismatched types — expected closure, found a different closure

    // ── 3. Kích thước ──────────────────────────────────────────────
    let rate = 0.07_f32;
    let local = TaxCalculator::new(move |a| a * rate);
    let dyn_calc = DynTaxCalculator {
        calculation: Box::new(|a| a * 0.2),
    };
    let ptr_calc = FnPtrTaxCalculator {
        calculation: |a| a * 0.2,
    };
    println!(
        "[3] size: generic (không capture) = {}, generic (capture f32) = {}, Box<dyn Fn> = {}, fn ptr = {}",
        size_of_val(&vat_calculator),
        size_of_val(&local),
        size_of_val(&dyn_calc),
        size_of_val(&ptr_calc)
    );
    println!(
        "[3] local 7% on 1000 = {}, dyn = {}, ptr = {}",
        local.calculate(1000.0),
        (dyn_calc.calculation)(1000.0),
        (ptr_calc.calculation)(1000.0)
    );

    // ── 4. fn pointer: cùng kiểu → Vec được, gán lại được ──────────
    let mut rules = vec![
        FnPtrTaxCalculator {
            calculation: |a| a * 0.2,
        },
        FnPtrTaxCalculator {
            calculation: |a| a * 0.3,
        },
    ];
    rules[0].calculation = |a| a * 0.1; // đổi quy tắc lúc chạy
    for r in &rules {
        println!("[4] fn-ptr rule on 1000 = {}", (r.calculation)(1000.0));
    }

    // ── 5. Embedded: Debouncer generic — không heap ────────────────
    let mut presses = 0;
    {
        // deb mượn &mut presses → để trong block riêng, ra khỏi block thì trả lại
        let mut deb = Debouncer::new(3, |pressed| {
            if pressed {
                presses += 1;
            }
            println!(
                "[5]   on_change → {}",
                if pressed { "PRESSED" } else { "RELEASED" }
            );
        });
        // tín hiệu thô có dội (bounce): 1 0 1 1 1 1 ... 0 1 0 0 0
        let raw = [
            true, false, true, true, true, true, false, true, false, false, false,
        ];
        for (ms, level) in raw.into_iter().enumerate() {
            print!("[5] t={ms:2} ms level={} ", u8::from(level));
            deb.sample(level);
            println!();
        }
    }
    println!("[5] presses = {presses}");
}
```
**Output:**
```
[1] VAT on 1000        = 200
[1] Income tax on 1000 = 300
[3] size: generic (không capture) = 0, generic (capture f32) = 4, Box<dyn Fn> = 16, fn ptr = 8
[3] local 7% on 1000 = 70, dyn = 200, ptr = 200
[4] fn-ptr rule on 1000 = 100
[4] fn-ptr rule on 1000 = 300
[5] t= 0 ms level=1 
[5] t= 1 ms level=0 
[5] t= 2 ms level=1 
[5] t= 3 ms level=1 
[5] t= 4 ms level=1 [5]   on_change → PRESSED

[5] t= 5 ms level=1 
[5] t= 6 ms level=0 
[5] t= 7 ms level=1 
[5] t= 8 ms level=0 
[5] t= 9 ms level=0 
[5] t=10 ms level=0 [5]   on_change → RELEASED

[5] presses = 1
```
> 📝 Ở phần `[5]`, dòng `on_change` in ra **ngay giữa dòng** của `t=4` và `t=10`, vì callback được gọi bên trong `sample()`, trước khi `println!()` kết thúc dòng. Debouncer chỉ báo **1 lần nhấn**: tín hiệu dội ở `t=0..2` và `t=6..8` bị lọc bỏ (cần 3 ms ổn định liên tiếp).

### 🏋️ Bài tập
**Bài 1:** struct generic `Filter<F: Fn(f32) -> f32>` có method `run(&self, data: &[f32]) -> Vec<f32>` áp dụng `F` lên từng phần tử. Tạo một filter kẹp giá trị vào `0..=100`.
- **Lời giải:**
  ```rust
  impl<F: Fn(f32) -> f32> Filter<F> {
      fn run(&self, data: &[f32]) -> Vec<f32> {
          data.iter().map(|&x| (self.f)(x)).collect()
      }
  }
  let lp = Filter { f: |x: f32| x.clamp(0.0, 100.0) };
  ```
  ```
  [135-1] clamp filter: [0.0, 42.5, 100.0]
  ```

### ❓ Quiz
**Câu 1.** `size_of_val(&TaxCalculator::new(|a| a * 0.2))` (generic, không capture)?
A. 0  B. 16

**Câu 2.** Hai `TaxCalculator` generic khác closure bỏ chung vào `Vec` được không?
A. Được  B. Không: khác kiểu

**Câu 3.** Trên MCU không có heap, nên chọn cách nào?
A. `Box<dyn Fn>`  B. Generic `F` hoặc con trỏ hàm

**Câu 4.** Ưu điểm của generic so với `Box<dyn Fn>`?
A. Static dispatch, inline được, không heap  B. Gom nhiều loại vào một Vec

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Closure không capture thì 0 byte |
| 2 | **B** | Mỗi closure một kiểu |
| 3 | **B** | Không cần allocator |
| 4 | **A** | Gom vào Vec là ưu điểm của `dyn` |

### 📌 Tóm tắt
| Muốn | Chọn |
|---|---|
| Nhanh nhất, không heap, một loại hành vi cố định | **Generic `F: Fn`** |
| Nhiều loại hành vi trong một collection, đổi lúc chạy | **`Box<dyn Fn>`** |
| Không capture, cần đổi lúc chạy, không heap | **`fn(..)`** |

> 🔑 **Ý quan trọng nhất:** generic = "**biết closure nào lúc compile**" (nhanh, không heap). `dyn` = "**biết lúc chạy**" (linh hoạt). Embedded mặc định chọn generic.

---

## Bài 136: Closures and event handling

> Slide: trang 250–252.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Xây dựng nút bấm kiểu GUI: mỗi nút lưu một closure xử lý click + dữ liệu riêng
- Truyền `&mut` dữ liệu vào closure, so với closure tự giữ trạng thái
- Viết event loop phát sự kiện tới danh sách handler khác kiểu
- Liên hệ với bảng handler ngắt GPIO trong firmware

### 1. Mô hình
Hai nút: **Subscribe** (mỗi lần bấm tăng và in số người đăng ký), **Send** (gửi tin nhắn). Mỗi lần click chạy **closure** lưu trong nút.
```rust
enum ButtonData {
    Count(u32),
    Message(String),
}

struct Button<F>
where
    F: Fn(&mut ButtonData),
{
    click_handler: F,           // hành vi khi click
    button_data: ButtonData,    // dữ liệu của nút
}

impl<F> Button<F>
where
    F: Fn(&mut ButtonData),
{
    fn new(click_handler: F, button_data: ButtonData) -> Self { Self { click_handler, button_data } }
    fn click(&mut self) { (self.click_handler)(&mut self.button_data); }
    fn set_message(&mut self, msg: String) { self.button_data = ButtonData::Message(msg); }
}
```
```
 click() ──► (self.click_handler)( &mut self.button_data )
                     │                      │
                     │  closure Fn          └── dữ liệu do NÚT sở hữu
                     └── chỉ chứa "cách xử lý", không chứa dữ liệu
```

### 2. Nút Subscribe
```rust
let mut subscribe_btn = Button::new(
    |btn_data| {
        if let ButtonData::Count(sub_count) = btn_data {   // sub_count: &mut u32
            *sub_count += 1;
            println!("Subscriber count: {sub_count}");
        }
    },
    ButtonData::Count(0),
);
subscribe_btn.click();   // 1
subscribe_btn.click();   // 2
```
Lỗi gặp trong bài (đã chạy thử):
| Code | Lỗi |
|---|---|
| `sub_count += 1;` | ⛔ `error[E0368]: binary assignment operation '+=' cannot be applied to type '&mut u32'` · `help: '+=' can be used on 'u32' if you dereference the left-hand side` → `*sub_count += 1` |
| `let subscribe_btn = ...; subscribe_btn.click();` | ⛔ `error[E0596]: cannot borrow 'subscribe_btn' as mutable, as it is not declared as mutable` |

### 3. Nút Send
```rust
let mut send_btn = Button::new(
    |btn_data| {
        if let ButtonData::Message(msg) = btn_data {
            println!("Your message sent: {msg}");
        }
    },
    ButtonData::Message(String::new()),
);
send_btn.set_message("Hello".to_string());
send_btn.click();     // Your message sent: Hello
```

### 4. Hai cách giữ trạng thái
| | Nút giữ dữ liệu, closure nhận `&mut ButtonData` (bài giảng) | Closure tự giữ trạng thái (`move \|\| { count += 1 }`) |
|---|---|---|
| Trait của closure | **`Fn`** (không sửa capture) | `FnMut` |
| Ai sở hữu dữ liệu | **Nút**: đọc/sửa được từ bên ngoài (`set_message`) | Closure: dữ liệu bị "giấu" bên trong |
| Tái sử dụng closure | Một closure dùng cho nhiều nút | Mỗi closure một trạng thái riêng |

### 5. Event loop: nhiều handler khác kiểu (bổ sung)
Các nút generic `Button<F>` **không** bỏ chung vào một `Vec` được (Bài 135). Muốn một **danh sách handler** thì dùng `Box<dyn FnMut>` (Bài 131/133):
```rust
type Handler = Box<dyn FnMut(&mut ButtonData)>;
struct EventBus { handlers: Vec<(&'static str, Handler)> }

impl EventBus {
    fn dispatch(&mut self, event: &str, data: &mut ButtonData) {
        for (name, handler) in self.handlers.iter_mut() {
            if *name == event { handler(data); }
        }
    }
}
```
Một sự kiện `"subscribe"` gọi **cả hai** handler (tăng bộ đếm + ghi log). Sự kiện `"unknown"` không gọi handler nào.

### 6. 💡 Embedded: nút bấm thật = ngắt GPIO
| GUI | Firmware |
|---|---|
| Click chuột | Ngắt EXTI khi chân GPIO đổi mức (sau debounce, Bài 135) |
| `Button` + closure | Bảng handler theo **chân**: `[Option<Box<dyn FnMut()>>; 16]` hoặc generic/fn pointer khi không có heap |
| `ButtonData` | Trạng thái riêng của từng handler (bộ đếm nhấn, chế độ...) |

🆚 **C:**
```c
typedef struct { void (*cb)(void *ctx); void *ctx; } exti_handler_t;
exti_handler_t handlers[16];
void EXTI2_IRQHandler(void) { if (handlers[2].cb) handlers[2].cb(handlers[2].ctx); }
```
Rust làm đúng việc đó, nhưng `ctx` **đúng kiểu**, không có con trỏ `NULL` (dùng `Option`), và dữ liệu được giải phóng tự động. Các framework như **RTIC**, **Embassy** đi xa hơn: mỗi ngắt hoặc sự kiện là một **task** (async), với dữ liệu chia sẻ được kiểm tra lúc compile.

### 7. 💻 Code đầy đủ
📄 [projects/s19_136_event_handling/src/main.rs](../projects/s19_136_event_handling/src/main.rs) · chạy: `cargo run -q -p s19_136_event_handling`
```rust
//! Section 19 - Bài 136: Closures and event handling
//! Chạy: cargo run -q -p s19_136_event_handling
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug)]
enum ButtonData {
    Count(u32),
    Message(String),
}

/// Nút bấm: lưu closure xử lý click + dữ liệu của nút
struct Button<F>
where
    F: Fn(&mut ButtonData),
{
    click_handler: F,
    button_data: ButtonData,
}

impl<F> Button<F>
where
    F: Fn(&mut ButtonData),
{
    fn new(click_handler: F, button_data: ButtonData) -> Self {
        Self {
            click_handler,
            button_data,
        }
    }

    fn click(&mut self) {
        (self.click_handler)(&mut self.button_data);
    }

    fn set_message(&mut self, msg: String) {
        self.button_data = ButtonData::Message(msg);
    }
}

/// Handler dạng trait object: chứa được closure bất kỳ có chữ ký này
type Handler = Box<dyn FnMut(&mut ButtonData)>;

/// Event loop đơn giản: các handler KHÁC kiểu → Box<dyn FnMut>
struct EventBus {
    handlers: Vec<(&'static str, Handler)>,
}

impl EventBus {
    fn dispatch(&mut self, event: &str, data: &mut ButtonData) {
        for (name, handler) in self.handlers.iter_mut() {
            if *name == event {
                handler(data);
            }
        }
    }
}

fn main() {
    // ── 1. Nút Subscribe ───────────────────────────────────────────
    let mut subscribe_btn = Button::new(
        |btn_data| {
            if let ButtonData::Count(sub_count) = btn_data {
                *sub_count += 1;
                // sub_count += 1;
                //   ⛔ error[E0368]: binary assignment operation `+=` cannot be applied to type `&mut u32`
                //      help: `+=` can be used on `u32` if you dereference the left-hand side
                println!("[1] Subscriber count: {sub_count}");
            }
        },
        ButtonData::Count(0),
    );
    subscribe_btn.click();
    subscribe_btn.click();
    // let subscribe_btn = ...; subscribe_btn.click();   (thiếu mut)
    //   ⛔ error[E0596]: cannot borrow `subscribe_btn` as mutable, as it is not declared as mutable

    // ── 2. Nút Send ────────────────────────────────────────────────
    let mut send_btn = Button::new(
        |btn_data| {
            if let ButtonData::Message(msg) = btn_data {
                println!("[2] Your message sent: {msg}");
            }
        },
        ButtonData::Message(String::new()),
    );
    send_btn.set_message("Hello".to_string());
    send_btn.click();
    send_btn.set_message("Hi, please call me".to_string());
    send_btn.click();

    // ── 3. Cách khác: closure FnMut TỰ giữ trạng thái ──────────────
    let mut count = 0;
    let mut on_subscribe = move || {
        count += 1;
        println!("[3] (closure tự đếm) Subscriber count: {count}");
    };
    on_subscribe();
    on_subscribe();

    // ── 4. Event loop: nhiều handler khác kiểu trong 1 Vec ─────────
    let mut log_count = 0;
    let mut bus = EventBus {
        handlers: vec![
            (
                "subscribe",
                Box::new(|d: &mut ButtonData| {
                    if let ButtonData::Count(c) = d {
                        *c += 1;
                        println!("[4] subscribe → count = {c}");
                    }
                }),
            ),
            (
                "subscribe",
                Box::new(move |_d: &mut ButtonData| {
                    log_count += 1;
                    println!("[4] logger: subscribe event #{log_count}");
                }),
            ),
            (
                "send",
                Box::new(|d: &mut ButtonData| {
                    if let ButtonData::Message(m) = d {
                        println!("[4] send → {m}");
                    }
                }),
            ),
        ],
    };
    let mut counter = ButtonData::Count(10);
    let mut msg = ButtonData::Message("Ping".to_string());
    for (event, data) in [
        ("subscribe", &mut counter),
        ("send", &mut msg),
        ("unknown", &mut ButtonData::Count(0)),
    ] {
        bus.dispatch(event, data);
    }
    bus.dispatch("subscribe", &mut counter);
    println!("[4] counter cuối = {counter:?}");

    // ── 5. Embedded: bảng handler theo chân GPIO ───────────────────
    let mut pin_handlers: [Option<Box<dyn FnMut()>>; 4] = [None, None, None, None];
    let mut presses = 0;
    pin_handlers[2] = Some(Box::new(move || {
        presses += 1;
        println!("[5] EXTI2: button pressed {presses} time(s)");
    }));
    pin_handlers[3] = Some(Box::new(|| println!("[5] EXTI3: door sensor opened")));
    for pin in [2_usize, 0, 3, 2] {
        match pin_handlers[pin].as_mut() {
            Some(handler) => handler(),
            None => println!("[5] EXTI{pin}: no handler registered"),
        }
    }
}
```
**Output:**
```
[1] Subscriber count: 1
[1] Subscriber count: 2
[2] Your message sent: Hello
[2] Your message sent: Hi, please call me
[3] (closure tự đếm) Subscriber count: 1
[3] (closure tự đếm) Subscriber count: 2
[4] subscribe → count = 11
[4] logger: subscribe event #1
[4] send → Ping
[4] subscribe → count = 12
[4] logger: subscribe event #2
[4] counter cuối = Count(12)
[5] EXTI2: button pressed 1 time(s)
[5] EXTI0: no handler registered
[5] EXTI3: door sensor opened
[5] EXTI2: button pressed 2 time(s)
```

### 🏋️ Bài tập
**Bài 1:** thêm nút **Reset** đưa `ButtonData::Count` về 0 khi click.
- **Lời giải:**
  ```rust
  let mut reset_btn = Button::new(
      |d| { if let ButtonData::Count(c) = d { *c = 0; println!("count reset"); } },
      ButtonData::Count(42),
  );
  reset_btn.click();
  ```
  Closure chỉ sửa **dữ liệu được truyền vào** (`&mut ButtonData`), không sửa biến capture, nên vẫn là `Fn`.

**Bài 2 (embedded):** đăng ký handler cho chân EXTI2 đếm số lần nhấn, EXTI0 chưa đăng ký. Xem output `[5]` trong code: `Option<Box<dyn FnMut()>>` cho phép "chưa có handler" mà không cần con trỏ `NULL`.

### ❓ Quiz
**Câu 1.** `sub_count += 1` với `sub_count: &mut u32` báo gì?
A. OK  B. ⛔ `E0368`: phải `*sub_count += 1`

**Câu 2.** Gọi `click(&mut self)` trên `let btn = ...` (không `mut`)?
A. OK  B. ⛔ `E0596`

**Câu 3.** Closure `|d: &mut ButtonData| { ... sửa d ... }` là Fn hay FnMut?
A. `Fn`: nó sửa **tham số**, không sửa **biến capture**  B. `FnMut`

**Câu 4.** Danh sách handler khác kiểu trong một `Vec` thì cần gì?
A. `Vec<Button<F>>`  B. `Vec<Box<dyn FnMut(..)>>`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Phải deref reference mới cộng được |
| 2 | **B** | `click` cần `&mut self` |
| 3 | **A** | Trait chỉ phụ thuộc vào cách dùng **capture** |
| 4 | **B** | Generic thì mỗi closure một kiểu |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Button | `struct Button<F: Fn(&mut Data)> { click_handler: F, button_data: Data }` · `click(&mut self)` |
| Dữ liệu | Truyền `&mut data` vào closure (closure vẫn là `Fn`) · hoặc closure tự giữ (`FnMut`) |
| Lỗi hay gặp | `*x += 1` với `&mut u32` · biến nút phải `mut` |
| Nhiều handler | `Vec<Box<dyn FnMut(..)>>` + `dispatch` |
| Embedded | Handler ngắt GPIO theo chân · `Option` thay cho callback NULL · RTIC/Embassy |

> 🔑 **Ý quan trọng nhất:** event handling = "**lưu hành vi để chạy sau**". Closure gói hành vi kèm dữ liệu cần thiết, và Rust bảo đảm dữ liệu đó còn sống, đúng kiểu, không bị hai handler cùng sửa.


---

## Bài 137: Introduction to Iterators

> Slide: `rust-part-2-...pdf` trang 253–258. Nhắc lại: vòng lặp [Bài 50–53](section10-loops.md), `chars()` [Bài 44](section08-strings.md), `Option` [Bài 72](section13-enums.md), associated type [Bài 117](section18-traits.md).

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu iterator là gì, và vì sao `for` chạy được trên array/Vec
- Biết `for e in arr` thực chất gọi `into_iter()`, và 3 cách lặp: `T` / `&T` / `&mut T`
- Tự "bóc vỏ" vòng `for` thành `while let Some(e) = it.next()`

### 1. Iterator là gì?
- **Iterator** = cơ chế **duyệt lần lượt** từng phần tử của một dãy hoặc collection. Ta đã dùng nó **ngầm** trong mọi vòng `for` trên array, Vec, HashMap.
- Lợi ích (slide trang 254):
  - **trừu tượng**: không cần biết dữ liệu nằm thế nào;
  - **an toàn**: không có lỗi tràn index;
  - **gọn** và **hiệu quả**.
- Trong Rust, **iterator = bất kỳ kiểu nào implement trait `Iterator`**:
  ```rust
  pub trait Iterator {
      type Item;                                    // kiểu phần tử (associated type, Bài 117)
      fn next(&mut self) -> Option<Self::Item>;     // Some(phần tử tiếp) hoặc None khi hết (Bài 72)
      // ... ~76 method có sẵn
  }
  ```

### 2. Vì sao `for` chạy được trên array?
Array implement trait **`IntoIterator`** (tài liệu: array → Trait Implementations). *"Implement `IntoIterator` cho một kiểu = định nghĩa cách nó được **chuyển thành iterator**. Lợi ích: dùng được với vòng `for`."*

```rust
for e in arr { ... }          // compiler hiểu là: for e in arr.into_iter() { ... }
```
Array có **3 impl** (slide trang 258):
```rust
impl<T, const N: usize>     IntoIterator for [T; N]          // Item = T       (theo giá trị)
impl<'a, T, const N: usize> IntoIterator for &'a [T; N]      // Item = &T      (mượn)
impl<'a, T, const N: usize> IntoIterator for &'a mut [T; N]  // Item = &mut T  (mượn để sửa)
```
Compiler **chọn impl theo biểu thức** sau chữ `in`:

| Viết | Tương đương | `e` có kiểu | Array sau vòng lặp |
|---|---|---|---|
| `for e in arr` | `arr.into_iter()` | `T` | `T: Copy` thì còn dùng được, `String` thì **bị move** |
| `for e in &arr` | `arr.iter()` | `&T` | Còn nguyên |
| `for e in &mut arr` | `arr.iter_mut()` | `&mut T` | Còn, và đã bị sửa |

```rust
let names = [String::from("UART"), String::from("SPI")];
for e in names { ... }
println!("{names:?}");
// ⛔ error[E0382]: borrow of moved value: `names`
//    `names` moved due to this implicit call to `.into_iter()`
```
Lặp bằng `iter()` (`&T`) mà cố sửa:
```
for e in arr.iter() { *e += 1; }
⛔ error[E0594]: cannot assign to `*e`, which is behind a `&` reference
```

### 3. ⭐ "Bóc vỏ" vòng `for`
```rust
for e in [10, 20, 30] { print!("{e}"); }
// ⇣ tương đương
let mut it = IntoIterator::into_iter([10, 20, 30]);
while let Some(e) = it.next() { print!("{e}"); }
```
Gọi `next()` bằng tay: `['a', 'b'].iter()` → `Some('a')`, `Some('b')`, `None`, `None`. Hết rồi thì luôn trả `None`.

🆚 **So với C/C++:**
```c
for (size_t i = 0; i < N; i++) { use(arr[i]); }          // C: tự quản lý index
for (int *p = arr; p != arr + N; p++) { use(*p); }       // C: con trỏ chạy
```
```cpp
for (auto it = v.begin(); it != v.end(); ++it) { use(*it); }   // C++: begin/end
```
Iterator Rust gộp "còn phần tử không?" và "lấy phần tử" vào **một lần gọi `next()`**, nên không thể quên kiểm tra điều kiện dừng.

> 💡 **Embedded:**
> - `dma_buf.iter().max()` duyệt buffer bằng **tham chiếu**, không copy.
> - `iter_mut()` đổi ADC sang mV **tại chỗ**. Khi viết code mẫu, tôi gặp 2 lỗi thật, đều đáng học:
>   1. `let peak = dma_buf.iter().max();` rồi `iter_mut()` → `E0502` (peak vẫn đang mượn buffer). Sửa bằng `.copied()`.
>   2. `*s * 3300` với `s: u16` → panic `attempt to multiply with overflow` (Bài 19). Phải nhân trong `u32`.

Laziness (iterator chỉ chạy khi được tiêu thụ) sẽ gặp ở [Bài 149](#bài-149-iterator-methods).

### 4. 💻 Code đầy đủ
📄 [projects/s19_137_iterators_intro/src/main.rs](../projects/s19_137_iterators_intro/src/main.rs) · chạy: `cargo run -q -p s19_137_iterators_intro`
```rust
//! Section 19 - Bài 137: Introduction to Iterators
//! Chạy: cargo run -q -p s19_137_iterators_intro
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[allow(clippy::while_let_on_iterator)] // cố ý viết while let để thấy dạng "bóc vỏ" của for
fn main() {
    // ── 1. for trên array: ngầm gọi into_iter() ─────────────────────
    let arr = [1, 2, 3, 4, 5];
    print!("[1] for e in arr:");
    for e in arr {
        // = for e in arr.into_iter() → e: i32 (THEO GIÁ TRỊ)
        print!(" {e}");
    }
    println!(" · arr vẫn dùng được (i32 là Copy): {arr:?}");

    // ── 2. Array String: theo giá trị → bị MOVE ─────────────────────
    let names = [String::from("UART"), String::from("SPI")];
    print!("[2] for e in names.iter():");
    for e in names.iter() {
        // e: &String — chỉ mượn
        print!(" {e}");
    }
    println!(" · names vẫn còn: {names:?}");
    // for e in names { ... }  rồi println!("{names:?}");
    //     ⛔ error[E0382]: borrow of moved value: `names`
    //        `names` moved due to this implicit call to `.into_iter()`
    for e in names {
        // lấy luôn quyền sở hữu từng String
        let owned: String = e;
        print!("[2] sở hữu: {owned} ");
    }
    println!();

    // ── 3. Ba cách lặp: T / &T / &mut T ─────────────────────────────
    let mut samples = [100, 200, 300];
    for s in &samples {
        // = samples.iter() → &i32
        print!("[3] &{s} ");
    }
    for s in &mut samples {
        // = samples.iter_mut() → &mut i32
        *s /= 10; // sửa tại chỗ
    }
    println!("→ sau &mut: {samples:?}");
    // for e in arr.iter() { *e += 1; }
    //     ⛔ error[E0594]: cannot assign to `*e`, which is behind a `&` reference

    // ── 4. Vòng for "bóc vỏ": IntoIterator + while let next() ───────
    let mut it = IntoIterator::into_iter([10, 20, 30]);
    print!("[4] while let Some(e) = it.next():");
    while let Some(e) = it.next() {
        print!(" {e}");
    }
    println!();

    // ── 5. Gọi next() bằng tay: Some(..) rồi None ───────────────────
    let v = ['a', 'b'];
    let mut it = v.iter();
    println!(
        "[5] next() = {:?}, {:?}, {:?}, {:?}",
        it.next(),
        it.next(),
        it.next(),
        it.next()
    );

    // ── 6. Embedded ─────────────────────────────────────────────────
    let mut dma_buf = [512u16, 498, 530, 470];
    // let peak = dma_buf.iter().max();  ← peak: Option<&u16> vẫn MƯỢN dma_buf...
    // for s in dma_buf.iter_mut() { .. } println!("{peak:?}");
    //     ⛔ error[E0502]: cannot borrow `dma_buf` as mutable because it is also borrowed as immutable
    let peak = dma_buf.iter().max().copied(); // .copied(): lấy GIÁ TRỊ ra → hết mượn
    for s in dma_buf.iter_mut() {
        // *s = *s * 3300 / 4095;  → 512 * 3300 TRÀN u16: panic 'attempt to multiply with overflow' (Bài 19)
        *s = (u32::from(*s) * 3300 / 4095) as u16; // nhân trong u32 rồi mới thu về u16
    }
    println!("[6] peak = {peak:?} · sau khi đổi mV: {dma_buf:?}");
}
```
**Output:**
```
[1] for e in arr: 1 2 3 4 5 · arr vẫn dùng được (i32 là Copy): [1, 2, 3, 4, 5]
[2] for e in names.iter(): UART SPI · names vẫn còn: ["UART", "SPI"]
[2] sở hữu: UART [2] sở hữu: SPI 
[3] &100 [3] &200 [3] &300 → sau &mut: [10, 20, 30]
[4] while let Some(e) = it.next(): 10 20 30
[5] next() = Some('a'), Some('b'), None, None
[6] peak = Some(530) · sau khi đổi mV: [412, 401, 427, 378]
```

### 🏋️ Bài tập
**Bài 1:** in mảng `[String; 3]` hai lần liên tiếp bằng `for`.
- **Lời giải:** `for s in &arr { .. } for s in &arr { .. }`. Nếu dùng `for s in arr` thì lần 2 sẽ báo `E0382`.

**Bài 2 (embedded):** nhân đôi mọi phần tử của `[u8; 4]` tại chỗ, kẹp ở 255.
- **Lời giải:** `for b in &mut buf { *b = b.saturating_mul(2); }`.

### ❓ Quiz
**Câu 1.** `for e in arr` gọi ngầm gì?  A. `iter()`  B. `IntoIterator::into_iter(arr)`
**Câu 2.** `for e in &arr` thì `e` có kiểu?  A. `T`  B. `&T`
**Câu 3.** Mảng `String` sau `for e in arr`?  A. Còn dùng được  B. Bị move (`E0382`)
**Câu 4.** `next()` trả gì khi hết phần tử?  A. Panic  B. `None`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Array implement IntoIterator |
| 2 | **B** | Impl cho `&[T; N]` |
| 3 | **B** | Theo giá trị, `String` không Copy |
| 4 | **B** | `Option` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Iterator | Kiểu implement `Iterator { type Item; fn next(&mut self) -> Option<Item> }` |
| `for` | Gọi `into_iter()` → lặp `next()` tới khi `None` |
| 3 cách | `arr` (T) · `&arr` / `iter()` (&T) · `&mut arr` / `iter_mut()` (&mut T) |

> 🔑 **Ý quan trọng nhất:** chữ sau `in` quyết định **lấy, mượn hay mượn để sửa** từng phần tử.

---

## Bài 138: Trait 'Iterator' Vs Trait 'IntoIterator'

> 📝 Bài này **tiếp nối bài tập Hotel bookings ở [Bài 140](#bài-140-creating-a-custom-iterator)** (thứ tự trên Udemy có thể khác). Nên đọc Bài 139, 140, 141 trước.
> Slide: `rust-part-2-...pdf` trang 259, 265–266.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu vì sao iterator chỉ đọc (`Item = &Booking`) không sửa được dữ liệu
- Phân biệt rõ `Iterator` ("**sinh** giá trị thế nào?") và `IntoIterator` ("**biến thành** iterator thế nào?")
- Implement `IntoIterator` cho `T`, `&T`, `&mut T` để dùng được cả 3 kiểu vòng `for`

### 1. Vấn đề: `BookingOnDate` chỉ trả `&Booking`
```rust
for b in bookings.on("2024-08-24") { b.guest_name = String::from("X"); }
// ⛔ error[E0594]: cannot assign to `b.guest_name`, which is behind a `&` reference
```
Muốn sửa thì cần iterator trả `&mut Booking`. Nhưng **không thể** implement `Iterator` hai lần cho cùng một struct:
```
⛔ error[E0119]: conflicting implementations of trait `Iterator` for type `BookingOnDate`
```
**Cách làm:** tạo **struct riêng** `BookingOnDateMut` chứa `std::slice::IterMut<'a, Booking>` (lấy từ `iter_mut()`), với `type Item = &'a mut Booking`. Collection phải được mượn `&mut`, nên biến gốc phải `let mut`. Nếu không:
```
⛔ error[E0596]: cannot borrow `bookings` as mutable, as it is not declared as mutable
```
Kết quả: đổi phòng `+100` và thêm `" (VIP)"` cho mọi booking ngày 24.

### 2. ⭐ Iterator vs IntoIterator
| | `Iterator` | `IntoIterator` |
|---|---|---|
| Trả lời câu hỏi | "Kiểu này **sinh giá trị** theo thứ tự thế nào?" | "Kiểu này **biến thành iterator** thế nào?" |
| Method bắt buộc | `fn next(&mut self) -> Option<Self::Item>` | `fn into_iter(self) -> Self::IntoIter` |
| Ai implement | Struct iterator (`slice::Iter`, `BookingOnDate`...) | Collection (`Vec`, `HashMap`, mảng, `Bookings`...) |
| Dùng ở | `next()`, mọi adaptor/consumer | Vòng `for`, `.into_iter()` |

```rust
pub trait IntoIterator {
    type Item;
    type IntoIter: Iterator<Item = Self::Item>;   // ← trait bound: phải là Iterator, cùng Item
    fn into_iter(self) -> Self::IntoIter;
}
```
- Có **2 associated type**. `IntoIter` bị ràng buộc là phải implement `Iterator` với **cùng `Item`**.
- **Mọi `Iterator` đều tự có `IntoIterator`** (blanket impl). Vì vậy `for x in some_iterator` chạy được.

```
collection ──into_iter()──► iterator ──next()──► Some(item) / None
  (IntoIterator)              (Iterator)
```

### 3. Implement cho cả 3 dạng
```rust
impl IntoIterator for Bookings          { type Item = Booking;         type IntoIter = std::vec::IntoIter<Booking>;      ... self.list.into_iter() }
impl<'a> IntoIterator for &'a Bookings  { type Item = &'a Booking;     type IntoIter = std::slice::Iter<'a, Booking>;    ... self.list.iter() }
impl<'a> IntoIterator for &'a mut Bookings { type Item = &'a mut Booking; type IntoIter = std::slice::IterMut<'a, Booking>; ... self.list.iter_mut() }
```
| Viết | Impl được chọn | Hệ quả |
|---|---|---|
| `for b in bookings` | `Bookings` | Tiêu thụ |
| `for b in &bookings` | `&Bookings` | Đọc |
| `for b in &mut bookings` | `&mut Bookings` | Sửa (đổi năm 2024 → 2025) |

Lợi ích: **tách biệt trách nhiệm**. Mỗi nhu cầu một iterator riêng, dễ dùng lại, và đúng thói quen Rust (`Vec`, `HashMap`, `BTreeMap`, mảng đều có đủ 3 impl).

> 💡 **Embedded:** collection các bản ghi log trong vùng Flash/RAM: `&log` trả `&Record` (đọc để gửi lên), `&mut log` trả `&mut Record` (đánh dấu đã gửi), còn theo giá trị thì drain sau khi lưu.

### 4. 💻 Code đầy đủ
📄 [projects/s19_138_iterator_vs_intoiterator/src/main.rs](../projects/s19_138_iterator_vs_intoiterator/src/main.rs) · chạy: `cargo run -q -p s19_138_iterator_vs_intoiterator`
```rust
//! Section 19 - Bài 138: Trait 'Iterator' Vs Trait 'IntoIterator'
//! (tiếp nối bài tập Hotel bookings ở Bài 140)
//! Chạy: cargo run -q -p s19_138_iterator_vs_intoiterator
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug)]
struct Booking {
    date: String,
    guest_name: String,
    room_number: u32,
}

impl Booking {
    fn new(date: &str, guest_name: &str, room_number: u32) -> Self {
        Booking {
            date: date.to_string(),
            guest_name: guest_name.to_string(),
            room_number,
        }
    }
}

// ── 1. Iterator chỉ đọc (như Bài 140) ───────────────────────────────
struct BookingOnDate<'a> {
    date: &'a str,
    iter: std::slice::Iter<'a, Booking>,
}

impl<'a> Iterator for BookingOnDate<'a> {
    type Item = &'a Booking;
    fn next(&mut self) -> Option<Self::Item> {
        self.iter.by_ref().find(|b| b.date == self.date)
    }
}

// for b in BookingOnDate { b.guest_name = ... }
//     ⛔ error[E0594]: cannot assign to `b.guest_name`, which is behind a `&` reference
// Không thể thêm impl thứ hai cho cùng struct:
// impl Iterator for BookingOnDate<'_> { type Item = &mut Booking; ... }
//     ⛔ error[E0119]: conflicting implementations of trait `Iterator`

// ── 2. Struct RIÊNG cho bản sửa được: BookingOnDateMut ──────────────
struct BookingOnDateMut<'a> {
    date: &'a str,
    iter: std::slice::IterMut<'a, Booking>, // từ iter_mut()
}

impl<'a> Iterator for BookingOnDateMut<'a> {
    type Item = &'a mut Booking;
    fn next(&mut self) -> Option<Self::Item> {
        let date = self.date;
        self.iter.by_ref().find(|b| b.date == date)
    }
}

// ── 3. Bộ sưu tập + IntoIterator cho T / &T / &mut T ────────────────
struct Bookings {
    list: Vec<Booking>,
}

impl Bookings {
    fn on<'a>(&'a self, date: &'a str) -> BookingOnDate<'a> {
        BookingOnDate {
            date,
            iter: self.list.iter(),
        }
    }
    fn on_mut<'a>(&'a mut self, date: &'a str) -> BookingOnDateMut<'a> {
        BookingOnDateMut {
            date,
            iter: self.list.iter_mut(),
        }
    }
}

impl IntoIterator for Bookings {
    type Item = Booking; // theo GIÁ TRỊ: tiêu thụ cả bộ sưu tập
    type IntoIter = std::vec::IntoIter<Booking>;
    fn into_iter(self) -> Self::IntoIter {
        self.list.into_iter()
    }
}

impl<'a> IntoIterator for &'a Bookings {
    type Item = &'a Booking; // mượn chỉ đọc
    type IntoIter = std::slice::Iter<'a, Booking>;
    fn into_iter(self) -> Self::IntoIter {
        self.list.iter()
    }
}

impl<'a> IntoIterator for &'a mut Bookings {
    type Item = &'a mut Booking; // mượn để sửa
    type IntoIter = std::slice::IterMut<'a, Booking>;
    fn into_iter(self) -> Self::IntoIter {
        self.list.iter_mut()
    }
}

fn main() {
    // let bookings = Bookings { .. }; for b in bookings.on_mut(..) { .. }
    //     ⛔ error[E0596]: cannot borrow `bookings` as mutable, as it is not declared as mutable
    let mut bookings = Bookings {
        list: vec![
            Booking::new("2024-08-24", "Alice", 101),
            Booking::new("2024-08-25", "Bob", 102),
            Booking::new("2024-08-24", "Charlie", 103),
        ],
    };

    println!("[1] Đọc (BookingOnDate):");
    for b in bookings.on("2024-08-24") {
        println!("    {} – phòng {}", b.guest_name, b.room_number);
    }

    for b in bookings.on_mut("2024-08-24") {
        b.room_number += 100; // đổi phòng tầng 2
        b.guest_name.push_str(" (VIP)");
    }
    println!("[2] Sau khi sửa qua BookingOnDateMut:");
    for b in &bookings {
        // &Bookings → IntoIterator for &Bookings
        println!(
            "    {} – {} – phòng {}",
            b.date, b.guest_name, b.room_number
        );
    }

    for b in &mut bookings {
        // &mut Bookings → IntoIterator for &mut Bookings
        b.date = b.date.replace("2024", "2025");
    }
    println!("[3] for b in &mut bookings → đổi năm:");

    let mut it = (&bookings).into_iter(); // gọi tường minh
    println!("[3] next() tường minh: {:?}", it.next().map(|b| &b.date));

    let names: Vec<String> = bookings.into_iter().map(|b| b.guest_name).collect(); // tiêu thụ
    println!("[4] for theo giá trị (tiêu thụ) → {names:?}");

    // ── Mọi Iterator đều tự có IntoIterator (blanket impl) ──────────
    let it = vec![1, 2, 3].into_iter().map(|x| x * 10);
    print!("[5] for x in <một iterator>:");
    for x in it {
        print!(" {x}");
    }
    println!();
}
```
**Output:**
```
[1] Đọc (BookingOnDate):
    Alice – phòng 101
    Charlie – phòng 103
[2] Sau khi sửa qua BookingOnDateMut:
    2024-08-24 – Alice (VIP) – phòng 201
    2024-08-25 – Bob – phòng 102
    2024-08-24 – Charlie (VIP) – phòng 203
[3] for b in &mut bookings → đổi năm:
[3] next() tường minh: Some("2025-08-24")
[4] for theo giá trị (tiêu thụ) → ["Alice (VIP)", "Bob", "Charlie (VIP)"]
[5] for x in <một iterator>: 10 20 30
```

### ❓ Quiz
**Câu 1.** Method bắt buộc của `IntoIterator`?  A. `next`  B. `into_iter`
**Câu 2.** Implement `Iterator` hai lần cho một struct?  A. Được  B. `E0119`
**Câu 3.** `for b in &mut coll` cần impl nào?  A. `IntoIterator for &mut Coll`  B. `Iterator for Coll`
**Câu 4.** Vì sao `for x in some_iterator` chạy được?  A. Blanket impl: mọi Iterator đều là IntoIterator  B. Compiler đặc cách

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | |
| 2 | **B** | Đã chạy thử |
| 3 | **A** | |
| 4 | **A** | |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `Iterator` | `next()`: sinh giá trị |
| `IntoIterator` | `into_iter()`: chuyển thành iterator · `type IntoIter: Iterator<Item = Self::Item>` |
| 3 impl | `T` / `&T` / `&mut T` → `for x in c` / `&c` / `&mut c` |

> 🔑 **Ý quan trọng nhất:** collection implement **IntoIterator**, iterator implement **Iterator**. Vòng `for` nối hai cái lại.

---

## Bài 139: About Trait 'Iterator'

> Slide: `rust-part-2-...pdf` trang 255.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Nắm định nghĩa trait `Iterator`: `type Item` + `next()`
- Tự viết iterator đầu tiên (`Counter`)
- Thấy "viết 1 method, được miễn phí cả chục method"

### 1. Trait `Iterator`
```rust
pub trait Iterator {
    type Item;                                  // kiểu phần tử: do kiểu implement chọn (Bài 117)
    fn next(&mut self) -> Option<Self::Item>;   // method BẮT BUỘC duy nhất
    // + ~76 method có sẵn: map, filter, sum, take, count, collect...
}
```
- `next()` trả `Some(giá trị tiếp)`, hoặc `None` khi **hết** (iterator đã cạn).
- `&mut self`: mỗi lần gọi thì iterator **cập nhật trạng thái** bên trong (đang ở đâu).
- `IntoIterator` = biến một kiểu thành iterator. `Iterator` = **định nghĩa** iterator ([Bài 138](#bài-138-trait-iterator-vs-trait-intoiterator)).

### 2. Iterator đầu tiên: `Counter`
```rust
struct Counter { count: u32, max: u32 }

impl Iterator for Counter {
    type Item = u32;
    fn next(&mut self) -> Option<Self::Item> {
        if self.count < self.max { self.count += 1; Some(self.count) } else { None }
    }
}
```
```
gọi next():   1        2        (hết)
count:  0 → 1    1 → 2    2 (= max)
trả:    Some(1)  Some(2)  None  None ...
```

### 3. ⭐ Viết `next()`, được miễn phí cả kho method
```rust
Counter::new(5).sum()                          // 15
Counter::new(5).map(|x| x * x).collect()       // [1, 4, 9, 16, 25]
Counter::new(100).take(3).collect()            // [1, 2, 3]
Counter::new(10).filter(|x| x % 2 == 0).count() // 5
```
Mọi method này được trait cài đặt **mặc định** dựa trên `next()` (Bài 116).

⚠️ **Adaptor lười:** gọi `.map(...)` mà không tiêu thụ thì **không chạy**, và compiler cảnh báo:
```
warning: unused `Map` that must be used
   = note: iterators are lazy and do nothing unless consumed
```

> 💡 **Embedded:** `RingIndices` là iterator trả về **chỉ số** của ring buffer từ phần tử **cũ nhất** tới mới nhất (`(pos + 1) % cap`, Bài 19). Ring `[40, 50, 10, 20, 30]` với head = 2 cho ra `[10, 20, 30, 40, 50]` theo thứ tự thời gian.

### 4. 💻 Code đầy đủ
📄 [projects/s19_139_iterator_trait/src/main.rs](../projects/s19_139_iterator_trait/src/main.rs) · chạy: `cargo run -q -p s19_139_iterator_trait`
```rust
//! Section 19 - Bài 139: About Trait 'Iterator'
//! Chạy: cargo run -q -p s19_139_iterator_trait

/// Iterator tự viết: đếm từ 1 tới max
struct Counter {
    count: u32,
    max: u32,
}

impl Counter {
    fn new(max: u32) -> Self {
        Counter { count: 0, max }
    }
}

impl Iterator for Counter {
    type Item = u32; // associated type (Bài 117)

    // Method BẮT BUỘC duy nhất
    fn next(&mut self) -> Option<Self::Item> {
        if self.count < self.max {
            self.count += 1;
            Some(self.count)
        } else {
            None // hết → vòng for dừng
        }
    }
}

/// Embedded: duyệt chỉ số của ring buffer từ phần tử cũ nhất tới mới nhất
struct RingIndices {
    pos: usize,
    remaining: usize,
    cap: usize,
}

impl Iterator for RingIndices {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        if self.remaining == 0 {
            return None;
        }
        let i = self.pos;
        self.pos = (self.pos + 1) % self.cap; // quay vòng (Bài 19)
        self.remaining -= 1;
        Some(i)
    }
}

fn main() {
    // ── 1. Dùng trong for ───────────────────────────────────────────
    print!("[1] for n in Counter::new(5):");
    for n in Counter::new(5) {
        print!(" {n}");
    }
    println!();

    // ── 2. Gọi next() bằng tay ──────────────────────────────────────
    let mut c = Counter::new(2);
    println!(
        "[2] next() → {:?}, {:?}, {:?}, {:?}",
        c.next(),
        c.next(),
        c.next(),
        c.next()
    );

    // ── 3. Chỉ viết next() → có sẵn hàng chục method khác ────────────
    let sum: u32 = Counter::new(5).sum();
    let squares: Vec<u32> = Counter::new(5).map(|x| x * x).collect();
    let first3: Vec<u32> = Counter::new(100).take(3).collect();
    let evens = Counter::new(10).filter(|x| x % 2 == 0).count();
    println!(
        "[3] sum = {sum}, map(x²) = {squares:?}, take(3) = {first3:?}, số chẵn ≤ 10 = {evens}"
    );

    // ── 4. Embedded: duyệt ring buffer từ cũ → mới ──────────────────
    let ring = [40, 50, 10, 20, 30]; // head = 2 (phần tử cũ nhất), đầy 5
    let order: Vec<i32> = RingIndices {
        pos: 2,
        remaining: ring.len(),
        cap: ring.len(),
    }
    .map(|i| ring[i])
    .collect();
    println!("[4] ring {ring:?}, head = 2 → theo thời gian: {order:?}");
}
```
**Output:**
```
[1] for n in Counter::new(5): 1 2 3 4 5
[2] next() → Some(1), Some(2), None, None
[3] sum = 15, map(x²) = [1, 4, 9, 16, 25], take(3) = [1, 2, 3], số chẵn ≤ 10 = 5
[4] ring [40, 50, 10, 20, 30], head = 2 → theo thời gian: [10, 20, 30, 40, 50]
```

### 🏋️ Bài tập
**Bài 1: Fibonacci.** Viết `struct Fibonacci { a: u64, b: u64 }` implement `Iterator<Item = u64>`.
- **Lời giải:**
  ```rust
  impl Iterator for Fibonacci {
      type Item = u64;
      fn next(&mut self) -> Option<u64> {
          let r = self.a;
          self.a = self.b;
          self.b = r.checked_add(self.b)?;   // tràn → None (dừng), không panic
          Some(r)
      }
  }
  // Fibonacci { a: 0, b: 1 }.take(8).collect::<Vec<_>>() == [0, 1, 1, 2, 3, 5, 8, 13]
  ```

### ❓ Quiz
**Câu 1.** Method bắt buộc của `Iterator`?  A. `next`  B. `map`
**Câu 2.** Vì sao `next` nhận `&mut self`?  A. Phải cập nhật trạng thái  B. Cho nhanh
**Câu 3.** `iter.map(f);` không dùng kết quả thì sao?  A. Chạy `f` cho mọi phần tử  B. Không chạy gì (lazy) + cảnh báo

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | |
| 2 | **A** | |
| 3 | **B** | Đã chạy thử |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Định nghĩa | `type Item` + `fn next(&mut self) -> Option<Item>` |
| Miễn phí | `sum`, `map`, `filter`, `take`, `count`, `collect`... |
| Lazy | Adaptor chỉ chạy khi có consumer |

> 🔑 **Ý quan trọng nhất:** chỉ cần viết **`next()`**, kiểu của bạn có ngay toàn bộ bộ công cụ iterator.

---

## Bài 140: Creating a custom iterator

> Slide: `rust-part-2-...pdf` trang 260 (đề bài Hotel Bookings).

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Tự viết iterator lọc dữ liệu: chỉ trả booking của một ngày
- Hiểu vai trò của **trạng thái** (`index`) giữa các lần gọi `next()`
- Hiểu lifetime `'a` nối phần tử trả ra với collection gốc

### 1. Đề bài
Quản lý booking khách sạn: struct `Booking` (date, guest_name, room_number) và iterator `BookingOnDate` duyệt **chỉ các booking của một ngày**.

```rust
#[derive(Debug)]                      // thiếu → error[E0277]: `Booking` doesn't implement `Debug`
struct Booking { date: String, guest_name: String, room_number: u32 }

struct BookingOnDate<'a> {
    date: &'a str,
    all_bookings: &'a Vec<Booking>,   // (bổ sung: &'a [Booking] tổng quát hơn)
    index: usize,                     // TRẠNG THÁI: đã duyệt tới đâu
}
```
Dùng trong `for` khi **chưa** implement `Iterator`:
```
error[E0277]: `BookingOnDate<'_>` is not an iterator
   help: the trait `Iterator` is not implemented for `BookingOnDate<'_>`
```

### 2. Implement `next()`
```rust
impl<'a> Iterator for BookingOnDate<'a> {
    type Item = &'a Booking;                  // tham chiếu vào Vec gốc
    fn next(&mut self) -> Option<Self::Item> {
        while self.index < self.all_bookings.len() {
            let booking = &self.all_bookings[self.index];
            self.index += 1;                  // lần gọi sau TIẾP TỤC từ đây
            if self.date == booking.date {
                return Some(booking);
            }
        }
        None
    }
}
```
**Lần theo `index` với dữ liệu mẫu** (Alice 24, Bob 25, Charlie 24, Diana 24; tìm ngày 24):

| Lần gọi `next()` | index trước → sau | Trả về |
|---|---|---|
| 1 | 0 → 1 | `Some(Alice)` |
| 2 | 1 → 3 (bỏ qua Bob) | `Some(Charlie)` |
| 3 | 3 → 4 | `Some(Diana)` |
| 4 | 4 → 4 | `None` → vòng `for` dừng |

- **`type Item = &'a Booking`**: phần tử trả ra **mượn từ Vec gốc** với lifetime `'a`, nên Vec không thể bị hủy khi iterator còn dùng (lifetime, Bài 112–114).
- Ngày không có booking nào (`2024-12-31`) → `next()` trả `None` ngay lần đầu.

### 3. Xem trước: cách idiomatic
```rust
fn bookings_on<'a>(all: &'a [Booking], date: &'a str) -> impl Iterator<Item = &'a Booking> {
    all.iter().filter(move |b| b.date == date)
}
```
Một dòng thay cả struct và `impl`. Test xác nhận cho cùng kết quả.

> 💡 **Embedded:** iterator lọc **bản ghi log theo loại sự kiện hoặc khoảng thời gian** trên buffer có sẵn (Flash/RAM), **không cấp phát**: chỉ giữ `&[Record]` + index.

### 4. 💻 Code đầy đủ
📄 [projects/s19_140_custom_iterator/src/main.rs](../projects/s19_140_custom_iterator/src/main.rs) · chạy: `cargo run -q -p s19_140_custom_iterator` · test: `cargo test -p s19_140_custom_iterator`
```rust
//! Section 19 - Bài 140: Creating a custom iterator (Hotel bookings)
//! Chạy:      cargo run -q -p s19_140_custom_iterator
//! Chạy test: cargo test -p s19_140_custom_iterator
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug)] // thiếu → ⛔ error[E0277]: `Booking` doesn't implement `Debug`
struct Booking {
    date: String,
    guest_name: String,
    room_number: u32,
}

impl Booking {
    fn new(date: &str, guest_name: &str, room_number: u32) -> Self {
        Booking {
            date: date.to_string(),
            guest_name: guest_name.to_string(),
            room_number,
        }
    }
}

/// Iterator: chỉ trả các booking của một ngày
struct BookingOnDate<'a> {
    date: &'a str,
    #[allow(clippy::ptr_arg)] // giữ kiểu như bài giảng; &'a [Booking] sẽ tổng quát hơn
    all_bookings: &'a Vec<Booking>,
    index: usize, // TRẠNG THÁI: đã duyệt tới đâu
}

impl<'a> BookingOnDate<'a> {
    #[allow(clippy::ptr_arg)]
    fn new(date: &'a str, all_bookings: &'a Vec<Booking>) -> Self {
        BookingOnDate {
            date,
            all_bookings,
            index: 0,
        }
    }
}

// Chưa có impl này mà viết `for b in bookings`:
//     ⛔ error[E0277]: `BookingOnDate<'_>` is not an iterator
//        help: the trait `Iterator` is not implemented for `BookingOnDate<'_>`
impl<'a> Iterator for BookingOnDate<'a> {
    type Item = &'a Booking; // trả THAM CHIẾU vào Vec gốc, sống theo 'a

    fn next(&mut self) -> Option<Self::Item> {
        while self.index < self.all_bookings.len() {
            let booking = &self.all_bookings[self.index];
            self.index += 1; // lần gọi next() sau sẽ TIẾP TỤC từ đây
            if self.date == booking.date {
                return Some(booking);
            }
        }
        None // hết danh sách
    }
}

/// Xem trước bài sau: cách "idiomatic" một dòng
fn bookings_on<'a>(all: &'a [Booking], date: &'a str) -> impl Iterator<Item = &'a Booking> {
    all.iter().filter(move |b| b.date == date)
}

#[allow(clippy::vec_init_then_push)] // giữ như bài giảng: Vec::new() rồi push
fn sample() -> Vec<Booking> {
    let mut all_bookings = Vec::new();
    all_bookings.push(Booking::new("2024-08-24", "Alice", 101));
    all_bookings.push(Booking::new("2024-08-25", "Bob", 102));
    all_bookings.push(Booking::new("2024-08-24", "Charlie", 103));
    all_bookings.push(Booking::new("2024-08-24", "Diana", 104));
    all_bookings
}

fn main() {
    let all_bookings = sample();

    for date in ["2024-08-24", "2024-08-25", "2024-12-31"] {
        println!("[1] Booking ngày {date}:");
        let bookings = BookingOnDate::new(date, &all_bookings);
        let mut found = false;
        for booking in bookings {
            found = true;
            println!(
                "    {} – phòng {} ({:?})",
                booking.guest_name, booking.room_number, booking
            );
        }
        if !found {
            println!("    (không có)");
        }
    }

    // Lần theo index qua từng lần gọi next()
    let mut it = BookingOnDate::new("2024-08-24", &all_bookings);
    for call in 1..=4 {
        let r = it.next().map(|b| b.guest_name.as_str());
        println!("[2] next() lần {call}: {r:?} → index = {}", it.index);
    }

    let names: Vec<&str> = bookings_on(&all_bookings, "2024-08-24")
        .map(|b| b.guest_name.as_str())
        .collect();
    println!("[3] cách idiomatic (filter): {names:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_bookings_on_a_date() {
        let all = sample();
        assert_eq!(3, BookingOnDate::new("2024-08-24", &all).count());
        assert_eq!(1, BookingOnDate::new("2024-08-25", &all).count());
    }

    #[test]
    fn no_match_returns_none_immediately() {
        let all = sample();
        let mut it = BookingOnDate::new("1999-01-01", &all);
        assert!(it.next().is_none());
        assert_eq!(all.len(), it.index); // đã duyệt hết
    }

    #[test]
    fn iterator_resumes_where_it_stopped() {
        let all = sample();
        let mut it = BookingOnDate::new("2024-08-24", &all);
        assert_eq!("Alice", it.next().unwrap().guest_name);
        assert_eq!("Charlie", it.next().unwrap().guest_name); // bỏ qua Bob
        assert_eq!("Diana", it.next().unwrap().guest_name);
        assert!(it.next().is_none());
    }

    #[test]
    fn idiomatic_version_matches() {
        let all = sample();
        let a: Vec<u32> = BookingOnDate::new("2024-08-24", &all)
            .map(|b| b.room_number)
            .collect();
        let b: Vec<u32> = bookings_on(&all, "2024-08-24")
            .map(|b| b.room_number)
            .collect();
        assert_eq!(a, b);
    }
}
```
**Output:**
```
[1] Booking ngày 2024-08-24:
    Alice – phòng 101 (Booking { date: "2024-08-24", guest_name: "Alice", room_number: 101 })
    Charlie – phòng 103 (Booking { date: "2024-08-24", guest_name: "Charlie", room_number: 103 })
    Diana – phòng 104 (Booking { date: "2024-08-24", guest_name: "Diana", room_number: 104 })
[1] Booking ngày 2024-08-25:
    Bob – phòng 102 (Booking { date: "2024-08-25", guest_name: "Bob", room_number: 102 })
[1] Booking ngày 2024-12-31:
    (không có)
[2] next() lần 1: Some("Alice") → index = 1
[2] next() lần 2: Some("Charlie") → index = 3
[2] next() lần 3: Some("Diana") → index = 4
[2] next() lần 4: None → index = 4
[3] cách idiomatic (filter): ["Alice", "Charlie", "Diana"]
```
**Test:**
```
running 4 tests
test tests::idiomatic_version_matches ... ok
test tests::counts_bookings_on_a_date ... ok
test tests::no_match_returns_none_immediately ... ok
test tests::iterator_resumes_where_it_stopped ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### ❓ Quiz
**Câu 1.** Vì sao cần trường `index`?  A. Để lần gọi `next()` sau đi tiếp chỗ cũ  B. Cho đẹp
**Câu 2.** `type Item = &'a Booking` nghĩa là?  A. Trả bản copy  B. Trả tham chiếu vào Vec gốc, sống theo `'a`
**Câu 3.** Ngày không có booking thì `next()` lần đầu?  A. Panic  B. `None`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Bảng lần theo index |
| 2 | **B** | |
| 3 | **B** | Test `no_match_returns_none_immediately` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Struct iterator | Giữ tham chiếu tới dữ liệu + **trạng thái** (index) |
| `next()` | Tìm phần tử thỏa điều kiện từ vị trí hiện tại, cập nhật trạng thái, `None` khi hết |
| Idiomatic | `iter().filter(..)` + `impl Iterator` |

> 🔑 **Ý quan trọng nhất:** iterator = **trạng thái + `next()`**. Mỗi lần gọi đi tiếp từ chỗ cũ.

---

## Bài 141: Iterating over custom iterator by value, mutable and immutable borrow

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu vì sao `for` **tiêu thụ** iterator, mà vẫn chạy được trên biến **không `mut`**
- Lặp bằng `&mut iter` để giữ iterator lại sau vòng lặp, và hiểu vì sao `&iter` thì không được
- Dùng `by_ref()` để lấy một phần rồi đi tiếp

### 1. Theo giá trị: vòng `for` tiêu thụ iterator
```rust
let bookings = BookingOnDate::new("2024-08-24", &all);   // KHÔNG mut
for b in bookings { ... }
println!("{}", bookings.date);
// ⛔ error[E0382]: borrow of moved value: `bookings`
//    `bookings` moved due to this implicit call to `.into_iter()`
```
Nhưng gọi `next()` trên biến không `mut` thì lỗi:
```
bookings.next();
⛔ error[E0596]: cannot borrow `bookings` as mutable, as it is not declared as mutable
```

### 2. ⭐ Vì sao `for` chạy được trên biến không `mut`?
Compiler viết lại vòng `for` thành (theo Rust Reference):
```rust
match IntoIterator::into_iter(bookings) {   // MOVE giá trị vào...
    mut iter => loop {                      // ...một biến MỚI có `mut`
        match Iterator::next(&mut iter) {
            None => break,
            Some(b) => { /* thân vòng for */ }
        }
    },
}
```
Code mẫu chạy đúng dạng này (khối `[2]`) và cho kết quả giống hệt vòng `for`.

> 📝 Giảng viên xem dạng này bằng `rustc +nightly -Zunpretty=hir src/main.rs`. Máy này **chưa cài toolchain nightly** (chỉ có stable), nên tôi viết lại bằng tay theo Rust Reference. Muốn tự xem:
> ```
> rustup toolchain install nightly
> rustc +nightly -Zunpretty=hir src/main.rs
> ```

### 3. Theo `&mut`: iterator không bị tiêu thụ
```rust
let mut bookings = BookingOnDate::new("2024-08-24", &all);
for b in &mut bookings { ... }        // nhờ impl<I: Iterator> Iterator for &mut I
println!("{}", bookings.date);        // ✅ vẫn dùng được
```
⚠️ Nhưng iterator đã **chạy tới cuối** (`index = 4`), nên lặp lần 2 ra **rỗng `[]`** (đã chạy thử).

### 4. Theo `&`: không được
```
for b in &bookings { }
⛔ error[E0277]: `&BookingOnDate<'_>` is not an iterator
   note: required for `&BookingOnDate<'_>` to implement `IntoIterator`
   help: consider removing the leading `&`-reference
```
Lý do: `next()` cần **`&mut self`** để cập nhật `index`, còn `&` chỉ cho đọc. Muốn có `for b in &collection` thì implement `IntoIterator` cho **collection** ([Bài 138](#bài-138-trait-iterator-vs-trait-intoiterator), [Bài 145–148](#bài-145-implementing-trait-intoiterator-for-a-custom-type-part-1)).

| `for x in EXPR` | `into_iter()` nhận | Tiêu thụ? | Biến cần |
|---|---|---|---|
| `it` | `it` (move) | ✅ | Không cần `mut` |
| `&mut it` | `&mut it` | ❌ (nhưng tiến tới cuối) | `let mut` |
| `&it` | `&it` | ⛔ `E0277`: không phải iterator | |
| `it.by_ref()` | `&mut it` | ❌ | `let mut` |

### 5. `by_ref()`: lấy một phần rồi đi tiếp
```rust
let first = names(it.by_ref().take(1));   // ["Alice"]
let rest  = names(it);                    // ["Charlie", "Diana"]
```

🆚 **So với C:** iterator ≈ struct trạng thái truyền **bằng con trỏ** vào hàm `next(&state)`. Truyền theo giá trị (copy) thì bản gốc không tiến. Rust làm rõ điều này bằng move và `&mut`.

> 💡 **Embedded:** parser đọc **một phần** buffer UART (header) bằng `by_ref().take(1)`, rồi phần code khác đọc **tiếp** phần thân: `header = ["AT+A"]`, `body = ["AT+B", "AT+C"]`.

### 6. 💻 Code đầy đủ
📄 [projects/s19_141_iterate_by_value_ref/src/main.rs](../projects/s19_141_iterate_by_value_ref/src/main.rs) · chạy: `cargo run -q -p s19_141_iterate_by_value_ref`
```rust
//! Section 19 - Bài 141: Iterating over custom iterator by value, mutable and immutable borrow
//! Chạy: cargo run -q -p s19_141_iterate_by_value_ref
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug)]
struct Booking {
    date: String,
    guest_name: String,
}

impl Booking {
    fn new(date: &str, guest_name: &str) -> Self {
        Booking {
            date: date.to_string(),
            guest_name: guest_name.to_string(),
        }
    }
}

struct BookingOnDate<'a> {
    date: &'a str,
    all_bookings: &'a [Booking],
    index: usize,
}

impl<'a> BookingOnDate<'a> {
    fn new(date: &'a str, all_bookings: &'a [Booking]) -> Self {
        BookingOnDate {
            date,
            all_bookings,
            index: 0,
        }
    }
}

impl<'a> Iterator for BookingOnDate<'a> {
    type Item = &'a Booking;
    fn next(&mut self) -> Option<Self::Item> {
        while self.index < self.all_bookings.len() {
            let booking = &self.all_bookings[self.index];
            self.index += 1;
            if self.date == booking.date {
                return Some(booking);
            }
        }
        None
    }
}

fn names(it: impl Iterator<Item = impl std::ops::Deref<Target = Booking>>) -> Vec<String> {
    it.map(|b| b.guest_name.clone()).collect()
}

#[allow(clippy::match_single_binding)] // cố ý viết dạng desugar của for
fn main() {
    let all = vec![
        Booking::new("2024-08-24", "Alice"),
        Booking::new("2024-08-25", "Bob"),
        Booking::new("2024-08-24", "Charlie"),
        Booking::new("2024-08-24", "Diana"),
    ];

    // ── 1. Theo giá trị: vòng for TIÊU THỤ iterator ─────────────────
    let bookings = BookingOnDate::new("2024-08-24", &all); // binding KHÔNG mut
    for b in bookings {
        println!("[1] {}", b.guest_name);
    }
    // println!("{}", bookings.date);
    //     ⛔ error[E0382]: borrow of moved value: `bookings`
    //        `bookings` moved due to this implicit call to `.into_iter()`
    // bookings.next();   (binding không mut)
    //     ⛔ error[E0596]: cannot borrow `bookings` as mutable, as it is not declared as mutable

    // ── 2. Vì sao for chạy được trên binding KHÔNG mut? Dạng "bóc vỏ": ─
    let bookings = BookingOnDate::new("2024-08-24", &all);
    match IntoIterator::into_iter(bookings) {
        mut iter => loop {
            // giá trị được MOVE vào biến mới `mut iter`
            match Iterator::next(&mut iter) {
                None => break,
                Some(b) => println!("[2] (desugar) {}", b.guest_name),
            }
        },
    }

    // ── 3. Theo &mut: iterator KHÔNG bị tiêu thụ ────────────────────
    let mut bookings = BookingOnDate::new("2024-08-24", &all);
    for b in &mut bookings {
        // impl<I: Iterator> Iterator for &mut I
        println!("[3] lần 1: {}", b.guest_name);
    }
    println!(
        "[3] bookings vẫn dùng được: date = {}, index = {}",
        bookings.date, bookings.index
    );
    let again = names(&mut bookings);
    println!("[3] lần 2 → {again:?} (index đã ở cuối nên không còn gì)");

    // ── 4. Theo & : không được ──────────────────────────────────────
    // for b in &bookings { }
    //     ⛔ error[E0277]: `&BookingOnDate<'_>` is not an iterator
    //        note: required for `&BookingOnDate<'_>` to implement `IntoIterator`
    //   → next() cần &mut self để cập nhật index

    // ── 5. by_ref(): mượn iterator, lấy một phần rồi đi tiếp ─────────
    let mut it = BookingOnDate::new("2024-08-24", &all);
    let first = names(it.by_ref().take(1));
    let rest = names(it);
    println!("[5] by_ref().take(1) → {first:?}, phần còn lại → {rest:?}");

    // ── 6. Embedded: parser đọc dở buffer UART rồi đọc tiếp ──────────
    let rx = b"AT+A\nAT+B\nAT+C\n";
    let mut lines = rx.split(|&c| c == b'\n').filter(|l| !l.is_empty());
    let header: Vec<_> = lines.by_ref().take(1).collect();
    let body: Vec<_> = lines.collect();
    println!(
        "[6] header = {:?}, body = {:?}",
        header
            .iter()
            .map(|l| String::from_utf8_lossy(l))
            .collect::<Vec<_>>(),
        body.iter()
            .map(|l| String::from_utf8_lossy(l))
            .collect::<Vec<_>>()
    );
}
```
**Output:**
```
[1] Alice
[1] Charlie
[1] Diana
[2] (desugar) Alice
[2] (desugar) Charlie
[2] (desugar) Diana
[3] lần 1: Alice
[3] lần 1: Charlie
[3] lần 1: Diana
[3] bookings vẫn dùng được: date = 2024-08-24, index = 4
[3] lần 2 → [] (index đã ở cuối nên không còn gì)
[5] by_ref().take(1) → ["Alice"], phần còn lại → ["Charlie", "Diana"]
[6] header = ["AT+A"], body = ["AT+B", "AT+C"]
```

### ❓ Quiz
**Câu 1.** `for b in it` (it không mut) có chạy không?  A. Có, vì giá trị bị move vào `mut iter`  B. Không
**Câu 2.** Sau `for b in &mut it`, lặp lại lần nữa thì sao?  A. Lặp lại từ đầu  B. Rỗng, iterator đã ở cuối
**Câu 3.** `for b in &it`?  A. OK  B. `E0277`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Dạng desugar |
| 2 | **B** | Đã chạy thử |
| 3 | **B** | `next` cần `&mut` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Theo giá trị | `for` move iterator vào `mut iter` → tiêu thụ |
| `&mut it` / `by_ref()` | Mượn, giữ iterator nhưng nó vẫn tiến |
| `&it` | Không được, vì `next` cần `&mut` |

> 🔑 **Ý quan trọng nhất:** iterator **có trạng thái**. Muốn giữ lại thì cho mượn `&mut`, và nhớ rằng nó vẫn tiến tới cuối.

---

## Bài 142: Creating a custom iterator: Refactoring 'next' method

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng `iter()`, `iter_mut()`, `into_iter()` trên collection
- Viết lại `next()` gọn bằng `slice::Iter` + `find()`
- Hiểu tham số `&&T` trong closure của `find`

### 1. `iter()` / `iter_mut()` / `into_iter()`
| Method | Trả | Collection |
|---|---|---|
| `arr[..2].iter()` | `&String` (chỉ 2 phần tử) | Còn nguyên |
| `arr.iter_mut()` | `&mut String` (sửa tại chỗ: thêm `"_EN"`) | Còn, cần `mut` |
| `arr.into_iter()` | `String` (sở hữu) | **Bị move**: dùng sau → `E0382` (`arr` moved due to this method call) |

`iter()` trả về **`std::slice::Iter<'a, T>`**, còn `iter_mut()` trả về **`std::slice::IterMut<'a, T>`**: đó là các **struct implement `Iterator`** (tài liệu: primitive slice).

### 2. ⭐ `next()` gọn hơn với `find`
```rust
struct BookingOnDate<'a> {
    date: &'a str,
    booking_iter: std::slice::Iter<'a, Booking>,   // thay cho index
}
fn new(date: &'a str, all_bookings: &'a Vec<Booking>) -> Self {
    Self { date, booking_iter: all_bookings.iter() }
}
fn next(&mut self) -> Option<Self::Item> {
    self.booking_iter.find(|booking| booking.date == self.date)
}
```
- **`find(pred)`**: chạy tới phần tử **khớp đầu tiên** thì **dừng** (short-circuit), trả `Some(phần tử)`, hoặc `None` nếu hết.
- `slice::Iter` **tự nhớ vị trí**, nên lần gọi `next()` sau, `find` **đi tiếp** từ sau phần tử vừa tìm được. Không cần trường `index`.
- Closure vừa đọc `self.date` trong khi `self.booking_iter` đang bị mượn `&mut`, mà vẫn compile được. Lý do: từ Rust 2021, closure chỉ **chụp đúng field `self.date`** (disjoint capture), không chụp cả `self`.

### 3. `&&T`: vì sao 2 dấu `*`?
`find` truyền vào closure **tham chiếu tới Item**. Với `iter()`, Item đã là `&i32`, nên tham số là `&&i32`:
```rust
[1, 2, -1, 4].iter().find(|x| **x < 0)        // Some(-1)
[1, 2, -1, 4].iter().find(|&&x| x < 0)        // pattern bóc 2 lớp
[1, 2, -1, 4].iter().copied().find(|x| *x < 0) // copied(): &i32 → i32, chỉ còn 1 lớp
[1, 2, -1, 4].iter().find(|x| *x < 0)
// ⛔ error[E0308]: mismatched types — help: consider dereferencing the borrow
```
Với struct thì không cần lo: `booking.date` **tự deref** qua mọi lớp `&`.

### 4. Bổ sung: bỏ hẳn struct
```rust
fn bookings_on<'a>(all: &'a [Booking], date: &'a str) -> impl Iterator<Item = &'a Booking> + 'a {
    all.iter().filter(move |b| b.date == date)
}
```
| | `find` trong `next()` | `filter` |
|---|---|---|
| Cần struct riêng | Có | Không |
| Dùng khi | Iterator có thêm logic hoặc trạng thái riêng | Chỉ cần lọc |

🆚 **So với C:** duyệt con trỏ kèm callback điều kiện: `const Booking *find(const Booking *p, const Booking *end, bool (*pred)(const Booking*))`. Rust dùng closure, nên chụp được `date` mà không cần `void *ctx`.

> 💡 **Embedded:**
> - `rx_buf.iter().position(|&b| b == b'\n')` → vị trí kết thúc frame (`Some(7)`).
> - `devices.iter().find(|&&(addr, _)| addr == 0x76)` → tìm thiết bị I2C trong bảng (`BME280`).

### 5. 💻 Code đầy đủ
📄 [projects/s19_142_refactor_next/src/main.rs](../projects/s19_142_refactor_next/src/main.rs) · chạy: `cargo run -q -p s19_142_refactor_next`
```rust
//! Section 19 - Bài 142: Creating a custom iterator: Refactoring 'next' method
//! Chạy: cargo run -q -p s19_142_refactor_next
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug)]
struct Booking {
    date: String,
    guest_name: String,
}

impl Booking {
    fn new(date: &str, guest_name: &str) -> Self {
        Booking {
            date: date.to_string(),
            guest_name: guest_name.to_string(),
        }
    }
}

// ── Phần B: next() gọn lại — iterator chuẩn giữ luôn trạng thái ──────
struct BookingOnDate<'a> {
    date: &'a str,
    booking_iter: std::slice::Iter<'a, Booking>, // thay cho index
}

impl<'a> BookingOnDate<'a> {
    #[allow(clippy::ptr_arg)] // giữ &Vec như bài giảng (&[Booking] tổng quát hơn)
    fn new(date: &'a str, all_bookings: &'a Vec<Booking>) -> Self {
        Self {
            date,
            booking_iter: all_bookings.iter(),
        }
    }
}

impl<'a> Iterator for BookingOnDate<'a> {
    type Item = &'a Booking;
    fn next(&mut self) -> Option<Self::Item> {
        // find: dừng ở phần tử khớp ĐẦU TIÊN; lần gọi sau đi tiếp từ đó
        self.booking_iter.find(|booking| booking.date == self.date)
    }
}

/// Bổ sung: bỏ hẳn struct — trả về iterator dựng từ filter
fn bookings_on<'a>(all: &'a [Booking], date: &'a str) -> impl Iterator<Item = &'a Booking> + 'a {
    all.iter().filter(move |b| b.date == date)
}

fn main() {
    // ── Phần A: iter / iter_mut / into_iter trên mảng String ─────────
    let mut arr = [
        String::from("UART"),
        String::from("SPI"),
        String::from("I2C"),
    ];
    let iterate_by_immutable_borrow = arr[..2].iter(); // chỉ 2 phần tử đầu, &String
    for s in iterate_by_immutable_borrow {
        print!("[A] {s} ");
    }
    println!("· arr còn: {arr:?}");
    for s in arr.iter_mut() {
        s.push_str("_EN"); // &mut String → sửa tại chỗ
    }
    println!("[A] sau iter_mut: {arr:?}");
    for s in arr.into_iter() {
        print!("[A] sở hữu {s} ");
    }
    println!();
    // println!("{arr:?}");
    //     ⛔ error[E0382]: borrow of moved value: `arr`   (`arr` moved due to this method call)

    // find: closure nhận &&i32 (Item = &i32, find thêm 1 lớp &)
    let ret = [1, 2, -1, 4].iter().find(|x| **x < 0);
    let ret2 = [1, 2, -1, 4].iter().find(|&&x| x < 0); // pattern bóc 2 lớp
    println!("[A] find(**x < 0) = {ret:?}, find(|&&x| x < 0) = {ret2:?}");
    // [1, 2, -1, 4].iter().find(|x| *x < 0)
    //     ⛔ error[E0308]: mismatched types — help: consider dereferencing the borrow
    let copied = [1, 2, -1, 4].iter().copied().find(|x| *x < 0); // copied(): &i32 → i32
    println!("[A] .copied().find(*x < 0) = {copied:?}");

    // ── Phần B ──────────────────────────────────────────────────────
    let all_bookings = vec![
        Booking::new("2024-08-24", "Alice"),
        Booking::new("2024-08-25", "Bob"),
        Booking::new("2024-08-24", "Charlie"),
        Booking::new("2024-08-25", "Diana"),
    ];
    for date in ["2024-08-24", "2024-08-25"] {
        let names: Vec<&str> = BookingOnDate::new(date, &all_bookings)
            .map(|b| b.guest_name.as_str())
            .collect();
        println!("[B] {date}: {names:?}");
    }
    let idiomatic: Vec<&str> = bookings_on(&all_bookings, "2024-08-25")
        .map(|b| b.guest_name.as_str())
        .collect();
    println!("[B] bookings_on (filter) 2024-08-25: {idiomatic:?}");

    // ── Embedded: tìm cuối frame & tìm thiết bị ─────────────────────
    let rx_buf = b"TEMP=25\nHUM";
    let end = rx_buf.iter().position(|&b| b == b'\n');
    let devices = [(0x48u8, "TMP117"), (0x76, "BME280"), (0x3C, "SSD1306")];
    let dev = devices.iter().find(|&&(addr, _)| addr == 0x76);
    println!("[C] '\\n' ở vị trí {end:?} · thiết bị 0x76 = {dev:?}");
}
```
**Output:**
```
[A] UART [A] SPI · arr còn: ["UART", "SPI", "I2C"]
[A] sau iter_mut: ["UART_EN", "SPI_EN", "I2C_EN"]
[A] sở hữu UART_EN [A] sở hữu SPI_EN [A] sở hữu I2C_EN 
[A] find(**x < 0) = Some(-1), find(|&&x| x < 0) = Some(-1)
[A] .copied().find(*x < 0) = Some(-1)
[B] 2024-08-24: ["Alice", "Charlie"]
[B] 2024-08-25: ["Bob", "Diana"]
[B] bookings_on (filter) 2024-08-25: ["Bob", "Diana"]
[C] '\n' ở vị trí Some(7) · thiết bị 0x76 = Some((118, "BME280"))
```

### ❓ Quiz
**Câu 1.** `[1, -1].iter().find(|x| *x < 0)`?  A. OK  B. `E0308`, cần `**x` hoặc `|&&x|`
**Câu 2.** Vì sao không cần `index` nữa?  A. `slice::Iter` tự nhớ vị trí  B. `find` luôn tìm từ đầu
**Câu 3.** `iter()` của slice trả struct gì?  A. `std::slice::Iter`  B. `Vec`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Đã chạy thử |
| 2 | **A** | |
| 3 | **A** | |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| 3 method | `iter` &T · `iter_mut` &mut T · `into_iter` T (tiêu thụ) |
| `find` | Dừng ở phần tử khớp đầu tiên · closure nhận `&Item` |
| Refactor | Giữ `slice::Iter` trong struct, `next` = `find(..)` |

> 🔑 **Ý quan trọng nhất:** đừng tự quản lý index. Hãy **giữ một iterator chuẩn** trong struct và gọi method của nó.

---

## Bài 143: Exercise: Priority iterator

> Slide: `rust-part-2-...pdf` trang 261–264.

### 1. Đề bài
To-do list, mỗi task có mức ưu tiên **High / Medium / Low**. Dùng code có sẵn: `enum Priority`, `struct Task { name, priority }` và iterator **`PriorityIterator`**. Hãy implement `Iterator` để vòng `for` trả các task theo thứ tự **High → Medium → Low**, và **giữ thứ tự gốc trong cùng một mức**.

Dữ liệu (theo sơ đồ slide trang 264):
```
Task-1 High · Task-2 Low · Task-3 Medium · Task-4 High · Task-5 High · Task-6 Low
→ mong đợi: Task-1, Task-4, Task-5 | Task-3 | Task-2, Task-6
```
Mức bắt đầu cấu hình được: bắt đầu từ **Medium** thì chỉ ra Medium rồi Low.

### 2. Gợi ý (slide trang 262)
1. Khi tạo iterator: `current_priority` = mức **cao nhất** (High).
2. Mỗi lần `next()`: tìm trong các task **còn lại** (từ vị trí đã lưu) một task có `priority == current_priority`.
3. Tìm thấy thì trả task đó và **cập nhật vị trí**.
4. Hết task ở mức này thì **hạ mức** (High → Medium → Low) và **quét lại từ đầu**.
5. Hết Low thì trả `None`.

```
start=High:   [T1 H][T2 L][T3 M][T4 H][T5 H][T6 L]  → T1, T4, T5
start=Medium: quét lại từ đầu                      → T3
start=Low:    quét lại từ đầu                      → T2, T6 → None
```

Lời giải của giảng viên và các biến thể ở [Bài 144](#bài-144-solution-priority-iterator-lời-giải-của-giảng-viên).

---

## Bài 144: Solution: Priority iterator (lời giải của giảng viên)

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Giải bài 143 bằng hàm thường với `position()` trên sub-slice, rồi đóng gói thành iterator
- Hiểu phép tính index `index += pos + 1`
- So sánh với cách idiomatic `derive(Ord)` + `sort_by_key`

### 1. Bước 1: hàm thường với `position()`
**`position(pred)`** → `Option<usize>`: chỉ số của phần tử khớp **đầu tiên**, dừng sớm.
```rust
fn execute_task_by_priority(all_tasks: &[Task], start_priority: Priority) {
    let mut index = 0;
    let mut current_priority = start_priority;
    loop {
        if let Some(pos) = all_tasks[index..].iter().position(|task| task.priority == current_priority) {
            index += pos + 1;
            execute_task(&all_tasks[index - 1]);
        } else {
            current_priority = match current_priority {
                Priority::High => Priority::Medium,
                Priority::Medium => Priority::Low,
                Priority::Low => break,
            };
            index = 0;
        }
    }
}
```
⭐ **`pos` là vị trí tính TỪ `index`** (trong sub-slice `all_tasks[index..]`), không phải từ đầu mảng:

| Bước | index | Sub-slice | pos (High) | index mới = index + pos + 1 | Task |
|---|---|---|---|---|---|
| 1 | 0 | T1..T6 | 0 | 1 | `all_tasks[0]` = T1 |
| 2 | 1 | T2..T6 | 2 (T4) | 4 | `all_tasks[3]` = T4 |
| 3 | 4 | T5, T6 | 0 | 5 | `all_tasks[4]` = T5 |
| 4 | 5 | T6 | `None` | hạ xuống Medium, index = 0 | |

**Bug của giảng viên:** lúc đầu in `all_tasks[pos]` (vị trí **tương đối**) thay vì `all_tasks[index - 1]`. Chạy lại bug này cho output **sai** (đã chạy thử):
```
Executing Task-1 (Priority: High)   [pos = 0, index = 1]
Executing Task-3 (Priority: Medium)   [pos = 2, index = 4]
Executing Task-1 (Priority: High)   [pos = 0, index = 5]
Executing Task-3 (Priority: Medium)   [pos = 2, index = 3]
Executing Task-2 (Priority: Low)   [pos = 1, index = 2]
Executing Task-4 (Priority: High)   [pos = 3, index = 6]
```
→ in ra lặp `Task-1`, `Task-3`... và lẫn lộn các mức.

`Priority` cần `#[derive(PartialEq)]` để so sánh bằng `==`. Code mẫu derive thêm `Clone, Copy` để gán lại `current_priority` thoải mái.

### 2. Bước 2: đóng gói thành iterator
```rust
struct PriorityIterator<'a> { tasks: &'a [Task], current_priority: Priority, index: usize }

impl<'a> Iterator for PriorityIterator<'a> {
    type Item = &'a Task;
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(pos) = self.tasks[self.index..].iter().position(|t| t.priority == self.current_priority) {
                self.index += pos + 1;
                return Some(&self.tasks[self.index - 1]);
            } else {
                self.current_priority = match self.current_priority {
                    Priority::High => Priority::Medium,
                    Priority::Medium => Priority::Low,
                    Priority::Low => return None,
                };
                self.index = 0;
            }
        }
    }
}
```
**Cần `loop`:** sau khi hạ mức thì phải **tìm tiếp ngay** trong cùng lần gọi `next()`, nếu không sẽ trả về mà không có task nào.

Lỗi giảng viên gặp:
| Lỗi | Sửa |
|---|---|
| `index: u32` → `error[E0277]: the type '[Task]' cannot be indexed by 'u32'` | Index phải là `usize` |
| `expected '&Task', found 'Task'` | Thêm `&` trước `self.tasks[...]` |
| `match` arms have incompatible types (`None` và `Priority`) | `Priority::Low => return None` |

### 3. Kết quả thật
```
[1] execute_task_by_priority(High):
    Executing Task-1 (Priority: High)
    Executing Task-4 (Priority: High)
    Executing Task-5 (Priority: High)
    Executing Task-3 (Priority: Medium)
    Executing Task-2 (Priority: Low)
    Executing Task-6 (Priority: Low)
[2] for task in PriorityIterator::new(&all_tasks, High):
    Executing Task-1 (Priority: High)
    Executing Task-4 (Priority: High)
    Executing Task-5 (Priority: High)
    Executing Task-3 (Priority: Medium)
    Executing Task-2 (Priority: Low)
    Executing Task-6 (Priority: Low)
[3] bắt đầu từ Medium:
    Executing Task-3 (Priority: Medium)
    Executing Task-2 (Priority: Low)
    Executing Task-6 (Priority: Low)
[4] iterator kết hợp adaptor: .take(2) → ["Task-1", "Task-4"]
[5] bổ sung — derive Ord + sort_by_key: ["Task-1", "Task-4", "Task-5", "Task-3", "Task-2", "Task-6"]
```
**Test** (thứ tự, ổn định trong cùng mức, bắt đầu từ Medium, danh sách rỗng, so với `sort`):
```
running 4 tests
test tests::empty_list_returns_none ... ok
test tests::high_to_low_and_stable_within_level ... ok
test tests::idiomatic_sort_gives_same_order ... ok
test tests::start_at_medium_skips_high ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### 4. Hàm vs iterator, và cách idiomatic (bổ sung)
| | Hàm `execute_task_by_priority` | `PriorityIterator` |
|---|---|---|
| Làm gì với task | **Cố định** (gọi `execute_task`) | Người dùng quyết định |
| Kết hợp được | Không | `.take(2)`, `.filter()`, `.map()`... (`take(2)` → Task-1, Task-4) |

**Cách idiomatic:** `#[derive(PartialOrd, Ord)]` cho enum (thứ tự khai báo: `High < Medium < Low`), rồi `tasks.sort_by_key(|t| t.priority)`. **Sort ổn định**, nên trong cùng mức giữ nguyên thứ tự cũ. Kết quả giống hệt iterator (có test).

Độ phức tạp: mỗi lần `next()` quét O(n) → tổng khoảng O(3n) với 3 mức. Hoàn toàn ổn.

> 💡 **Embedded:** đây là **ready list nhiều mức ưu tiên** của RTOS: luôn lấy task mức cao nhất trước, cùng mức thì theo thứ tự (FIFO). RTOS thật như FreeRTOS dùng **mảng danh sách theo mức + bitmap** để tìm mức cao nhất có task trong O(1) (lệnh `CLZ` trên Cortex-M). Cũng áp dụng cho **hàng đợi công việc trì hoãn** của ngắt (deferred work).

### 5. 💻 Code đầy đủ
📄 [exercises/s19_143_priority_iterator/src/main.rs](../exercises/s19_143_priority_iterator/src/main.rs) · chạy: `cargo run -q -p s19_143_priority_iterator` · test: `cargo test -p s19_143_priority_iterator`
```rust
//! Section 19 - Bài 143–144: Exercise — Priority iterator
//! Chạy:      cargo run -q -p s19_143_priority_iterator
//! Chạy test: cargo test -p s19_143_priority_iterator

#[derive(Debug, PartialEq, Clone, Copy)]
enum Priority {
    High,
    Medium,
    Low,
}

#[derive(Debug)]
struct Task {
    name: String,
    priority: Priority,
}

impl Task {
    fn new(name: &str, priority: Priority) -> Self {
        Task {
            name: name.to_string(),
            priority,
        }
    }
}

fn execute_task(task: &Task) {
    println!(
        "    Executing {} (Priority: {:?})",
        task.name, task.priority
    );
}

// ── Bước 1 (giảng viên): hàm thường dùng position() trên sub-slice ──
fn execute_task_by_priority(all_tasks: &[Task], start_priority: Priority) {
    let mut index = 0;
    let mut current_priority = start_priority;
    loop {
        if let Some(pos) = all_tasks[index..]
            .iter()
            .position(|task| task.priority == current_priority)
        {
            index += pos + 1; // pos tính TỪ index → cộng dồn, +1 để lần sau bỏ qua task vừa lấy
            execute_task(&all_tasks[index - 1]);
        } else {
            current_priority = match current_priority {
                Priority::High => Priority::Medium,
                Priority::Medium => Priority::Low,
                Priority::Low => break,
            };
            index = 0; // mức mới → quét lại từ đầu
        }
    }
}

// ── Bước 2 (giảng viên): đóng gói thành iterator ────────────────────
struct PriorityIterator<'a> {
    tasks: &'a [Task],
    current_priority: Priority,
    index: usize, // u32 → ⛔ error[E0277]: the type `[Task]` cannot be indexed by `u32`
}

impl<'a> PriorityIterator<'a> {
    fn new(tasks: &'a [Task], start_priority: Priority) -> Self {
        PriorityIterator {
            tasks,
            current_priority: start_priority,
            index: 0,
        }
    }
}

impl<'a> Iterator for PriorityIterator<'a> {
    type Item = &'a Task;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(pos) = self.tasks[self.index..]
                .iter()
                .position(|t| t.priority == self.current_priority)
            {
                self.index += pos + 1;
                return Some(&self.tasks[self.index - 1]); // thiếu & → expected `&Task`, found `Task`
            } else {
                self.current_priority = match self.current_priority {
                    Priority::High => Priority::Medium,
                    Priority::Medium => Priority::Low,
                    Priority::Low => return None, // `None` trần → match arms have incompatible types
                };
                self.index = 0;
            }
        }
    }
}

// ── Bổ sung: cách idiomatic ─────────────────────────────────────────
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum Prio {
    High, // khai báo trước → nhỏ hơn → đứng trước khi sort
    Medium,
    Low,
}

fn sorted_names(mut tasks: Vec<(&str, Prio)>) -> Vec<&str> {
    tasks.sort_by_key(|t| t.1); // sort ỔN ĐỊNH: cùng mức giữ thứ tự cũ
    tasks.into_iter().map(|t| t.0).collect()
}

fn sample() -> Vec<Task> {
    vec![
        Task::new("Task-1", Priority::High),
        Task::new("Task-2", Priority::Low),
        Task::new("Task-3", Priority::Medium),
        Task::new("Task-4", Priority::High),
        Task::new("Task-5", Priority::High),
        Task::new("Task-6", Priority::Low),
    ]
}

fn main() {
    let all_tasks = sample();

    println!("[1] execute_task_by_priority(High):");
    execute_task_by_priority(&all_tasks, Priority::High);

    println!("[2] for task in PriorityIterator::new(&all_tasks, High):");
    let prioritized_tasks = PriorityIterator::new(&all_tasks, Priority::High);
    for task in prioritized_tasks {
        execute_task(task);
    }

    println!("[3] bắt đầu từ Medium:");
    for task in PriorityIterator::new(&all_tasks, Priority::Medium) {
        execute_task(task);
    }

    let top2: Vec<&str> = PriorityIterator::new(&all_tasks, Priority::High)
        .take(2)
        .map(|t| t.name.as_str())
        .collect();
    println!("[4] iterator kết hợp adaptor: .take(2) → {top2:?}");

    let idiomatic = sorted_names(vec![
        ("Task-1", Prio::High),
        ("Task-2", Prio::Low),
        ("Task-3", Prio::Medium),
        ("Task-4", Prio::High),
        ("Task-5", Prio::High),
        ("Task-6", Prio::Low),
    ]);
    println!("[5] bổ sung — derive Ord + sort_by_key: {idiomatic:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(start: Priority) -> Vec<String> {
        let tasks = sample();
        PriorityIterator::new(&tasks, start)
            .map(|t| t.name.clone())
            .collect()
    }

    #[test]
    fn high_to_low_and_stable_within_level() {
        assert_eq!(
            vec!["Task-1", "Task-4", "Task-5", "Task-3", "Task-2", "Task-6"],
            order(Priority::High)
        );
    }

    #[test]
    fn start_at_medium_skips_high() {
        assert_eq!(vec!["Task-3", "Task-2", "Task-6"], order(Priority::Medium));
    }

    #[test]
    fn empty_list_returns_none() {
        let empty: Vec<Task> = vec![];
        assert!(
            PriorityIterator::new(&empty, Priority::High)
                .next()
                .is_none()
        );
    }

    #[test]
    fn idiomatic_sort_gives_same_order() {
        let a = sorted_names(vec![
            ("Task-1", Prio::High),
            ("Task-2", Prio::Low),
            ("Task-3", Prio::Medium),
            ("Task-4", Prio::High),
            ("Task-5", Prio::High),
            ("Task-6", Prio::Low),
        ]);
        assert_eq!(order(Priority::High), a);
    }
}
```

### ❓ Quiz
**Câu 1.** `pos` từ `all_tasks[index..].position(..)` tính từ đâu?  A. Đầu mảng  B. Từ `index`
**Câu 2.** Vì sao `next()` cần `loop`?  A. Sau khi hạ mức phải tìm tiếp ngay  B. Cho đẹp
**Câu 3.** `derive(Ord)` cho `enum { High, Medium, Low }` xếp thế nào?  A. High < Medium < Low (theo thứ tự khai báo)  B. Theo tên

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Bảng lần theo ở trên |
| 2 | **A** | |
| 3 | **A** | |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `position` | `Option<usize>` của phần tử khớp đầu tiên · trên sub-slice thì là vị trí **tương đối** |
| Index | `index += pos + 1`, phần tử là `[index - 1]` |
| Iterator | Đóng gói trạng thái (mức + index), kết hợp được với adaptor |
| Idiomatic | `derive(Ord)` + `sort_by_key` (ổn định) |

> 🔑 **Ý quan trọng nhất:** đóng gói thuật toán duyệt vào iterator thì người dùng **tự quyết** làm gì với từng phần tử.

---

## Bài 145: Implementing Trait 'IntoIterator' for a custom type Part-1

> Slide: `rust-part-2-...pdf` trang 265–270.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu lợi ích của việc implement `IntoIterator` cho kiểu của mình
- Nắm đề bài `CarCollection` (lọc theo khoảng giá) và lỗi khi chưa có impl
- Có kế hoạch 3 impl giống `Vec`

### 1. Nhắc lại
- `Iterator`: "kiểu này **sinh** giá trị thế nào?" → `next()`.
- `IntoIterator`: "kiểu này **biến thành** iterator thế nào?" → `into_iter()`, trả về một kiểu implement `Iterator`.

**Lợi ích khi implement `IntoIterator`** (slide trang 268):
1. Dùng **trực tiếp trong `for`**.
2. **Linh hoạt**: theo giá trị, `&`, `&mut`.
3. Dùng được **adaptor** (`map`, `filter`, `fold`...).
4. **Đúng thói quen** Rust.

**2 bước** (slide trang 269):
1. Có một iterator (chưa có thì tự implement `Iterator`).
2. Implement `IntoIterator` cho kiểu của bạn, chỉ ra cách đổi sang iterator đó.

### 2. Đề bài: duyệt bộ sưu tập xe theo khoảng giá (slide trang 270)
```rust
struct Car { make: String, model: String, price: u32 }
struct CarCollection { cars: Vec<Car>, price_range: (u32, u32) }
```
Yêu cầu: implement `IntoIterator` cho `CarCollection` ở **cả 3 dạng**. Iterator chỉ trả **các xe có giá trong khoảng**.
```rust
let car_collection_1 = CarCollection::new(cars, (8000, 10000));
for car in car_collection_1 { println!("{car:?}"); }     // theo giá trị
for car in &car_collection_2 { .. }                       // đọc
for car in &mut car_collection_2 { .. }                   // sửa (cần let mut)
```
Khi **chưa** có impl:
```
error[E0277]: `CarCollection` is not an iterator
   help: the trait `Iterator` is not implemented for `CarCollection`
   = note: required for `CarCollection` to implement `IntoIterator`
error[E0277]: `&CarCollection` is not an iterator
```

### 3. Kế hoạch: 3 impl, giống hệt `Vec`
| Impl | `Item` | `IntoIter` (iterator riêng) | Vec dùng |
|---|---|---|---|
| `IntoIterator for CarCollection` | `Car` | `CarPriceRangeIteratorByValue` | `vec::IntoIter<T>` |
| `IntoIterator for &'a CarCollection` | `&'a Car` | `CarPriceRangeIteratorByRef<'a>` | `slice::Iter<'a, T>` |
| `IntoIterator for &'a mut CarCollection` | `&'a mut Car` | `CarPriceRangeIteratorByMutRef<'a>` | `slice::IterMut<'a, T>` |

> 💡 **Embedded:** một kiểu buffer mẫu cảm biến chỉ cho duyệt các mẫu **trong khoảng hợp lệ**: theo giá trị (drain gửi đi), `&` (đọc để hiển thị), `&mut` (hiệu chỉnh offset tại chỗ).

Code sẽ hoàn thiện qua [Bài 146](#bài-146-implementing-trait-intoiterator-for-a-custom-type-part-2), [147](#bài-147-implementing-trait-intoiterator-for-a-custom-type-part-3), [148](#bài-148-implementing-trait-intoiterator-for-a-custom-type-part-4-lời-giải).

---

## Bài 146: Implementing Trait 'IntoIterator' for a custom type Part-2

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Viết khung (skeleton) cho 3 impl
- Hiểu `self` trong `into_iter` của từng impl, và vì sao bắt buộc phải có lifetime
- Dùng `todo!()` để khung compile được

### 1. Khung 3 impl
```rust
impl IntoIterator for CarCollection {
    type Item = Car;
    type IntoIter = /* ??? */;
    fn into_iter(self) -> Self::IntoIter { todo!() }     // self: CarCollection
}
impl<'a> IntoIterator for &'a CarCollection {
    type Item = &'a Car;
    type IntoIter = /* ??? */;
    fn into_iter(self) -> Self::IntoIter { todo!() }     // self: &CarCollection
}
impl<'a> IntoIterator for &'a mut CarCollection {
    type Item = &'a mut Car;
    type IntoIter = /* ??? */;
    fn into_iter(self) -> Self::IntoIter { todo!() }     // self: &mut CarCollection
}
```
| Impl cho | `self` trong `into_iter` | `Item` | Vòng `for` |
|---|---|---|---|
| `CarCollection` | `CarCollection` | `Car` | `for c in coll` |
| `&'a CarCollection` | `&CarCollection` | `&'a Car` | `for c in &coll` |
| `&'a mut CarCollection` | `&mut CarCollection` | `&'a mut Car` | `for c in &mut coll` |

- `IntoIterator` **không** định nghĩa cách lấy phần tử tiếp. Việc đó thuộc `Iterator`. Thông thường ta viết `Iterator` trước, giảng viên làm ngược lại để thấy khung trước.
- `IntoIter` **phải** implement `Iterator<Item = Self::Item>` (trait bound, [Bài 138](#bài-138-trait-iterator-vs-trait-intoiterator)).

### 2. Vì sao bắt buộc có lifetime?
```rust
impl IntoIterator for &CarCollection { type Item = &Car; ... }
// ⛔ error: missing lifetime in associated type
//    help: add a lifetime to the impl block and use it in the self type and associated type
```
`&Car` trả ra **mượn từ** collection. Compiler cần biết nó sống **bao lâu**: bằng đúng lifetime `'a` của `&'a CarCollection`.

### 3. `todo!()`: chỗ giữ tạm
- Compile được (kiểu của nó khớp với mọi kiểu trả về).
- Chạy tới thì **panic** với thông báo `not yet implemented` (đã chạy thử), kèm cảnh báo `unreachable statement` cho code phía sau.

---

## Bài 147: Implementing Trait 'IntoIterator' for a custom type Part-3

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hoàn thiện impl **theo giá trị** với `std::vec::IntoIter<Car>`
- Viết lại `next()` gọn bằng `find`
- Biết cách tạm loại code khỏi compile, và cảnh báo `unexpected cfg`

### 1. Iterator theo giá trị
```rust
struct CarPriceRangeIteratorByValue {
    remaining_cars: std::vec::IntoIter<Car>,   // SỞ HỮU các Car, move từng chiếc ra
    price_range: (u32, u32),
}

impl Iterator for CarPriceRangeIteratorByValue {
    type Item = Car;
    fn next(&mut self) -> Option<Self::Item> {
        while let Some(car) = self.remaining_cars.next() {
            if car.price >= self.price_range.0 && car.price <= self.price_range.1 {
                return Some(car);
            }
        }
        None
    }
}

impl IntoIterator for CarCollection {
    type Item = Car;
    type IntoIter = CarPriceRangeIteratorByValue;
    fn into_iter(self) -> Self::IntoIter {
        CarPriceRangeIteratorByValue { remaining_cars: self.cars.into_iter(), price_range: self.price_range }
    }
}
```
```
vec::IntoIter (sở hữu buffer)              slice::Iter (mượn)
[Car][Car][Car] ──next()──► Car (move ra)  [Car][Car][Car] ──next()──► &Car
   Vec gốc đã bị tiêu thụ                     Vec gốc vẫn còn
```

**Viết gọn bằng `find`:**
```rust
self.remaining_cars.find(|car| car.price >= self.price_range.0 && car.price <= self.price_range.1)
```
`car` là `&Car` (find thêm `&`). Field tự deref, viết `(*car).price` cũng được.

**Bổ sung: kiểm tra khoảng kiểu idiomatic** (Bài 36): `(lo..=hi).contains(&car.price)`. Code mẫu dùng cách này.
> 📝 Lint clippy `manual_range_contains` **không** bật với điều kiện của giảng viên (`car.price >= ... && car.price <= ...` là truy cập field). Lint chỉ bật khi so một **biến đơn giản** (`x >= 8000 && x <= 10000`), đã chạy thử.

### 2. Tạm loại code chưa xong khỏi compile
Giảng viên dùng `#[cfg(feature = "not_yet_ready")]` trên khối code chưa xong. Feature này không tồn tại nên khối bị **loại khỏi compile**. Rust bản hiện tại cảnh báo:
```
warning: unexpected `cfg` condition value: `not_yet_ready`
   = note: no expected values for `feature`
   = help: consider adding `not_yet_ready` as a feature in `Cargo.toml`
```
Đây là **check-cfg**: compiler kiểm tra tên trong `cfg` có thật không, để bắt lỗi gõ sai như `#[cfg(featrue = ...)]`. Muốn hết cảnh báo thì khai báo `[features] not_yet_ready = []` trong `Cargo.toml`, hoặc dùng comment hay `todo!()` ([Bài 146](#bài-146-implementing-trait-intoiterator-for-a-custom-type-part-2)).

### 3. Bài tập về nhà (lời giải ở [Bài 148](#bài-148-implementing-trait-intoiterator-for-a-custom-type-part-4-lời-giải))
Viết thêm 2 iterator dùng `slice::Iter<'a, Car>` và `slice::IterMut<'a, Car>`, kèm impl `IntoIterator` cho `&CarCollection` và `&mut CarCollection`.

Output theo giá trị (khoảng 8000..=10000): Vios 9000, Morning 8500, i10 10000. Đổi khoảng 11000..=13000 thì chỉ còn `["City"]`.

---

## Bài 148: Implementing Trait 'IntoIterator' for a custom type Part-4 (lời giải)

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Implement `IntoIterator` cho `&CarCollection` (theo giảng viên) và `&mut CarCollection` (lời giải bài tập)
- Hiểu toàn bộ đường đi của vòng `for` qua 3 impl

### 1. Theo `&` (giảng viên)
```rust
struct CarPriceRangeIteratorByRef<'a> {
    remaining_cars: std::slice::Iter<'a, Car>,    // mượn chỉ đọc
    price_range: (u32, u32),
}
impl<'a> Iterator for CarPriceRangeIteratorByRef<'a> {
    type Item = &'a Car;
    fn next(&mut self) -> Option<Self::Item> {
        self.remaining_cars.find(|car| car.price >= self.price_range.0 && car.price <= self.price_range.1)
    }
}
impl<'a> IntoIterator for &'a CarCollection {
    type Item = &'a Car;
    type IntoIter = CarPriceRangeIteratorByRef<'a>;
    fn into_iter(self) -> Self::IntoIter {              // self: &CarCollection
        CarPriceRangeIteratorByRef { remaining_cars: self.cars.iter(), price_range: self.price_range }
    }
}
```
- `'a` buộc mỗi `&Car` trả ra **không sống lâu hơn** collection.
- Trong `find`, `car` là `&&Car`, nhưng `car.price` tự deref (`(**car).price` cũng được).
- Closure đọc `self.price_range` trong khi `self.remaining_cars` đang bị mượn `&mut` vẫn được, nhờ closure chỉ chụp đúng field ([Bài 142](#bài-142-creating-a-custom-iterator-refactoring-next-method)).
- Dùng lại một collection đã bị vòng `for` theo giá trị tiêu thụ → `E0382` (borrow of moved value).

### 2. Theo `&mut` (lời giải bài tập về nhà, bổ sung)
```rust
struct CarPriceRangeIteratorByMutRef<'a> {
    remaining_cars: std::slice::IterMut<'a, Car>,
    price_range: (u32, u32),
}
impl<'a> Iterator for CarPriceRangeIteratorByMutRef<'a> {
    type Item = &'a mut Car;
    fn next(&mut self) -> Option<Self::Item> {
        let (lo, hi) = self.price_range;
        self.remaining_cars.find(|car| (lo..=hi).contains(&car.price))
    }
}
impl<'a> IntoIterator for &'a mut CarCollection {
    type Item = &'a mut Car;
    type IntoIter = CarPriceRangeIteratorByMutRef<'a>;
    fn into_iter(self) -> Self::IntoIter {
        CarPriceRangeIteratorByMutRef { remaining_cars: self.cars.iter_mut(), price_range: self.price_range }
    }
}
```
Dùng thử: giảm giá 5% các xe trong khoảng. Chỉ Vios, Morning, i10 bị đổi, City và Ranger giữ nguyên.

### 3. Toàn cảnh 3 đường đi
```
for car in  coll       ─► IntoIterator for CarCollection      ─► ByValue    (vec::IntoIter)    ─► Car
for car in &coll       ─► IntoIterator for &CarCollection     ─► ByRef      (slice::Iter)      ─► &Car
for car in &mut coll   ─► IntoIterator for &mut CarCollection ─► ByMutRef   (slice::IterMut)   ─► &mut Car
                                       └── rồi gọi next() lặp lại tới khi None
```
**Cách idiomatic (bổ sung):** không cần 3 struct, chỉ cần method trả `impl Iterator`:
```rust
fn in_range(&self) -> impl Iterator<Item = &Car> + '_ {
    let (lo, hi) = self.price_range;
    self.cars.iter().filter(move |c| (lo..=hi).contains(&c.price))
}
```

### 4. 💻 Code đầy đủ (Bài 145–148)
📄 [exercises/s19_145_into_iterator_cars/src/main.rs](../exercises/s19_145_into_iterator_cars/src/main.rs) · chạy: `cargo run -q -p s19_145_into_iterator_cars` · test: `cargo test -p s19_145_into_iterator_cars`
```rust
//! Section 19 - Bài 145–147: Implementing Trait 'IntoIterator' for a custom type (CarCollection)
//! Chạy:      cargo run -q -p s19_145_into_iterator_cars
//! Chạy test: cargo test -p s19_145_into_iterator_cars

#[derive(Debug)]
struct Car {
    make: String,
    model: String,
    price: u32,
}

impl Car {
    fn new(make: &str, model: &str, price: u32) -> Self {
        Car {
            make: make.to_string(),
            model: model.to_string(),
            price,
        }
    }
}

struct CarCollection {
    cars: Vec<Car>,
    price_range: (u32, u32),
}

impl CarCollection {
    fn new(cars: Vec<Car>, price_range: (u32, u32)) -> Self {
        CarCollection { cars, price_range }
    }
}

// ── Bài 147 (giảng viên): theo GIÁ TRỊ — vec::IntoIter sở hữu các Car ─
struct CarPriceRangeIteratorByValue {
    remaining_cars: std::vec::IntoIter<Car>,
    price_range: (u32, u32),
}

impl Iterator for CarPriceRangeIteratorByValue {
    type Item = Car;
    fn next(&mut self) -> Option<Self::Item> {
        // Bản đầu của giảng viên:
        //   while let Some(car) = self.remaining_cars.next() {
        //       if car.price >= self.price_range.0 && car.price <= self.price_range.1 { return Some(car); }
        //   }
        //   None
        // (clippy manual_range_contains khuyên dùng (lo..=hi).contains(&x))
        let (lo, hi) = self.price_range;
        self.remaining_cars
            .find(|car| (lo..=hi).contains(&car.price))
    }
}

impl IntoIterator for CarCollection {
    type Item = Car;
    type IntoIter = CarPriceRangeIteratorByValue;
    fn into_iter(self) -> Self::IntoIter {
        CarPriceRangeIteratorByValue {
            remaining_cars: self.cars.into_iter(),
            price_range: self.price_range,
        }
    }
}

// ── Bài 148 (giảng viên): &CarCollection — mượn chỉ đọc ──────────────────────
struct CarPriceRangeIteratorByRef<'a> {
    remaining_cars: std::slice::Iter<'a, Car>,
    price_range: (u32, u32),
}

impl<'a> Iterator for CarPriceRangeIteratorByRef<'a> {
    type Item = &'a Car;
    fn next(&mut self) -> Option<Self::Item> {
        let (lo, hi) = self.price_range;
        self.remaining_cars
            .find(|car| (lo..=hi).contains(&car.price))
    }
}

impl<'a> IntoIterator for &'a CarCollection {
    type Item = &'a Car;
    type IntoIter = CarPriceRangeIteratorByRef<'a>;
    fn into_iter(self) -> Self::IntoIter {
        CarPriceRangeIteratorByRef {
            remaining_cars: self.cars.iter(),
            price_range: self.price_range,
        }
    }
}

// ── Bài 148 — bài tập về nhà (lời giải, bổ sung): &mut CarCollection ───────────────────
struct CarPriceRangeIteratorByMutRef<'a> {
    remaining_cars: std::slice::IterMut<'a, Car>,
    price_range: (u32, u32),
}

impl<'a> Iterator for CarPriceRangeIteratorByMutRef<'a> {
    type Item = &'a mut Car;
    fn next(&mut self) -> Option<Self::Item> {
        let (lo, hi) = self.price_range;
        self.remaining_cars
            .find(|car| (lo..=hi).contains(&car.price))
    }
}

impl<'a> IntoIterator for &'a mut CarCollection {
    type Item = &'a mut Car;
    type IntoIter = CarPriceRangeIteratorByMutRef<'a>;
    fn into_iter(self) -> Self::IntoIter {
        CarPriceRangeIteratorByMutRef {
            remaining_cars: self.cars.iter_mut(),
            price_range: self.price_range,
        }
    }
}

fn sample_cars() -> Vec<Car> {
    vec![
        Car::new("Toyota", "Vios", 9_000),
        Car::new("Honda", "City", 12_000),
        Car::new("Kia", "Morning", 8_500),
        Car::new("Ford", "Ranger", 25_000),
        Car::new("Hyundai", "i10", 10_000),
    ]
}

fn main() {
    // Theo giá trị: tiêu thụ car_collection_1
    let car_collection_1 = CarCollection::new(sample_cars(), (8000, 10000));
    println!("[1] for car in car_collection_1 (8000..=10000, theo giá trị):");
    for car in car_collection_1 {
        println!("    {car:?}");
    }

    // Theo &: car_collection_2 vẫn còn
    let mut car_collection_2 = CarCollection::new(sample_cars(), (8000, 10000));
    println!("[2] for car in &car_collection_2:");
    for car in &car_collection_2 {
        println!("    {} {} – {}", car.make, car.model, car.price);
    }

    // Theo &mut: giảm giá 5% các xe trong khoảng
    for car in &mut car_collection_2 {
        car.price = car.price * 95 / 100;
    }
    println!("[3] sau khi giảm 5% qua &mut (toàn bộ danh sách):");
    for car in &car_collection_2.cars {
        println!("    {} {} – {}", car.make, car.model, car.price);
    }

    // Đổi khoảng giá → chỉ một kết quả
    let narrow = CarCollection::new(sample_cars(), (11_000, 13_000));
    let found: Vec<String> = narrow.into_iter().map(|c| c.model).collect();
    println!("[4] khoảng 11000..=13000 → {found:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn by_value_filters_range() {
        let c = CarCollection::new(sample_cars(), (8000, 10000));
        let models: Vec<String> = c.into_iter().map(|c| c.model).collect();
        assert_eq!(vec!["Vios", "Morning", "i10"], models);
    }

    #[test]
    fn by_ref_keeps_collection() {
        let c = CarCollection::new(sample_cars(), (20_000, 30_000));
        assert_eq!(1, (&c).into_iter().count());
        assert_eq!(5, c.cars.len());
    }

    #[test]
    fn by_mut_only_touches_cars_in_range() {
        let mut c = CarCollection::new(sample_cars(), (8000, 10000));
        for car in &mut c {
            car.price = 0;
        }
        let prices: Vec<u32> = c.cars.iter().map(|c| c.price).collect();
        assert_eq!(vec![0, 12_000, 0, 25_000, 0], prices);
    }
}
```
**Output:**
```
[1] for car in car_collection_1 (8000..=10000, theo giá trị):
    Car { make: "Toyota", model: "Vios", price: 9000 }
    Car { make: "Kia", model: "Morning", price: 8500 }
    Car { make: "Hyundai", model: "i10", price: 10000 }
[2] for car in &car_collection_2:
    Toyota Vios – 9000
    Kia Morning – 8500
    Hyundai i10 – 10000
[3] sau khi giảm 5% qua &mut (toàn bộ danh sách):
    Toyota Vios – 8550
    Honda City – 12000
    Kia Morning – 8075
    Ford Ranger – 25000
    Hyundai i10 – 9500
[4] khoảng 11000..=13000 → ["City"]
```
**Test** (3 dạng):
```
running 3 tests
test tests::by_ref_keeps_collection ... ok
test tests::by_value_filters_range ... ok
test tests::by_mut_only_touches_cars_in_range ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### ❓ Quiz
**Câu 1.** `&CarCollection` dùng iterator chuẩn nào bên trong?  A. `vec::IntoIter`  B. `slice::Iter`
**Câu 2.** Vì sao cần `'a` trong `Item = &'a Car`?  A. Để `&Car` không sống lâu hơn collection  B. Cho đẹp
**Câu 3.** Xe ngoài khoảng giá có bị sửa trong `for car in &mut coll` không?  A. Có  B. Không, iterator bỏ qua

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | |
| 2 | **A** | |
| 3 | **B** | Test `by_mut_only_touches_cars_in_range` |

### 📌 Tóm tắt (Bài 145–148)
| Chủ đề | Nhớ gì |
|---|---|
| 2 bước | Có iterator (`Iterator`) → implement `IntoIterator` cho collection |
| 3 dạng | `T` → `vec::IntoIter` · `&T` → `slice::Iter` · `&mut T` → `slice::IterMut` |
| Lọc | `find` trong `next()` · `(lo..=hi).contains(&x)` |
| Lifetime | Bắt buộc trên impl cho `&` / `&mut` |

> 🔑 **Ý quan trọng nhất:** implement đủ 3 dạng `IntoIterator` thì kiểu của bạn "cư xử" giống hệt `Vec` trong mọi vòng `for`.

---

## Bài 149: Iterator Methods

> Slide: `rust-part-2-...pdf` trang 277–279.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Phân biệt **adaptor** (lười) và **consumer** (tiêu thụ)
- Dùng `for_each` thay vòng index
- Thấy tận mắt tính lười của iterator

### 1. Hai loại method
| | Adaptor | Consumer |
|---|---|---|
| Làm gì | Biến iterator → **iterator mới** | Duyệt hết để **ra kết quả** |
| Ví dụ | `map`, `filter`, `skip`, `take`, `enumerate`, `zip` | `collect`, `sum`, `max`, `count`, `for_each`, `find` |
| Khi nào chạy | **Lười**: chỉ khi có consumer | Ngay lập tức |
| Trả về | Struct implement `Iterator` (`Map`, `Filter`...) | Giá trị (`Vec`, `i32`, `Option`...) |
| Dùng lại iterator sau đó | (vẫn là iterator) | ❌ đã tiêu thụ |

### 2. Vòng index → `for_each`
```rust
for i in 0..numbers.len() { numbers[i] = numbers[i] * numbers[i]; }   // dài, clippy: needless_range_loop
numbers.iter_mut().for_each(|number| *number *= *number);              // gọn
```
Giảng viên viết thiếu `*`:
```
numbers.iter_mut().for_each(|number| number *= number);
⛔ error[E0368]: binary assignment operation `*=` cannot be applied to type `&mut {integer}`
```
`number` là `&mut i32`, nên phải `*number`. Chỉ đọc thì `iter()` là đủ.

### 3. ⭐ Tính lười: thấy tận mắt
```rust
v.iter().map(|x| { println!("map {x}"); x * 2 });       // KHÔNG in gì
// warning: unused `Map` that must be used
//    = note: iterators are lazy and do nothing unless consumed
let d: Vec<i32> = v.iter().map(|x| { println!("map {x}"); x * 2 }).collect();   // giờ mới in
```
**Consumer dùng một lần là hết:**
```
let it = v.iter(); it.count(); it.count();
⛔ error[E0382]: use of moved value: `it`
```

🆚 **So với C:** hàm duyệt nhận callback cho mỗi phần tử, như `void for_each(int *a, size_t n, void (*f)(int*))`. Rust dùng closure (chụp được biến xung quanh) và compiler inline được.

> 💡 **Embedded:**
> - Chuỗi iterator là **zero-cost**: compiler tối ưu thành vòng lặp giống viết tay, và thường **bỏ được bounds check**. Máy chưa cài `cargo asm` nên tôi chưa chứng minh bằng mã máy ở đây.
> - Trừ offset ADC tại chỗ, không xuống dưới 0: `samples.iter_mut().for_each(|s| *s = s.saturating_sub(offset))` → `[80, 10, 2028, 0]`.

### 4. 💻 Code đầy đủ
📄 [projects/s19_149_iterator_methods/src/main.rs](../projects/s19_149_iterator_methods/src/main.rs) · chạy: `cargo run -q -p s19_149_iterator_methods`
```rust
//! Section 19 - Bài 149: Iterator Methods
//! Chạy: cargo run -q -p s19_149_iterator_methods
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Bình phương từng phần tử: kiểu index ─────────────────────
    let mut numbers = vec![1, 2, 3, 4, 5];
    #[allow(clippy::needless_range_loop)] // giữ như bài giảng để so sánh
    for i in 0..numbers.len() {
        numbers[i] = numbers[i] * numbers[i];
    }
    println!("[1] vòng index: {numbers:?}");

    // ── 2. Cùng việc đó với iter_mut().for_each ─────────────────────
    let mut numbers = vec![1, 2, 3, 4, 5];
    // numbers.iter_mut().for_each(|number| number *= number);
    //     ⛔ error[E0368]: binary assignment operation `*=` cannot be applied to type `&mut {integer}`
    numbers.iter_mut().for_each(|number| *number *= *number); // number: &mut i32 → phải *
    println!("[2] iter_mut().for_each: {numbers:?}");

    // Chỉ đọc → iter() là đủ
    print!("[2] > 10 ?");
    numbers
        .iter()
        .for_each(|number| print!(" {}", *number > 10));
    println!();

    // ── 3. Adaptor LƯỜI: không tiêu thụ thì không chạy ──────────────
    let v = [1, 2, 3];
    #[allow(unused_must_use)] // cố ý: để thấy map không chạy (bình thường: warning unused `Map`)
    {
        v.iter().map(|x| {
            println!("    map {x}");
            x * 2
        });
    }
    println!("[3] gọi .map() mà không tiêu thụ → không in gì ở trên");
    let doubled: Vec<i32> = v
        .iter()
        .map(|x| {
            println!("    map {x}");
            x * 2
        })
        .collect(); // consumer → giờ mới chạy
    println!("[3] sau .collect(): {doubled:?}");

    // ── 4. Consumer dùng một lần là hết ─────────────────────────────
    let it = v.iter();
    let count = it.count(); // count() lấy self → iterator bị tiêu thụ
    // it.count();
    //     ⛔ error[E0382]: use of moved value: `it`
    println!(
        "[4] count = {count}, sum = {}, max = {:?}",
        v.iter().sum::<i32>(),
        v.iter().max()
    );

    // ── 5. Chuỗi adaptor + consumer ─────────────────────────────────
    let total: i32 = (1..=10).filter(|x| x % 2 == 0).map(|x| x * x).sum();
    println!("[5] tổng bình phương các số chẵn 1..=10 = {total}");

    // ── 6. Embedded: trừ offset ADC tại chỗ (không âm) ──────────────
    let mut samples = [100u16, 30, 2048, 15];
    let offset = 20;
    samples
        .iter_mut()
        .for_each(|s| *s = s.saturating_sub(offset));
    println!("[6] sau khi trừ offset {offset}: {samples:?}");
}
```
**Output:**
```
[1] vòng index: [1, 4, 9, 16, 25]
[2] iter_mut().for_each: [1, 4, 9, 16, 25]
[2] > 10 ? false false false true true
[3] gọi .map() mà không tiêu thụ → không in gì ở trên
    map 1
    map 2
    map 3
[3] sau .collect(): [2, 4, 6]
[4] count = 3, sum = 6, max = Some(3)
[5] tổng bình phương các số chẵn 1..=10 = 220
[6] sau khi trừ offset 20: [80, 10, 2028, 0]
```

### ❓ Quiz
**Câu 1.** `map` là?  A. Adaptor (lười)  B. Consumer
**Câu 2.** `for_each` là?  A. Adaptor  B. Consumer
**Câu 3.** `it.count(); it.count();`?  A. OK  B. `E0382`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | |
| 2 | **B** | |
| 3 | **B** | `count(self)` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Adaptor | Lười, trả iterator mới: `map`, `filter`, `take`... |
| Consumer | Chạy và tiêu thụ: `collect`, `sum`, `count`, `for_each`... |
| `for_each` | `iter_mut().for_each(\|x\| *x ...)` thay vòng index |

> 🔑 **Ý quan trọng nhất:** **không có consumer thì không có gì chạy cả.**

---

## Bài 150: for_each() as an alternate to for loop

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết khi nào dùng `for_each`, khi nào dùng `for`
- Tránh bẫy `return` trong closure của `for_each`
- Dừng sớm bằng `find` / `any` / `position` / `try_for_each`

### 1. Khi nào dùng cái nào?
| Tình huống | `for_each` | `for` |
|---|---|---|
| Làm một việc với mỗi phần tử (in, sửa, gửi) | ✅ | ✅ |
| Cuối chuỗi adaptor `.filter().map()...` | ✅ gọn | |
| Cần `break` / `continue` | ❌ | ✅ |
| Logic phức tạp, nhiều nhánh, lồng nhau | | ✅ dễ đọc |
| Cần `return` khỏi **hàm** / dừng sớm | ❌ | ✅ |

### 2. ⚠️ Bẫy: `return` trong closure = `continue`
```rust
v.iter().for_each(|x| {
    if *x == 3 { return; }   // chỉ thoát CLOSURE cho phần tử này
    print!(" {x}");
});
// 1 2 4 5   ← vẫn chạy tiếp tới 5!
```
Còn `for` + `break` thì dừng hẳn: `1 2`.

### 3. Dừng sớm bằng method
| Method | Kết quả (`[1, 2, 3, 4, 5]`, điều kiện `> 3`) |
|---|---|
| `find` | `Some(4)` |
| `any` | `true` |
| `position` | `Some(3)` |
| `try_for_each(\|x\| if *x > 3 { Err(*x) } else { Ok(()) })` | `Err(4)`: dừng ngay khi gặp `Err` |

`for` + `return` thoát khỏi **hàm**: `first_negative_for([4, -2, -7]) = Some(-2)` (clippy gợi ý viết thành `.find()`).

**Sở hữu:** `names.iter().for_each(..)` chỉ mượn. `names.into_iter().for_each(..)` tiêu thụ `names`.

> 💡 **Embedded:**
> - Gửi buffer ra UART từng byte: `b"AT\r\n".iter().for_each(|&b| uart.write(b))`, rất hợp với `for_each`.
> - **Chờ ACK**: phải dừng khi nhận được, nên dùng `for` + `break` (nhận ACK sau 3 lần đọc).

### 4. 💻 Code đầy đủ
📄 [projects/s19_150_for_each_vs_for/src/main.rs](../projects/s19_150_for_each_vs_for/src/main.rs) · chạy: `cargo run -q -p s19_150_for_each_vs_for`
```rust
//! Section 19 - Bài 150: for_each() as an alternate to for loop
//! Chạy: cargo run -q -p s19_150_for_each_vs_for

/// UART giả lập: ghi từng byte
struct MockUart {
    tx: Vec<u8>,
}

impl MockUart {
    fn write(&mut self, b: u8) {
        self.tx.push(b);
    }
}

/// Dừng sớm: for cho phép `return` khỏi HÀM
#[allow(clippy::manual_find)] // cố ý viết for + return (clippy khuyên v.iter().find(..))
fn first_negative_for(v: &[i32]) -> Option<i32> {
    for &x in v {
        if x < 0 {
            return Some(x); // thoát luôn hàm
        }
    }
    None
}

fn main() {
    let v = vec![1, 2, 3, 4, 5];

    // ── 1. for_each ở cuối chuỗi adaptor ────────────────────────────
    print!("[1] chẵn × 10:");
    v.iter()
        .filter(|x| *x % 2 == 0)
        .map(|x| x * 10)
        .for_each(|x| print!(" {x}"));
    println!();

    // ── 2. BẪY: `return` trong closure của for_each = continue ──────
    print!("[2] for_each với return khi x == 3:");
    v.iter().for_each(|x| {
        if *x == 3 {
            return; // chỉ thoát CLOSURE cho phần tử này
        }
        print!(" {x}");
    });
    println!("  ← vẫn chạy tiếp tới 5");

    print!("[2] for với break khi x == 3:");
    for x in &v {
        if *x == 3 {
            break; // dừng hẳn vòng lặp
        }
        print!(" {x}");
    }
    println!();

    // ── 3. Dừng sớm bằng method của iterator ────────────────────────
    let r = v
        .iter()
        .try_for_each(|x| if *x > 3 { Err(*x) } else { Ok(()) });
    println!(
        "[3] try_for_each → {r:?} · find(>3) = {:?} · any(>3) = {} · position(>3) = {:?}",
        v.iter().find(|x| **x > 3),
        v.iter().any(|x| *x > 3),
        v.iter().position(|x| *x > 3)
    );
    println!(
        "[3] first_negative_for([4, -2, -7]) = {:?}",
        first_negative_for(&[4, -2, -7])
    );

    // ── 4. Sở hữu: iter() vs into_iter() ────────────────────────────
    let names = vec![String::from("A"), String::from("B")];
    names.iter().for_each(|n| print!("[4] mượn {n} "));
    println!("· names còn: {names:?}");
    names.into_iter().for_each(|n| print!("[4] sở hữu {n} "));
    println!("· names đã bị tiêu thụ");

    // ── 5. Embedded ─────────────────────────────────────────────────
    let mut uart = MockUart { tx: Vec::new() };
    b"AT\r\n".iter().for_each(|&b| uart.write(b)); // gửi từng byte: for_each hợp
    println!("[5] UART TX = {:02X?}", uart.tx);

    let responses = ["BUSY", "BUSY", "OK", "never reached"];
    let mut tries = 0;
    for r in responses {
        // chờ ACK: cần break → dùng for
        tries += 1;
        if r == "OK" {
            break;
        }
    }
    println!("[5] nhận ACK sau {tries} lần đọc");
}
```
**Output:**
```
[1] chẵn × 10: 20 40
[2] for_each với return khi x == 3: 1 2 4 5  ← vẫn chạy tiếp tới 5
[2] for với break khi x == 3: 1 2
[3] try_for_each → Err(4) · find(>3) = Some(4) · any(>3) = true · position(>3) = Some(3)
[3] first_negative_for([4, -2, -7]) = Some(-2)
[4] mượn A [4] mượn B · names còn: ["A", "B"]
[4] sở hữu A [4] sở hữu B · names đã bị tiêu thụ
[5] UART TX = [41, 54, 0D, 0A]
[5] nhận ACK sau 3 lần đọc
```

### ❓ Quiz
**Câu 1.** `return` trong closure của `for_each`?  A. Thoát hàm  B. Bỏ qua phần tử hiện tại, chạy tiếp (như `continue`)
**Câu 2.** Cần `break` thì dùng?  A. `for`  B. `for_each`
**Câu 3.** Dừng ở phần tử thỏa điều kiện đầu tiên?  A. `find` / `position` / `any`  B. `map`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Đã chạy: `1 2 4 5` |
| 2 | **A** | |
| 3 | **A** | |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `for_each` | Việc đơn giản cho mọi phần tử, cuối chuỗi adaptor |
| `for` | Có `break` / `continue` / `return`, logic phức tạp |
| Dừng sớm | `find`, `any`, `position`, `try_for_each` |

> 🔑 **Ý quan trọng nhất:** `for_each` **luôn đi hết**. Cần dừng giữa chừng thì dùng `for` hoặc method dừng sớm.

---

## Bài 151: iter(), iter_mut() and into_iter() explanation

> Slide: `rust-part-2-...pdf` trang 286–293. Mọi ô trong bảng dưới đều đã **chạy thử** và in ra kiểu thật bằng `type_name_of_val`.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Có bảng tham chiếu đầy đủ `iter` / `iter_mut` / `into_iter` cho từng loại collection
- Biết vì sao `String` không có `iter()`

### 1. Ba method
| Method | Item | Collection | Dùng khi |
|---|---|---|---|
| `iter()` | `&T` | Còn nguyên | Chỉ đọc, tránh clone |
| `iter_mut()` | `&mut T` | Còn, phải `mut` | Sửa tại chỗ |
| `into_iter()` | `T` | **Bị tiêu thụ** | Không cần collection nữa, đổi sang kiểu khác mà không clone |

### 2. ⭐ Bảng tham chiếu (đã kiểm chứng)
| Collection | `iter()` | `iter_mut()` | `into_iter()` | Ghi chú |
|---|---|---|---|---|
| `Vec<String>` | `&String` | `&mut String` | `String` (Vec bị tiêu thụ) | |
| `VecDeque<i32>` | `&i32` | `&mut i32` | `i32` | Theo thứ tự **logic** (`[0, 1, 2]` sau `push_front(0)`) |
| `LinkedList<i32>` | `&i32` | `&mut i32` | `i32` | |
| `[i32; N]` | `&i32` | `&mut i32` | `i32` | **Copy** → mảng **vẫn dùng được** |
| `[String; N]` | `&String` | `&mut String` | `String` | Mảng **bị move** (`E0382`) |
| `HashMap<K, V>` | `(&K, &V)` | `(&K, &mut V)` | `(K, V)` | **Không bao giờ** `&mut K`: sửa khóa sẽ phá bảng băm |
| `BTreeMap<K, V>` | `(&K, &V)` | `(&K, &mut V)` | `(K, V)` | Theo **thứ tự khóa** |
| `&[T]` | `&T` | | `&T` (không tiêu thụ) | `into_iter()` trên `&[T]` = `iter()` |
| `&mut [T]` | `&T` | `&mut T` | `&mut T` | |
| `String` | ❌ | ❌ | ❌ | Dùng `chars()` (char), `bytes()` (u8), `char_indices()`, `into_bytes()` |
| `&str` | ❌ | ❌ | ❌ | `chars()`, `bytes()` |

```
s.iter()
⛔ error[E0599]: no method named `iter` found for struct `String` in the current scope
   help: because of the in-memory representation of `&str`, to obtain an `Iterator`
         over each of its codepoint use method `chars`
```
**Vì sao String không có `iter_mut()`?** Chuỗi là byte **UTF-8** ([Bài 40](section08-strings.md)). Sửa từng "ký tự" có thể đổi số byte và **phá vỡ mã hóa**. Muốn sửa chuỗi thì dùng `push`, `push_str`, `insert`.

`"Việt"`: `chars()` → 4 char, `bytes()` → 6 byte, `char_indices()` → `[(0,'V'), (1,'i'), (2,'ệ'), (5,'t')]` (chữ `ệ` chiếm 3 byte).

> 🔧 Clippy cảnh báo `into_iter()` trên `&[T]`: *"this `.into_iter()` call is equivalent to `.iter()` and will not consume the slice"*. Code mẫu cố ý giữ lại để minh họa.

> 💡 **Embedded:**
> - Gửi `&str` ra UART: `cmd.bytes()` → `41 54 0D 0A`.
> - Vẽ chữ lên LCD: `chars()` (nhớ chữ có dấu nhiều byte, Bài 40).
> - Bảng tra trong Flash `static LOOKUP: &[u8]` → `LOOKUP.iter()` trả `&u8`, không copy bảng.

### 3. 💻 Code đầy đủ
📄 [projects/s19_151_iter_methods_by_collection/src/main.rs](../projects/s19_151_iter_methods_by_collection/src/main.rs) · chạy: `cargo run -q -p s19_151_iter_methods_by_collection`
```rust
//! Section 19 - Bài 151: iter(), iter_mut() and into_iter() explanation
//! Chạy: cargo run -q -p s19_151_iter_methods_by_collection
//!
//! In KIỂU THẬT của phần tử mà mỗi iterator trả ra.
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::collections::{BTreeMap, HashMap, LinkedList, VecDeque};

fn item_type<I: Iterator>(mut it: I) -> String {
    match it.next() {
        Some(x) => std::any::type_name_of_val(&x).replace("alloc::string::", ""),
        None => "(rỗng)".into(),
    }
}

static LOOKUP: &[u8] = &[0x00, 0x7F, 0xFF]; // bảng tra nằm trong Flash/.rodata

#[allow(clippy::into_iter_on_ref)] // cố ý: cho thấy into_iter() trên &[T] chỉ là iter()
fn main() {
    // ── Vec / VecDeque / LinkedList ─────────────────────────────────
    let mut v = vec![String::from("a")];
    println!(
        "[Vec]        iter → {:<18} iter_mut → {}",
        item_type(v.iter()),
        item_type(v.iter_mut())
    );
    let mut dq: VecDeque<i32> = VecDeque::from([1, 2]);
    dq.push_front(0);
    println!(
        "[VecDeque]   iter → {:<18} iter_mut → {} · thứ tự logic: {:?}",
        item_type(dq.iter()),
        item_type(dq.iter_mut()),
        dq.iter().collect::<Vec<_>>()
    );
    let mut ll: LinkedList<i32> = LinkedList::from([1]);
    println!(
        "[LinkedList] iter → {:<18} iter_mut → {}",
        item_type(ll.iter()),
        item_type(ll.iter_mut())
    );
    println!(
        "[Vec]        into_iter → {} (Vec bị tiêu thụ)",
        item_type(v.into_iter())
    );

    // ── Array: into_iter() chỉ "tiêu thụ" khi T không Copy ──────────
    let a = [1, 2, 3];
    for _x in a.into_iter() {}
    println!(
        "[Array i32]  into_iter → {} · a vẫn dùng được: {a:?}",
        item_type(a.into_iter())
    );
    let s = [String::from("x")];
    println!(
        "[Array Str]  into_iter → {} (mảng bị move)",
        item_type(s.into_iter())
    );
    // println!("{s:?}");  ⛔ error[E0382]: borrow of moved value: `s`

    // ── HashMap / BTreeMap ──────────────────────────────────────────
    let mut hm: HashMap<&str, i32> = HashMap::from([("temp", 25)]);
    println!(
        "[HashMap]    iter → {} · iter_mut → {}",
        item_type(hm.iter()),
        item_type(hm.iter_mut())
    );
    println!("[HashMap]    into_iter → {}", item_type(hm.into_iter()));
    let bt = BTreeMap::from([(3, 'c'), (1, 'a'), (2, 'b')]);
    println!(
        "[BTreeMap]   iter theo THỨ TỰ khóa: {:?}",
        bt.iter().collect::<Vec<_>>()
    );

    // ── Slice ───────────────────────────────────────────────────────
    let mut arr = [10, 20];
    let sl: &[i32] = &arr;
    println!(
        "[&[T]]       iter → {} · into_iter → {} (không tiêu thụ)",
        item_type(sl.iter()),
        item_type(sl.into_iter())
    );
    let msl: &mut [i32] = &mut arr;
    println!("[&mut [T]]   iter_mut → {}", item_type(msl.iter_mut()));

    // ── String / &str: KHÔNG có iter(); dùng chars() / bytes() ──────
    let text = String::from("Việt");
    // text.iter();
    //     ⛔ error[E0599]: no method named `iter` found for struct `String` in the current scope
    //        help: ... to obtain an `Iterator` over each of its codepoint use method `chars`
    let vec_of_bytes: Vec<u8> = text.bytes().collect();
    let vec_of_chars: Vec<char> = text.chars().collect();
    println!(
        "[String]     chars → {:?} ({} char) · bytes → {:02X?} ({} byte)",
        vec_of_chars,
        vec_of_chars.len(),
        vec_of_bytes,
        vec_of_bytes.len()
    );
    println!(
        "[String]     char_indices → {:?}",
        text.char_indices().collect::<Vec<_>>()
    );
    println!(
        "[String]     into_bytes → {}",
        std::any::type_name_of_val(&text.into_bytes())
    );

    // ── Embedded ────────────────────────────────────────────────────
    let cmd: &str = "AT\r\n";
    print!("[UART]       bytes():");
    cmd.bytes().for_each(|b| print!(" {b:02X}"));
    println!();
    println!(
        "[Flash]      LOOKUP.iter() → {} = {:?}",
        item_type(LOOKUP.iter()),
        LOOKUP
    );
}
```
**Output:**
```
[Vec]        iter → &String            iter_mut → &mut String
[VecDeque]   iter → &i32               iter_mut → &mut i32 · thứ tự logic: [0, 1, 2]
[LinkedList] iter → &i32               iter_mut → &mut i32
[Vec]        into_iter → String (Vec bị tiêu thụ)
[Array i32]  into_iter → i32 · a vẫn dùng được: [1, 2, 3]
[Array Str]  into_iter → String (mảng bị move)
[HashMap]    iter → (&&str, &i32) · iter_mut → (&&str, &mut i32)
[HashMap]    into_iter → (&str, i32)
[BTreeMap]   iter theo THỨ TỰ khóa: [(1, 'a'), (2, 'b'), (3, 'c')]
[&[T]]       iter → &i32 · into_iter → &i32 (không tiêu thụ)
[&mut [T]]   iter_mut → &mut i32
[String]     chars → ['V', 'i', 'ệ', 't'] (4 char) · bytes → [56, 69, E1, BB, 87, 74] (6 byte)
[String]     char_indices → [(0, 'V'), (1, 'i'), (2, 'ệ'), (5, 't')]
[String]     into_bytes → alloc::vec::Vec<u8>
[UART]       bytes(): 41 54 0D 0A
[Flash]      LOOKUP.iter() → &u8 = [0, 127, 255]
```

### ❓ Quiz
**Câu 1.** `HashMap::iter_mut()` trả?  A. `(&mut K, &mut V)`  B. `(&K, &mut V)`
**Câu 2.** `[1, 2, 3].into_iter()` xong, mảng còn dùng được không?  A. Có (i32 Copy)  B. Không
**Câu 3.** `String` duyệt ký tự bằng?  A. `iter()`  B. `chars()`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Khóa không được sửa |
| 2 | **A** | Đã chạy |
| 3 | **B** | `E0599` nếu dùng `iter()` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Quy tắc chung | `iter` &T · `iter_mut` &mut T · `into_iter` T |
| HashMap | `(&K, &V)` / `(&K, &mut V)` / `(K, V)` |
| String | `chars()` / `bytes()` / `char_indices()` |

> 🔑 **Ý quan trọng nhất:** chọn method theo **cần gì**: chỉ đọc (`iter`), sửa (`iter_mut`), hay lấy luôn (`into_iter`).

---

## Bài 152: Commonly used iterator adapters

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng `map` + `collect` thay vòng `for` + `push`
- Biết chỉ định kiểu cho `collect`
- Lướt qua các adaptor hay dùng khác

### 1. `map`: biến đổi từng phần tử
```rust
let mut doubled = Vec::new();                            // cách truyền thống
for number in &numbers { doubled.push(number * 2); }

let doubled: Vec<_> = numbers.iter().map(|&n| n * 2).collect();   // iterator
```
- `|&n|`: tham số là `&i32`, pattern `&n` bóc ra thành `i32`.
- `map` trả **iterator mới** (lười). `collect()` gom lại thành collection theo **kiểu đã chỉ định** (`Vec<_>`: kiểu phần tử tự suy ra).
- Không ghi kiểu đích:
  ```
  let doubled = numbers.iter().map(|&n| n * 2).collect();
  ⛔ error[E0283]: type annotations needed
     = note: the type must implement `FromIterator<i32>`
  ```
- Không còn cần `mut`. Để thừa sẽ có `warning: variable does not need to be mutable`.

**Các cách khác:**
- Hàm đặt tên: `.map(double)`.
- Turbofish: `.collect::<Vec<i32>>()`.
- Gom vào kiểu khác: `String` từ các `char`, `HashMap` từ các tuple.
- Chuỗi: `.map(|n| n * n).filter(|n| n % 2 == 1).sum()` → 35.

### 2. Bổ sung: tour nhanh các adaptor (giảng viên có thể nói kỹ ở bài sau)
| Adaptor | Ví dụ trên `[10, 20, 30, 40, 50]` | Kết quả |
|---|---|---|
| `filter` | `> 25` | `[30, 40, 50]` |
| `enumerate` | `.take(2)` | `[(0, 10), (1, 20)]` |
| `zip` | với `['a', 'b']` | `[(10, 'a'), (20, 'b')]` |
| `skip(3)` / `take(2)` | | `[40, 50]` / `[10, 20]` |
| `chain` | `[..2]` + `[3..]` | `[10, 20, 40, 50]` |
| `rev` | | `[50, 40, 30, 20, 10]` |
| `flat_map` | `[[1, 2], [3, 4]]` | `[1, 2, 3, 4]` |
| `take_while(<35)` / `skip_while(<35)` | | `[10, 20, 30]` / `[40, 50]` |
| `peekable` | `peek, next, peek` | `Some(10), Some(10), Some(20)` |

⚠️ Gọi `p.peek()` và `p.next()` trong **cùng một** `println!` bị lỗi:
```
⛔ error[E0499]: cannot borrow `p` as mutable more than once at a time
```
`peek()` trả `&` còn đang mượn `p`, trong khi `next()` cần `&mut p`. Phải tách thành các câu lệnh riêng và `.copied()` giá trị ra.

🆚 **So với C:** tự cấp phát mảng kết quả rồi viết vòng ghi vào `out[i]`, dễ sai kích thước. `collect` tự cấp phát đúng cỡ.

> 💡 **Embedded:**
> - ADC → mV: `raw.iter().map(|&r| r as u32 * 3300 / 4095)` → `[0, 825, 1650, 3300]`.
> - Checksum XOR: `frame.iter().fold(0u8, |acc, &b| acc ^ b)`.
> - `no_std`: `heapless::Vec<T, N>` cũng implement `FromIterator`, nên `collect` được mà không cần heap.

### 3. 💻 Code đầy đủ
📄 [projects/s19_152_iterator_adapters/src/main.rs](../projects/s19_152_iterator_adapters/src/main.rs) · chạy: `cargo run -q -p s19_152_iterator_adapters`
```rust
//! Section 19 - Bài 152: Commonly used iterator adapters
//! Chạy: cargo run -q -p s19_152_iterator_adapters
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::collections::HashMap;

fn double(x: &i32) -> i32 {
    x * 2
}

fn main() {
    let numbers = vec![1, 2, 3, 4, 5];

    // ── 1. map: kiểu truyền thống vs iterator ───────────────────────
    let mut doubled_loop = Vec::new();
    for number in &numbers {
        doubled_loop.push(number * 2);
    }
    let doubled: Vec<_> = numbers.iter().map(|&n| n * 2).collect(); // không cần mut
    println!("[1] for + push = {doubled_loop:?} · map + collect = {doubled:?}");
    // let doubled = numbers.iter().map(|&n| n * 2).collect();
    //     ⛔ error[E0283]: type annotations needed — note: the type must implement `FromIterator<i32>`
    // let mut doubled: Vec<_> = ...collect();
    //     ⚠️ warning: variable does not need to be mutable

    let by_fn = numbers.iter().map(double).collect::<Vec<i32>>(); // hàm đặt tên + turbofish
    println!("[1] map(double) + turbofish = {by_fn:?}");

    // collect vào kiểu khác
    let word: String = ['r', 'u', 's', 't'].iter().collect();
    let table: HashMap<&str, i32> = [("temp", 25), ("hum", 60)].into_iter().collect();
    let sum_sq: i32 = numbers.iter().map(|n| n * n).filter(|n| n % 2 == 1).sum();
    println!(
        "[1] String = {word:?} · HashMap có {} khóa · tổng bình phương lẻ = {sum_sq}",
        table.len()
    );

    // ── 2. Bổ sung: tour nhanh các adaptor khác ─────────────────────
    let v = [10, 20, 30, 40, 50];
    println!(
        "[2] filter(>25)       = {:?}",
        v.iter().filter(|&&x| x > 25).collect::<Vec<_>>()
    );
    println!(
        "[2] enumerate         = {:?}",
        v.iter().enumerate().take(2).collect::<Vec<_>>()
    );
    println!(
        "[2] zip               = {:?}",
        v.iter().zip(['a', 'b']).collect::<Vec<_>>()
    );
    println!(
        "[2] skip(3)           = {:?}",
        v.iter().skip(3).collect::<Vec<_>>()
    );
    println!(
        "[2] take(2)           = {:?}",
        v.iter().take(2).collect::<Vec<_>>()
    );
    println!(
        "[2] chain             = {:?}",
        v[..2].iter().chain(&v[3..]).collect::<Vec<_>>()
    );
    println!(
        "[2] rev               = {:?}",
        v.iter().rev().collect::<Vec<_>>()
    );
    println!(
        "[2] flat_map          = {:?}",
        [[1, 2], [3, 4]]
            .iter()
            .flat_map(|r| r.iter())
            .collect::<Vec<_>>()
    );
    println!(
        "[2] take_while(<35)   = {:?}",
        v.iter().take_while(|&&x| x < 35).collect::<Vec<_>>()
    );
    println!(
        "[2] skip_while(<35)   = {:?}",
        v.iter().skip_while(|&&x| x < 35).collect::<Vec<_>>()
    );
    let mut p = v.iter().peekable();
    // println!("{:?} {:?} {:?}", p.peek(), p.next(), p.peek());
    //     ⛔ error[E0499]: cannot borrow `p` as mutable more than once at a time
    //        (peek() trả &: còn mượn p trong khi next() cần &mut p)
    let first_peek = p.peek().copied();
    let next = p.next();
    let second_peek = p.peek().copied();
    println!("[2] peekable: peek = {first_peek:?}, next = {next:?}, peek = {second_peek:?}");

    // ── 3. Embedded ─────────────────────────────────────────────────
    let raw: [u16; 4] = [0, 1024, 2048, 4095];
    let mv: Vec<u32> = raw.iter().map(|&r| r as u32 * 3300 / 4095).collect();
    let frame = [0x01u8, 0x10, 0x20, 0x30];
    let checksum = frame.iter().fold(0u8, |acc, &b| acc ^ b); // XOR checksum
    println!("[3] ADC → mV = {mv:?} · XOR checksum = {checksum:#04X}");
}
```
**Output:**
```
[1] for + push = [2, 4, 6, 8, 10] · map + collect = [2, 4, 6, 8, 10]
[1] map(double) + turbofish = [2, 4, 6, 8, 10]
[1] String = "rust" · HashMap có 2 khóa · tổng bình phương lẻ = 35
[2] filter(>25)       = [30, 40, 50]
[2] enumerate         = [(0, 10), (1, 20)]
[2] zip               = [(10, 'a'), (20, 'b')]
[2] skip(3)           = [40, 50]
[2] take(2)           = [10, 20]
[2] chain             = [10, 20, 40, 50]
[2] rev               = [50, 40, 30, 20, 10]
[2] flat_map          = [1, 2, 3, 4]
[2] take_while(<35)   = [10, 20, 30]
[2] skip_while(<35)   = [40, 50]
[2] peekable: peek = Some(10), next = Some(10), peek = Some(20)
[3] ADC → mV = [0, 825, 1650, 3300] · XOR checksum = 0x01
```

### ❓ Quiz
**Câu 1.** `numbers.iter().map(|&n| n * 2).collect()` không ghi kiểu?  A. OK  B. `E0283`
**Câu 2.** `|&n|` trong `iter().map` để làm gì?  A. Bóc `&i32` thành `i32`  B. Tạo tham chiếu
**Câu 3.** `peek()` và `next()` trong cùng biểu thức?  A. OK  B. `E0499`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | |
| 2 | **A** | |
| 3 | **B** | Đã chạy thử |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `map` | Biến đổi từng phần tử, lười |
| `collect` | Phải có kiểu đích: `let v: Vec<_>` hoặc `::<Vec<_>>` |
| Adaptor khác | `filter`, `enumerate`, `zip`, `skip`, `take`, `chain`, `rev`, `flat_map`, `take_while`, `peekable` |

> 🔑 **Ý quan trọng nhất:** `for` + `push` = `map` + `collect`, nhưng gọn hơn và không cần `mut`.

---

## Bài 153: map() method explanation with examples

> Phần cơ bản của `map` ở [Bài 152](#bài-152-commonly-used-iterator-adapters).

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Đọc hiểu chữ ký của `map`
- Biết **không** dùng `map` cho tác dụng phụ
- Dùng `map` để tạo struct: closure, `From`, constructor của tuple struct

### 1. Chữ ký
```rust
fn map<B, F>(self, f: F) -> Map<Self, F>
where F: FnMut(Self::Item) -> B
```
Nhận iterator, áp `f` lên **từng phần tử**, trả về **iterator mới** gồm các giá trị đã biến đổi, kiểu phần tử `B` có thể khác. Tài liệu: *"map() transforms one iterator into another"*.
```rust
let strings: Vec<String> = numbers.iter().map(|&num| num.to_string()).collect();   // i32 → String
```

### 2. ⚠️ `map` để **biến đổi**, không phải để **tác dụng phụ**
**Tác dụng phụ** (side effect) = thay đổi thứ bên ngoài: biến toàn cục, in ra màn hình, sửa dữ liệu tại chỗ.
```rust
let _ = numbers.iter_mut().map(|n| *n += 1);   // numbers KHÔNG đổi: [1, 2, 3]
```
- `map` lười, mà `let _ =` còn **nuốt luôn** cảnh báo `unused Map`, nên lỗi này rất khó thấy (đã chạy thử).
- Thêm `.collect()` thì chạy, nhưng nhận về `Vec<()>` = `[(), (), ()]`: đúng mà khó hiểu.
- ✅ Cách đúng: `numbers.iter_mut().for_each(|n| *n += 1)` (hoặc vòng `for`).

### 3. `map` sang kiểu tự định nghĩa
```rust
let coords = [(1, 2), (3, 4), (5, 6)];
coords.iter().map(|(x, y)| Point { x, y })
// ⛔ error[E0308]: mismatched types — help: consider dereferencing the borrow
```
Lý do: Item là `&(i32, i32)`, pattern `(x, y)` khớp với tham chiếu nên `x`, `y` là `&i32` (match ergonomics, [Bài 58](section11-tuples.md)). Ba cách sửa:
| Cách | Code |
|---|---|
| Deref | `.map(\|(x, y)\| Point { x: *x, y: *y })` |
| Pattern bóc `&` | `.map(\|&(x, y)\| Point { x, y })` |
| Trait `From` | `impl From<(i32, i32)> for Point` → `.into_iter().map(Point::from)` |

Tên của **tuple struct** cũng là một hàm: `.map(Millivolts)` → `[Millivolts(3300), Millivolts(1650)]`.

### 4. `inspect`: nhìn trộm hợp lệ
```rust
[1, 2, 3].iter().inspect(|x| print!("thấy {x} ")).map(|x| x * 10).sum()   // log mà không lạm dụng map
```

### 5. `map` trên `Option` / `Result`
Cùng ý tưởng: biến đổi giá trị **bên trong**:
- `Some("42").map(|s| s.len())` → `Some(2)`
- `Err(e).map_err(|e| e.to_string())` (Bài 101)

> 💡 **Embedded:**
> - Byte nhận được → lệnh: `rx.iter().copied().map(Command::from_byte)` → `[LedOn, LedOff, Unknown(127)]`.
> - `raw.iter().map(adc_to_mv).collect::<heapless::Vec<_, 64>>()` (không heap).

### 6. 💻 Code đầy đủ
📄 [projects/s19_153_map_examples/src/main.rs](../projects/s19_153_map_examples/src/main.rs) · chạy: `cargo run -q -p s19_153_map_examples`
```rust
//! Section 19 - Bài 153: map() method explanation with examples
//! Chạy: cargo run -q -p s19_153_map_examples
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[allow(dead_code)] // field chỉ được đọc qua Debug
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

impl From<(i32, i32)> for Point {
    fn from((x, y): (i32, i32)) -> Self {
        Point { x, y }
    }
}

#[allow(dead_code)]
#[derive(Debug)]
struct Millivolts(u32); // tuple struct: tên kiểu cũng là một HÀM tạo

#[derive(Debug, PartialEq)]
enum Command {
    LedOn,
    LedOff,
    Unknown(u8),
}

impl Command {
    fn from_byte(b: u8) -> Self {
        match b {
            0x01 => Command::LedOn,
            0x02 => Command::LedOff,
            other => Command::Unknown(other),
        }
    }
}

fn main() {
    // ── 1. map đổi KIỂU: i32 → String ───────────────────────────────
    let numbers = vec![1, 2, 3];
    let strings: Vec<String> = numbers.iter().map(|&num| num.to_string()).collect();
    println!("[1] {numbers:?} → {strings:?}");

    // ── 2. Dùng sai map cho tác dụng phụ ────────────────────────────
    let mut numbers = vec![1, 2, 3];
    let _ = numbers.iter_mut().map(|n| *n += 1); // lười + `let _` NUỐT luôn warning!
    println!("[2] sau `let _ = iter_mut().map(..)`: {numbers:?} ← KHÔNG đổi");
    #[allow(clippy::unit_arg)]
    let units: Vec<()> = numbers.iter_mut().map(|n| *n += 1).collect();
    println!("[2] thêm .collect(): {numbers:?}, nhận về {units:?} ← chạy nhưng khó hiểu");
    numbers.iter_mut().for_each(|n| *n += 1); // ✅ cách đúng
    println!("[2] iter_mut().for_each: {numbers:?}");

    // ── 3. map sang kiểu tự định nghĩa ──────────────────────────────
    let coords = [(1, 2), (3, 4), (5, 6)];
    // coords.iter().map(|(x, y)| Point { x, y })
    //     ⛔ error[E0308]: mismatched types — help: consider dereferencing the borrow   (x, y là &i32)
    let p1: Vec<Point> = coords.iter().map(|(x, y)| Point { x: *x, y: *y }).collect();
    let p2: Vec<Point> = coords.iter().map(|&(x, y)| Point { x, y }).collect();
    let p3: Vec<Point> = coords.into_iter().map(Point::from).collect(); // From
    println!("[3] *x,*y = {p1:?}");
    println!("[3] |&(x, y)| = {p2:?}");
    println!("[3] map(Point::from) = {p3:?}");
    let mv: Vec<Millivolts> = [3300u32, 1650].into_iter().map(Millivolts).collect();
    println!("[3] map(Millivolts) = {mv:?}");

    // ── 4. inspect: nhìn trộm mà không lạm dụng map ─────────────────
    let total: i32 = [1, 2, 3]
        .iter()
        .inspect(|x| print!("[4] thấy {x} "))
        .map(|x| x * 10)
        .sum();
    println!("→ tổng = {total}");

    // ── 5. map trên Option / Result ─────────────────────────────────
    let maybe: Option<&str> = Some("42");
    let parsed: Result<i32, String> = "x".parse::<i32>().map_err(|e| e.to_string());
    println!(
        "[5] Some(\"42\").map(len) = {:?} · Err.map_err(to_string) = {parsed:?}",
        maybe.map(|s| s.len())
    );

    // ── 6. Embedded: byte nhận được → lệnh ──────────────────────────
    let rx = [0x01u8, 0x02, 0x7F];
    let cmds: Vec<Command> = rx.iter().copied().map(Command::from_byte).collect();
    println!("[6] {rx:02X?} → {cmds:?}");
}
```
**Output:**
```
[1] [1, 2, 3] → ["1", "2", "3"]
[2] sau `let _ = iter_mut().map(..)`: [1, 2, 3] ← KHÔNG đổi
[2] thêm .collect(): [2, 3, 4], nhận về [(), (), ()] ← chạy nhưng khó hiểu
[2] iter_mut().for_each: [3, 4, 5]
[3] *x,*y = [Point { x: 1, y: 2 }, Point { x: 3, y: 4 }, Point { x: 5, y: 6 }]
[3] |&(x, y)| = [Point { x: 1, y: 2 }, Point { x: 3, y: 4 }, Point { x: 5, y: 6 }]
[3] map(Point::from) = [Point { x: 1, y: 2 }, Point { x: 3, y: 4 }, Point { x: 5, y: 6 }]
[3] map(Millivolts) = [Millivolts(3300), Millivolts(1650)]
[4] thấy 1 [4] thấy 2 [4] thấy 3 → tổng = 60
[5] Some("42").map(len) = Some(2) · Err.map_err(to_string) = Err("invalid digit found in string")
[6] [01, 02, 7F] → [LedOn, LedOff, Unknown(127)]
```

### ❓ Quiz
**Câu 1.** `let _ = v.iter_mut().map(|n| *n += 1);` có sửa `v` không?  A. Có  B. Không (lười, không có consumer)
**Câu 2.** `coords.iter().map(|(x, y)| Point { x, y })`?  A. OK  B. `E0308`: x, y là `&i32`
**Câu 3.** Muốn log giữa chuỗi iterator thì dùng?  A. `map` có `println!`  B. `inspect`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Đã chạy thử |
| 2 | **B** | |
| 3 | **B** | |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `map` | `FnMut(Item) -> B`: biến đổi, kiểu có thể khác |
| Không dùng cho | Tác dụng phụ → `for_each` / `for` |
| Tạo struct | `\|&(x, y)\|` · `map(Point::from)` · `map(TupleStruct)` |
| `inspect` | Nhìn trộm hợp lệ |

> 🔑 **Ý quan trọng nhất:** `map` **biến A thành B**. Sửa tại chỗ là việc của `for_each`.

---

## Bài 154: collect()

> Slide: `rust-part-2-...pdf` trang 299.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng `collect` gom vào `Vec`, `HashMap`, `BTreeMap`, `HashSet`, `String`
- Collect `Result` / `Option` để gom lỗi
- Hiểu `collect` dựa trên trait `FromIterator`

### 1. Phải chỉ rõ kiểu đích
```rust
let v: Vec<String> = words.iter().map(|w| w.to_uppercase()).collect();   // annotate biến
let v2 = words.iter().map(|w| w.len()).collect::<Vec<_>>();               // turbofish
let x = words.iter().collect();
// ⛔ error[E0283]: type annotations needed
```

### 2. Các kiểu đích
| Từ | Đích | Kết quả |
|---|---|---|
| `Vec<(&str, i32)>` | `HashMap<_, _>` | Tra `banana` → `Some(5)` |
| | `BTreeMap<&str, i32>` | **Sắp xếp** theo khóa |
| `Vec<char>` (`iter()` hoặc `into_iter()`) | `String` | `"hello"`: String implement cả `FromIterator<char>` và `<&char>` |
| `["AT", "+", "RST"]` | `String` | `"AT+RST"` |
| `[3, 1, 3, 2, 1]` | `HashSet` | Loại trùng → `{1, 2, 3}` |

**`collect` tiêu thụ iterator:** collect lần 2 → `E0382: use of moved value`.

### 3. ⭐ Gom `Result` / `Option` (bổ sung, rất hay dùng)
```rust
let ok: Result<Vec<i32>, _>  = ["1", "2", "3"].iter().map(|s| s.parse::<i32>()).collect();   // Ok([1, 2, 3])
let bad: Result<Vec<i32>, _> = ["1", "x", "3"].iter().map(|s| s.parse::<i32>()).collect();   // Err(InvalidDigit)
let none: Option<Vec<i32>>   = [Some(1), None].into_iter().collect();                         // None
```
**Dừng ở lỗi đầu tiên**: một phần tử lỗi thì cả kết quả là `Err` (Section 15).

Khác:
- `unzip` → 2 Vec.
- `extend` thêm vào Vec **có sẵn**, còn `collect` tạo **mới**.
- `collect` dùng `size_hint` để **cấp phát trước** đúng kích thước.

### 4. Trait `FromIterator`
`collect()` được bao nhiêu kiểu là nhờ **kiểu đích implement `FromIterator<Item>`**. Collect vào kiểu tự định nghĩa sẽ học ở [Bài 155–156](#bài-155-using-collect-with-custom-collection).

> 💡 **Embedded:** parse các trường số của câu **NMEA**:
> ```rust
> let fields: Result<Vec<u8>, _> = "$GPXXX,12,34,56".split(',').skip(1).map(|f| f.parse::<u8>()).collect();
> // Ok([12, 34, 56]) · câu hỏng "12,ZZ,56" → Err(InvalidDigit)
> ```
> Trên `no_std` thì collect vào `heapless::Vec<u8, N>`.

### 5. 💻 Code đầy đủ
📄 [projects/s19_154_collect/src/main.rs](../projects/s19_154_collect/src/main.rs) · chạy: `cargo run -q -p s19_154_collect`
```rust
//! Section 19 - Bài 154: collect()
//! Chạy: cargo run -q -p s19_154_collect
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::collections::{BTreeMap, HashMap, HashSet};

fn main() {
    // ── 1. Phải chỉ rõ kiểu đích ────────────────────────────────────
    let words = ["rust", "c", "embedded"];
    let v: Vec<String> = words.iter().map(|w| w.to_uppercase()).collect(); // annotate biến
    let v2 = words.iter().map(|w| w.len()).collect::<Vec<_>>(); // turbofish, `_` = tự suy ra
    println!("[1] {v:?} · {v2:?}");
    // let x = words.iter().collect();
    //     ⛔ error[E0283]: type annotations needed

    // ── 2. Vec tuple → HashMap / BTreeMap ───────────────────────────
    let vec_of_tuples = vec![("apple", 3), ("banana", 5), ("cherry", 7)];
    let fruits_map: HashMap<_, _> = vec_of_tuples.clone().into_iter().collect();
    let sorted: BTreeMap<&str, i32> = vec_of_tuples.into_iter().collect();
    println!(
        "[2] HashMap có {} khóa, banana = {:?} · BTreeMap (sắp xếp) = {sorted:?}",
        fruits_map.len(),
        fruits_map.get("banana")
    );

    // ── 3. char → String ────────────────────────────────────────────
    let chars = vec!['h', 'e', 'l', 'l', 'o'];
    let s1: String = chars.iter().collect(); // String: FromIterator<&char>
    let s2: String = chars.into_iter().collect(); // String: FromIterator<char>
    let s3: String = ["AT", "+", "RST"].iter().copied().collect(); // từ các &str
    println!("[3] {s1} · {s2} · {s3}");

    // ── 4. collect TIÊU THỤ iterator ────────────────────────────────
    let it = [1, 2, 3].iter().map(|x| x * 2);
    let once: Vec<i32> = it.collect();
    // let twice: Vec<i32> = it.collect();
    //     ⛔ error[E0382]: use of moved value: `it`
    println!("[4] {once:?}");

    // ── 5. Bổ sung: HashSet, Result/Option, unzip ───────────────────
    let unique: HashSet<i32> = [3, 1, 3, 2, 1].into_iter().collect();
    let mut u: Vec<_> = unique.into_iter().collect();
    u.sort();
    println!("[5] HashSet loại trùng → {u:?}");

    let ok: Result<Vec<i32>, _> = ["1", "2", "3"].iter().map(|s| s.parse::<i32>()).collect();
    let bad: Result<Vec<i32>, _> = ["1", "x", "3"].iter().map(|s| s.parse::<i32>()).collect();
    let some: Option<Vec<i32>> = [Some(1), Some(2)].into_iter().collect();
    let none: Option<Vec<i32>> = [Some(1), None].into_iter().collect();
    println!("[5] Result: {ok:?} · {bad:?} (dừng ở lỗi đầu tiên)");
    println!("[5] Option: {some:?} · {none:?}");

    let (names, ages): (Vec<&str>, Vec<u8>) = [("An", 20), ("Bình", 30)].into_iter().unzip();
    println!("[5] unzip → {names:?} {ages:?}");

    let mut acc = vec![0];
    acc.extend([1, 2].iter()); // thêm vào Vec CÓ SẴN (collect thì tạo mới)
    println!("[5] extend → {acc:?}");

    // ── 6. Embedded: parse các trường số của câu NMEA ───────────────
    let nmea = "$GPXXX,12,34,56";
    let fields: Result<Vec<u8>, _> = nmea.split(',').skip(1).map(|f| f.parse::<u8>()).collect();
    let broken: Result<Vec<u8>, _> = "$GPXXX,12,ZZ,56"
        .split(',')
        .skip(1)
        .map(|f| f.parse::<u8>())
        .collect();
    println!("[6] {fields:?} · câu hỏng → {broken:?}");
}
```
**Output:**
```
[1] ["RUST", "C", "EMBEDDED"] · [4, 1, 8]
[2] HashMap có 3 khóa, banana = Some(5) · BTreeMap (sắp xếp) = {"apple": 3, "banana": 5, "cherry": 7}
[3] hello · hello · AT+RST
[4] [2, 4, 6]
[5] HashSet loại trùng → [1, 2, 3]
[5] Result: Ok([1, 2, 3]) · Err(ParseIntError { kind: InvalidDigit }) (dừng ở lỗi đầu tiên)
[5] Option: Some([1, 2]) · None
[5] unzip → ["An", "Bình"] [20, 30]
[5] extend → [0, 1, 2]
[6] Ok([12, 34, 56]) · câu hỏng → Err(ParseIntError { kind: InvalidDigit })
```

### ❓ Quiz
**Câu 1.** Collect `["1", "x"]` parse vào `Result<Vec<i32>, _>`?  A. `Ok([1])`  B. `Err(..)`
**Câu 2.** Gom vào `BTreeMap` thì thứ tự?  A. Theo thứ tự chèn  B. Theo khóa
**Câu 3.** `collect` dựa trên trait nào?  A. `FromIterator`  B. `IntoIterator`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Dừng ở lỗi đầu tiên |
| 2 | **B** | |
| 3 | **A** | |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Kiểu đích | `let v: Vec<_>` / `::<HashMap<_, _>>` (không có → `E0283`) |
| Đích phổ biến | `Vec`, `HashMap`, `BTreeMap`, `HashSet`, `String`, `Result<Vec<_>, E>`, `Option<Vec<_>>` |
| Tiêu thụ | Iterator không dùng lại được |

> 🔑 **Ý quan trọng nhất:** `collect::<Result<Vec<_>, _>>()` là cách gọn nhất để parse một loạt giá trị và **dừng ở lỗi đầu tiên**.

---

## Bài 155: Using collect() with custom collection

> Slide: `rust-part-2-...pdf` trang 300–302.

### 1. Đề bài: tổng hợp giao dịch
```rust
struct Transaction { amount: f64, description: String }
let summary: (f64, usize) = transactions.into_iter().collect();   // (tổng tiền, số giao dịch)
```
Chưa implement gì:
```
error[E0277]: a value of type `(f64, usize)` cannot be built from an iterator over elements of type `Transaction`
   = help: the trait `FromIterator<Transaction>` is not implemented for `(f64, usize)`
```

### 2. Trait `FromIterator`
```rust
pub trait FromIterator<A>: Sized {
    fn from_iter<T: IntoIterator<Item = A>>(iter: T) -> Self;
}
```
`iter.collect()` thực chất gọi `FromIterator::from_iter(iter)` **trên kiểu đích**. Muốn collect vào kiểu nào thì kiểu đó phải implement `FromIterator<Item>`.

Hướng làm: implement `FromIterator<Transaction> for (f64, usize)`. Lời giải đầy đủ ở [Bài 156](#bài-156-implementing-trait-fromiterator-on-a-type).

> 📝 **Quy tắc orphan** (Bài 102): `(f64, usize)` là kiểu ngoài, `FromIterator` là trait ngoài, nhưng **tham số kiểu của trait** (`Transaction`) là kiểu **của crate mình**, nên impl **được phép** (đã compile thử).

---

## Bài 156: Implementing Trait 'FromIterator' on a type

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Implement `FromIterator` để `collect()` ra kiểu của mình
- Hiểu từng phần của chữ ký: `A`, `T`, `Self`, `Sized`
- Giải bài tập về nhà: collect vào `HashMap<String, f64>`

### 1. Định nghĩa trait
```rust
pub trait FromIterator<A>: Sized {
    fn from_iter<T: IntoIterator<Item = A>>(iter: T) -> Self;
}
```
| Phần | Ý nghĩa |
|---|---|
| `A` | Kiểu phần tử iterator sinh ra (ở đây `Transaction`) |
| `T: IntoIterator<Item = A>` | **Bất kỳ** thứ gì duyệt được ra `A` |
| `Self` | Kiểu được tạo ra (kiểu đích của `collect`) |
| `: Sized` | Kiểu đích phải biết kích thước lúc compile (DST như `str`, `[T]` không được) |

- **Khớp kiểu phần tử:** impl cho `FromIterator<i32>` thì chỉ collect được từ iterator ra `i32`.

```
iterator.collect::<X>()  ──►  <X as FromIterator<Item>>::from_iter(iterator)
                                   ↑ compiler chọn impl theo KIỂU ĐÍCH X
```

### 2. Lời giải của giảng viên
```rust
impl FromIterator<Transaction> for (f64, usize) {
    fn from_iter<T: IntoIterator<Item = Transaction>>(iter: T) -> Self {
        let mut total_amount = 0.0;
        let mut total_transactions = 0;
        for transaction in iter {
            total_amount += transaction.amount;
            total_transactions += 1;
        }
        (total_amount, total_transactions)
    }
}
// 50 + 120 + 30 → (200.0, 3)
```
Annotation viết `(_, _)` cũng được, compiler vẫn suy ra (đã chạy thử).

**Bổ sung:** thêm `impl<'a> FromIterator<&'a Transaction>` (cần lifetime) để collect được từ `iter()`, **không tiêu thụ** Vec gốc.

### 3. Bài tập về nhà: `HashMap<String, f64>` (lời giải)
```rust
impl FromIterator<Transaction> for HashMap<String, f64> {
    fn from_iter<T: IntoIterator<Item = Transaction>>(iter: T) -> Self {
        let mut map = HashMap::new();
        for t in iter { *map.entry(t.description).or_insert(0.0) += t.amount; }   // cùng mô tả → cộng dồn
        map
    }
}
```
- **Orphan rule:** `HashMap` và `FromIterator` đều là của std, nhưng `Transaction` là kiểu **local**, nên được phép.
- **Không xung đột** với impl có sẵn `FromIterator<(K, V)> for HashMap`, vì `Transaction` khác `(K, V)` (đã compile thử).
- Kết quả: `Groceries` = 80.0 (50 + 30 cộng dồn), `Electricity` = 120.0.

**Cách idiomatic** không cần impl riêng: `.map(|t| (t.description, t.amount)).collect::<HashMap<_, _>>()`. ⚠️ Khóa trùng thì giá trị **sau ghi đè** giá trị trước (`Groceries` = 30.0), **không cộng dồn**.

**Vì sao tuple collect được vào HashMap mà số thì không?**
```
vec![1, 2, 3].into_iter().collect::<HashMap<_, _>>()
⛔ error[E0277]: a value of type `HashMap<_, _>` cannot be built from an iterator over elements of type `{integer}`
   help: ... expected `(_, _)`, found `{integer}`
```
Std chỉ có `impl<K, V, S> FromIterator<(K, V)> for HashMap<K, V, S>`: iterator phải sinh ra **cặp** `(K, V)`.

### 4. Bổ sung: struct có tên và `fold`
- `struct Summary { total, count }` implement `FromIterator`: rõ nghĩa hơn tuple trần.
- `fold`: `.fold((0.0, 0), |(t, c), tx| (t + tx.amount, c + 1))` → cùng kết quả, không cần impl.
- ⚠️ Tiền tệ bằng `f64` có sai số làm tròn. Thực tế nên lưu **số xu kiểu `i64`**.

> 💡 **Embedded:** `Stats { min, max, sum, count }` implement `FromIterator<i16>`: gom thống kê mẫu cảm biến **không cần heap**. Ví dụ `[235, 240, 228, 251].into_iter().collect::<Stats>()` → min 228, max 251.

### 5. 💻 Code đầy đủ (Bài 155–156)
📄 [exercises/s19_155_from_iterator_summary/src/main.rs](../exercises/s19_155_from_iterator_summary/src/main.rs) · chạy: `cargo run -q -p s19_155_from_iterator_summary` · test: `cargo test -p s19_155_from_iterator_summary`
```rust
//! Section 19 - Bài 155–156: collect() với kiểu tự định nghĩa — FromIterator
//! Chạy:      cargo run -q -p s19_155_from_iterator_summary
//! Chạy test: cargo test -p s19_155_from_iterator_summary
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::collections::HashMap;

#[derive(Debug)]
struct Transaction {
    amount: f64,
    description: String,
}

// Chưa có impl này:
// let summary: (f64, usize) = transactions.into_iter().collect();
//     ⛔ error[E0277]: a value of type `(f64, usize)` cannot be built from an iterator over elements of type `Transaction`
//        help: the trait `FromIterator<Transaction>` is not implemented for `(f64, usize)`

// ── Bài 156 (giảng viên) ────────────────────────────────────────────
impl FromIterator<Transaction> for (f64, usize) {
    fn from_iter<T: IntoIterator<Item = Transaction>>(iter: T) -> Self {
        let mut total_amount = 0.0;
        let mut total_transactions = 0;
        for transaction in iter {
            total_amount += transaction.amount;
            total_transactions += 1;
        }
        (total_amount, total_transactions)
    }
}

// ── Bổ sung: bản cho &Transaction → collect từ iter(), không tiêu thụ ─
impl<'a> FromIterator<&'a Transaction> for (f64, usize) {
    fn from_iter<T: IntoIterator<Item = &'a Transaction>>(iter: T) -> Self {
        iter.into_iter()
            .fold((0.0, 0), |(t, c), tx| (t + tx.amount, c + 1))
    }
}

// ── Bài tập về nhà (lời giải): Vec<Transaction> → HashMap<String, f64> ─
impl FromIterator<Transaction> for HashMap<String, f64> {
    fn from_iter<T: IntoIterator<Item = Transaction>>(iter: T) -> Self {
        let mut map = HashMap::new();
        for t in iter {
            *map.entry(t.description).or_insert(0.0) += t.amount; // cùng mô tả → cộng dồn
        }
        map
    }
}

// ── Bổ sung: struct có tên rõ ràng thay cho tuple ───────────────────
#[derive(Debug, PartialEq)]
struct Summary {
    total: f64,
    count: usize,
}

impl FromIterator<Transaction> for Summary {
    fn from_iter<T: IntoIterator<Item = Transaction>>(iter: T) -> Self {
        let (total, count): (f64, usize) = iter.into_iter().collect(); // dùng lại impl tuple
        Summary { total, count }
    }
}

// ── Bổ sung (embedded): thống kê cảm biến, KHÔNG cần heap ───────────
#[derive(Debug, PartialEq)]
struct Stats {
    min: i16,
    max: i16,
    sum: i32,
    count: u16,
}

impl FromIterator<i16> for Stats {
    fn from_iter<T: IntoIterator<Item = i16>>(iter: T) -> Self {
        let mut s = Stats {
            min: i16::MAX,
            max: i16::MIN,
            sum: 0,
            count: 0,
        };
        for x in iter {
            s.min = s.min.min(x);
            s.max = s.max.max(x);
            s.sum += i32::from(x);
            s.count += 1;
        }
        s
    }
}

fn transactions() -> Vec<Transaction> {
    vec![
        Transaction {
            amount: 50.0,
            description: "Groceries".to_string(),
        },
        Transaction {
            amount: 120.0,
            description: "Electricity".to_string(),
        },
        Transaction {
            amount: 30.0,
            description: "Groceries".to_string(),
        },
    ]
}

fn main() {
    let all = transactions();
    let by_ref: (f64, usize) = all.iter().collect(); // không tiêu thụ
    let summary: (f64, usize) = all.into_iter().collect(); // tiêu thụ
    println!("[1] summary (theo giá trị) = {summary:?} · (theo &) = {by_ref:?}");

    let by_desc: HashMap<String, f64> = transactions().into_iter().collect();
    let mut keys: Vec<_> = by_desc.iter().collect();
    keys.sort_by(|a, b| a.0.cmp(b.0));
    println!("[2] HashMap (impl tự viết) = {keys:?}");

    let idiomatic: HashMap<String, f64> = transactions()
        .into_iter()
        .map(|t| (t.description, t.amount))
        .collect(); // ⚠️ khóa trùng → giá trị SAU ghi đè giá trị trước
    println!(
        "[2] map → (k, v) → collect: Groceries = {:?} (bị ghi đè, không cộng dồn)",
        idiomatic.get("Groceries")
    );
    // let m: HashMap<_, _> = vec![1, 2, 3].into_iter().collect();
    //     ⛔ error[E0277]: a value of type `HashMap<_, _>` cannot be built from an iterator over elements of type `{integer}`
    //        help: ... expected `(_, _)`, found `{integer}`

    let s: Summary = transactions().into_iter().collect();
    let fold = transactions()
        .iter()
        .fold((0.0, 0), |(t, c), tx| (t + tx.amount, c + 1));
    println!("[3] Summary = {s:?} · fold = {fold:?}");

    let stats: Stats = [235i16, 240, 228, 251].into_iter().collect();
    println!("[4] Stats nhiệt độ ×10 = {stats:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tuple_summary() {
        let s: (f64, usize) = transactions().into_iter().collect();
        assert_eq!((200.0, 3), s);
    }

    #[test]
    fn tuple_summary_by_ref_does_not_consume() {
        let all = transactions();
        let s: (f64, usize) = all.iter().collect();
        assert_eq!((200.0, 3), s);
        assert_eq!(3, all.len());
    }

    #[test]
    fn hashmap_accumulates_same_description() {
        let m: HashMap<String, f64> = transactions().into_iter().collect();
        assert_eq!(Some(&80.0), m.get("Groceries"));
        assert_eq!(Some(&120.0), m.get("Electricity"));
    }

    #[test]
    fn stats_from_samples() {
        let s: Stats = [5i16, -3, 10].into_iter().collect();
        assert_eq!(
            Stats {
                min: -3,
                max: 10,
                sum: 12,
                count: 3
            },
            s
        );
    }
}
```
**Output:**
```
[1] summary (theo giá trị) = (200.0, 3) · (theo &) = (200.0, 3)
[2] HashMap (impl tự viết) = [("Electricity", 120.0), ("Groceries", 80.0)]
[2] map → (k, v) → collect: Groceries = Some(30.0) (bị ghi đè, không cộng dồn)
[3] Summary = Summary { total: 200.0, count: 3 } · fold = (200.0, 3)
[4] Stats nhiệt độ ×10 = Stats { min: 228, max: 251, sum: 954, count: 4 }
```
**Test:**
```
running 4 tests
test tests::stats_from_samples ... ok
test tests::tuple_summary_by_ref_does_not_consume ... ok
test tests::tuple_summary ... ok
test tests::hashmap_accumulates_same_description ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### ❓ Quiz
**Câu 1.** `collect()` gọi trait nào của kiểu đích?  A. `FromIterator`  B. `IntoIterator`
**Câu 2.** Implement `FromIterator<Transaction> for (f64, usize)` có vi phạm orphan rule không?  A. Có  B. Không, `Transaction` là kiểu local
**Câu 3.** `map(|t| (desc, amount)).collect::<HashMap<_, _>>()` với mô tả trùng?  A. Cộng dồn  B. Giá trị sau ghi đè

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | |
| 2 | **B** | Đã compile thử |
| 3 | **B** | Đã chạy: `Groceries` = 30.0 |

### 📌 Tóm tắt (Bài 155–156)
| Chủ đề | Nhớ gì |
|---|---|
| `FromIterator<A>` | `fn from_iter<T: IntoIterator<Item = A>>(iter: T) -> Self` |
| `collect` | = `FromIterator::from_iter` trên kiểu đích |
| Orphan | Được phép khi tham số của trait là kiểu local |
| Thay thế | `fold`, hoặc `map` sang `(K, V)` rồi collect |

> 🔑 **Ý quan trọng nhất:** implement `FromIterator` thì `collect()` hiểu kiểu của bạn, giống như hiểu `Vec` hay `HashMap`.

---

## Bài 157: filter()

> Có xem trước ở [Bài 152](#bài-152-commonly-used-iterator-adapters). Slide: `rust-part-2-...pdf` trang 306.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng `filter` để giữ phần tử thỏa điều kiện
- Hiểu vì sao closure của `filter` nhận **tham chiếu** (`&&T` với `iter()`)
- Phân biệt `filter` / `filter_map` / `retain` / `partition`

### 1. `filter`: giữ, không biến đổi
```rust
fn filter<P>(self, predicate: P) -> Filter<Self, P>
where P: FnMut(&Self::Item) -> bool
```
- Trả **iterator lười**, **cùng kiểu phần tử** với đầu vào.
- Closure nhận **`&Self::Item`**:

| Nguồn | Item | Tham số closure | Viết |
|---|---|---|---|
| `numbers.iter()` | `&i32` | `&&i32` | `\|x\| **x % 2 == 0` hoặc `\|&&x\| x % 2 == 0` |
| `numbers.iter().copied()` | `i32` | `&i32` | `\|x\| x % 2 == 0` (phép `%` tự xử lý `&i32`) |
| `numbers.into_iter()` | `i32` | `&i32` | `\|&x\| x % 2 == 0` |

- Kết quả: `iter()` → `Vec<&i32>`, còn `copied()` / `into_iter()` → `Vec<i32>`.
- Sơ đồ "iterator vào → closure → iterator ra" của giảng viên chỉ để **hình dung**: thực tế `filter` xử lý **từng phần tử một**, mỗi lần iterator được kéo tiếp.
- Đừng dùng `filter` cho tác dụng phụ. `filter` **chọn**, không **biến đổi**.

### 2. Struct: field tự deref
```rust
points.iter().filter(|p| p.x < 5)     // p: &&Point, nhưng p.x tự deref, không cần (**p).x
```

### 3. String: 3 cách, 3 chi phí
| Cách | Kết quả | Chi phí |
|---|---|---|
| `strings.iter().filter(..)` | `Vec<&String>` | Rẻ nhất (mượn) |
| `strings.iter().filter(..).cloned()` | `Vec<String>` | **Copy trên heap** |
| `strings.into_iter().filter(..)` | `Vec<String>` | Không copy, nhưng `strings` **bị tiêu thụ** |

### 4. Bổ sung: họ hàng của `filter`
| Method | Kết quả (code mẫu) | Ghi chú |
|---|---|---|
| `filter_map(\|s\| s.parse().ok())` | `["12", "abc", "7", "-3", "x9"]` → `[12, 7, -3]` | Lọc + biến đổi một bước |
| `.filter(..).count()` | `count(>2)` = 4 | Đếm |
| `partition(\|x\| x <= 3)` | `[1, 2, 3]` \| `[4, 5, 6]` | Chia làm 2 Vec |
| `retain` (Bài 81) | `[3, 6]` | Lọc **tại chỗ** trên Vec |
| `copied()` vs `cloned()` | | `copied` cho kiểu `Copy` (rẻ), `cloned` gọi `.clone()` |

> 💡 **Embedded:**
> - Bỏ mẫu ADC vượt 12-bit: `samples.iter().copied().filter(|&s| s <= 4095)` → `[512, 498, 530]`.
> - Lấy các cảnh báo đang bật: `alarms.iter().filter(|(_, on)| *on).map(|(n, _)| *n)` → `["OVERTEMP", "DOOR"]`.

### 5. 💻 Code đầy đủ
📄 [projects/s19_157_filter/src/main.rs](../projects/s19_157_filter/src/main.rs) · chạy: `cargo run -q -p s19_157_filter`
```rust
//! Section 19 - Bài 157: filter()
//! Chạy: cargo run -q -p s19_157_filter

#[allow(dead_code)] // y chỉ được đọc qua Debug
#[derive(Debug, Clone)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];

    // ── 1. filter: GIỮ phần tử thỏa điều kiện, KHÔNG đổi kiểu ────────
    let evens = numbers.iter().filter(|x| **x % 2 == 0); // x: &&i32
    print!("[1] for trên filter:");
    for e in evens {
        print!(" {e}");
    }
    println!();
    let v1: Vec<&i32> = numbers.iter().filter(|&&x| x % 2 == 0).collect(); // pattern bóc 2 lớp
    let v2: Vec<i32> = numbers.iter().copied().filter(|x| x % 2 == 0).collect();
    let v3: Vec<i32> = numbers
        .clone()
        .into_iter()
        .filter(|&x| x % 2 == 0)
        .collect(); // x: &i32
    println!("[1] iter → {v1:?} (Vec<&i32>) · copied → {v2:?} · into_iter → {v3:?}");

    // ── 2. Struct: truy cập field tự deref qua && ───────────────────
    let points = [
        Point { x: 1, y: 9 },
        Point { x: 7, y: 2 },
        Point { x: 3, y: 4 },
    ];
    let left: Vec<&Point> = points.iter().filter(|p| p.x < 5).collect(); // không cần (**p).x
    println!("[2] x < 5 → {left:?}");

    // ── 3. String: 3 cách và chi phí ────────────────────────────────
    let strings = vec![
        String::from("UART"),
        String::from("ETHERNET"),
        String::from("SPI"),
    ];
    let short_ref: Vec<&String> = strings.iter().filter(|s| s.len() < 5).collect();
    let short_clone: Vec<String> = strings.iter().filter(|s| s.len() < 5).cloned().collect();
    println!("[3] iter (mượn) → {short_ref:?} · cloned (copy heap) → {short_clone:?}");
    let short_owned: Vec<String> = strings.into_iter().filter(|s| s.len() < 5).collect();
    println!("[3] into_iter (tiêu thụ strings) → {short_owned:?}");

    // ── 4. Bổ sung: filter_map, count, partition, retain ────────────
    let raw = ["12", "abc", "7", "-3", "x9"];
    let nums: Vec<i32> = raw.iter().filter_map(|s| s.parse::<i32>().ok()).collect();
    let cnt = numbers.iter().filter(|x| **x > 2).count();
    let (small, big): (Vec<i32>, Vec<i32>) = numbers.iter().partition(|x| **x <= 3);
    let mut keep = numbers.clone();
    keep.retain(|x| x % 3 == 0); // tại chỗ (Bài 81)
    println!(
        "[4] filter_map(parse) = {nums:?} · count(>2) = {cnt} · partition(≤3) = {small:?} | {big:?} · retain(%3) = {keep:?}"
    );

    // ── 5. Embedded ─────────────────────────────────────────────────
    let samples = [512u16, 4096, 498, 65535, 530];
    let valid: Vec<u16> = samples.iter().copied().filter(|&s| s <= 4095).collect();
    let alarms = [("OVERTEMP", true), ("LOWBATT", false), ("DOOR", true)];
    let active: Vec<&str> = alarms
        .iter()
        .filter(|(_, on)| *on)
        .map(|(name, _)| *name)
        .collect();
    println!("[5] mẫu ADC hợp lệ = {valid:?} · cảnh báo đang bật = {active:?}");
}
```
**Output:**
```
[1] for trên filter: 2 4 6
[1] iter → [2, 4, 6] (Vec<&i32>) · copied → [2, 4, 6] · into_iter → [2, 4, 6]
[2] x < 5 → [Point { x: 1, y: 9 }, Point { x: 3, y: 4 }]
[3] iter (mượn) → ["UART", "SPI"] · cloned (copy heap) → ["UART", "SPI"]
[3] into_iter (tiêu thụ strings) → ["UART", "SPI"]
[4] filter_map(parse) = [12, 7, -3] · count(>2) = 4 · partition(≤3) = [1, 2, 3] | [4, 5, 6] · retain(%3) = [3, 6]
[5] mẫu ADC hợp lệ = [512, 498, 530] · cảnh báo đang bật = ["OVERTEMP", "DOOR"]
```

### 🏋️ Bài tập
**Bài 1:** từ `["ok", "", "  ", "data"]`, giữ chuỗi không rỗng sau `trim`, kết quả là `Vec<&str>`.
- **Lời giải:** `v.iter().copied().filter(|s| !s.trim().is_empty()).collect::<Vec<&str>>()` → `["ok", "data"]`.

**Bài 2 (embedded):** từ `&[(u8, u16)]` (id, giá trị ADC), lấy **id** các cảm biến có giá trị > 3000.
- **Lời giải:** `readings.iter().filter(|(_, v)| *v > 3000).map(|(id, _)| *id).collect::<Vec<u8>>()`. Hoặc gộp một bước: `.filter_map(|&(id, v)| (v > 3000).then_some(id))`.

### ❓ Quiz
**Câu 1.** Closure của `numbers.iter().filter(..)` nhận kiểu?  A. `&i32`  B. `&&i32`
**Câu 2.** `filter` có đổi kiểu phần tử không?  A. Có  B. Không
**Câu 3.** Lọc và parse trong một bước?  A. `filter_map`  B. `partition`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Item `&i32` + `&` của filter |
| 2 | **B** | Chỉ giữ hoặc bỏ |
| 3 | **A** | |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `filter` | `FnMut(&Item) -> bool`, lười, giữ nguyên kiểu |
| Tham số | `iter()` → `&&T` (`**x` / `\|&&x\|`), `into_iter()` / `copied()` → `&T` |
| Họ hàng | `filter_map`, `count`, `partition`, `retain`, `copied` / `cloned` |

> 🔑 **Ý quan trọng nhất:** `filter` **chọn** phần tử. Muốn vừa chọn vừa đổi kiểu thì dùng `filter_map`.

---

## 🏁 Tổng kết Section 19: Closures and Iterators

| Chủ đề | Nhớ gì |
|---|---|
| Closure | Hàm ẩn danh `\|x\| x + 1`, bắt được biến bên ngoài · kiểu tham số tự suy từ lần gọi đầu · mỗi closure là **một kiểu riêng** (2 closure giống hệt vẫn khác kiểu) |
| Cách bắt biến | Mượn đọc (`&`) · mượn sửa (`&mut`, closure phải `let mut`) · `move` (chuyển quyền sở hữu; kiểu Copy thì là bản sao) · closure = struct ẩn danh chứa phần bắt được (0 byte nếu không bắt gì) |
| Fn / FnMut / FnOnce | `Fn` đọc · `FnMut` sửa · `FnOnce` tiêu thụ (gọi 1 lần) · thứ bậc Fn ⊂ FnMut ⊂ FnOnce: nhận `FnOnce` là rộng nhất |
| Truyền closure | `fn(i32) -> i32` (con trỏ hàm, chỉ khi không bắt biến) · generic `F: Fn(..)` (tĩnh, nhanh) · `&dyn Fn` / `Box<dyn Fn>` (động) |
| Closure trong struct | `Box<dyn Fn(..)>` (chứa chung Vec được, cần heap, ngầm `'static`) vs generic `F` (không heap, mỗi instance một kiểu) · gọi bằng `(s.action)(x)` |
| Iterator | Trait `Iterator { type Item; fn next(&mut self) -> Option<Item> }` · `for` = `into_iter()` + gọi `next()` tới khi `None` |
| IntoIterator | "Chuyển kiểu thành iterator" · cài cho `T`, `&T`, `&mut T` → `for x in c` / `&c` / `&mut c` · iterator tự viết cần struct giữ trạng thái |
| iter / iter_mut / into_iter | `&T` / `&mut T` / `T` (tiêu thụ) · HashMap: `(&K, &mut V)` · String không có `iter()`: dùng `chars()`, `bytes()` |
| Adaptor (lười) | `map`, `filter`, `take`, `skip`, `enumerate`, `zip`, `filter_map`… · không chạy cho tới khi bị tiêu thụ · `filter` nhận `&Item` (với `iter()` là `&&T`) |
| Consumer | `collect`, `sum`, `count`, `max`, `find`, `position`, `for_each` · `collect` cần kiểu đích (`Vec<_>`, `HashMap`, `String`, `Result<Vec<_>, _>`) |
| FromIterator | Quyết định `collect()` tạo kiểu đích ra sao · tự cài được cho kiểu của bạn |
| Bẫy | `map` để sửa dữ liệu (lười, không chạy) · `return` trong `for_each` = `continue` · dùng lại iterator đã tiêu thụ (`E0382`) |
| Embedded | Closure generic không cần heap · bảng `[fn(u8); N]` cho handler · chuỗi iterator compile ra vòng lặp nhanh như viết tay · `heapless` cho `collect` trên `no_std` |

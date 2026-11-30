# Section 21: Smart Pointers and Raw Pointers

> Tên section lấy theo slide mở đầu (`rust-part-3.pdf` trang 41: "Smart Pointers and Raw Pointers").
>
> Slide: `rust-part-3.pdf` trang 41–77.

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 168 | Raw Pointers (*mut T and *const T) | [Bài 168](#bài-168-raw-pointers-mut-t-và-const-t) | [s21_168_raw_pointers](../projects/s21_168_raw_pointers/src/main.rs) |
| 169 | Smart Pointer Box<T> | [Bài 169](#bài-169-smart-pointer-boxt) | [s21_169_box_basics](../projects/s21_169_box_basics/src/main.rs) |
| 170 | Box<String> | [Bài 170](#bài-170-boxstring) | [s21_170_box_string](../projects/s21_170_box_string/src/main.rs) |
| 171 | Using Dynamically Sized Type (DST) | [Bài 171](#bài-171-using-dynamically-sized-type-dst) | [s21_171_dst](../projects/s21_171_dst/src/main.rs) |
| 172 | Box<[T]> | [Bài 172](#bài-172-boxt) | [s21_172_boxed_slice](../projects/s21_172_boxed_slice/src/main.rs) |
| 173 | Box<dyn Trait> | [Bài 173](#bài-173-boxdyn-trait) | [s21_173_box_dyn_trait](../projects/s21_173_box_dyn_trait/src/main.rs) |
| 174 | Storing heterogeneous data in a Vector using Box<dyn Trait> | [Bài 174](#bài-174-storing-heterogeneous-data-in-a-vector-using-boxdyn-trait) | [s21_174_hetero_vec](../projects/s21_174_hetero_vec/src/main.rs) |
| 175 | Converting Box<T> into raw pointers and vice versa | [Bài 175](#bài-175-converting-boxt-into-raw-pointers-and-vice-versa) | [s21_175_box_raw](../projects/s21_175_box_raw/src/main.rs) |
| 176 | Borrow of Box<T> | [Bài 176](#bài-176-borrow-of-boxt) | [s21_176_borrow_box](../projects/s21_176_borrow_box/src/main.rs) |
| 177 | Enabling recursive types using Box<T> | [Bài 177](#bài-177-enabling-recursive-types-using-boxt) | [s21_177_recursive_types](../projects/s21_177_recursive_types/src/main.rs) |
| 178 | Rc<T> | [Bài 178](#bài-178-rct) | [s21_178_rc_basics](../projects/s21_178_rc_basics/src/main.rs) |
| 179 | Rc<T>: Weak and strong count | [Bài 179](#bài-179-rct-weak-and-strong-count) | [s21_179_rc_weak](../projects/s21_179_rc_weak/src/main.rs) |
| 180 | Mutating Rc<T> | [Bài 180](#bài-180-mutating-rct) | [s21_180_mutating_rc](../projects/s21_180_mutating_rc/src/main.rs) |
| 181 | Interior mutability | [Bài 181](#bài-181-interior-mutability) | [s21_181_interior_mutability](../projects/s21_181_interior_mutability/src/main.rs) |

➡️ [Tổng kết Section 21](#-tổng-kết-section-21-smart-pointers-and-raw-pointers)

---

## Bài 168: Raw Pointers (`*mut T` và `*const T`)

> Slide: trang 41–46 (trang 42 có 2 ảnh code C/Rust, đã xem).

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Phân biệt **reference** (`&T`, `&mut T`) với **raw pointer** (`*const T`, `*mut T`)
- Tạo raw pointer bằng ép kiểu `as` hoặc cú pháp `&raw const` / `&raw mut`
- Hiểu vì sao **dereference** raw pointer phải nằm trong `unsafe`
- Ánh xạ chính xác 4 kiểu con trỏ `const` trong C sang Rust
- Biết raw pointer dùng vào đâu: FFI với C, truy cập thanh ghi MMIO

### 1. Từ con trỏ C đến raw pointer Rust
Trong C, **mọi** con trỏ đều là "raw pointer": compiler không kiểm tra con trỏ còn hợp lệ hay không.

```c
int main(void) {
    int x = 5;
    int *raw_ptr = &x;
    printf("raw_ptr points to: %d\n", *raw_ptr);   // 5
    *raw_ptr = 10;
    printf("raw_ptr points to: %d\n", *raw_ptr);   // 10
    return 0;
}
```

Code Rust tương đương (slide trang 42):

```rust
fn main() {
    let mut x = 5;
    let raw_ptr = &mut x as *mut i32;   // &mut x (reference) → ép thành *mut i32
    unsafe {
        println!("raw_ptr points to: {}", *raw_ptr);
        *raw_ptr = 10;
        println!("raw_ptr points to: {}", *raw_ptr);
    }
}
```

Từng bước:

| Bước | Ý nghĩa |
|---|---|
| `&mut x` | Tạo **reference** có quyền ghi. Borrow checker theo dõi nó |
| `as *mut i32` | Ép thành **raw pointer**. Từ đây compiler **không theo dõi** nữa |
| `unsafe { *raw_ptr }` | Dereference raw pointer. Lập trình viên tự chịu trách nhiệm |

⚠️ `&x` **không phải** raw pointer. `&x` là reference, có đủ quy tắc ownership, borrowing và lifetime. Muốn có raw pointer phải ép kiểu tường minh.

Muốn `*mut` thì phải đi từ `&mut`. Đi từ `&x` sẽ báo lỗi:

```
error[E0606]: casting `&i32` as `*mut i32` is invalid
 --> e2.rs:3:19
  |
3 |     let raw_ptr = &x as *mut i32;
  |                   ^^^^^^^^^^^^^^
```

Quên `unsafe` khi dereference:

```
error[E0133]: dereference of raw pointer is unsafe and requires unsafe block
 --> e1.rs:4:20
  |
4 |     println!("{}", *raw_ptr);
  |                    ^^^^^^^^ dereference of raw pointer
  |
  = note: raw pointers may be null, dangling or unaligned; they can violate aliasing rules and cause data races: all of these are undefined behavior
```

> 📝 Lỗi "variable does not need to be mutable" mà giảng viên gặp là do viết `let mut raw_ptr = ...`. Biến **con trỏ** không cần `mut`, vì ta không gán lại con trỏ. Ta chỉ ghi vào **dữ liệu** nó trỏ tới:
> ```
> warning: variable does not need to be mutable
>  --> e7.rs:3:9
>   |
> 3 |     let mut raw_ptr = &mut x as *mut i32;
>   |         ----^^^^^^^
>   |         |
>   |         help: remove this `mut`
> ```

### 2. Vì sao dereference raw pointer là unsafe?
Slide trang 43 nêu 5 lý do, đều xoay quanh an toàn bộ nhớ:

| # | Rủi ro | Trong C gọi là |
|---|---|---|
| 1 | Dữ liệu được trỏ tới có thể đã bị giải phóng hoặc move (**không có lifetime**) | Use-after-free, dangling pointer |
| 2 | Có thể trỏ tới địa chỉ không hợp lệ (null, chưa căn chỉnh, vùng nhớ hệ thống) | Segfault, HardFault |
| 3 | Borrow checker **không theo dõi**: nhiều `*mut` cùng trỏ một chỗ vẫn được | Aliasing bug |
| 4 | Kiểu dữ liệu tại địa chỉ có thể không khớp | Type confusion |
| 5 | Đọc/ghi không đồng bộ giữa các thread | Data race |

Tất cả dẫn tới **undefined behavior (UB)**: chương trình có thể chạy đúng, sai, hoặc crash, không đoán trước được.

**(bổ sung) Quan trọng:** **tạo** raw pointer là hoàn toàn an toàn và không cần `unsafe`. Chỉ một số thao tác mới cần `unsafe`: **dereference**, gọi `unsafe fn`, đọc/ghi `static mut`… Lý do: con trỏ chưa dùng thì chưa gây hại gì.

```
       REFERENCE (&T / &mut T)                 RAW POINTER (*const T / *mut T)
  ┌─────────────────────────────────┐     ┌─────────────────────────────────┐
  │ ✅ không bao giờ null            │     │ ❌ có thể null                   │
  │ ✅ luôn trỏ tới dữ liệu còn sống │     │ ❌ có thể dangling               │
  │ ✅ &mut là độc quyền (borrowck)  │     │ ❌ nhiều *mut cùng lúc vẫn được  │
  │ ✅ có lifetime                   │     │ ❌ không có lifetime             │
  │ → kiểm tra lúc COMPILE           │     │ → lập trình viên tự đảm bảo      │
  └─────────────────────────────────┘     │   (unsafe + // SAFETY: …)        │
                                           └─────────────────────────────────┘
```

### 3. Hai loại raw pointer
| Kiểu | Ý nghĩa | Tương đương C |
|---|---|---|
| `*mut T` | Đọc **và ghi** qua con trỏ | `int *p` |
| `*const T` | Chỉ **đọc** qua con trỏ (ý định, không phải dữ liệu bất biến) | `const int *p` |

Slide trang 44 nhấn mạnh: dữ liệu mà `*const T` trỏ tới **không nhất thiết** bất biến. `*const` chỉ thể hiện ý định "không sửa **qua con trỏ này**".

Thử ghi qua `*const`:

```
error[E0594]: cannot assign to `*ptr`, which is behind a `*const` pointer
 --> e3.rs:5:9
  |
5 |         *ptr = 30;
  |         ^^^^^^^^^ `ptr` is a `*const` pointer, so it cannot be written to
  |
help: consider specifying this binding's type
  |
3 |     let ptr: *mut i32 = &x as *const i32;
  |            ++++++++++
```

Trong C, lỗi tương ứng là `error: assignment of read-only location '*ptr'`.

### 4. ⭐ Bảng ánh xạ `const` C ↔ Rust (làm rõ phần giảng viên nói)
Trong C có **hai chỗ** đặt `const`: phía **dữ liệu** (bên trái `*`) và phía **con trỏ** (bên phải `*`). Rust tách hai ý này ra:
- Phía dữ liệu → kiểu `*const T` hay `*mut T`
- Phía con trỏ → biến khai báo `let` hay `let mut`

| C | Rust | Ghi qua `*p`? | Gán `p = &y`? |
|---|---|---|---|
| `int *p` | `let mut p: *mut i32` | ✅ | ✅ |
| `const int *p` | `let mut p: *const i32` | ❌ | ✅ |
| `int *const p` | `let p: *mut i32` | ✅ | ❌ |
| `const int *const p` | `let p: *const i32` | ❌ | ❌ |

Gán lại một con trỏ khai báo bằng `let` (không `mut`):

```
error[E0384]: cannot assign twice to immutable variable `ptr`
 --> e4.rs:5:5
  |
4 |     let ptr = &x as *const i32;
  |         --- first assignment to `ptr`
5 |     ptr = &y;
  |     ^^^^^^^^ cannot assign twice to immutable variable
```

### 5. Raw pointer thiếu gì so với smart pointer (slide trang 45)
| Thiếu | Smart pointer nào có |
|---|---|
| An toàn khi dereference | Mọi smart pointer |
| Tự cấp phát và giải phóng | `Box<T>` (Bài 169) |
| Ownership và borrowing | `Box`, `Rc`, `Arc` |
| Lifetime (dễ dangling) | Reference, `Box` |
| Đếm tham chiếu | `Rc<T>`, `Arc<T>` (Bài 178) |
| Kiểm tra mượn lúc chạy | `RefCell<T>` (Bài 181) |
| An toàn giữa thread | `Arc` + `Mutex` |

Vậy tại sao Rust vẫn có raw pointer? **Để làm việc với C và hệ thống cấp thấp** (slide trang 46): thư viện C, API hệ điều hành, thanh ghi phần cứng. Những API đó đều dùng con trỏ thô.

### 6. (bổ sung) Các công cụ raw pointer thường dùng
| Công cụ | Ý nghĩa |
|---|---|
| `&raw const x` / `&raw mut x` | Tạo raw pointer **trực tiếp**, không qua reference trung gian (ổn định từ Rust 1.82). Nên dùng thay cho `&x as *const _` |
| `std::ptr::addr_of!(x)` | Cách cũ, tương đương `&raw const x` |
| `ptr::null()` / `ptr::null_mut()` / `p.is_null()` | Con trỏ null (= `NULL` trong C) |
| `p.add(n)` | Số học con trỏ: nhảy `n` **phần tử** (không phải `n` byte), giống `p + n` trong C. Phải ở trong `unsafe` |
| `unsafe { &*p }` | Raw pointer → reference (tự đảm bảo còn hợp lệ) |
| `{:p}` | In địa chỉ |
| `ptr::read_volatile` / `write_volatile` | Đọc/ghi **không cho compiler tối ưu bỏ**, dùng cho thanh ghi MMIO |

**`unsafe fn` trong edition 2024:** thân một `unsafe fn` **không còn** tự động là khối unsafe. Thao tác unsafe bên trong vẫn phải bọc `unsafe { }`. Thiếu thì có cảnh báo:

```
warning[E0133]: dereference of raw pointer is unsafe and requires unsafe block
 --> e6.rs:2:5
  |
2 |     *p
  |     ^^ dereference of raw pointer
  |
note: an unsafe function restricts its caller, but its body is safe by default
  = note: `#[warn(unsafe_op_in_unsafe_fn)]` (part of `#[warn(rust_2024_compatibility)]`) on by default
```

**Quy ước `// SAFETY:`:** trước mỗi khối `unsafe`, viết một comment giải thích **vì sao** đoạn đó an toàn. Clippy có lint `undocumented_unsafe_blocks` để bắt buộc quy ước này.

### 7. 💡 Embedded: thanh ghi MMIO
Trên MCU, thanh ghi ngoại vi là các địa chỉ cố định. Ví dụ `GPIO_OUT` của nRF52 ở `0x5000_0504`.

```rust
// Trên MCU thật (KHÔNG chạy trên PC: địa chỉ này không hợp lệ → UB)
const GPIO_OUT: *mut u32 = 0x5000_0504 as *mut u32;

fn led_on(pin: u32) {
    // SAFETY: GPIO_OUT là thanh ghi hợp lệ của chip, chỉ main loop truy cập.
    unsafe {
        let v = core::ptr::read_volatile(GPIO_OUT);
        core::ptr::write_volatile(GPIO_OUT, v | (1 << pin));
    }
}
```

**Vì sao phải dùng volatile?** Compiler không biết phần cứng có thể đổi giá trị thanh ghi bất cứ lúc nào. Nếu ghi thường, compiler có thể:
- gộp nhiều lần ghi thành một;
- bỏ lần đọc thứ hai vì "giá trị chưa đổi".

`read_volatile` / `write_volatile` bắt compiler phát ra **đúng từng** lệnh đọc/ghi, giống `volatile uint32_t *` trong C.

Trong code thực tế, bạn hiếm khi tự viết đoạn này. Các crate **PAC** (sinh từ file SVD) và **HAL** đã bọc raw pointer + volatile thành API an toàn, kiểu `p.P0.out.modify(|r, w| ...)`.

**(bổ sung) FFI:** gọi hàm C từ Rust. Edition 2024 bắt buộc viết `unsafe extern`:

```rust
unsafe extern "C" {
    fn strlen(s: *const core::ffi::c_char) -> usize;
}
```

### 8. 💻 Code đầy đủ
📄 [projects/s21_168_raw_pointers/src/main.rs](../projects/s21_168_raw_pointers/src/main.rs) · chạy: `cargo run -q -p s21_168_raw_pointers`
```rust
//! Section 21 - Bài 168: Raw Pointers (*mut T và *const T)
//! Chạy: cargo run -q -p s21_168_raw_pointers
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::ptr;

fn main() {
    // ── 1. *mut T: con trỏ thô có quyền ghi (ví dụ trên slide) ─────────
    let mut x = 5;
    let raw_ptr = &mut x as *mut i32; // tạo raw pointer: AN TOÀN, không cần unsafe
    // println!("{}", *raw_ptr);
    //     ⛔ error[E0133]: dereference of raw pointer is unsafe and requires unsafe block
    // SAFETY: raw_ptr trỏ tới x còn sống trong scope, đúng kiểu, không ai khác truy cập.
    unsafe {
        println!("[1] raw_ptr points to: {}", *raw_ptr);
        *raw_ptr = 10;
        println!("[1] raw_ptr points to: {}", *raw_ptr);
    }
    println!("[1] x = {x}");

    // let y = 10;
    // let bad = &y as *mut i32;
    //     ⛔ error[E0606]: casting `&i32` as `*mut i32` is invalid

    // ── 2. *const T: "không ghi qua con trỏ này" ───────────────────────
    let a = 10;
    let ptr = &a as *const i32;
    // unsafe { *ptr = 30; }
    //     ⛔ error[E0594]: cannot assign to `*ptr`, which is behind a `*const` pointer
    // SAFETY: ptr trỏ tới a còn sống.
    unsafe {
        println!("[2] *ptr = {}", *ptr);
    }

    // let mut → con trỏ đổi được địa chỉ (giống `const int *p` trong C)
    let b = 20;
    let mut movable = &a as *const i32;
    // SAFETY: a và b đều còn sống.
    unsafe {
        print!("[2] movable -> {}", *movable);
        movable = &b;
        println!(", sau khi gán lại -> {}", *movable);
    }

    // ── 3. (bổ sung) &raw const / &raw mut, addr_of! ────────────────────
    let mut reg = 0u32;
    let p1 = &raw const reg; // *const u32, không qua reference trung gian
    let p2 = ptr::addr_of!(reg); // macro cũ, tương đương
    println!("[3] &raw const == addr_of!: {}", p1 == p2);
    let p3 = &raw mut reg; // *mut u32
    // SAFETY: p3 trỏ tới reg còn sống; không có reference nào khác đang mượn reg.
    unsafe {
        *p3 |= 0b1010;
    }
    println!("[3] reg = {reg:#06b}");

    // ── 4. (bổ sung) null, is_null, in địa chỉ ──────────────────────────
    let null_p: *const i32 = ptr::null();
    let null_m: *mut i32 = ptr::null_mut();
    println!(
        "[4] null_p.is_null() = {}, null_m.is_null() = {}",
        null_p.is_null(),
        null_m.is_null()
    );
    let same = raw_ptr == &raw mut x;
    println!("[4] raw_ptr = {raw_ptr:p}, trỏ đúng x? {same}");

    // ── 5. (bổ sung) Số học con trỏ trên mảng: ptr.add(n) ───────────────
    let samples: [u16; 4] = [100, 200, 300, 400];
    let base = samples.as_ptr(); // *const u16
    let mut sum = 0u32;
    for i in 0..samples.len() {
        // SAFETY: i < len nên base.add(i) vẫn nằm trong mảng.
        let v = unsafe { *base.add(i) };
        sum += u32::from(v);
    }
    println!("[5] sum = {sum}");
    // SAFETY: phần tử 1 và 2 nằm trong mảng.
    unsafe {
        println!(
            "[5] base = {:p}, base.add(1) = {:p} (cách {} byte)",
            base,
            base.add(1),
            (base.add(1) as usize) - (base as usize)
        );
    }

    // ── 6. (bổ sung) Raw pointer -> reference: &*ptr ────────────────────
    let value = 42;
    let rp = &raw const value;
    // SAFETY: rp trỏ tới value còn sống suốt thời gian dùng r.
    let r: &i32 = unsafe { &*rp };
    println!("[6] r = {r}");

    // ── 7. (bổ sung) Mô phỏng thanh ghi MMIO bằng volatile ──────────────
    // Trên MCU thật: const GPIO_OUT: *mut u32 = 0x5000_0504 as *mut u32;
    // Trên PC, địa chỉ đó là UB → dùng một biến cục bộ làm "thanh ghi giả".
    let mut fake_gpio_out: u32 = 0;
    let gpio_out = &raw mut fake_gpio_out;
    set_pin(gpio_out, 3);
    set_pin(gpio_out, 5);
    // SAFETY: gpio_out trỏ tới biến cục bộ còn sống.
    let now = unsafe { ptr::read_volatile(gpio_out) };
    println!("[7] GPIO_OUT = {now:#010b}");

    // ── 8. (bổ sung) unsafe fn: thân hàm vẫn cần unsafe {} (edition 2024)
    let data = 7;
    // SAFETY: &data là con trỏ hợp lệ.
    let got = unsafe { read_raw(&data) };
    println!("[8] read_raw = {got}");
}

/// Bật bit `pin` trong "thanh ghi" mà `reg` trỏ tới.
fn set_pin(reg: *mut u32, pin: u32) {
    // SAFETY: caller đảm bảo reg trỏ tới vùng nhớ u32 hợp lệ (trong demo là biến cục bộ).
    unsafe {
        let old = ptr::read_volatile(reg);
        ptr::write_volatile(reg, old | (1 << pin));
    }
}

/// # Safety
/// `p` phải khác null, căn chỉnh đúng và trỏ tới i32 còn sống.
unsafe fn read_raw(p: *const i32) -> i32 {
    // Edition 2024: thiếu khối unsafe này → warning[E0133] (unsafe_op_in_unsafe_fn)
    // SAFETY: điều kiện đã nêu ở doc comment.
    unsafe { *p }
}
```
Output (địa chỉ thay đổi mỗi lần chạy):
```
[1] raw_ptr points to: 5
[1] raw_ptr points to: 10
[1] x = 10
[2] *ptr = 10
[2] movable -> 10, sau khi gán lại -> 20
[3] &raw const == addr_of!: true
[3] reg = 0b1010
[4] null_p.is_null() = true, null_m.is_null() = true
[4] raw_ptr = 0x3c745ff54c, trỏ đúng x? true
[5] sum = 1000
[5] base = 0x3c745ff708, base.add(1) = 0x3c745ff70a (cách 2 byte)
[6] r = 42
[7] GPIO_OUT = 0b00101000
[8] read_raw = 7
```

### 🏋️ Bài tập
**Bài 1:** viết `unsafe fn swap_raw(a: *mut i32, b: *mut i32)` hoán đổi hai giá trị qua raw pointer.
- **Gợi ý:** dùng biến tạm. Thân hàm phải có `unsafe { }` (edition 2024).
- **Lời giải:**
  ```rust
  /// # Safety
  /// a, b khác null, hợp lệ, căn chỉnh đúng.
  unsafe fn swap_raw(a: *mut i32, b: *mut i32) {
      // SAFETY: theo hợp đồng của hàm.
      unsafe {
          let tmp = *a;
          *a = *b;
          *b = tmp;
      }
  }
  let (mut x, mut y) = (1, 2);
  unsafe { swap_raw(&raw mut x, &raw mut y) };
  println!("[168-1] x = {x}, y = {y}");
  ```
  ```
  [168-1] x = 2, y = 1
  ```

**Bài 2 (embedded):** viết `modify_reg(reg: *mut u32, clear: u32, set: u32)` theo kiểu read-modify-write của thanh ghi: xóa các bit `clear`, bật các bit `set`, dùng volatile.
- **Lời giải:**
  ```rust
  fn modify_reg(reg: *mut u32, clear: u32, set: u32) {
      // SAFETY: demo trên biến cục bộ hợp lệ.
      unsafe {
          let v = std::ptr::read_volatile(reg);
          std::ptr::write_volatile(reg, (v & !clear) | set);
      }
  }
  let mut ctrl: u32 = 0b1111_0000;
  modify_reg(&raw mut ctrl, 0b1100_0000, 0b0000_0011);
  println!("[168-2] ctrl = {ctrl:#010b}");
  ```
  ```
  [168-2] ctrl = 0b00110011
  ```

### ❓ Quiz
**Câu 1.** `let p = &x as *const i32;` (không có `unsafe`) có compile không?
A. Có  B. Không

**Câu 2.** `let x = 10; let p = &x as *mut i32;` báo lỗi gì?
A. E0133  B. E0606  C. E0594

**Câu 3.** `const int *p` trong C tương đương gì trong Rust?
A. `let p: *mut i32`  B. `let mut p: *const i32`  C. `let p: *const i32`

**Câu 4.** Trong khối `unsafe`, borrow checker có bị tắt không?
A. Có  B. Không

**Câu 5.** Vì sao truy cập thanh ghi phải dùng `write_volatile`?
A. Cho nhanh hơn  B. Để compiler không gộp hay bỏ lần ghi  C. Để an toàn với thread

**Câu 6.** Edition 2024: trong `unsafe fn f(p: *const i32) -> i32 { *p }` có cảnh báo không?
A. Không  B. Có: `unsafe_op_in_unsafe_fn`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Tạo raw pointer là an toàn, chỉ dereference mới cần `unsafe` |
| 2 | **B** | `casting &i32 as *mut i32 is invalid`: muốn `*mut` phải đi từ `&mut` |
| 3 | **B** | Dữ liệu chỉ đọc (`*const`), con trỏ gán lại được (`let mut`) |
| 4 | **B** | `unsafe` chỉ mở thêm vài thao tác. Xem chứng minh ở Bài 176 |
| 5 | **B** | Volatile = phát ra đúng từng lệnh truy cập bộ nhớ |
| 6 | **B** | Thân `unsafe fn` vẫn phải có `unsafe { }` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Reference vs raw | `&T`/`&mut T` được kiểm tra lúc compile · `*const T`/`*mut T` không được kiểm tra gì |
| Tạo | `&mut x as *mut T`, `&x as *const T`, `&raw mut x`, `&raw const x` → **an toàn** |
| Dùng | Dereference phải trong `unsafe { }` + comment `// SAFETY:` |
| `*const` | "Không ghi qua con trỏ này" (E0594), không phải dữ liệu bất biến |
| Ánh xạ C | Phía dữ liệu = `*const`/`*mut`, phía con trỏ = `let`/`let mut` |
| Rủi ro | Null, dangling, aliasing, sai kiểu, data race → UB |
| Dùng vào đâu | FFI với C, MMIO (`read_volatile`/`write_volatile`), cấu trúc dữ liệu cấp thấp |

> 🔑 **Ý quan trọng nhất:** raw pointer = con trỏ C trong Rust. Tạo thì thoải mái, nhưng mỗi lần dereference bạn phải tự chứng minh nó an toàn.

---

## Bài 169: Smart Pointer `Box<T>`

> Slide: trang 47–49 (trang 49 là sơ đồ vẽ bằng hình khối, không trích được ảnh; đã dựng lại từ text).

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết các smart pointer của Rust, và `Box<T>` là loại đơn giản nhất
- Hiểu bố cục bộ nhớ của `Box<i32>`: con trỏ trên stack, dữ liệu trên heap
- Đọc và sửa giá trị trong Box, in địa chỉ heap và địa chỉ stack
- Hiểu Box **sở hữu** dữ liệu và tự giải phóng khi ra khỏi scope

### 1. Smart pointer là gì?
**Smart pointer** (con trỏ thông minh) là một struct:
- hoạt động như con trỏ (nhờ trait `Deref`);
- kèm thêm "trí thông minh": **tự giải phóng** (trait `Drop`), **đếm tham chiếu**, **kiểm tra mượn lúc chạy**…

Slide trang 47 liệt kê 8 loại: `Box<T>`, `Rc<T>`, `Arc<T>`, `Cell<T>`, `RefCell<T>`, `Mutex<T>`, `RwLock<T>`, `Cow<B>`. Section này học Box, Rc và RefCell. Arc và Mutex học ở phần concurrency.

Thực ra bạn đã dùng smart pointer từ lâu: `String` và `Vec<T>` cũng sở hữu vùng heap và tự giải phóng.

### 2. `Box<T>`: đặt một giá trị lên heap
```rust
let mut p: Box<i32> = Box::new(100);
```

`Box::new(100)` làm 3 việc:
1. Xin 4 byte trên heap.
2. Chép `100` vào đó.
3. Trả về địa chỉ heap, gói trong `Box`.

```
        STACK (frame của main)                 HEAP
       ┌─────────────────────┐            ┌───────────┐
   p   │  0x500  (8 byte)    │ ─────────▶ │    100    │ 0x500  (4 byte)
       └─────────────────────┘            └───────────┘
        Box<i32> = 1 con trỏ                p SỞ HỮU vùng này
```

⭐ Đây là **ownership**, không phải mượn. `p` không chỉ trỏ tới dữ liệu mà còn **sở hữu** nó (slide trang 49: "'p' is not just pointing to the data; it also owns it").

| Thao tác | Code | Ghi chú |
|---|---|---|
| Đọc | `*p` hoặc in thẳng `{p}` | `println!` tự deref vì `Box<T>` cài `Display` khi `T: Display` |
| Sửa | `*p = 200;` | Biến phải là `let mut p` |
| Địa chỉ heap | `{:p}` với `p` | Giá trị của con trỏ |
| Địa chỉ stack | `{:p}` với `&p` | Nơi biến `p` nằm |

Quên `mut`:

```
error[E0594]: cannot assign to `*p`, as `p` is not declared as mutable
 --> b1.rs:3:5
  |
3 |     *p = 200;
  |     ^^^^^^^^ cannot assign
  |
help: consider changing this to be mutable
  |
2 |     let mut p = Box::new(100);
  |         +++
```

`let val = 100; let q = Box::new(val);`: vì `i32` là `Copy`, `val` được **chép** lên heap. `val` vẫn dùng được và không đổi khi sửa `*q`.

### 3. Kích thước và quyền sở hữu
- `Box<i32>` trên stack chỉ là **một con trỏ**: 8 byte trên máy 64-bit, **4 byte trên MCU 32-bit** (Cortex-M, ESP32).
- **(bổ sung)** `Option<Box<T>>` cũng chỉ 8 byte. Box không bao giờ null, nên Rust dùng giá trị null để biểu diễn `None` (**niche optimization**).
- Box là **chủ duy nhất**. Khi `p` ra khỏi scope, `Drop` chạy và giải phóng heap. Không cần `free`, nên **không thể** double free hay quên free.
- **(bổ sung)** Move một Box chỉ chép **8 byte con trỏ**, dữ liệu trên heap đứng yên. Vì vậy move `Box<[u8; 1024]>` gần như miễn phí.

### 4. 🆚 So với C / FreeRTOS
| | C (`malloc`/`free`) | FreeRTOS (`pvPortMalloc`) | Rust `Box<T>` |
|---|---|---|---|
| Cấp phát | `int *p = malloc(sizeof(int));` | `pvPortMalloc(sizeof(int))` | `Box::new(100)` |
| Kiểm tra lỗi cấp phát | Tự kiểm tra NULL | Tự kiểm tra NULL | Hết bộ nhớ → `handle_alloc_error` (mặc định abort) |
| Giải phóng | `free(p)`: tự nhớ | `vPortFree(p)` | **Tự động** khi ra khỏi scope (RAII) |
| Double free / quên free | Dễ xảy ra | Dễ xảy ra | Compiler chặn |
| Dùng sau khi free | UB | UB | Compiler chặn (E0382) |

### 5. 💡 Embedded
- `Box` cần **global allocator** (bộ cấp phát heap).
  - Trên `std` có sẵn.
  - Trên `no_std` phải `extern crate alloc;` và khai báo một allocator, ví dụ `embedded-alloc` (Cortex-M) hoặc `esp-alloc` (ESP32), kèm một vùng RAM làm heap.
- Nhiều firmware **không dùng heap** để tránh phân mảnh và đảm bảo thời gian thực. Thay vào đó dùng `static`, mảng cố định, hoặc crate `heapless`.
- ⚠️ `Box::new([0u8; 8192])` có thể **tạo mảng trên stack trước** rồi mới chép lên heap. Với task FreeRTOS chỉ có 2–4 KB stack, việc này có thể tràn stack. Cách an toàn: `vec![0u8; 8192].into_boxed_slice()` (Bài 172).
- Box còn dùng cho kiểu đệ quy (Bài 177), trait object (Bài 173) và FFI (Bài 175).

### 6. 💻 Code đầy đủ
📄 [projects/s21_169_box_basics/src/main.rs](../projects/s21_169_box_basics/src/main.rs) · chạy: `cargo run -q -p s21_169_box_basics`
```rust
//! Section 21 - Bài 169: Smart Pointer Box<T>
//! Chạy: cargo run -q -p s21_169_box_basics
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

/// Struct có Drop để thấy rõ thời điểm Box giải phóng bộ nhớ
struct Frame {
    id: u8,
}

impl Drop for Frame {
    fn drop(&mut self) {
        println!("[5]   drop Frame {} (heap được giải phóng)", self.id);
    }
}

fn main() {
    // ── 1. Box::new: cấp phát i32 trên heap ─────────────────────────────
    let mut p: Box<i32> = Box::new(100);
    println!("[1] p = {p}, *p = {}", *p); // Display tự deref
    println!("[1] heap address (giá trị của p) = {:p}", p);
    println!("[1] stack address (của biến p)   = {:p}", &p);

    // let p = Box::new(100); *p = 200;
    //     ⛔ error[E0594]: cannot assign to `*p`, as `p` is not declared as mutable
    *p = 200; // sửa giá trị trên heap
    println!("[1] sau *p = 200 → p = {p}");

    // ── 2. Box::new(val) copy giá trị (i32 là Copy) ─────────────────────
    let val = 100;
    let mut q = Box::new(val);
    *q += 1;
    println!("[2] val = {val}, *q = {q}");

    // ── 3. Kích thước: Box chỉ là 1 con trỏ trên stack ──────────────────
    println!(
        "[3] size_of::<Box<i32>>() = {} byte, size_of::<i32>() = {} byte",
        size_of::<Box<i32>>(),
        size_of::<i32>()
    );
    println!(
        "[3] size_of::<Option<Box<i32>>>() = {} byte (niche: Box không bao giờ null)",
        size_of::<Option<Box<i32>>>()
    );

    // ── 4. (bổ sung) Move một Box: chỉ chép 8 byte con trỏ ─────────────
    let big = Box::new([7u8; 1024]); // 1 KB trên heap
    let addr_before = format!("{:p}", big);
    let moved = big; // move: dữ liệu heap KHÔNG bị copy
    println!(
        "[4] địa chỉ heap trước/sau move giống nhau: {}",
        addr_before == format!("{:p}", moved)
    );
    // println!("{}", big[0]);
    //     ⛔ error[E0382]: borrow of moved value: `big`

    // ── 5. (bổ sung) Drop tự động khi ra khỏi scope ─────────────────────
    {
        let _f = Box::new(Frame { id: 1 });
        println!("[5] trong scope, Frame 1 đang sống trên heap");
    }
    println!("[5] đã ra khỏi scope");
    let f2 = Box::new(Frame { id: 2 });
    drop(f2); // giải phóng sớm
    println!("[5] sau drop(f2)");

    // (bổ sung) Box::into_raw / from_raw / leak → xem Bài 175
}
```
Output:
```
[1] p = 100, *p = 100
[1] heap address (giá trị của p) = 0x254a93d62b0
[1] stack address (của biến p)   = 0x8ca5dff418
[1] sau *p = 200 → p = 200
[2] val = 100, *q = 101
[3] size_of::<Box<i32>>() = 8 byte, size_of::<i32>() = 4 byte
[3] size_of::<Option<Box<i32>>>() = 8 byte (niche: Box không bao giờ null)
[4] địa chỉ heap trước/sau move giống nhau: true
[5] trong scope, Frame 1 đang sống trên heap
[5]   drop Frame 1 (heap được giải phóng)
[5] đã ra khỏi scope
[5]   drop Frame 2 (heap được giải phóng)
[5] sau drop(f2)
```

### 🏋️ Bài tập
**Bài 1:** cho `struct Big { samples: [u16; 512] }`. In `size_of::<Big>()` và `size_of::<Box<Big>>()`. Giải thích kết quả.
- **Lời giải:**
  ```rust
  struct Big { samples: [u16; 512] }
  println!("[169-1] Big = {} B, Box<Big> = {} B", size_of::<Big>(), size_of::<Box<Big>>());
  ```
  ```
  [169-1] Big = 1024 B, Box<Big> = 8 B
  ```
  Box chỉ giữ con trỏ. Truyền hay move `Box<Big>` chỉ tốn 8 byte thay vì 1 KB.

**Bài 2:** viết `fn make_frame(id: u8) -> Box<Frame>`. `Frame` có `Drop` in ra thông báo. Chứng minh Frame **không** bị drop khi hàm kết thúc mà bị drop ở cuối `main`.
- **Lời giải:**
  ```rust
  fn make_frame(id: u8) -> Box<Frame> {
      let f = Box::new(Frame { id });
      println!("[169-2]   make_frame tạo Frame {id}");
      f // move ra ngoài, KHÔNG drop ở đây
  }
  let f = make_frame(7);
  println!("[169-2] main nhận Frame {}", f.id);
  ```
  ```
  [169-2]   make_frame tạo Frame 7
  [169-2] main nhận Frame 7
  [169-2]   drop Frame 7
  ```

### ❓ Quiz
**Câu 1.** `let p = Box::new(5u8);` trên MCU 32-bit, `p` chiếm bao nhiêu byte stack?
A. 1  B. 4  C. 8

**Câu 2.** `let p = Box::new(1); *p = 2;` có compile không?
A. Có  B. Không, E0594

**Câu 3.** `let v = 7; let b = Box::new(v); println!("{v}");` có compile không?
A. Có (`i32` là Copy)  B. Không (E0382)

**Câu 4.** Ai giải phóng vùng heap của Box?
A. Phải gọi `free`  B. `Drop` của Box, khi chủ sở hữu ra khỏi scope

**Câu 5.** `size_of::<Option<Box<i32>>>()` trên máy 64-bit?
A. 8  B. 16

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Box = 1 con trỏ, bằng kích thước địa chỉ |
| 2 | **B** | Sửa qua Box cần `let mut` |
| 3 | **A** | `v` được chép lên heap |
| 4 | **B** | RAII: tự động, đúng một lần |
| 5 | **A** | Niche: `None` = null |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Smart pointer | Struct hoạt động như con trỏ + tự quản lý (Deref + Drop) |
| `Box<T>` | Đặt `T` lên heap · stack chỉ giữ 1 con trỏ (8 B / 4 B trên MCU) |
| Ownership | Box **sở hữu** dữ liệu, duy nhất · ra khỏi scope → tự free |
| Đọc/sửa | `*p`, `*p = ..` (cần `mut`) · in trực tiếp `{p}` |
| Move | Chỉ chép con trỏ, dữ liệu heap không đổi chỗ |
| Embedded | Cần allocator (`alloc` + `embedded-alloc`/`esp-alloc`) · cẩn thận mảng lớn tạo trên stack |
| Liên quan | `into_raw`/`from_raw`/`leak` → Bài 175 |

> 🔑 **Ý quan trọng nhất:** `Box<T>` = `malloc` + `free` tự động, có chủ sở hữu rõ ràng. Không thể quên free, không thể free hai lần.

---

## Bài 170: `Box<String>`

> Slide: trang 50–51 (trang 50 là ảnh tiêu đề; trang 51 là sơ đồ vẽ bằng hình khối, đã dựng lại từ text).

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết `Box::new(s)` **move** `String` vào Box
- Vẽ được bố cục bộ nhớ **trước và sau** khi boxing một String
- Chứng minh bằng địa chỉ thật rằng dữ liệu ký tự **không bị chép**
- Phân biệt `String`, `Box<String>`, `Box<str>`, `&str`

### 1. Boxing một String
```rust
let s = String::from("Good day");
let boxed_string: Box<String> = Box::new(s);
println!("{}", boxed_string);
```

`String` không phải `Copy`, nên `Box::new(s)` **move** `s` vào Box. Dùng lại `s`:

```
error[E0382]: borrow of moved value: `s`
 --> b2.rs:5:16
  |
2 |     let s = String::from("Good day");
  |         - move occurs because `s` has type `String`, which does not implement the `Copy` trait
3 |     let boxed_string = Box::new(s);
  |                                 - value moved here
4 |     println!("{boxed_string}");
5 |     println!("{s}");
  |                ^ value borrowed here after move
```

### 2. ⭐ Bố cục bộ nhớ trước và sau
`String` gồm 3 trường (24 byte): `ptr`, `len`, `capacity`. Phần **dữ liệu ký tự** nằm ở chỗ khác trên heap.

```
TRƯỚC:  let s = String::from("Good day");

        STACK                                  HEAP
       ┌──────────────────────────┐        ┌──────────────┐
   s   │ ptr=0x500 │ len=8 │ cap=8 │ ────▶ │ "Good day"   │ 0x500
       └──────────────────────────┘        └──────────────┘
            24 byte metadata

SAU:   let boxed_string = Box::new(s);

        STACK                     HEAP
       ┌───────────┐          ┌──────────────────────────┐       ┌──────────────┐
boxed_ │ 0x800 (8B)│ ───────▶ │ ptr=0x500 │ len=8 │ cap=8 │ ────▶ │ "Good day"   │ 0x500
string └───────────┘          └──────────────────────────┘       └──────────────┘
                               0x800: metadata ĐƯỢC CHUYỂN         dữ liệu KHÔNG đổi chỗ,
                               lên một vùng heap MỚI               KHÔNG bị chép
```

Chỉ **24 byte metadata** được move sang một vùng heap mới (0x800). Chuỗi `"Good day"` vẫn ở nguyên 0x500. Output thật ở mục 4 chứng minh điều này: `as_ptr()` trước và sau khi boxing **giống hệt nhau**.

### 3. (bổ sung) `Box<String>` hiếm khi hữu ích, dùng `Box<str>`
`Box<String>` là **hai lần trỏ** (Box → String → ký tự): tốn **hai lần cấp phát**, truy cập chậm hơn một bậc. Thực tế gần như không ai dùng.

Nếu muốn một chuỗi **sở hữu, không thay đổi**, hãy dùng `Box<str>`:

| Kiểu | Kích thước trên stack | Cấp phát heap | Sửa được? |
|---|---|---|---|
| `String` | 24 B (ptr, len, cap) | 1 | ✅ push, insert |
| `Box<String>` | 8 B | **2** | ✅ (qua Box) |
| `Box<str>` | 16 B (ptr, len), **fat pointer** | 1, vừa khít `len` | ❌ |
| `&str` | 16 B (ptr, len) | 0 (mượn) | ❌ |

- `String::into_boxed_str()` → `Box<str>`. Capacity thừa bị cắt bỏ.
- `Box<str>::into_string()` → lại thành `String`.

### 4. 💡 Embedded
- Mỗi lần cấp phát heap tốn thêm **header của allocator** (thường 4–8 byte) và làm **phân mảnh** heap. `Box<String>` cấp phát 2 lần cho cùng một chuỗi là lãng phí trên MCU có 64 KB RAM.
- Tên thiết bị hay chuỗi cấu hình đọc một lần lúc khởi động: dùng `Box<str>` (vừa khít, không sửa nữa), hoặc `heapless::String<N>` nếu không có heap.

### 5. 💻 Code đầy đủ
📄 [projects/s21_170_box_string/src/main.rs](../projects/s21_170_box_string/src/main.rs) · chạy: `cargo run -q -p s21_170_box_string`
```rust
//! Section 21 - Bài 170: Box<String>
//! Chạy: cargo run -q -p s21_170_box_string
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. String trên stack: {ptr, len, cap} → dữ liệu ký tự trên heap ─
    let s = String::from("Good day");
    let data_before = s.as_ptr(); // địa chỉ các byte "Good day"
    let meta_on_stack = &raw const s; // địa chỉ bộ 3 {ptr,len,cap} (đang ở stack)
    println!("[1] s = {s:?}, len = {}, cap = {}", s.len(), s.capacity());
    println!("[1] metadata của s ở (stack) : {meta_on_stack:p}");
    println!("[1] dữ liệu ký tự ở (heap)  : {data_before:p}");

    // ── 2. Box::new(s): s bị MOVE vào box ───────────────────────────────
    let boxed_string: Box<String> = Box::new(s);
    println!("[2] boxed_string = {boxed_string}");
    // println!("{s}");
    //     ⛔ error[E0382]: borrow of moved value: `s`

    // ── 3. Metadata chuyển lên heap, dữ liệu ký tự KHÔNG bị chép ────────
    println!("[3] boxed_string (stack) ở  : {:p}", &boxed_string);
    println!("[3] metadata giờ ở (heap)   : {:p}", boxed_string);
    println!("[3] dữ liệu ký tự ở (heap)  : {:p}", boxed_string.as_ptr());
    println!(
        "[3] dữ liệu ký tự có bị chép? {}",
        if boxed_string.as_ptr() == data_before {
            "KHÔNG (cùng địa chỉ)"
        } else {
            "CÓ"
        }
    );

    // ── 4. Kích thước ──────────────────────────────────────────────────
    println!(
        "[4] size_of: String = {}, Box<String> = {}, Box<str> = {}, &str = {}",
        size_of::<String>(),
        size_of::<Box<String>>(),
        size_of::<Box<str>>(),
        size_of::<&str>()
    );

    // ── 5. (bổ sung) Box<str>: 1 lần cấp phát, không có capacity ────────
    let mut name = String::with_capacity(32);
    name.push_str("UART1");
    println!("[5] name: len = {}, cap = {}", name.len(), name.capacity());
    let frozen: Box<str> = name.into_boxed_str(); // co capacity về đúng len
    println!("[5] frozen = {frozen}, len = {}", frozen.len());
    // frozen.push_str("!");
    //     ⛔ error[E0599]: no method named `push_str` found for struct `Box<str>`
    let back: String = frozen.into_string(); // muốn sửa tiếp thì đổi lại String
    println!("[5] back = {back}, cap = {}", back.capacity());

    // ── 6. Deref: Box<String> dùng như &str ─────────────────────────────
    print_label(&boxed_string); // &Box<String> → &String → &str
    println!("[6] chữ hoa: {}", boxed_string.to_uppercase());
}

fn print_label(label: &str) {
    println!("[6] print_label nhận &str: {label}");
}
```
Output (địa chỉ thay đổi mỗi lần chạy; chú ý hai dòng "dữ liệu ký tự" **trùng địa chỉ**):
```
[1] s = "Good day", len = 8, cap = 8
[1] metadata của s ở (stack) : 0xe808fff140
[1] dữ liệu ký tự ở (heap)  : 0x251b3274e70
[2] boxed_string = Good day
[3] boxed_string (stack) ở  : 0xe808fff238
[3] metadata giờ ở (heap)   : 0x251b327c9f0
[3] dữ liệu ký tự ở (heap)  : 0x251b3274e70
[3] dữ liệu ký tự có bị chép? KHÔNG (cùng địa chỉ)
[4] size_of: String = 24, Box<String> = 8, Box<str> = 16, &str = 16
[5] name: len = 5, cap = 32
[5] frozen = UART1, len = 5
[5] back = UART1, cap = 5
[6] print_label nhận &str: Good day
[6] chữ hoa: GOOD DAY
```

### 🏋️ Bài tập
**Bài 1:** `let a: Box<String> = Box::new(String::from("ESP32")); let b = a.clone();`. Dữ liệu ký tự của `a` và `b` có chung địa chỉ không?
- **Lời giải:** không. `clone` của `Box<String>` là **deep clone**: tạo Box mới, String mới và chuỗi mới.
  ```rust
  println!("[170-1] cùng dữ liệu ký tự? {}, cùng metadata? {}",
      a.as_ptr() == b.as_ptr(), std::ptr::eq(&*a, &*b));
  ```
  ```
  [170-1] cùng dữ liệu ký tự? false, cùng metadata? false
  ```

**Bài 2:** viết `fn freeze(s: String) -> Box<str>` cho tên thiết bị đọc lúc khởi động. In `len` và `size_of_val(&f)`.
- **Lời giải:**
  ```rust
  fn freeze(s: String) -> Box<str> { s.into_boxed_str() }
  let mut s = String::with_capacity(64);
  s.push_str("nRF52840");
  let f = freeze(s);
  println!("[170-2] frozen = {f}, len = {}, size_of_val(&f) = {} B", f.len(), size_of_val(&f));
  ```
  ```
  [170-2] frozen = nRF52840, len = 8, size_of_val(&f) = 16 B
  ```

### ❓ Quiz
**Câu 1.** Sau `let b = Box::new(s);` (với `s: String`), `s` còn dùng được không?
A. Có  B. Không, `s` đã bị move

**Câu 2.** `Box::new(s)` có chép các byte của chuỗi không?
A. Có  B. Không, chỉ move 24 byte metadata

**Câu 3.** `size_of::<Box<String>>()` trên máy 64-bit?
A. 8  B. 24  C. 32

**Câu 4.** `Box<str>` khác `Box<String>` ở điểm nào?
A. Không khác  B. `Box<str>` là fat pointer 16 B, chỉ 1 lần cấp phát, không có capacity

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | String không phải Copy, E0382 |
| 2 | **B** | Dữ liệu ký tự đứng yên, `as_ptr()` không đổi |
| 3 | **A** | Box của kiểu Sized = 1 con trỏ |
| 4 | **B** | `Box<str>` trỏ thẳng vào chuỗi |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `Box::new(s)` | Move String vào Box: `s` hết hiệu lực |
| Bộ nhớ | 24 B metadata chuyển lên heap mới · dữ liệu ký tự **không** đổi chỗ |
| Kích thước | `String` 24 · `Box<String>` 8 · `Box<str>` 16 · `&str` 16 |
| Thực tế | `Box<String>` = 2 lần trỏ, 2 lần cấp phát → dùng `Box<str>` (`into_boxed_str`) |

> 🔑 **Ý quan trọng nhất:** boxing chỉ di chuyển **phần đầu** (metadata) của giá trị. Dữ liệu mà giá trị đó trỏ tới thì đứng yên.

---

## Bài 171: Using Dynamically Sized Type (DST)

> Slide: trang 52–56 (trang 55, 56 là ảnh code; trang 53 là bảng Sized vs DST).

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Phân biệt kiểu **có kích thước cố định** (Sized) với **DST** (Dynamically Sized Type)
- Hiểu vì sao `let s: [i32] = ...` không compile được
- Biết hai cách dùng DST: sau **reference** hoặc sau **smart pointer**
- Dùng `?Sized` để hàm generic nhận được cả DST

### 1. Sized vs DST
**DST** là kiểu mà **kích thước chỉ biết lúc chạy**, compile time không biết.

| Loại | Ví dụ | Kích thước |
|---|---|---|
| Sized | `i32`, `bool`, `char`, `f32`, `u8`, struct, enum, `[i32; 5]` | Biết lúc compile (struct = tổng các field + padding) |
| DST | `[T]` (slice), `str`, `dyn Trait` | Chỉ biết lúc chạy |

Compiler cần biết kích thước **mọi biến cục bộ** để cấp chỗ trên stack frame. DST không có kích thước cố định nên **không thể** đặt trực tiếp vào biến:

```rust
let array1 = [1, 2, 3, 4];          // [i32; 4]: 16 byte, Sized
let slice: [i32] = array1[0..=2];   // ⛔
```
```
error[E0277]: the size for values of type `[i32]` cannot be known at compilation time
 --> d1.rs:3:9
  |
3 |     let slice: [i32] = array1[0..=2];
  |         ^^^^^ doesn't have a size known at compile-time
  |
  = help: the trait `Sized` is not implemented for `[i32]`
  = note: all local variables must have a statically known size
help: consider borrowing here
  |
3 |     let slice: &[i32] = array1[0..=2];
  |                +
```

Compiler gợi ý thêm `&`: đặt DST **sau một con trỏ**.

> 📝 Gọi cho đúng: `[i32]` là **slice**, `&[i32]` là **slice reference** (tham chiếu tới slice). Hằng ngày người ta gọi chung `&[i32]` là "slice".

### 2. Hai cách dùng DST (slide trang 54, 57)
| Cách | Slice | Trait object |
|---|---|---|
| Sau reference (mượn) | `&[T]`, `&mut [T]` | `&dyn Trait`, `&mut dyn Trait` |
| Sau smart pointer (sở hữu) | `Box<[T]>`, `Rc<[T]>`, `Arc<[T]>` | `Box<dyn Trait>` |

Con trỏ tới DST là **fat pointer** (con trỏ béo, 2 word). Đã gặp ở Section 6 (slice) và Section 18 (vtable):

```
&[i32] (16 B trên stack)                    DỮ LIỆU
┌────────────┬─────────┐            ┌────┬────┬────┬────┐
│ ptr ───────┼──┐      │            │ 1  │ 2  │ 3  │ 4  │  array1
│            │  │ len=3│            └────┴────┴────┴────┘
└────────────┴──┼──────┘              ▲
                └─────────────────────┘   chỉ "nhìn" 3 phần tử đầu

&dyn Trait (16 B)  = { ptr tới dữ liệu, ptr tới vtable }
```

Kích thước của DST nằm **trong fat pointer** (`len`) hoặc **trong vtable** (field size). Nhờ vậy, bản thân con trỏ có kích thước cố định.

### 3. (bổ sung) Bảng kích thước con trỏ
| Kiểu | Kích thước (64-bit) | Gồm |
|---|---|---|
| `&i32` | 8 | ptr (thin) |
| `&[i32]` | 16 | ptr + len |
| `&str` | 16 | ptr + len |
| `Box<[i32]>` | 16 | ptr + len |
| `&dyn Display` | 16 | ptr + vtable |

- `size_of::<T>()` cần `T: Sized`.
- `size_of_val(&x)` đo **lúc chạy**, nên dùng được cho DST: `size_of_val(slice)` = 3 × 4 = 12 byte dữ liệu.
- **`str` cũng là DST**:
  - `"UART"` có kiểu `&'static str`, trỏ vào chuỗi trong `.rodata`;
  - `String` thì Sized (24 B), vì nó chỉ giữ ptr, len, cap.

### 4. (bổ sung) Trait `Sized` và `?Sized`
Mọi tham số generic **ngầm định** có bound `T: Sized`. Vì vậy hàm sau **không** nhận được slice:

```rust
fn print<T: Debug>(x: &T) { println!("{x:?}"); }
print(&a[..]);  // ⛔
```
```
error[E0277]: the size for values of type `[{integer}]` cannot be known at compilation time
 --> d2.rs:5:11
  |
5 |     print(&a[..]);
  |     ----- ^^^^^^ doesn't have a size known at compile-time
  |     |
  |     required by a bound introduced by this call
  |
  = help: the trait `Sized` is not implemented for `[{integer}]`
note: required by an implicit `Sized` bound in `print`
help: consider relaxing the implicit `Sized` restriction
  |
2 | fn print<T: Debug + ?Sized>(x: &T) { println!("{x:?}"); }
  |                   ++++++++
```

`?Sized` nghĩa là "**có thể** không Sized". Khi đó `T` chỉ được dùng sau con trỏ (`&T`, `Box<T>`), và hàm nhận được cả `[i32]`, `str`, `dyn Trait`.

**(bổ sung, nâng cao)** Struct có field **cuối** là DST thì cả struct cũng thành DST. Ví dụ `struct Packet { len: u16, data: [u8] }`: chỉ dùng được qua con trỏ, và tạo ra khá phức tạp. Ít gặp, chỉ cần biết là có.

### 5. 💡 Embedded
- API HAL nhận **slice** thay vì mảng cố định: `spi.write(&[u8])`, `uart.read(&mut [u8])`. Một hàm dùng được cho buffer mọi độ dài, không cần generic theo `N`.
- Trên MCU 32-bit, fat pointer = 2 × 4 = **8 byte**: truyền `&[u8]` tốn 2 thanh ghi (r0 = ptr, r1 = len), giống `(uint8_t *buf, size_t len)` trong C nhưng **không thể lệch** nhau.
- Không có heap: lấy slice từ `static mut BUF: [u8; 256]` (qua `&raw mut` + `unsafe`), hoặc dùng `static_cell`. Không cần `Box<[T]>`.

### 6. 💻 Code đầy đủ
📄 [projects/s21_171_dst/src/main.rs](../projects/s21_171_dst/src/main.rs) · chạy: `cargo run -q -p s21_171_dst`
```rust
//! Section 21 - Bài 171: Using Dynamically Sized Type (DST)
//! Chạy: cargo run -q -p s21_171_dst
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::fmt::{Debug, Display};

fn main() {
    // ── 1. Kiểu có kích thước cố định (Sized) ───────────────────────────
    let array1 = [1, 2, 3, 4]; // [i32; 4]
    println!(
        "[1] i32 = {} B, [i32; 4] = {} B, bool = {} B, char = {} B",
        size_of::<i32>(),
        size_of::<[i32; 4]>(),
        size_of::<bool>(),
        size_of::<char>()
    );

    // ── 2. [i32] là DST → phải đứng sau một con trỏ ─────────────────────
    // let slice: [i32] = array1[0..=2];
    //     ⛔ error[E0277]: the size for values of type `[i32]` cannot be known at compilation time
    //        help: consider borrowing here: `&[i32]`
    let slice: &[i32] = &array1[0..=2]; // slice reference = fat pointer
    println!("[2] slice = {slice:?}");
    println!(
        "[2] size_of_val(slice) = {} B (dữ liệu, biết lúc chạy), size_of::<&[i32]>() = {} B",
        size_of_val(slice),
        size_of::<&[i32]>()
    );

    // ── 3. (bổ sung) Bảng kích thước con trỏ: mỏng vs béo ───────────────
    println!("[3] &i32          = {} B (thin)", size_of::<&i32>());
    println!("[3] &[i32]        = {} B (ptr + len)", size_of::<&[i32]>());
    println!("[3] &str          = {} B (ptr + len)", size_of::<&str>());
    println!(
        "[3] Box<[i32]>    = {} B (ptr + len)",
        size_of::<Box<[i32]>>()
    );
    println!(
        "[3] &dyn Display  = {} B (ptr + vtable)",
        size_of::<&dyn Display>()
    );

    // ── 4. (bổ sung) str cũng là DST ────────────────────────────────────
    let s: &str = "UART"; // str nằm trong .rodata, &str là fat pointer
    let owned = String::from("SPI"); // String: Sized (ptr, len, cap)
    println!(
        "[4] size_of_val(\"UART\") = {}, size_of::<String>() = {}",
        size_of_val(s),
        size_of::<String>()
    );

    // ── 5. (bổ sung) ?Sized: generic nhận được cả DST ───────────────────
    // fn print<T: Debug>(x: &T)  → print(&array1[..]) lỗi
    //     ⛔ error[E0277]: the size for values of type `[{integer}]` cannot be known at compilation time
    //        help: consider relaxing the implicit `Sized` restriction: `T: Debug + ?Sized`
    print_any(&array1[..]); // T = [i32]
    print_any("hello"); // T = str
    print_any(&owned); // T = String (Sized vẫn được)
    print_any(&42); // T = i32

    // ── 6. (bổ sung) Bộ đệm nhận: hàm nhận &[u8] làm việc với mọi độ dài
    let rx_small: [u8; 4] = [0x12, 0x34, 0x56, 0x78];
    let rx_big: [u8; 64] = std::array::from_fn(|i| i as u8);
    println!(
        "[6] checksum 4 B = {:#04x}, 64 B = {:#04x}",
        checksum(&rx_small),
        checksum(&rx_big)
    );
}

fn print_any<T: Debug + ?Sized>(x: &T) {
    println!("[5] {:?} (size_of_val = {} B)", x, size_of_val(x));
}

/// Kiểu HAL: nhận slice thay vì mảng cố định → dùng cho buffer bất kỳ độ dài
fn checksum(buf: &[u8]) -> u8 {
    buf.iter().fold(0u8, |acc, &b| acc.wrapping_add(b))
}
```
Output:
```
[1] i32 = 4 B, [i32; 4] = 16 B, bool = 1 B, char = 4 B
[2] slice = [1, 2, 3]
[2] size_of_val(slice) = 12 B (dữ liệu, biết lúc chạy), size_of::<&[i32]>() = 16 B
[3] &i32          = 8 B (thin)
[3] &[i32]        = 16 B (ptr + len)
[3] &str          = 16 B (ptr + len)
[3] Box<[i32]>    = 16 B (ptr + len)
[3] &dyn Display  = 16 B (ptr + vtable)
[4] size_of_val("UART") = 4, size_of::<String>() = 24
[5] [1, 2, 3, 4] (size_of_val = 16 B)
[5] "hello" (size_of_val = 5 B)
[5] "SPI" (size_of_val = 24 B)
[5] 42 (size_of_val = 4 B)
[6] checksum 4 B = 0x14, 64 B = 0xe0
```

### 🏋️ Bài tập
**Bài 1:** viết `fn average(xs: &[f32]) -> f32`. Gọi được với mảng, `Vec` và một đoạn của mảng.
- **Lời giải:**
  ```rust
  fn average(xs: &[f32]) -> f32 {
      if xs.is_empty() { return 0.0; }
      xs.iter().sum::<f32>() / xs.len() as f32
  }
  let arr = [1.0, 2.0, 3.0, 4.0];
  let v = vec![10.0, 20.0];
  println!("[171-1] avg(arr) = {}, avg(vec) = {}, avg(&arr[1..3]) = {}",
      average(&arr), average(&v), average(&arr[1..3]));
  ```
  ```
  [171-1] avg(arr) = 2.5, avg(vec) = 15, avg(&arr[1..3]) = 2.5
  ```

**Bài 2:** viết `fn byte_size<T: ?Sized>(x: &T) -> usize` trả về số byte dữ liệu. Thử với `"ADC0"`, `&samples[..]` (`[u16; 6]`) và `&0u64`.
- **Lời giải:**
  ```rust
  fn byte_size<T: ?Sized>(x: &T) -> usize { size_of_val(x) }
  ```
  ```
  [171-2] str = 4, [u16] = 12, u64 = 8
  ```

### ❓ Quiz
**Câu 1.** Kiểu nào là DST?
A. `[i32; 4]`  B. `[i32]`  C. `&[i32]`

**Câu 2.** `size_of::<&[u8]>()` trên máy 64-bit?
A. 8  B. 16

**Câu 3.** `let s: str = *"abc";` có compile không?
A. Có  B. Không, E0277

**Câu 4.** `fn f<T>(x: &T)` gọi với `f("hi")` được không?
A. Được  B. Không, vì ngầm có `T: Sized` mà `str` không Sized

**Câu 5.** `size_of_val(&[1u8, 2, 3][..])` = ?
A. 3  B. 16

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `[i32; 4]` Sized, `&[i32]` là con trỏ (Sized) |
| 2 | **B** | ptr + len |
| 3 | **B** | Biến cục bộ phải Sized |
| 4 | **B** | Cần `T: ?Sized` |
| 5 | **A** | Đo dữ liệu: 3 × 1 byte |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| DST | Kích thước chỉ biết lúc chạy: `[T]`, `str`, `dyn Trait` |
| Dùng DST | Luôn sau con trỏ: `&[T]`, `&str`, `&dyn Trait`, `Box<[T]>`, `Box<dyn Trait>` |
| Fat pointer | Slice: ptr + len · dyn: ptr + vtable · 16 B (8 B trên MCU 32-bit) |
| `Sized` | Bound ngầm của generic · `?Sized` để nhận cả DST |
| Đo | `size_of::<T>()` cần Sized · `size_of_val(&x)` đo lúc chạy |

> 🔑 **Ý quan trọng nhất:** không cất DST trực tiếp được. Luôn cất **con trỏ béo** tới nó, và kích thước nằm trong con trỏ đó.

---

## Bài 172: `Box<[T]>`

> Slide: trang 54–56.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Phân biệt **borrowed slice** `&[T]` với **owned (boxed) slice** `Box<[T]>`
- Tạo `Box<[T]>` từ slice, `Vec` hoặc iterator
- Biết khi nào phải dùng bản sở hữu (trả dữ liệu ra khỏi hàm)
- So sánh `Box<[T]>` với `Vec<T>`

### 1. `[T]` là DST, nhưng `Box<[T]>` thì Sized
"Box của bất cứ thứ gì cũng có kích thước cố định": `Box<[T]>` là fat pointer 16 byte (ptr + len).

| | Borrowed `&[T]` | Owned `Box<[T]>` |
|---|---|---|
| Sở hữu dữ liệu? | ❌ mượn | ✅ sở hữu (trên heap) |
| Ràng buộc lifetime | Dữ liệu gốc phải sống lâu hơn slice | Không |
| Giải phóng | Không (chủ gốc lo) | Tự động khi drop |
| Dùng khi | Đọc hay xử lý một phần mảng/Vec | Cần giữ dữ liệu độc lập, trả ra khỏi hàm |

### 2. Tạo `Box<[T]>`
```rust
let array1 = [1, 2, 3, 4, 5, 6];
let s1: Box<[i32]> = Box::from(&array1[0..=5]);               // COPY lên heap
let s1b: Box<[i32]> = array1[0..=2].to_vec().into_boxed_slice(); // slice → Vec → Box<[T]>
```

- `Box::from(&[T])` **chép** các phần tử lên heap. `s1` không còn liên quan gì tới `array1`. Output cho thấy `s1.as_ptr() != array1.as_ptr()`.
- `to_vec()` (của slice) → `Vec<T>`, rồi `into_boxed_slice()` → `Box<[T]>`.

Sub-slice của `s1`:

```rust
let owned_sub: Box<[i32]> = s1[0..=1].to_vec().into_boxed_slice(); // cấp phát MỚI + copy
let s2: &[i32] = &s1[3..=4];                                         // MƯỢN một đoạn heap của s1
```

```
STACK                                         HEAP
array1 [1|2|3|4|5|6]  (24 B trên stack)

s1 ┌ptr─────┬len=6┐       ┌───┬───┬───┬───┬───┬───┐
   │   ─────┼─────┼─────▶ │ 1 │ 2 │ 3 │ 4 │ 5 │ 6 │  (bản COPY)
   └────────┴─────┘       └───┴───┴───┴───┴───┴───┘
                                       ▲
s2 ┌ptr─────┬len=2┐                    │
   │   ─────┼─────┼────────────────────┘   s2 MƯỢN phần tử [3..=4] của s1
   └────────┴─────┘

owned_sub ┌ptr┬len=2┐ ──▶ ┌───┬───┐  (khối heap riêng)
          └───┴─────┘     │ 1 │ 2 │
                          └───┴───┘
```

> 📝 Trong video, giảng viên đổi range giữa chừng (`s1` lúc chỉ có 3 phần tử nhưng lại lấy `[3..=4]`). Code ở đây dùng `s1` đủ 6 phần tử để các range nhất quán.

### 3. (bổ sung) `Box<[T]>` vs `Vec<T>`
| | `Vec<T>` | `Box<[T]>` |
|---|---|---|
| Kích thước trên stack | 24 B (ptr, len, cap) | 16 B (ptr, len) |
| Thêm/bớt phần tử | ✅ `push`, `pop` | ❌ cố định |
| Heap | Có thể dư capacity | Vừa khít `len` |
| Chuyển đổi | `v.into_boxed_slice()` (co capacity, có thể cấp phát lại) | `b.into_vec()` |

```
error[E0599]: no method named `push` found for struct `Box<[i32]>` in the current scope
 --> f2.rs:3:7
  |
3 |     b.push(3);
  |       ^^^^ method not found in `Box<[i32]>`
```

Các cách khác để tạo: `vec.into()`, `Box::<[T]>::from(vec)`, `iter.collect::<Box<[T]>>()`. Bản tương tự cho chuỗi là `Box<str>` (Bài 170).

### 4. (bổ sung) Lý do thật sự cần bản sở hữu
Hàm **không thể** trả về slice mượn từ dữ liệu cục bộ:

```rust
fn first_three() -> &'static [i32] {
    let v = vec![1, 2, 3, 4];
    &v[0..3]          // ⛔ v bị drop khi hàm kết thúc
}
```
```
error[E0515]: cannot return value referencing local variable `v`
 --> f1.rs:3:5
  |
3 |     &v[0..3]
  |     ^-^^^^^^
  |     ||
  |     |`v` is borrowed here
  |     returns a value referencing data owned by the current function
```

Sửa: trả về `Box<[i32]>` (hoặc `Vec<i32>`), như hàm `top_n` trong code.

### 5. 💡 Embedded
- Buffer **kích thước đọc từ cấu hình lúc chạy** (độ dài DMA, kích thước ring buffer RX) và **cố định sau khi khởi tạo**:
  - `vec![0u8; len].into_boxed_slice()` cấp phát **một lần** lúc init;
  - nhỏ hơn `Vec` 8 byte và không ai `push` nhầm làm cấp phát lại giữa chừng.
- `vec![0u8; N].into_boxed_slice()` tạo dữ liệu **thẳng trên heap**, không tạo mảng tạm trên stack như `Box::new([0u8; N])` (Bài 169).
- Không có allocator: dùng `static` buffer `[u8; N]` hoặc `heapless::Vec<u8, N>`.

### 6. 💻 Code đầy đủ
📄 [projects/s21_172_boxed_slice/src/main.rs](../projects/s21_172_boxed_slice/src/main.rs) · chạy: `cargo run -q -p s21_172_boxed_slice`
```rust
//! Section 21 - Bài 172: Box<[T]>
//! Chạy: cargo run -q -p s21_172_boxed_slice
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    let array1 = [1, 2, 3, 4, 5, 6];

    // ── 1. Borrowed slice &[T]: không sở hữu, trỏ vào array1 ────────────
    let borrowed: &[i32] = &array1[0..=2];
    println!(
        "[1] borrowed = {borrowed:?}, trỏ vào array1? {}",
        borrowed.as_ptr() == array1.as_ptr()
    );

    // ── 2. Owned slice Box<[T]>: COPY dữ liệu lên heap ──────────────────
    let s1: Box<[i32]> = Box::from(&array1[0..=5]);
    println!(
        "[2] s1 = {s1:?}, trỏ vào array1? {} (đã copy lên heap)",
        s1.as_ptr() == array1.as_ptr()
    );

    // Cách 2: slice → Vec → Box<[T]>
    let s1b: Box<[i32]> = array1[0..=2].to_vec().into_boxed_slice();
    println!("[2] s1b = {s1b:?}");

    // ── 3. Sub-slice của s1: owned (copy) vs borrowed (mượn) ────────────
    let owned_sub: Box<[i32]> = s1[0..=1].to_vec().into_boxed_slice(); // cấp phát mới
    let s2: &[i32] = &s1[3..=4]; // mượn một đoạn trong heap của s1
    println!("[3] owned_sub = {owned_sub:?}, s2 = {s2:?}");
    println!(
        "[3] s2 nằm trong khối heap của s1? {}",
        s2.as_ptr() == s1[3..].as_ptr()
    );

    // ── 4. (bổ sung) Kích thước: Box<[T]> không có capacity ─────────────
    println!(
        "[4] size_of: Vec<i32> = {}, Box<[i32]> = {}, &[i32] = {}",
        size_of::<Vec<i32>>(),
        size_of::<Box<[i32]>>(),
        size_of::<&[i32]>()
    );
    let mut v = Vec::with_capacity(16);
    v.extend_from_slice(&[10, 20, 30]);
    println!("[4] v: len = {}, cap = {}", v.len(), v.capacity());
    let frozen: Box<[i32]> = v.into_boxed_slice(); // capacity co về đúng len
    println!("[4] frozen = {frozen:?}, len = {}", frozen.len());
    // frozen.push(40);
    //     ⛔ error[E0599]: no method named `push` found for struct `Box<[i32]>` in the current scope
    let mut again: Vec<i32> = frozen.into_vec(); // muốn thêm phần tử thì đổi lại Vec
    again.push(40);
    println!("[4] again = {again:?}");

    // ── 5. (bổ sung) Các cách khác tạo Box<[T]> ─────────────────────────
    let from_vec: Box<[u8]> = vec![1, 2, 3].into();
    let collected: Box<[u32]> = (1..=4).map(|x| x * x).collect();
    println!("[5] from_vec = {from_vec:?}, collected = {collected:?}");

    // ── 6. (bổ sung) Trả về dữ liệu tạo trong hàm: cần OWNED ────────────
    // fn first_three() -> &'static [i32] { let v = vec![1,2,3,4]; &v[0..3] }
    //     ⛔ error[E0515]: cannot return value referencing local variable `v`
    let top = top_n(&[9, 3, 7, 1, 8], 3);
    println!("[6] top_n = {top:?}");

    // ── 7. (bổ sung) Bộ đệm RX độ dài đọc từ cấu hình lúc chạy ──────────
    let rx_len = read_rx_len_from_config();
    let mut rx_buf: Box<[u8]> = vec![0u8; rx_len].into_boxed_slice();
    rx_buf[0] = 0x7E; // ghi như mảng bình thường
    println!(
        "[7] rx_buf: len = {}, rx_buf[0] = {:#04x}, sum = {}",
        rx_buf.len(),
        rx_buf[0],
        rx_buf.iter().map(|&b| u32::from(b)).sum::<u32>()
    );
}

/// Trả về n phần tử lớn nhất — dữ liệu mới tạo nên trả về Box<[i32]> (owned)
fn top_n(data: &[i32], n: usize) -> Box<[i32]> {
    let mut v = data.to_vec();
    v.sort_unstable_by(|a, b| b.cmp(a));
    v.truncate(n);
    v.into_boxed_slice()
}

fn read_rx_len_from_config() -> usize {
    256 // giả lập: đọc từ flash/EEPROM
}
```
Output:
```
[1] borrowed = [1, 2, 3], trỏ vào array1? true
[2] s1 = [1, 2, 3, 4, 5, 6], trỏ vào array1? false (đã copy lên heap)
[2] s1b = [1, 2, 3]
[3] owned_sub = [1, 2], s2 = [4, 5]
[3] s2 nằm trong khối heap của s1? true
[4] size_of: Vec<i32> = 24, Box<[i32]> = 16, &[i32] = 16
[4] v: len = 3, cap = 16
[4] frozen = [10, 20, 30], len = 3
[4] again = [10, 20, 30, 40]
[5] from_vec = [1, 2, 3], collected = [1, 4, 9, 16]
[6] top_n = [9, 8, 7]
[7] rx_buf: len = 256, rx_buf[0] = 0x7e, sum = 126
```

### 🏋️ Bài tập
**Bài 1:** viết `fn moving_avg(data: &[i32], w: usize) -> Box<[i32]>` tính trung bình trượt cửa sổ `w`.
- **Gợi ý:** `data.windows(w)` + `collect()` thẳng ra `Box<[i32]>`.
- **Lời giải:**
  ```rust
  fn moving_avg(data: &[i32], w: usize) -> Box<[i32]> {
      data.windows(w)
          .map(|win| win.iter().sum::<i32>() / w as i32)
          .collect()
  }
  ```
  ```
  [172-1] moving_avg = [20, 30, 40]
  ```
  (với `data = [10, 20, 30, 40, 50]`, `w = 3`)

**Bài 2 (embedded):** gói tin `Box<[u8]>` = `[0xAA, 0x03, 0x10, 0x20, 0x30]`. Tách thành `header` (2 byte) và `payload`, **không chép** dữ liệu.
- **Lời giải:**
  ```rust
  let packet: Box<[u8]> = vec![0xAA, 0x03, 0x10, 0x20, 0x30].into_boxed_slice();
  let (header, payload) = packet.split_at(2);   // hai &[u8] mượn từ packet
  println!("[172-2] header = {header:02X?}, payload = {payload:02X?}");
  ```
  ```
  [172-2] header = [AA, 03], payload = [10, 20, 30]
  ```

### ❓ Quiz
**Câu 1.** `Box::from(&arr[0..3])` có chép dữ liệu không?
A. Có, lên heap  B. Không, trỏ vào `arr`

**Câu 2.** `size_of::<Box<[u8]>>()` trên máy 64-bit?
A. 8  B. 16  C. 24

**Câu 3.** `Box<[i32]>` có `push` không?
A. Có  B. Không (E0599). Muốn thêm thì `into_vec()`

**Câu 4.** Hàm trả về dữ liệu mới tạo bên trong nên trả kiểu nào?
A. `&[T]`  B. `Box<[T]>` hoặc `Vec<T>`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Box sở hữu nên phải có bản riêng |
| 2 | **B** | ptr + len, không có cap |
| 3 | **B** | Kích thước cố định |
| 4 | **B** | Trả `&` tới biến cục bộ → E0515 |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `&[T]` | Mượn, dữ liệu gốc phải sống lâu hơn |
| `Box<[T]>` | Sở hữu, trên heap, cố định, 16 B |
| Tạo | `Box::from(&s[..])`, `s.to_vec().into_boxed_slice()`, `vec.into()`, `collect()` |
| vs Vec | Vec 24 B, co giãn được · Box<[T]> 16 B, vừa khít · `into_boxed_slice` ⇄ `into_vec` |
| Khi nào | Trả dữ liệu ra khỏi hàm, buffer cố định sau init |

> 🔑 **Ý quan trọng nhất:** `&[T]` = mượn một khung nhìn. `Box<[T]>` = sở hữu một mảng heap có kích thước chốt lúc chạy.

---

## Bài 173: `Box<dyn Trait>`

> Slide: trang 57. Nhắc lại kiến thức Section 18: [Bài 122 Trait objects and Virtual table](section18-traits.md#bài-122-trait-objects-and-virtual-table), [Bài 123 Boxing the DST](section18-traits.md#bài-123-boxing-the-dst), [Bài 124 Memory layout of Box<dyn Trait>](section18-traits.md#bài-124-memory-layout-of-boxdyn-trait).

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng trait object qua `&dyn Trait` và `Box<dyn Trait>`
- Hiểu **unsized coercion** `Box<T>` → `Box<dyn Trait>`
- Phân biệt dynamic dispatch (vtable) với static dispatch (generic)
- Biết khi nào **bắt buộc** dùng `Box<dyn Trait>` (chọn kiểu lúc chạy)

### 1. Trait object = DST thứ hai
`dyn InterestCalculator` là DST: compiler không biết đằng sau là `SavingsAccount` (16 B) hay `FixedDeposit` (24 B). Vì vậy phải đặt nó sau con trỏ.

```rust
trait InterestCalculator { fn calculate_interest(&self) -> f64; }

struct SavingsAccount { balance: f64, rate: f64 }
struct FixedDeposit  { principal: f64, rate: f64, years: u32 }
// mỗi struct impl với công thức riêng

fn display_interest(account: &dyn InterestCalculator) {
    println!("Interest: {:.2}", account.calculate_interest());
}
display_interest(&savings);   // &SavingsAccount → &dyn InterestCalculator
display_interest(&fd);
```

**Dynamic dispatch:** trong `display_interest`, compiler không biết kiểu cụ thể. Lúc chạy, Rust tra hàm `calculate_interest` trong **vtable** mà fat pointer mang theo.

### 2. Phiên bản Box
```rust
fn display_interest(account: Box<dyn InterestCalculator>) { ... }

let savings = Box::new(SavingsAccount { .. });   // kiểu: Box<SavingsAccount>
display_interest(savings);                       // tự ép → Box<dyn InterestCalculator>
```

`Box<SavingsAccount>` tự **ép** (unsized coercion) thành `Box<dyn InterestCalculator>` vì `SavingsAccount: InterestCalculator`. Lúc ép, compiler gắn thêm con trỏ vtable: con trỏ 8 B thành fat pointer 16 B.

```
STACK                         HEAP                         .rodata (KHÔNG phải heap)
┌──────────┬───────────┐    ┌──────────────────┐        ┌─────────────────────────────┐
│ data ptr─┼──────────────▶ │ balance: 10000.0 │        │ vtable SavingsAccount as     │
│ vtable ──┼──┐        │    │ rate: 4.0        │        │   InterestCalculator:        │
└──────────┴──┼────────┘    └──────────────────┘        │ drop_in_place, size=16, align│
 Box<dyn …> 16 B            └─────────────────────────▶ │ calculate_interest → fn ptr │
                                                         └─────────────────────────────┘
```

(Vtable nằm trong vùng dữ liệu tĩnh của chương trình. Con trỏ vtable nằm **trong fat pointer**, không nằm trên heap: đúng như đính chính ở Bài 124.)

### 3. ⚠️ Đính chính: `display_interest` **không** phải hàm generic
Giảng viên gọi `display_interest` là "generic function", nhưng nó **không generic**: chỉ có **một** bản mã máy, dispatch lúc chạy qua vtable. Hàm generic thật sự:

| | `fn f(a: &dyn Trait)` | `fn f<T: Trait>(a: &T)` / `fn f(a: &impl Trait)` |
|---|---|---|
| Dispatch | Động (vtable) | Tĩnh (monomorphization, Section 16) |
| Số bản mã máy | 1 | 1 bản cho mỗi kiểu |
| Tốc độ | Thêm 1 lần gọi gián tiếp, khó inline | Nhanh nhất, inline được |
| Kích thước binary | Nhỏ | Lớn hơn khi có nhiều kiểu |
| Chứa kiểu khác nhau trong 1 Vec | ✅ | ❌ |

### 4. (bổ sung) Box truyền theo giá trị = move
```
error[E0382]: use of moved value: `a`
  --> t4.rs:12:10
   |
10 |     let a = Box::new(A);
   |         - move occurs because `a` has type `Box<A>`, which does not implement the `Copy` trait
11 |     show(a);
   |          - value moved here
12 |     show(a);
   |          ^ value used here after move
   |
note: consider changing this parameter type in function `show` to borrow instead if owning the value isn't necessary
```

Nếu hàm chỉ cần đọc, nhận `&dyn Trait` và gọi bằng `display_interest_ref(&*savings_box)`. Clippy cũng cảnh báo `boxed_local` khi hàm nhận `Box<T>` theo giá trị mà không cần ownership.

### 5. (bổ sung) Khi nào **bắt buộc** `Box<dyn Trait>`: kiểu chọn lúc chạy
Factory trả về kiểu khác nhau tùy dữ liệu đầu vào. `impl Trait` **không** làm được, vì `impl Trait` vẫn là **một** kiểu cụ thể:

```
error[E0308]: `if` and `else` have incompatible types
 --> t4.rs:6:33
  |
6 |     if kind == "a" { A } else { B }
  |                      -          ^ expected `A`, found `B`
  |                      |
  |                      expected because of this
  |
help: you could change the return type to be a boxed trait object
  |
5 - fn make(kind: &str) -> impl Calc {
5 + fn make(kind: &str) -> Box<dyn Calc> {
```

Compiler gợi ý đúng giải pháp: `-> Box<dyn InterestCalculator>` (hàm `open_account` trong code). Trường hợp thứ hai là **Vec chứa nhiều kiểu**: xem đầy đủ ở Bài 174.

### 6. 🆚 C: bảng con trỏ hàm + `void *`
Mẫu "driver interface" trong HAL viết bằng C chính là vtable làm tay:

```c
typedef struct {
    float (*calculate_interest)(const void *self);
} interest_ops_t;                         // ≈ vtable

typedef struct {
    const interest_ops_t *ops;            // ≈ con trỏ vtable
    void *ctx;                            // ≈ con trỏ dữ liệu
} account_t;                              // ≈ &dyn InterestCalculator (fat pointer)

float r = acc.ops->calculate_interest(acc.ctx);
```

Rust tự sinh vtable, tự ép kiểu, và kiểm tra `ctx` đúng kiểu. Trong C, `void *` sai kiểu chỉ lộ ra lúc chạy.

### 7. 💡 Embedded
- Lớp trừu tượng driver: `Vec<Box<dyn Sensor>>` tiện nhưng cần heap.
- Không có heap:
  - `&mut dyn Sensor` trỏ tới driver nằm trong `static` hoặc trên stack của `main`;
  - hoặc dùng **enum dispatch** `enum AnySensor { Tmp(Tmp117), Bme(Bme280) }`: không vtable, không heap (Bài 174).
- Chi phí dyn: 1 lần đọc vtable + gọi gián tiếp, và không inline được. Thường không đáng kể, trừ khi nằm trong ISR gọi 100 kHz.

### 8. 💻 Code đầy đủ
📄 [projects/s21_173_box_dyn_trait/src/main.rs](../projects/s21_173_box_dyn_trait/src/main.rs) · chạy: `cargo run -q -p s21_173_box_dyn_trait`
```rust
//! Section 21 - Bài 173: Box<dyn Trait>
//! Chạy: cargo run -q -p s21_173_box_dyn_trait
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

trait InterestCalculator {
    fn calculate_interest(&self) -> f64;
}

struct SavingsAccount {
    balance: f64,
    rate: f64, // %/năm
}

struct FixedDeposit {
    principal: f64,
    rate: f64, // %/năm
    years: u32,
}

impl InterestCalculator for SavingsAccount {
    fn calculate_interest(&self) -> f64 {
        self.balance * self.rate / 100.0
    }
}

impl InterestCalculator for FixedDeposit {
    fn calculate_interest(&self) -> f64 {
        self.principal * self.rate * f64::from(self.years) / 100.0
    }
}

// ── Phiên bản 1: nhận &dyn Trait (mượn) ────────────────────────────────
fn display_interest_ref(account: &dyn InterestCalculator) {
    println!("[1] Interest: {:.2}", account.calculate_interest());
}

// ── Phiên bản 2: nhận Box<dyn Trait> (lấy quyền sở hữu) ────────────────
#[allow(clippy::boxed_local)] // cố ý nhận Box theo bài giảng
fn display_interest(account: Box<dyn InterestCalculator>) {
    println!("[2] Interest: {:.2}", account.calculate_interest());
}

// ── (bổ sung) Generic thật sự: static dispatch ─────────────────────────
fn display_interest_generic<T: InterestCalculator>(account: &T) {
    println!(
        "[3] Interest (generic): {:.2}",
        account.calculate_interest()
    );
}

// ── (bổ sung) Factory chọn kiểu lúc chạy → bắt buộc Box<dyn Trait> ─────
fn open_account(kind: &str, amount: f64) -> Box<dyn InterestCalculator> {
    match kind {
        "fd" => Box::new(FixedDeposit {
            principal: amount,
            rate: 7.0,
            years: 2,
        }),
        _ => Box::new(SavingsAccount {
            balance: amount,
            rate: 4.0,
        }),
    }
}
// fn open_account(kind: &str) -> impl InterestCalculator { if .. { SavingsAccount{..} } else { FixedDeposit{..} } }
//     ⛔ error[E0308]: `if` and `else` have incompatible types
//        help: you could change the return type to be a boxed trait object

fn main() {
    let savings = SavingsAccount {
        balance: 10_000.0,
        rate: 4.0,
    };
    let fd = FixedDeposit {
        principal: 50_000.0,
        rate: 7.0,
        years: 3,
    };

    // 1. &dyn: &SavingsAccount → &dyn InterestCalculator (coercion)
    display_interest_ref(&savings);
    display_interest_ref(&fd);

    // 2. Box<dyn>: Box<SavingsAccount> → Box<dyn InterestCalculator> (unsized coercion)
    let savings_box = Box::new(SavingsAccount {
        balance: 10_000.0,
        rate: 4.0,
    });
    let fd_box = Box::new(FixedDeposit {
        principal: 50_000.0,
        rate: 7.0,
        years: 3,
    });
    display_interest_ref(&*savings_box); // mượn nội dung box, không move
    display_interest(savings_box); // move box vào hàm
    // display_interest(savings_box);
    //     ⛔ error[E0382]: use of moved value: `savings_box`
    display_interest(fd_box);

    // 3. (bổ sung) static dispatch
    display_interest_generic(&savings);
    display_interest_generic(&fd);

    // 4. (bổ sung) Kích thước: Box thường 8 B, Box<dyn> 16 B (data + vtable)
    println!(
        "[4] Box<SavingsAccount> = {} B, Box<dyn InterestCalculator> = {} B, &dyn = {} B",
        size_of::<Box<SavingsAccount>>(),
        size_of::<Box<dyn InterestCalculator>>(),
        size_of::<&dyn InterestCalculator>()
    );

    // 5. (bổ sung) Factory: kiểu cụ thể được chọn lúc chạy
    for kind in ["savings", "fd"] {
        let acc = open_account(kind, 1_000.0);
        println!(
            "[5] open_account({kind:?}) → interest {:.2}",
            acc.calculate_interest()
        );
    }
}
```
Output:
```
[1] Interest: 400.00
[1] Interest: 10500.00
[1] Interest: 400.00
[2] Interest: 400.00
[2] Interest: 10500.00
[3] Interest (generic): 400.00
[3] Interest (generic): 10500.00
[4] Box<SavingsAccount> = 8 B, Box<dyn InterestCalculator> = 16 B, &dyn = 16 B
[5] open_account("savings") → interest 40.00
[5] open_account("fd") → interest 140.00
```

### 🏋️ Bài tập
**Bài 1:** thêm `struct CurrentAccount { balance: f64 }` (lãi 0%), cài `InterestCalculator` và truyền vào `display_interest`.
- **Lời giải:**
  ```rust
  struct CurrentAccount { balance: f64 }
  impl InterestCalculator for CurrentAccount {
      fn calculate_interest(&self) -> f64 { 0.0 }
  }
  display_interest(&CurrentAccount { balance: 5000.0 });
  ```
  ```
  [173-1] Interest: 0.00
  ```
  `display_interest` không phải sửa gì: đó là lợi ích của trait object.

**Bài 2 (embedded):** viết `fn make_sensor(chip_id: u8) -> Option<Box<dyn Sensor>>` chọn driver theo **chip ID** đọc từ thanh ghi WHO_AM_I: `0x60` → BME280, `0x11` → TMP117, còn lại → `None`.
- **Lời giải:**
  ```rust
  trait Sensor { fn read(&self) -> i32; fn name(&self) -> &str; }
  // impl Sensor cho Tmp117 (read = 2512) và Bme280 (read = 2480)
  fn make_sensor(chip_id: u8) -> Option<Box<dyn Sensor>> {
      match chip_id {
          0x11 => Some(Box::new(Tmp117)),
          0x60 => Some(Box::new(Bme280)),
          _ => None,
      }
  }
  for id in [0x60u8, 0x11, 0x99] {
      match make_sensor(id) {
          Some(s) => println!("[173-2] chip {id:#04x} → {} = {}", s.name(), s.read()),
          None => println!("[173-2] chip {id:#04x} → không hỗ trợ"),
      }
  }
  ```
  ```
  [173-2] chip 0x60 → BME280 = 2480
  [173-2] chip 0x11 → TMP117 = 2512
  [173-2] chip 0x99 → không hỗ trợ
  ```

### ❓ Quiz
**Câu 1.** `fn f(a: &dyn Trait)` là static hay dynamic dispatch?
A. Static  B. Dynamic

**Câu 2.** `size_of::<Box<dyn Trait>>()` trên máy 64-bit?
A. 8  B. 16

**Câu 3.** Vtable nằm ở đâu?
A. Trên heap, cạnh dữ liệu  B. Vùng dữ liệu tĩnh; con trỏ tới nó nằm trong fat pointer

**Câu 4.** `fn make(k: u8) -> impl Trait { if k == 0 { A } else { B } }` có compile không?
A. Có  B. Không, E0308

**Câu 5.** Gọi `show(b)` hai lần với `fn show(x: Box<dyn T>)`?
A. Được  B. E0382, lần đầu đã move `b`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Tra vtable lúc chạy |
| 2 | **B** | Data ptr + vtable ptr |
| 3 | **B** | Mỗi cặp (kiểu, trait) có một vtable tĩnh |
| 4 | **B** | `impl Trait` = một kiểu duy nhất · dùng `Box<dyn Trait>` |
| 5 | **B** | Box không Copy |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Trait object | DST · dùng qua `&dyn Trait` (mượn) hoặc `Box<dyn Trait>` (sở hữu) |
| Coercion | `Box<T>` → `Box<dyn Trait>` tự động khi `T: Trait` |
| Dispatch | `dyn` = động (vtable, 1 bản mã) · generic/`impl` = tĩnh (nhiều bản, nhanh) |
| Bắt buộc Box<dyn> | Kiểu chọn lúc chạy (factory) · Vec nhiều kiểu (Bài 174) |
| Bộ nhớ | Fat pointer 16 B → dữ liệu heap + vtable tĩnh |
| So với C | `struct { const ops_t *ops; void *ctx; }` |

> 🔑 **Ý quan trọng nhất:** `Box<dyn Trait>` = "một đối tượng **nào đó** biết làm `Trait`, nằm trên heap". Kiểu thật chỉ được biết lúc chạy.

---

## Bài 174: Storing heterogeneous data in a Vector using `Box<dyn Trait>`

> Slide: trang 58 (có ảnh sơ đồ bộ nhớ).

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu vì sao `Vec<dyn Shape>` không compile được
- Chứa nhiều kiểu khác nhau trong một Vec bằng `Vec<&dyn Shape>` hoặc `Vec<Box<dyn Shape>>`
- Vẽ được bố cục bộ nhớ của `Vec<Box<dyn Shape>>`
- So sánh với phương án `enum`: tập kiểu đóng, không heap

### 1. Vì sao `Vec<dyn Shape>` không được?
Vec lưu các phần tử **liền nhau**, mỗi ô **cùng kích thước**: phần tử thứ `i` nằm ở `ptr + i * size_of::<T>()`. `Circle` và `Square` có thể khác kích thước, và `dyn Shape` thì không có kích thước cố định.

```rust
let shapes: Vec<dyn Shape> = vec![Circle { radius: 1.0 }, Square { side: 2.0 }];
```
```
error[E0277]: the size for values of type `dyn Shape` cannot be known at compilation time
   --> t1.rs:7:17
    |
  7 |     let shapes: Vec<dyn Shape> = vec![Circle { r: 1.0 }, Square { s: 2.0 }];
    |                 ^^^^^^^^^^^^^^ doesn't have a size known at compile-time
    |
    = help: the trait `Sized` is not implemented for `dyn Shape`
note: required by an implicit `Sized` bound in `Vec`

error[E0308]: mismatched types
 --> t1.rs:7:58
  |
7 |     let shapes: Vec<dyn Shape> = vec![Circle { r: 1.0 }, Square { s: 2.0 }];
  |                                                          ^^^^^^^^^^^^^^^^^ expected `Circle`, found `Square`
```

Giải pháp: cất **con trỏ** (fat pointer cùng 16 byte) thay vì cất đối tượng.

### 2. Cách 1: `Vec<&dyn Shape>`
```rust
let shapes: Vec<&dyn Shape> = vec![&Circle { radius: 1.0 }, &Square { side: 2.0 }];
for shape in shapes.iter() { shape.draw(); }
```

**(bổ sung) Bẫy lifetime:** ví dụ của giảng viên chạy được là nhờ **constant promotion**. `Circle { radius: 1.0 }` toàn hằng số nên compiler đặt nó vào bộ nhớ tĩnh, và `&` trở thành `&'static`. Chỉ cần một giá trị **lúc chạy**, nó trở thành temporary và bị drop cuối câu lệnh:

```
error[E0716]: temporary value dropped while borrowed
  --> t2.rs:10:42
   |
10 |     let shapes2: Vec<&dyn Shape> = vec![&Circle { r }, &Square { s: r }];
   |                                          ^^^^^^^^^^^^                   - temporary value is freed at the end of this statement
   |                                          |
   |                                          creates a temporary value which is freed while still in use
11 |     for s in shapes2.iter() { s.draw(); }
   |              ------- borrow later used here
   |
help: consider using a `let` binding to create a longer lived value
```

Phải tạo biến riêng (`let c = Circle { radius: r };`) rồi mới `&c`. Và **không thể** trả `Vec<&dyn Shape>` trỏ vào biến cục bộ ra khỏi hàm:

```
error[E0515]: cannot return value referencing local variable `c`
 --> t3.rs:6:5
  |
6 |     vec![&c]
  |     ^^^^^--^
  |     |    |
  |     |    `c` is borrowed here
  |     returns a value referencing data owned by the current function
```

### 3. Cách 2: `Vec<Box<dyn Shape>>`: sở hữu, sống độc lập
```rust
let mut shapes: Vec<Box<dyn Shape>> =
    vec![Box::new(Circle { radius: 1.0 }), Box::new(Square { side: 2.0 })];
shapes.push(Box::new(Circle { radius: 2.0 }));        // thêm lúc chạy
let total: f64 = shapes.iter().map(|s| s.area()).sum(); // iterator (Section 19)
```

```
STACK              HEAP: buffer của Vec (mỗi ô 16 B)            HEAP: từng đối tượng   .rodata
shapes            ┌───────────────┬───────────────┐
┌ptr ──────────▶  │ data │ vtable │ data │ vtable │ ...
│len=3           └──┼──────┼─────┴──┼──────┼─────┘
│cap             ┌──┘      │     ┌──┘      └─────────────────────────────▶ vtable Square
└────            ▼         │     ▼
             ┌────────┐    │  ┌──────┐
             │Circle  │    │  │Square│
             │r = 1.0 │    │  │s=2.0 │
             └────────┘    │  └──────┘
                           └─────────────────────────────────────────────▶ vtable Circle
```

- Vec: **1** khối heap chứa N fat pointer, mỗi cái 16 B.
- Đối tượng: **mỗi phần tử 1 khối heap riêng**.
- Vtable: mỗi **kiểu** một bảng tĩnh, dùng chung.

**(bổ sung) Hạn chế:** qua `Box<dyn Shape>` chỉ gọi được method của trait. Không truy cập trực tiếp `radius` được. Muốn "ép xuống" kiểu cụ thể phải dùng `std::any::Any` + `downcast_ref`. Nếu phải làm vậy thường xuyên, enum hợp hơn.

### 4. (bổ sung) Phương án enum: tập kiểu đóng
```rust
enum ShapeEnum { Circle(Circle), Square(Square) }
let shapes = [ShapeEnum::Circle(..), ShapeEnum::Square(..)];   // mảng trên stack!
```

| | `Vec<Box<dyn Shape>>` | `Vec<ShapeEnum>` / `[ShapeEnum; N]` |
|---|---|---|
| Tập kiểu | **Mở**: crate khác thêm kiểu mới được | **Đóng**: phải sửa enum |
| Heap | 1 + N lần cấp phát | 0 (mảng) hoặc 1 (Vec) |
| Gọi method | Qua vtable | `match`, inline được |
| Kích thước phần tử | 16 B + đối tượng riêng | = biến thể lớn nhất + tag |
| Truy cập field riêng | Phải downcast | `match` trực tiếp |
| `no_std` không alloc | ❌ | ✅ |

### 5. 💡 Embedded
- Danh sách task, driver, màn hình menu… là nơi hay cần Vec nhiều kiểu.
- Không có heap:
  - `static SCREENS: [&dyn Screen; 3] = [&HOME, &SETTINGS, &ABOUT];` (đối tượng `static` → `&'static dyn`);
  - hoặc `heapless::Vec<&'static dyn Task, 8>`;
  - hoặc enum dispatch như mục 4.
- Firmware nhỏ thường chọn enum: không vtable, không heap, `match` exhaustive giúp không quên xử lý màn hình mới.

🆚 **C:** mảng `struct { const ops_t *ops; void *ctx; } devices[N];` rồi lặp `devices[i].ops->draw(devices[i].ctx)`. Rust làm đúng như vậy, nhưng có kiểm tra kiểu.

### 6. 💻 Code đầy đủ
📄 [projects/s21_174_hetero_vec/src/main.rs](../projects/s21_174_hetero_vec/src/main.rs) · chạy: `cargo run -q -p s21_174_hetero_vec`
```rust
//! Section 21 - Bài 174: Storing heterogeneous data in a Vector using Box<dyn Trait>
//! Chạy: cargo run -q -p s21_174_hetero_vec
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::f64::consts::PI;

trait Shape {
    fn draw(&self);
    fn area(&self) -> f64; // (bổ sung)
}

struct Circle {
    radius: f64,
}

struct Square {
    side: f64,
}

impl Shape for Circle {
    fn draw(&self) {
        println!("    Drawing a circle with radius {}", self.radius);
    }
    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }
}

impl Shape for Square {
    fn draw(&self) {
        println!("    Drawing a square with side {}", self.side);
    }
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

// ── (bổ sung) Phương án enum: tập kiểu ĐÓNG, không heap, không vtable ──
enum ShapeEnum {
    Circle(Circle),
    Square(Square),
}

impl ShapeEnum {
    fn area(&self) -> f64 {
        match self {
            ShapeEnum::Circle(c) => c.area(),
            ShapeEnum::Square(s) => s.area(),
        }
    }
}

/// (bổ sung) Trả về danh sách hình tạo trong hàm → phải là Box (owned)
fn default_shapes() -> Vec<Box<dyn Shape>> {
    vec![
        Box::new(Circle { radius: 0.5 }),
        Box::new(Square { side: 1.0 }),
    ]
}
// fn default_shapes() -> Vec<&'static dyn Shape> { let c = Circle{radius: 0.5}; vec![&c] }
//     ⛔ error[E0515]: cannot return value referencing local variable `c`

fn main() {
    // ── 1. Vec<dyn Shape>: KHÔNG được ───────────────────────────────────
    // let shapes: Vec<dyn Shape> = vec![Circle { radius: 1.0 }, Square { side: 2.0 }];
    //     ⛔ error[E0277]: the size for values of type `dyn Shape` cannot be known at compilation time
    //     ⛔ error[E0308]: mismatched types: expected `Circle`, found `Square`

    // ── 2. Cách 1: Vec<&dyn Shape> ──────────────────────────────────────
    println!("[2] Vec<&dyn Shape>:");
    let shapes: Vec<&dyn Shape> = vec![&Circle { radius: 1.0 }, &Square { side: 2.0 }];
    for shape in shapes.iter() {
        shape.draw();
    }
    // Giá trị chỉ biết lúc chạy → temporary không được "promote" → cần biến riêng
    let r = 3.0;
    // let bad: Vec<&dyn Shape> = vec![&Circle { radius: r }];  (rồi dùng bad)
    //     ⛔ error[E0716]: temporary value dropped while borrowed
    let c = Circle { radius: r };
    let sq = Square { side: r };
    let shapes_rt: Vec<&dyn Shape> = vec![&c, &sq];
    for shape in &shapes_rt {
        shape.draw();
    }

    // ── 3. Cách 2: Vec<Box<dyn Shape>> (sở hữu, sống độc lập) ──────────
    println!("[3] Vec<Box<dyn Shape>>:");
    let mut boxed: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 1.0 }),
        Box::new(Square { side: 2.0 }),
    ];
    boxed.push(Box::new(Circle { radius: 2.0 })); // thêm lúc chạy
    boxed.extend(default_shapes());
    for shape in &boxed {
        shape.draw();
    }
    let total: f64 = boxed.iter().map(|s| s.area()).sum();
    println!("[3] {} hình, tổng diện tích = {total:.2}", boxed.len());

    // ── 4. (bổ sung) Bộ nhớ ─────────────────────────────────────────────
    println!(
        "[4] mỗi phần tử Box<dyn Shape> = {} B, Circle = {} B, Square = {} B",
        size_of::<Box<dyn Shape>>(),
        size_of::<Circle>(),
        size_of::<Square>()
    );
    for (i, s) in boxed.iter().take(3).enumerate() {
        let data = &raw const **s as *const ();
        println!("[4] boxed[{i}] → dữ liệu heap ở {data:p}");
    }

    // ── 5. (bổ sung) Phương án enum ─────────────────────────────────────
    let shapes_enum = [
        ShapeEnum::Circle(Circle { radius: 1.0 }),
        ShapeEnum::Square(Square { side: 2.0 }),
    ];
    let total_enum: f64 = shapes_enum.iter().map(ShapeEnum::area).sum();
    println!(
        "[5] enum: size_of::<ShapeEnum>() = {} B, tổng diện tích = {total_enum:.2} (không heap)",
        size_of::<ShapeEnum>()
    );
}
```
Output (địa chỉ thay đổi mỗi lần chạy):
```
[2] Vec<&dyn Shape>:
    Drawing a circle with radius 1
    Drawing a square with side 2
    Drawing a circle with radius 3
    Drawing a square with side 3
[3] Vec<Box<dyn Shape>>:
    Drawing a circle with radius 1
    Drawing a square with side 2
    Drawing a circle with radius 2
    Drawing a circle with radius 0.5
    Drawing a square with side 1
[3] 5 hình, tổng diện tích = 21.49
[4] mỗi phần tử Box<dyn Shape> = 16 B, Circle = 8 B, Square = 8 B
[4] boxed[0] → dữ liệu heap ở 0x2d6da194e70
[4] boxed[1] → dữ liệu heap ở 0x2d6da194e90
[4] boxed[2] → dữ liệu heap ở 0x2d6da194eb0
[5] enum: size_of::<ShapeEnum>() = 16 B, tổng diện tích = 7.14 (không heap)
```

### 🏋️ Bài tập
**Bài 1:** trong `Vec<Box<dyn Shape>>`, tìm hình có diện tích **lớn nhất**.
- **Gợi ý:** `f64` không có `Ord`. Dùng `max_by` + `total_cmp`.
- **Lời giải:**
  ```rust
  let biggest = shapes
      .iter()
      .max_by(|a, b| a.area().total_cmp(&b.area()))
      .unwrap();
  println!("[174-1] lớn nhất: {} ({:.2})", biggest.name(), biggest.area());
  ```
  ```
  [174-1] lớn nhất: Square (4.00)
  ```
  (với Circle r = 1.0, Square s = 2.0, Circle r = 0.5)

**Bài 2 (embedded):** scheduler đơn giản: `trait Task { fn name(&self) -> &str; fn run(&mut self); }`. Hai task `Blink` (đảo LED) và `Counter` nằm trong `Vec<Box<dyn Task>>`. Chạy 2 tick.
- **Gợi ý:** `run` cần `&mut self` → lặp bằng `iter_mut()`.
- **Lời giải:**
  ```rust
  let mut tasks: Vec<Box<dyn Task>> =
      vec![Box::new(Blink { on: false }), Box::new(Counter { n: 0 })];
  for tick in 0..2 {
      println!("[174-2] tick {tick}");
      for t in tasks.iter_mut() { t.run(); }
  }
  ```
  ```
  [174-2] tick 0
  [174-2]   blink: led = true
  [174-2]   counter: n = 1
  [174-2] tick 1
  [174-2]   blink: led = false
  [174-2]   counter: n = 2
  [174-2] tasks: ["blink", "counter"]
  ```

### ❓ Quiz
**Câu 1.** Vì sao `Vec<dyn Shape>` không compile được?
A. Vec không chứa được trait  B. Phần tử Vec phải Sized, cùng kích thước

**Câu 2.** `vec![&Circle { radius: 1.0 }]` chạy được, `vec![&Circle { radius: r }]` thì không. Vì sao?
A. Bug của compiler  B. Hằng số được promote thành `'static`, giá trị lúc chạy là temporary

**Câu 3.** `Vec<Box<dyn Shape>>` có 3 phần tử: bao nhiêu lần cấp phát heap?
A. 1  B. 4 (1 buffer + 3 đối tượng)

**Câu 4.** Muốn thêm kiểu hình mới từ một crate khác mà không sửa code gốc thì chọn gì?
A. enum  B. `Box<dyn Shape>`

**Câu 5.** Không có heap, cách nào **không** dùng được?
A. `[&'static dyn Shape; N]`  B. Mảng enum  C. `Vec<Box<dyn Shape>>`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `dyn Shape` không Sized (E0277) |
| 2 | **B** | Constant promotion · runtime → E0716 |
| 3 | **B** | Mỗi Box một khối, cộng buffer của Vec |
| 4 | **B** | Trait object là tập kiểu mở |
| 5 | **C** | Box cần allocator |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Vấn đề | Vec cần phần tử Sized, cùng cỡ → `Vec<dyn Trait>` lỗi E0277 |
| `Vec<&dyn Trait>` | Mượn · đối tượng phải sống lâu hơn Vec (E0716, E0515) |
| `Vec<Box<dyn Trait>>` | Sở hữu · mỗi phần tử 16 B + 1 khối heap · thêm lúc chạy được |
| Hạn chế | Chỉ gọi method của trait · downcast cần `Any` |
| Enum | Tập đóng, không heap, nhanh · hợp với firmware |
| So với C | Mảng `{ops*, ctx*}` |

> 🔑 **Ý quan trọng nhất:** muốn Vec chứa nhiều kiểu thì cất **con trỏ cùng cỡ** (`Box<dyn Trait>`). Nếu danh sách kiểu cố định, enum thường tốt hơn.

---

## Bài 175: Converting `Box<T>` into raw pointers and vice versa

> Slide: trang 59–62 (trang 60 có ảnh code, đã xem nội dung text).

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Dùng `Box::into_raw` để **trao** ownership cho một raw pointer
- Dùng `Box::from_raw` để **lấy lại** ownership và giải phóng đúng cách
- Nhận ra các lỗi chết người: use-after-free, double free, leak
- Viết API kiểu C "create/use/destroy" bằng opaque handle
- So sánh `Vec<T>` với `Box<[T]>` khi giao tiếp FFI

### 1. Tình huống: FFI với C
**FFI** (Foreign Function Interface) là gọi qua lại giữa Rust và C/C++. C không biết `Box`, chỉ biết con trỏ:
- Rust → C: phải đưa ra `*mut T` / `*const T`.
- C → Rust: nhận về raw pointer, cần đổi lại thành kiểu Rust để quản lý an toàn.

### 2. `Box::into_raw`: Rust buông quyền quản lý
```rust
let boxed_int = Box::new(100);
let raw_ptr: *mut i32 = Box::into_raw(boxed_int);   // boxed_int bị TIÊU THỤ
```

- `into_raw` **tiêu thụ** Box và trả về `*mut T` trỏ tới vùng heap. Địa chỉ không đổi; output cho thấy `box ở X, raw_ptr = X`.
- Từ lúc này Rust **không còn quản lý** vùng nhớ đó. Khi `raw_ptr` ra khỏi scope, **không có gì được giải phóng**. Nếu bạn không trả lại thì sẽ **leak**.

### 3. `Box::from_raw`: lấy lại quyền, tự giải phóng
Cách đúng duy nhất để giải phóng là biến raw pointer trở lại thành Box, rồi để Box drop (slide trang 61):

```rust
unsafe {
    let b = Box::from_raw(raw_ptr);   // Box sở hữu lại
}                                     // b drop → free
```

`from_raw` nhận `*mut T`. Đưa `*const T` vào sẽ báo lỗi:

```
error[E0308]: mismatched types
    --> g1.rs:6:32
     |
   6 |         let _b = Box::from_raw(const_ptr);
     |                  ------------- ^^^^^^^^^ types differ in mutability
     |                  |
     |                  arguments to this function are incorrect
     |
     = note: expected raw pointer `*mut _`
                found raw pointer `*const i32`
note: associated function defined here
    --> ...\alloc\src\boxed.rs:1374:19
     |
1374 |     pub unsafe fn from_raw(raw: *mut T) -> Self {
```

Sửa: `Box::from_raw(const_ptr as *mut i32)`.

### 4. ⚠️ Ba lỗi chết người (chỉ để đọc, **không chạy**)
| Lỗi | Code | Hậu quả |
|---|---|---|
| Use-after-free | `from_raw(p)` → drop → `*p` | UB: đọc vùng đã free |
| Double free | `from_raw(p)` hai lần | UB: heap hỏng |
| Leak | `into_raw` mà không bao giờ `from_raw` | Mất bộ nhớ (an toàn nhưng lãng phí) |
| Sai allocator/kiểu | `from_raw` một con trỏ không đến từ `into_raw` (vd. từ `malloc` của C) | UB |

Trong video, giảng viên đọc `*raw_ptr` **sau khi** Box đã drop và thấy in ra `0`. Đó là **may rủi**: UB có thể in ra 0, giá trị cũ, rác, hoặc crash. Note này **không chạy** code UB. Công cụ **Miri** (`cargo +nightly miri run`) sẽ báo ngay lỗi `use-after-free`.

**Quy tắc vàng:** mỗi `into_raw` khớp với **đúng một** `from_raw`, cùng kiểu `T`.

### 5. (bổ sung) `into_raw` chặn `Drop`
Trong code, Sensor 1 **không** in `drop` sau `into_raw`. Chỉ sau `from_raw` + `drop` mới thấy `drop Sensor 1`. Bài tập 2 kiểm chứng bằng bộ đếm: `into_raw` → 0 lần drop, `from_raw` → đúng 1 lần.

**`Box::leak(b) -> &'static mut T`:** cố ý không bao giờ giải phóng. Hợp với dữ liệu **khởi tạo một lần, sống suốt chương trình**: cấu hình, driver singleton trên MCU. Leak có chủ đích không phải bug.

### 6. Vec<T> → Box<[T]> (chi tiết ở Bài 172)
```rust
let vec_of_i32 = vec![10; 100];
let boxed_i32: Box<[i32]> = vec_of_i32.into_boxed_slice();   // vec bị move
```
- Dùng `Vec` khi số phần tử thay đổi.
- Dùng `Box<[T]>` khi kích thước chốt sau khi cấp phát.

`Box::into_raw` trên `Box<[T]>` cho ra **fat** raw pointer `*mut [T]` (16 B). Đưa cho C thì tách thành `(ptr as *mut T, len)`.

### 7. (bổ sung) Mẫu opaque handle: API kiểu C
Đây là mẫu chuẩn khi viết thư viện Rust cho code C gọi, giống `xQueueCreate` / `vQueueDelete` của FreeRTOS:

```
   C code                           Rust library
   ──────                           ────────────
   Counter *h = counter_new();  ──▶ Box::into_raw(Box::new(Counter{..}))   (trao ownership cho C)
   counter_inc(h);              ──▶ unsafe { &mut *h }                       (mượn tạm)
   counter_free(h);             ──▶ drop(Box::from_raw(h))                   (nhận lại, free)
```

C chỉ thấy một con trỏ "mờ" (opaque): không biết bên trong `Counter` có gì. Code dùng `#[unsafe(no_mangle)]` (cú pháp edition 2024) để C gọi được đúng tên hàm. Ở đây ta gọi thẳng từ Rust để demo.

### 8. 💡 Embedded
- **Truyền buffer cho driver C hoặc DMA:** `into_raw` khi giao buffer, `from_raw` trong callback "transfer complete". Ownership đi theo buffer, nên không ai dùng nhầm khi DMA đang ghi.
- **Context cho ISR / callback C:** nhiều API C nhận `void *user_data`. Truyền `Box::into_raw(ctx) as *mut c_void`, trong callback ép ngược `&mut *(p as *mut Ctx)`, và `from_raw` khi hủy đăng ký.
- **Driver singleton:** `Box::leak` → `&'static mut Driver` dùng suốt chương trình (cần heap).

### 9. 💻 Code đầy đủ
📄 [projects/s21_175_box_raw/src/main.rs](../projects/s21_175_box_raw/src/main.rs) · chạy: `cargo run -q -p s21_175_box_raw`
```rust
//! Section 21 - Bài 175: Converting Box<T> into raw pointers and vice versa
//! Chạy: cargo run -q -p s21_175_box_raw
//!
//! Các dòng ⛔ là code KHÔNG compile được, ⚠️ là code compile được nhưng UB — chỉ để đọc.

/// Struct có Drop để thấy khi nào bộ nhớ thật sự được giải phóng
struct Sensor {
    id: u8,
}

impl Drop for Sensor {
    fn drop(&mut self) {
        println!("    drop Sensor {}", self.id);
    }
}

// ── (bổ sung) API kiểu C: opaque handle create/inc/free ──────────────
pub struct Counter {
    value: u32,
}

/// Giống `xQueueCreate`: cấp phát và trả handle cho phía C
#[unsafe(no_mangle)]
pub extern "C" fn counter_new() -> *mut Counter {
    Box::into_raw(Box::new(Counter { value: 0 }))
}

/// # Safety
/// `c` phải là handle từ `counter_new` và chưa bị `counter_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn counter_inc(c: *mut Counter) -> u32 {
    // SAFETY: theo hợp đồng ở trên.
    let c = unsafe { &mut *c };
    c.value += 1;
    c.value
}

/// Giống `vQueueDelete`: lấy lại quyền sở hữu rồi drop
///
/// # Safety
/// `c` phải là handle từ `counter_new`, chỉ được free ĐÚNG MỘT LẦN.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn counter_free(c: *mut Counter) {
    if c.is_null() {
        return;
    }
    // SAFETY: theo hợp đồng ở trên.
    drop(unsafe { Box::from_raw(c) });
}

fn main() {
    // ── 1. into_raw: Box → *mut T (Rust thôi quản lý bộ nhớ) ────────────
    let boxed_int = Box::new(100);
    let addr_box = format!("{:p}", boxed_int);
    let raw_ptr: *mut i32 = Box::into_raw(boxed_int); // boxed_int đã bị move
    println!("[1] box ở {addr_box}, raw_ptr = {raw_ptr:p}");
    // SAFETY: raw_ptr đến từ into_raw, còn hợp lệ.
    unsafe {
        *raw_ptr += 1;
        println!("[1] *raw_ptr = {}", *raw_ptr);
    }

    // ── 2. from_raw: *mut T → Box (Rust quản lý lại, tự free) ───────────
    let const_ptr = raw_ptr as *const i32;
    // unsafe { let _b = Box::from_raw(const_ptr); }
    //     ⛔ error[E0308]: mismatched types — expected raw pointer `*mut _`, found raw pointer `*const i32`
    // SAFETY: const_ptr thực chất là raw_ptr từ into_raw; chỉ from_raw MỘT lần.
    unsafe {
        let b = Box::from_raw(const_ptr as *mut i32);
        println!("[2] lấy lại Box: {b} ở {:p} → sẽ free khi ra khỏi khối", b);
    }
    // ⚠️ println!("{}", unsafe { *raw_ptr });   → use-after-free = UB (đừng chạy!)
    // ⚠️ unsafe { Box::from_raw(raw_ptr) };      → double free = UB

    // ── 3. into_raw chặn Drop cho tới khi from_raw ──────────────────────
    println!("[3] into_raw Sensor 1...");
    let p = Box::into_raw(Box::new(Sensor { id: 1 }));
    println!("[3] (chưa thấy drop — bộ nhớ đang 'mồ côi')");
    // SAFETY: p đến từ into_raw, from_raw đúng một lần.
    unsafe {
        println!("[3] đọc qua raw: id = {}", (*p).id);
        drop(Box::from_raw(p));
    }
    println!("[3] sau from_raw + drop");

    // ── 4. (bổ sung) Box::leak → &'static mut T ─────────────────────────
    let cfg: &'static mut Sensor = Box::leak(Box::new(Sensor { id: 9 }));
    cfg.id = 10;
    println!("[4] leaked Sensor id = {} (không bao giờ drop)", cfg.id);

    // ── 5. Vec<T> → Box<[T]> (xem thêm Bài 172) ─────────────────────────
    let vec_of_i32 = vec![10; 100];
    let boxed_i32: Box<[i32]> = vec_of_i32.into_boxed_slice();
    println!(
        "[5] boxed_i32: len = {}, sum = {}",
        boxed_i32.len(),
        boxed_i32.iter().sum::<i32>()
    );

    // ── 6. (bổ sung) Box<[T]> → fat raw pointer *mut [T] ───────────────
    let buf: Box<[u8]> = vec![1, 2, 3, 4].into_boxed_slice();
    let fat: *mut [u8] = Box::into_raw(buf);
    println!(
        "[6] size_of::<*mut [u8]>() = {} B (ptr + len), size_of::<*mut u8>() = {} B",
        size_of::<*mut [u8]>(),
        size_of::<*mut u8>()
    );
    let (c_ptr, c_len) = (fat as *mut u8, fat.len()); // dạng (uint8_t*, size_t) cho C
    println!("[6] gửi cho C: ptr = {c_ptr:p}, len = {c_len}");
    // SAFETY: fat đến từ into_raw của Box<[u8]>; trả lại đúng một lần.
    drop(unsafe { Box::from_raw(fat) });

    // ── 7. (bổ sung) Opaque handle, gọi như phía C sẽ gọi ───────────────
    let h = counter_new();
    // SAFETY: h từ counter_new, free đúng một lần ở cuối.
    unsafe {
        counter_inc(h);
        counter_inc(h);
        println!("[7] counter = {}", counter_inc(h));
        counter_free(h);
    }
}
```
Output (địa chỉ thay đổi mỗi lần chạy):
```
[1] box ở 0x1aec09b7670, raw_ptr = 0x1aec09b7670
[1] *raw_ptr = 101
[2] lấy lại Box: 101 ở 0x1aec09b7670 → sẽ free khi ra khỏi khối
[3] into_raw Sensor 1...
[3] (chưa thấy drop — bộ nhớ đang 'mồ côi')
[3] đọc qua raw: id = 1
    drop Sensor 1
[3] sau from_raw + drop
[4] leaked Sensor id = 10 (không bao giờ drop)
[5] boxed_i32: len = 100, sum = 1000
[6] size_of::<*mut [u8]>() = 16 B (ptr + len), size_of::<*mut u8>() = 8 B
[6] gửi cho C: ptr = 0x1aec09c1f60, len = 4
[7] counter = 3
```

### 🏋️ Bài tập
**Bài 1:** viết bộ ba hàm `extern "C"`: `name_new() -> *mut String`, `name_len(*const String) -> usize`, `name_free(*mut String)`.
- **Gợi ý:** gọi method qua raw pointer: viết `(&*p).len()`. Viết `(*p).len()` sẽ bị lint `dangerous_implicit_autorefs` (deny mặc định) chặn, vì nó **ngầm** tạo reference từ raw pointer.
- **Lời giải:**
  ```rust
  pub extern "C" fn name_new() -> *mut String {
      Box::into_raw(Box::new(String::from("sensor-01")))
  }
  /// # Safety
  /// p từ name_new, chưa free.
  pub unsafe extern "C" fn name_len(p: *const String) -> usize {
      unsafe { (&*p).len() }
  }
  /// # Safety
  /// p từ name_new, free đúng một lần.
  pub unsafe extern "C" fn name_free(p: *mut String) {
      if !p.is_null() {
          drop(unsafe { Box::from_raw(p) });
      }
  }
  ```
  ```
  [175-1] name_len = 9
  ```

**Bài 2:** chứng minh `into_raw` + `from_raw` gọi `Drop` **đúng một lần**. Dùng `static DROPS: AtomicUsize` đếm trong `Drop`.
- **Lời giải:**
  ```rust
  static DROPS: AtomicUsize = AtomicUsize::new(0);
  struct Packet;
  impl Drop for Packet {
      fn drop(&mut self) { DROPS.fetch_add(1, Ordering::Relaxed); }
  }
  let p = Box::into_raw(Box::new(Packet));
  println!("[175-2] sau into_raw: DROPS = {}", DROPS.load(Ordering::Relaxed));
  drop(unsafe { Box::from_raw(p) });
  println!("[175-2] sau from_raw: DROPS = {}", DROPS.load(Ordering::Relaxed));
  ```
  ```
  [175-2] sau into_raw: DROPS = 0
  [175-2] sau from_raw: DROPS = 1
  ```

### ❓ Quiz
**Câu 1.** Sau `let p = Box::into_raw(b);`, khi `p` ra khỏi scope thì sao?
A. Tự free  B. Không gì cả → leak nếu không `from_raw`

**Câu 2.** `Box::from_raw` nhận kiểu gì?
A. `*const T`  B. `*mut T`

**Câu 3.** Đọc `*p` sau khi `from_raw(p)` đã drop thì in ra gì?
A. Luôn 0  B. Không đoán được (UB)

**Câu 4.** Gọi `from_raw` hai lần trên cùng con trỏ?
A. An toàn  B. Double free → UB

**Câu 5.** Con trỏ từ `malloc` của C có đưa vào `Box::from_raw` được không?
A. Được  B. Không: phải là con trỏ từ `Box::into_raw`, cùng allocator

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Raw pointer không có Drop |
| 2 | **B** | E0308 nếu đưa `*const` |
| 3 | **B** | Use-after-free |
| 4 | **B** | Mỗi `into_raw` ↔ đúng một `from_raw` |
| 5 | **B** | Bộ nhớ của C phải trả bằng `free` của C |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `Box::into_raw(b)` | Tiêu thụ Box → `*mut T` · Rust thôi quản lý · Drop không chạy |
| `Box::from_raw(p)` | `unsafe` · nhận `*mut T` từ `into_raw` · Box sở hữu lại, tự free |
| Lỗi | Use-after-free, double free (UB), quên `from_raw` (leak) |
| `Box::leak` | `&'static mut T`, cố ý không free, cho dữ liệu sống suốt chương trình |
| Vec → Box<[T]> | `into_boxed_slice()` · `into_raw` → fat `*mut [T]` |
| Dùng vào đâu | FFI (opaque handle), buffer DMA, `void *user_data` |

> 🔑 **Ý quan trọng nhất:** `into_raw` = "C ơi, giữ hộ". `from_raw` = "trả lại cho Rust". Mỗi lần giữ hộ phải có **đúng một** lần trả.

---

## Bài 176: Borrow of `Box<T>`

> Slide: trang 63.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Lấy raw pointer **tạm thời** từ Box mà Box vẫn giữ ownership
- Hiểu đúng `unsafe` làm gì và **không** làm gì
- Tránh UB do aliasing khi trộn `*const` và `*mut`
- So sánh `into_raw` với "mượn thành raw pointer"

### 1. Mượn thay vì tiêu thụ
`into_raw` tiêu thụ Box. Nếu chỉ cần raw pointer **trong chốc lát** (truyền vào một hàm C chẳng hạn), hãy **mượn** nội dung Box:

```rust
let mut boxed_int = Box::new(100);

let immutable_raw_ptr = &*boxed_int as *const i32;   // *boxed_int: i32 → &i32 → *const i32
let mutable_raw_ptr   = &mut *boxed_int as *mut i32; // &mut i32 → *mut i32
unsafe { *mutable_raw_ptr = 200; }
```

Đọc `&*boxed_int` từ trong ra ngoài:

| Bước | Kiểu |
|---|---|
| `boxed_int` | `Box<i32>` |
| `*boxed_int` | `i32` (deref Box) |
| `&*boxed_int` | `&i32` |
| `... as *const i32` | `*const i32` |

> 📝 Giảng viên viết `&mut boxed_int as mut i32`. Cú pháp đúng là `&mut *boxed_int as *mut i32` (thiếu `*` ở cả hai chỗ).

Box **vẫn sở hữu** vùng nhớ và sẽ tự free khi ra khỏi scope. Raw pointer chỉ "ghé xem".

### 2. ⚠️ Đính chính 1: `unsafe` **không** tắt borrow checker
Giảng viên nói "trong khối unsafe, compiler bỏ qua kiểm tra an toàn bộ nhớ và borrow". Điều này **sai**. `unsafe` chỉ mở khóa **5 thao tác** mà code thường không được làm:

| # | Thao tác chỉ được làm trong `unsafe` |
|---|---|
| 1 | Dereference raw pointer |
| 2 | Gọi `unsafe fn` (kể cả hàm FFI) |
| 3 | Đọc/ghi `static mut` |
| 4 | Cài đặt `unsafe trait` (`Send`, `Sync` thủ công…) |
| 5 | Đọc field của `union` |

Mọi kiểm tra khác (borrow, kiểu, lifetime) **vẫn hoạt động** trong `unsafe`. Chứng minh: tạo hai `&mut` cùng lúc **ngay trong** khối unsafe:

```
warning: unnecessary `unsafe` block
 --> g2.rs:3:5
  |
3 |     unsafe {
  |     ^^^^^^ unnecessary `unsafe` block

error[E0499]: cannot borrow `x` as mutable more than once at a time
 --> g2.rs:5:17
  |
4 |         let a = &mut x;
  |                 ------ first mutable borrow occurs here
5 |         let b = &mut x;
  |                 ^^^^^^ second mutable borrow occurs here
6 |         *a += 1;
  |         ------- first borrow later used here
```

**Lý do thật** khiến code của bài compile được:
- `&*boxed_int` và `&mut *boxed_int` là các borrow **kết thúc ngay** sau khi ép sang raw pointer;
- raw pointer thì borrow checker **không theo dõi**.

Không có borrow nào "còn sống" chồng lên nhau, nên compiler không có gì để báo.

### 3. ⚠️ Đính chính 2: aliasing. Compile được chưa chắc đã đúng
Thứ tự trong video:
1. `immutable_raw_ptr` lấy từ `&*boxed_int` (shared).
2. `mutable_raw_ptr` lấy từ `&mut *boxed_int` (exclusive, **mới**).
3. Ghi qua `mutable_raw_ptr`.
4. Đọc lại qua `immutable_raw_ptr`. ⚠️

Theo mô hình aliasing của Rust (Stacked Borrows / Tree Borrows), tạo `&mut` mới ở bước 2 **vô hiệu hóa** các con trỏ suy ra từ borrow cũ. Đọc ở bước 4 là **UB**: compiler được phép giả định giá trị không đổi. **Miri** sẽ báo lỗi. Bản chạy được của crate **không** làm vậy.

**Cách đúng:** mọi con trỏ suy ra từ **một** gốc `*mut`:

```rust
let p: *mut i32 = &raw mut *boxed_int;   // hoặc Box::as_mut_ptr(&mut boxed_int)
let q: *const i32 = p;                   // cùng gốc
unsafe { *p = 300; println!("{}", *q); } // ✅ hợp lệ
```

`Box::as_ptr` / `Box::as_mut_ptr` đã ổn định trên toolchain đang dùng (rustc 1.100). Đã kiểm tra compile và chạy được.

### 4. ⚠️ Con trỏ mượn không được sống lâu hơn Box
```rust
let dangling;
{
    let b = Box::new(5);
    dangling = &*b as *const i32;
}                       // b drop → vùng nhớ free
unsafe { *dangling }    // ⚠️ use-after-free (UB), compiler KHÔNG báo
```

Với **reference**, compiler sẽ báo lỗi lifetime. Với raw pointer thì **im lặng**. Cách đúng: đọc xong **trong** scope của Box (mục `[4]` trong code).

### 5. `into_raw` vs mượn thành raw pointer
| | `Box::into_raw(b)` | `&raw mut *b` / `Box::as_mut_ptr(&mut b)` |
|---|---|---|
| Ownership | Chuyển cho raw pointer | **Box giữ** |
| Box sau đó | Đã bị tiêu thụ | Vẫn dùng được |
| Giải phóng | Phải `from_raw` | Box tự free |
| Con trỏ hợp lệ đến khi | Gọi `from_raw` | Box còn sống **và chưa bị move** |
| Dùng khi | Giao hẳn cho C (handle) | Truyền tạm cho một lần gọi C |

### 6. 💡 Embedded
- Gửi buffer cho driver C hoặc DMA **trong thời gian một lần gọi**: `drv_read(buf.as_mut_ptr(), buf.len())`. Mục `[5]` trong code mô phỏng việc này.
- ⚠️ Với **DMA bất đồng bộ** (DMA còn ghi sau khi hàm trả về): phải giữ Box **sống và không bị move** tới khi ngắt "transfer complete". Nếu Box bị drop sớm, DMA ghi vào vùng nhớ đã free, một bug kinh điển rất khó tìm. Các HAL Rust (`embedded-dma`) giải quyết việc này bằng cách **chuyển ownership** buffer vào đối tượng transfer.

### 7. 💻 Code đầy đủ
📄 [projects/s21_176_borrow_box/src/main.rs](../projects/s21_176_borrow_box/src/main.rs) · chạy: `cargo run -q -p s21_176_borrow_box`
```rust
//! Section 21 - Bài 176: Borrow of Box<T>
//! Chạy: cargo run -q -p s21_176_borrow_box
//!
//! Các dòng ⛔ là code KHÔNG compile được, ⚠️ là code compile được nhưng UB — chỉ để đọc.

fn main() {
    // ── 1. Mượn nội dung Box thành raw pointer (Box vẫn sở hữu) ─────────
    let mut boxed_int = Box::new(100);

    let immutable_raw_ptr = &*boxed_int as *const i32; // Box → i32 → &i32 → *const i32
    // SAFETY: boxed_int còn sống, chưa có ghi nào sau khi lấy con trỏ.
    unsafe {
        println!("[1] *immutable_raw_ptr = {}", *immutable_raw_ptr);
    }

    let mutable_raw_ptr = &mut *boxed_int as *mut i32; // &mut i32 → *mut i32
    // SAFETY: boxed_int còn sống; chỉ truy cập qua mutable_raw_ptr ở đây.
    unsafe {
        *mutable_raw_ptr = 200;
        println!("[1] *mutable_raw_ptr = {}", *mutable_raw_ptr);
    }
    println!("[1] boxed_int vẫn sở hữu: {boxed_int}");

    // ⚠️ Thứ tự trong video: đọc lại immutable_raw_ptr SAU khi đã tạo &mut và ghi
    //    unsafe { println!("{}", *immutable_raw_ptr); }
    //    → compile được, nhưng là UB theo mô hình aliasing (Miri sẽ báo):
    //      &mut *boxed_int mới tạo đã "vô hiệu hóa" con trỏ suy ra từ & cũ.

    // ── 2. Cách đúng: suy ra mọi con trỏ từ MỘT *mut ────────────────────
    let p: *mut i32 = &raw mut *boxed_int;
    let q: *const i32 = p; // *mut → *const: cùng "gốc"
    // SAFETY: p, q cùng nguồn; boxed_int còn sống; không có &/&mut nào xen giữa.
    unsafe {
        *p = 300;
        println!("[2] ghi qua p, đọc qua q = {}", *q);
    }

    // Hoặc dùng API có sẵn (ổn định trên toolchain này)
    let p2 = Box::as_mut_ptr(&mut boxed_int);
    // SAFETY: như trên.
    unsafe {
        *p2 += 1;
    }
    println!("[2] Box::as_mut_ptr → boxed_int = {boxed_int}");

    // ── 3. unsafe KHÔNG tắt borrow checker ─────────────────────────────
    // let mut x = 5;
    // unsafe { let a = &mut x; let b = &mut x; *a += 1; *b += 1; }
    //     ⛔ error[E0499]: cannot borrow `x` as mutable more than once at a time
    //     (kèm warning: unnecessary `unsafe` block)

    // ── 4. Con trỏ mượn sống không lâu hơn Box ─────────────────────────
    // ⚠️ let dangling;
    //    { let b = Box::new(5); dangling = &*b as *const i32; } // b drop → free
    //    unsafe { *dangling }  → use-after-free = UB
    let value = {
        let b = Box::new(5);
        let ptr = &*b as *const i32;
        // SAFETY: b còn sống trong khối này.
        unsafe { *ptr } // đọc XONG rồi mới để b drop
    };
    println!("[4] đọc trong scope của Box: {value}");

    // ── 5. (bổ sung) Gửi buffer của Box cho "driver C" trong thời gian gọi
    let mut rx: Box<[u8]> = vec![0u8; 8].into_boxed_slice();
    let n = fake_c_driver_read(rx.as_mut_ptr(), rx.len());
    println!("[5] driver ghi {n} byte: {:?}", &rx[..n]);
}

/// Giả lập hàm C `size_t uart_read(uint8_t *buf, size_t cap)`
fn fake_c_driver_read(buf: *mut u8, cap: usize) -> usize {
    let n = cap.min(4);
    for i in 0..n {
        // SAFETY: i < n <= cap, buf trỏ tới vùng cap byte còn sống trong lúc gọi.
        unsafe { buf.add(i).write(0xA0 + i as u8) };
    }
    n
}
```
Output:
```
[1] *immutable_raw_ptr = 100
[1] *mutable_raw_ptr = 200
[1] boxed_int vẫn sở hữu: 200
[2] ghi qua p, đọc qua q = 300
[2] Box::as_mut_ptr → boxed_int = 301
[4] đọc trong scope của Box: 5
[5] driver ghi 4 byte: [160, 161, 162, 163]
```

### 🏋️ Bài tập
**Bài 1:** cho `Box<[u16]>` 5 phần tử 0. Dùng **một** con trỏ từ `as_mut_ptr()` và `add(i)` ghi giá trị `(i + 1) * 100`.
- **Lời giải:**
  ```rust
  let mut buf: Box<[u16]> = vec![0u16; 5].into_boxed_slice();
  let p = buf.as_mut_ptr();
  for i in 0..buf.len() {
      // SAFETY: i < len; buf còn sống; chỉ truy cập qua p trong vòng lặp.
      unsafe { p.add(i).write((i as u16 + 1) * 100) };
  }
  println!("[176-1] buf = {buf:?}");
  ```
  ```
  [176-1] buf = [100, 200, 300, 400, 500]
  ```

**Bài 2 (phân tích, không cần chạy):** đoạn nào là UB?
```rust
// (a)
let mut b = Box::new(1);
let p = &raw mut *b; let q = p as *const i32;
unsafe { *p = 2; println!("{}", *q); }
// (b)
let mut b = Box::new(1);
let q = &*b as *const i32;
let p = &mut *b as *mut i32;
unsafe { *p = 2; println!("{}", *q); }
// (c)
let p = { let b = Box::new(1); &*b as *const i32 };
unsafe { println!("{}", *p); }
```
- **Lời giải:**
  - **(a)** hợp lệ: `p` và `q` cùng gốc.
  - **(b)** UB: `&mut *b` tạo sau đã vô hiệu hóa `q`, đọc `*q` là aliasing violation.
  - **(c)** UB: `b` drop ở cuối khối, `p` dangling (use-after-free).

  Cả ba đều **compile được**: đó chính là lý do phải cẩn thận với `unsafe`.

### ❓ Quiz
**Câu 1.** `unsafe { }` có tắt borrow checker không?
A. Có  B. Không (vẫn E0499)

**Câu 2.** Sau `let p = &mut *b as *mut i32;`, `b` còn sở hữu dữ liệu không?
A. Có  B. Không

**Câu 3.** `unsafe` mở khóa thao tác nào sau đây?
A. Tạo hai `&mut` cùng lúc  B. Dereference raw pointer  C. Bỏ qua kiểm tra kiểu

**Câu 4.** Raw pointer mượn từ Box hợp lệ đến khi nào?
A. Mãi mãi  B. Khi Box còn sống và chưa bị move

**Câu 5.** Cách lấy đồng thời con trỏ đọc và con trỏ ghi an toàn nhất?
A. Một từ `&`, một từ `&mut`  B. Cùng suy ra từ một `*mut` gốc

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Chỉ mở 5 thao tác |
| 2 | **A** | Mượn, không tiêu thụ |
| 3 | **B** | Thao tác #1 trong danh sách 5 |
| 4 | **B** | Drop hoặc move Box → con trỏ dangling |
| 5 | **B** | Tránh vô hiệu hóa lẫn nhau |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Mượn thành raw | `&*b as *const T`, `&mut *b as *mut T`, `&raw mut *b`, `Box::as_mut_ptr` |
| Ownership | Box vẫn giữ, tự free · con trỏ chỉ hợp lệ khi Box còn sống và chưa move |
| `unsafe` | Chỉ mở 5 thao tác · **không** tắt borrow checker hay kiểm tra kiểu |
| Vì sao compile được | Borrow kết thúc ngay khi ép sang raw · raw không bị theo dõi |
| Aliasing | Suy mọi con trỏ từ **một** gốc `*mut` · trộn `&` cũ với `&mut` mới = UB (Miri bắt được) |
| Dùng vào đâu | Truyền buffer tạm cho hàm C / DMA đồng bộ |

> 🔑 **Ý quan trọng nhất:** "compile được trong `unsafe`" không có nghĩa là "đúng". Bạn đang ký cam kết thay compiler.

---

## Bài 177: Enabling recursive types using `Box<T>`

> Slide: trang 64–67 (trang 64–66 có ảnh; trang 67 là sơ đồ node vẽ bằng hình khối, đã dựng lại bằng ASCII).

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu kiểu đệ quy là gì, và vì sao `struct Node { next: Node }` có kích thước vô hạn
- Dùng `Option<Box<Node>>` để tạo danh sách liên kết
- Giải thích vì sao `Vec<Self>` thì không cần Box
- Duyệt, thêm phần tử và giải phóng danh sách dài an toàn

### 1. Kiểu đệ quy
**Kiểu đệ quy** là kiểu mà một giá trị của nó chứa giá trị **cùng kiểu**. Ví dụ 1: cây thư mục.

```rust
enum FileSystemNode {
    File(String),                              // tên file
    Directory(String, Vec<FileSystemNode>),    // tên thư mục + danh sách con
}
```

### 2. Kích thước vô hạn
Ví dụ 2: node của danh sách liên kết, viết thẳng:

```rust
struct Node { data: i32, next: Node }
```

Để tính `size_of::<Node>()` cần biết `size_of::<Node>()`:

```
Node = { data: i32, next: Node }
     = { data, next: { data, next: { data, next: { data, ... } } } }   → vô hạn
```

```
error[E0072]: recursive type `Node` has infinite size
 --> g3.rs:2:1
  |
2 | struct Node { data: i32, next: Node }
  | ^^^^^^^^^^^                    ---- recursive without indirection
  |
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
2 | struct Node { data: i32, next: Box<Node> }
  |                                ++++    +
```

Đến cả việc **tạo** giá trị cũng không kết thúc được: `Node { data, next: Node { data, next: ... } }`.

### 3. Sửa bằng indirection: `Option<Box<Node>>`
```rust
#[derive(Debug)]
struct Node {
    data: i32,
    next: Option<Box<Node>>,   // Box: con trỏ cỡ cố định · Option: có thể hết (None)
}
let node4 = Node { data: 50, next: None };
let node3 = Node { data: 40, next: Some(Box::new(node4)) };
```

- **Box** biến "chứa một Node" thành "chứa **con trỏ** tới Node". Con trỏ có cỡ cố định 8 byte.
- **Option** đánh dấu node cuối (`None`), giống `NULL` trong C.

```
STACK                       HEAP
node3                      ┌────────────────────┐
┌──────────┬──────────┐    │ data = 50          │
│ data=40  │ next ────┼──▶ │ next = None (null) │
└──────────┴──────────┘    └────────────────────┘
   Node = 16 B (4 + pad 4 + 8)
```

**(bổ sung) Niche optimization:** `Option<Box<Node>>` = **8 byte**, bằng đúng `Box<Node>`. Box không bao giờ null, nên `None` được mã hóa bằng giá trị null, không tốn thêm tag. Bố cục thành ra y hệt `struct node *next` trong C.

### 4. (bổ sung) Vì sao `FileSystemNode` không cần Box?
`Vec<FileSystemNode>` **đã là** một indirection: trên stack Vec chỉ có (ptr, len, cap) = 24 byte, còn các phần tử nằm trên heap. Kích thước của `FileSystemNode` vì vậy hữu hạn (48 B, xem output). Tương tự, `String`, `Rc<T>`, `&T` đều "cắt vòng" đệ quy được, đúng như compiler gợi ý.

### 5. 🆚 C
```c
struct node {
    int data;
    struct node *next;   // ✅ con trỏ → cỡ cố định
};

struct bad {
    int data;
    struct bad next;     // ⛔ error: field 'next' has incomplete type
};
```

C cũng cấm struct chứa chính nó theo giá trị. Khác biệt nằm ở chỗ: con trỏ C có thể dangling hoặc rò rỉ, còn `Option<Box<Node>>` tự giải phóng cả chuỗi và không thể dangling.

### 6. (bổ sung) Thao tác trên danh sách
| Việc | Cách |
|---|---|
| Dựng từ mảng | `iter().rev().fold(None, \|next, &d\| Some(Box::new(Node { data: d, next })))` |
| Duyệt | `let mut cur = &head; while let Some(n) = cur { ...; cur = &n.next; }` |
| Thêm đầu | `head = Some(Box::new(Node { data, next: head }))` |
| Thêm cuối | Đi tới `None` bằng `&mut`, rồi gán (bài tập 1) |
| Cây đệ quy | Hàm tự gọi chính nó: `print_tree`, `count_files` |

Cons list cổ điển trong sách Rust: `enum List { Cons(i32, Box<List>), Nil }`.

### 7. ⚠️ (bổ sung) Drop danh sách rất dài có thể tràn stack
Drop mặc định của `Box<Node>` là **đệ quy**: drop node 1 → drop `next` → drop node 2 → … Danh sách 1 triệu node có thể gây 1 triệu khung stack lồng nhau và **tràn stack**. Trên MCU với task 2 KB stack, vài trăm node là đủ chết.

Cách sửa: **tháo từng node trong vòng lặp** (hàm `drop_iterative` trong code, dùng `take()`). Code demo giải phóng 100 000 node không lỗi.

### 8. 💡 Embedded
- Danh sách liên kết trên heap gây phân mảnh và khó dự đoán thời gian. Firmware thường dùng:
  - **mảng + chỉ số** (`next: Option<u8>` trỏ tới ô khác trong `[Node; 32]`);
  - hoặc `heapless::Vec`, `heapless::spsc::Queue`.
- Danh sách intrusive (như list trong kernel FreeRTOS hay Zephyr) thường viết bằng raw pointer trong `unsafe`, kèm API an toàn bọc ngoài.

### 9. 💻 Code đầy đủ
📄 [projects/s21_177_recursive_types/src/main.rs](../projects/s21_177_recursive_types/src/main.rs) · chạy: `cargo run -q -p s21_177_recursive_types`
```rust
//! Section 21 - Bài 177: Enabling recursive types using Box<T>
//! Chạy: cargo run -q -p s21_177_recursive_types
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── 1. Kiểu đệ quy qua Vec: compile được (Vec đã là indirection) ──────
#[derive(Debug)]
enum FileSystemNode {
    File(String),
    Directory(String, Vec<FileSystemNode>),
}

// ── 2. Kiểu đệ quy "trực tiếp": kích thước vô hạn ──────────────────────
// struct Node { data: i32, next: Node }
//     ⛔ error[E0072]: recursive type `Node` has infinite size
//        help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle

// ── 3. Sửa bằng Option<Box<Node>> ─────────────────────────────────────
#[derive(Debug)]
struct Node {
    data: i32,
    next: Option<Box<Node>>,
}

// ── (bổ sung) Cons list cổ điển ───────────────────────────────────────
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

impl List {
    fn sum(&self) -> i32 {
        match self {
            List::Cons(v, rest) => v + rest.sum(),
            List::Nil => 0,
        }
    }
}

fn main() {
    // 3. Hai node của bài giảng
    let node4 = Node {
        data: 50,
        next: None,
    };
    let node3 = Node {
        data: 40,
        next: Some(Box::new(node4)),
    };
    println!("[3] node3 = {node3:#?}");

    // 4. (bổ sung) Kích thước
    println!(
        "[4] size_of: Node = {} B, Box<Node> = {} B, Option<Box<Node>> = {} B, FileSystemNode = {} B",
        size_of::<Node>(),
        size_of::<Box<Node>>(),
        size_of::<Option<Box<Node>>>(),
        size_of::<FileSystemNode>()
    );

    // 5. (bổ sung) Dựng list từ mảng bằng fold (thêm vào đầu)
    let head: Option<Box<Node>> = [10, 20, 30, 40]
        .iter()
        .rev()
        .fold(None, |next, &data| Some(Box::new(Node { data, next })));

    // 6. (bổ sung) Duyệt bằng while let
    let mut cur = &head;
    let mut sum = 0;
    print!("[6] list:");
    while let Some(n) = cur {
        print!(" {} ->", n.data);
        sum += n.data;
        cur = &n.next;
    }
    println!(" None   (sum = {sum})");

    // push_front
    let head = Some(Box::new(Node {
        data: 0,
        next: head,
    }));
    println!("[6] sau push_front: đầu = {}", head.as_ref().unwrap().data);

    // 7. (bổ sung) Cây thư mục, in đệ quy
    let root = FileSystemNode::Directory(
        "firmware".into(),
        vec![
            FileSystemNode::File("Cargo.toml".into()),
            FileSystemNode::Directory(
                "src".into(),
                vec![
                    FileSystemNode::File("main.rs".into()),
                    FileSystemNode::Directory(
                        "drivers".into(),
                        vec![FileSystemNode::File("uart.rs".into())],
                    ),
                ],
            ),
        ],
    );
    println!("[7] cây thư mục:");
    print_tree(&root, 1);
    println!("[7] tổng số file = {}", count_files(&root));

    // 8. (bổ sung) Cons list
    let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
    println!("[8] cons list = {list:?}, sum = {}", list.sum());

    // 9. (bổ sung) List rất dài: Drop lặp thay vì đệ quy
    let long = build_long(100_000);
    println!("[9] dựng list 100000 node xong, giải phóng bằng drop lặp...");
    drop_iterative(long);
    println!("[9] xong, không tràn stack");
}

fn print_tree(node: &FileSystemNode, depth: usize) {
    let pad = "  ".repeat(depth);
    match node {
        FileSystemNode::File(name) => println!("{pad}📄 {name}"),
        FileSystemNode::Directory(name, children) => {
            println!("{pad}📁 {name}/");
            for c in children {
                print_tree(c, depth + 1); // hàm tự gọi chính nó
            }
        }
    }
}

fn count_files(node: &FileSystemNode) -> usize {
    match node {
        FileSystemNode::File(_) => 1,
        FileSystemNode::Directory(_, children) => children.iter().map(count_files).sum(),
    }
}

fn build_long(n: i32) -> Option<Box<Node>> {
    let mut head = None;
    for data in 0..n {
        head = Some(Box::new(Node { data, next: head }));
    }
    head
}

/// Tháo từng node ra trước khi drop → không đệ quy
fn drop_iterative(mut cur: Option<Box<Node>>) {
    while let Some(mut node) = cur {
        cur = node.next.take(); // node giờ không còn trỏ tiếp → drop không đệ quy
    }
}
```
Output:
```
[3] node3 = Node {
    data: 40,
    next: Some(
        Node {
            data: 50,
            next: None,
        },
    ),
}
[4] size_of: Node = 16 B, Box<Node> = 8 B, Option<Box<Node>> = 8 B, FileSystemNode = 48 B
[6] list: 10 -> 20 -> 30 -> 40 -> None   (sum = 100)
[6] sau push_front: đầu = 0
[7] cây thư mục:
  📁 firmware/
    📄 Cargo.toml
    📁 src/
      📄 main.rs
      📁 drivers/
        📄 uart.rs
[7] tổng số file = 3
[8] cons list = Cons(1, Cons(2, Nil)), sum = 3
[9] dựng list 100000 node xong, giải phóng bằng drop lặp...
[9] xong, không tràn stack
```

### 🏋️ Bài tập
**Bài 1:** viết `len(&Option<Box<Node>>) -> usize` (đệ quy) và `push_back(&mut Option<Box<Node>>, i32)` (vòng lặp).
- **Gợi ý:** `push_back` đi bằng `&mut` tới ô `None` cuối cùng rồi gán.
- **Lời giải:**
  ```rust
  fn len(list: &Option<Box<Node>>) -> usize {
      match list {
          None => 0,
          Some(n) => 1 + len(&n.next),
      }
  }
  fn push_back(list: &mut Option<Box<Node>>, data: i32) {
      let mut cur = list;
      while let Some(node) = cur {
          cur = &mut node.next;
      }
      *cur = Some(Box::new(Node { data, next: None }));
  }
  let mut list = None;
  for v in [1, 2, 3] { push_back(&mut list, v); }
  println!("[177-1] len = {}, đầu = {}", len(&list), list.as_ref().unwrap().data);
  ```
  ```
  [177-1] len = 3, đầu = 1
  ```

**Bài 2:** cây nhị phân tìm kiếm `enum Tree { Leaf, Node(Box<Tree>, i32, Box<Tree>) }`. Viết `insert` và duyệt `inorder` (kết quả phải tăng dần).
- **Lời giải:**
  ```rust
  impl Tree {
      fn insert(self, v: i32) -> Tree {
          match self {
              Tree::Leaf => Tree::Node(Box::new(Tree::Leaf), v, Box::new(Tree::Leaf)),
              Tree::Node(l, x, r) => {
                  if v < x { Tree::Node(Box::new(l.insert(v)), x, r) }
                  else     { Tree::Node(l, x, Box::new(r.insert(v))) }
              }
          }
      }
      fn inorder(&self, out: &mut Vec<i32>) {
          if let Tree::Node(l, x, r) = self {
              l.inorder(out); out.push(*x); r.inorder(out);
          }
      }
  }
  let t = [50, 30, 70, 20, 40].into_iter().fold(Tree::Leaf, Tree::insert);
  ```
  ```
  [177-2] inorder = [20, 30, 40, 50, 70]
  ```

### ❓ Quiz
**Câu 1.** `struct A { x: u8, a: A }` báo lỗi gì?
A. E0072 recursive type has infinite size  B. E0277

**Câu 2.** `enum T { Leaf, Dir(Vec<T>) }` có compile không?
A. Có, Vec là indirection  B. Không, phải có Box

**Câu 3.** `size_of::<Option<Box<Node>>>()` trên máy 64-bit?
A. 8  B. 16

**Câu 4.** Vai trò của `Option` trong `next: Option<Box<Node>>`?
A. Cho phép node cuối không có node kế  B. Để compile nhanh hơn

**Câu 5.** Drop một list 10 triệu node với Drop mặc định có thể gây gì?
A. Không sao  B. Tràn stack do drop đệ quy

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Cần indirection |
| 2 | **A** | Phần tử Vec nằm trên heap |
| 3 | **A** | Niche: None = null |
| 4 | **A** | Giống NULL trong C |
| 5 | **B** | Viết Drop dạng vòng lặp |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Kiểu đệ quy | Chứa chính nó · chứa trực tiếp → kích thước vô hạn (E0072) |
| Sửa | Indirection: `Box`, `Rc`, `&`, `Vec` · danh sách: `Option<Box<Node>>` |
| Bộ nhớ | `Option<Box<Node>>` = 8 B (niche) = `struct node *next` của C |
| Thao tác | `while let` duyệt · `fold` dựng · đệ quy cho cây |
| Bẫy | Drop đệ quy với list dài → tràn stack · dùng Drop dạng vòng lặp |
| Embedded | Ưu tiên mảng + chỉ số / heapless |

> 🔑 **Ý quan trọng nhất:** Box biến "chứa một X" thành "chứa con trỏ tới X". Nhờ đó kích thước hữu hạn, như `struct node *next` trong C nhưng tự giải phóng.

---

## Bài 178: `Rc<T>`

> Slide: trang 68–73 (ảnh tiêu đề "Rc<T>: Single-threaded shared ownership" ở trang 68; sơ đồ bộ nhớ trang 72 đã xem). Trang 68 là slide tiêu đề **của bài**, không phải trang chia section như trang 41, nên Rc vẫn thuộc section này.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu vì sao cần **nhiều chủ sở hữu** cho cùng một dữ liệu
- Dùng `Rc::new`, `Rc::clone`, `Rc::strong_count`
- Vẽ được bố cục `Rc<String>`: con trỏ trên stack, `RcInner` trên heap
- Biết giới hạn của Rc: chỉ đọc, chỉ một thread

### 1. Nhắc lại: một owner, nhiều borrower
```rust
let s = String::from("Hello, world!");
let s1 = s;            // move: s hết hiệu lực, chỉ có MỘT owner
let r1 = &s1;          // borrower
let r2 = &s1;          // borrower (bao nhiêu & cũng được)
```

- Borrower **không được sống lâu hơn** owner. Điều này được kiểm tra lúc compile bằng lifetime.
- Owner ra khỏi scope thì dữ liệu được giải phóng.

Vấn đề: đôi khi **không có một owner rõ ràng**. Ví dụ: cấu hình UART được cả driver và logger dùng, hoặc một node được nhiều node khác trỏ tới. Ai drop sau cùng thì người đó phải dọn, nhưng lúc compile không biết ai sẽ là người cuối.

### 2. `Rc<T>`: Reference Counted, sở hữu chung
```rust
use std::rc::Rc;
let s1 = Rc::new(String::from("Hello, world!"));
let s2 = Rc::clone(&s1);
let s3 = Rc::clone(&s1);
```

⭐ `s2`, `s3` là **owner**, không phải borrower. Dữ liệu sống tới khi owner **cuối cùng** biến mất.

```
STACK                             HEAP
s1 ┌──────┐                      ┌─────────────────────────────┐        ┌───────────────┐
   │ ptr ─┼─────────────────────▶│ strong = 3                  │        │ Hello, world! │
   └──────┘              ┌──────▶│ weak   = 1 (ngầm, xem 179)  │   ┌──▶ └───────────────┘
s2 ┌──────┐              │  ┌───▶│ value: String               │   │     0x200
   │ ptr ─┼──────────────┘  │    │   ptr=0x200 len=13 cap=13 ──┼───┘
   └──────┘                 │    └─────────────────────────────┘
s3 ┌──────┐                 │       RcInner<String>  @0x500
   │ ptr ─┼─────────────────┘
   └──────┘
```

| Sự kiện | strong | Ghi chú |
|---|---|---|
| `Rc::new` | 1 | Cấp phát RcInner trên heap |
| `Rc::clone(&s1)` | 2 | **Chỉ chép con trỏ + tăng đếm**, không chép chuỗi |
| `Rc::clone(&s1)` | 3 | |
| `s3` drop | 2 | |
| `s2` drop | 1 | |
| `s1` drop | 0 | Drop `String` + free RcInner |

Với `Rc::new(42)`, số 42 nằm **trực tiếp** trong RcInner.

- **(bổ sung)** `s1.clone()` cũng được, nhưng `Rc::clone(&s1)` là cách viết **idiomatic**: người đọc thấy ngay đây là phép chép con trỏ rẻ, không phải deep clone.
- **(bổ sung)** `Rc::ptr_eq(&s1, &s2)` = `true`, `Rc::as_ptr` cho cùng địa chỉ (output `[2]`). `size_of::<Rc<String>>()` = 8 byte: chỉ một con trỏ.

> 📝 Sơ đồ của giảng viên ghi `weak = 0`. Bên trong, std lưu `weak = 1` khi còn strong (một weak "ngầm" do các strong cùng giữ). Nhưng `Rc::weak_count()` **trả về 0** vì đã trừ đi phần ngầm đó. Output `[2]` in `weak = 0`. Chi tiết ở Bài 179.

### 3. Giới hạn 1: Rc chỉ cho **đọc**
Nhiều owner cùng **sửa** sẽ gây aliasing bug (Bài 180 giải thích kỹ):

```
error[E0596]: cannot borrow data in an `Rc` as mutable
 --> r1.rs:4:5
  |
4 |     s1.push_str("!");
  |     ^^ cannot borrow as mutable
  |
  = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Rc<String>`
```

Muốn sửa: `Rc<RefCell<T>>` (Bài 181) hoặc `Rc::get_mut` (Bài 179–180).

### 4. Giới hạn 2: Rc chỉ dùng trong **một thread**
Rc tăng/giảm bộ đếm bằng phép `+= 1` thường, **không atomic**. Nhờ vậy nó nhẹ, nhưng hai thread cùng clone sẽ làm hỏng bộ đếm. Compiler chặn:

```
error[E0277]: `Rc<String>` cannot be sent between threads safely
   --> r2.rs:4:32
    |
  4 |     let h = std::thread::spawn(move || println!("{s1}"));
    |             ------------------ -------^^^^^^^^^^^^^^^^^
    |             |                  |
    |             |                  `Rc<String>` cannot be sent between threads safely
    |             required by a bound introduced by this call
    |
    = help: within `{closure@r2.rs:4:32: 4:39}`, the trait `Send` is not implemented for `Rc<String>`
```

Đa luồng thì dùng **`Arc<T>`** (Atomically Reference Counted): API giống hệt, đếm bằng lệnh atomic.

### 5. (bổ sung) Ví dụ thực tế
- **Thứ tự drop** (`[6]`): `Config` có `Drop` chỉ bị giải phóng sau khi owner thứ 3 drop.
- **Hai danh sách chung đuôi** (`[7]`): `list_a = 1 → [3 → 4]`, `list_b = 2 → [3 → 4]`. Đuôi được dùng chung, không chép.
  ```
  list_a: 1 ─┐
             ├──▶ tail: 3 ──▶ 4 ──▶ Nil      (tail strong = 3: biến tail + list_a + list_b)
  list_b: 2 ─┘
  ```

### 6. 🆚 C và 💡 Embedded
Trong C, đếm tham chiếu phải làm tay. Ví dụ `pbuf` của lwIP:

```c
pbuf_ref(p);      // p->ref++
...
pbuf_free(p);     // if (--p->ref == 0) free(p);
```

Quên một `pbuf_free` thì leak, thừa một lần thì double free. Rc làm việc này **tự động**: clone = ref++, drop = ref--.

- Rc cần `alloc` (heap). Mỗi lần cấp phát thêm **2 word** cho strong + weak: 8 byte trên MCU 32-bit, 16 byte trên PC.
- Trong RTOS, dữ liệu dùng chung giữa các task là **đa luồng** → `Arc` (cần atomic CAS; Cortex-M0 không có thì dùng crate `portable-atomic`), hoặc `static` + critical section.

### 7. 💻 Code đầy đủ
📄 [projects/s21_178_rc_basics/src/main.rs](../projects/s21_178_rc_basics/src/main.rs) · chạy: `cargo run -q -p s21_178_rc_basics`
```rust
//! Section 21 - Bài 178: Rc<T>
//! Chạy: cargo run -q -p s21_178_rc_basics
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::rc::Rc;

/// Struct có Drop để thấy dữ liệu chỉ bị giải phóng khi owner CUỐI cùng biến mất
#[derive(Debug)]
struct Config {
    baud: u32,
}

impl Drop for Config {
    fn drop(&mut self) {
        println!("    drop Config {{ baud: {} }}", self.baud);
    }
}

// (bổ sung) Hai list dùng chung một đuôi
#[derive(Debug)]
enum List {
    Cons(i32, Rc<List>),
    Nil,
}

impl List {
    fn sum(&self) -> i32 {
        match self {
            List::Cons(v, rest) => v + rest.sum(),
            List::Nil => 0,
        }
    }
}

fn main() {
    // ── 1. Nhắc lại: một owner, nhiều borrower ─────────────────────────
    let s = String::from("Hello, world!");
    let s1 = s; // move: s hết hiệu lực
    let (r1, r2) = (&s1, &s1); // borrower, không sống lâu hơn s1
    println!("[1] {r1} / {r2}");

    // ── 2. Rc: nhiều OWNER cùng một dữ liệu heap ───────────────────────
    let s1 = Rc::new(String::from("Hello, world!"));
    println!("[2] sau Rc::new      strong = {}", Rc::strong_count(&s1));
    let s2 = Rc::clone(&s1); // chỉ copy con trỏ + tăng đếm
    println!("[2] sau clone s2     strong = {}", Rc::strong_count(&s1));
    {
        let s3 = Rc::clone(&s1);
        println!(
            "[2] sau clone s3     strong = {}, weak = {}",
            Rc::strong_count(&s3),
            Rc::weak_count(&s3)
        );
    } // s3 drop → strong giảm
    println!("[2] s3 ra khỏi scope strong = {}", Rc::strong_count(&s1));

    println!("[2] Rc::ptr_eq(&s1, &s2) = {}", Rc::ptr_eq(&s1, &s2));
    println!(
        "[2] Rc::as_ptr: s1 → {:p}, s2 → {:p}",
        Rc::as_ptr(&s1),
        Rc::as_ptr(&s2)
    );
    println!(
        "[2] chuỗi byte ở {:p} (cùng một chỗ cho mọi owner)",
        s2.as_ptr()
    );
    println!(
        "[2] size_of::<Rc<String>>() = {} B",
        size_of::<Rc<String>>()
    );

    // ── 3. Rc chỉ cho đọc ──────────────────────────────────────────────
    // s1.push_str("!");
    //     ⛔ error[E0596]: cannot borrow data in an `Rc` as mutable
    println!(
        "[3] đọc được: len = {}, upper = {}",
        s1.len(),
        s1.to_uppercase()
    );

    // ── 4. Không gửi Rc sang thread khác được ──────────────────────────
    // std::thread::spawn(move || println!("{s1}"));
    //     ⛔ error[E0277]: `Rc<String>` cannot be sent between threads safely

    // ── 5. Weak, get_mut, make_mut → xem Bài 179, 180 ────────────────

    // ── 6. (bổ sung) Thứ tự drop: dữ liệu sống tới owner cuối cùng ─────
    let uart_cfg = Rc::new(Config { baud: 115_200 });
    let driver_a = Rc::clone(&uart_cfg);
    let driver_b = Rc::clone(&uart_cfg);
    println!("[6] 3 owner, baud = {}", driver_a.baud);
    drop(uart_cfg);
    println!(
        "[6] drop uart_cfg → strong = {}",
        Rc::strong_count(&driver_a)
    );
    drop(driver_a);
    println!(
        "[6] drop driver_a → strong = {}",
        Rc::strong_count(&driver_b)
    );
    println!("[6] drop driver_b ...");
    drop(driver_b);
    println!("[6] (Config đã được giải phóng ở trên)");

    // ── 7. (bổ sung) Hai list dùng chung đuôi ──────────────────────────
    let tail = Rc::new(List::Cons(3, Rc::new(List::Cons(4, Rc::new(List::Nil)))));
    let list_a = List::Cons(1, Rc::clone(&tail));
    let list_b = List::Cons(2, Rc::clone(&tail));
    println!("[7] list_a = {list_a:?}");
    println!("[7] list_b = {list_b:?}");
    println!(
        "[7] tail strong = {}, sum(a) = {}, sum(b) = {}",
        Rc::strong_count(&tail),
        list_a.sum(),
        list_b.sum()
    );
}
```
Output (địa chỉ thay đổi mỗi lần chạy):
```
[1] Hello, world! / Hello, world!
[2] sau Rc::new      strong = 1
[2] sau clone s2     strong = 2
[2] sau clone s3     strong = 3, weak = 0
[2] s3 ra khỏi scope strong = 2
[2] Rc::ptr_eq(&s1, &s2) = true
[2] Rc::as_ptr: s1 → 0x256103124e0, s2 → 0x256103124e0
[2] chuỗi byte ở 0x25610312a60 (cùng một chỗ cho mọi owner)
[2] size_of::<Rc<String>>() = 8 B
[3] đọc được: len = 13, upper = HELLO, WORLD!
[6] 3 owner, baud = 115200
[6] drop uart_cfg → strong = 2
[6] drop driver_a → strong = 1
[6] drop driver_b ...
    drop Config { baud: 115200 }
[6] (Config đã được giải phóng ở trên)
[7] list_a = Cons(1, Cons(3, Cons(4, Nil)))
[7] list_b = Cons(2, Cons(3, Cons(4, Nil)))
[7] tail strong = 3, sum(a) = 8, sum(b) = 9
```

### 🏋️ Bài tập
**Bài 1 (embedded):** `Config { baud }` dùng chung bởi `Uart { cfg: Rc<Config> }` và `Logger { cfg: Rc<Config> }`. In `strong_count` trước và sau khi drop `Uart`.
- **Lời giải:**
  ```rust
  let cfg = Rc::new(Config { baud: 115_200 });
  let u = Uart { cfg: Rc::clone(&cfg) };
  let l = Logger { cfg: Rc::clone(&cfg) };
  println!("[178-1] uart baud = {}, logger baud = {}, strong = {}",
      u.cfg.baud, l.cfg.baud, Rc::strong_count(&cfg));
  drop(u);
  println!("[178-1] sau drop(uart): strong = {}", Rc::strong_count(&cfg));
  ```
  ```
  [178-1] uart baud = 115200, logger baud = 115200, strong = 3
  [178-1] sau drop(uart): strong = 2
  ```

**Bài 2:** với `tail`, `list_a`, `list_b` như mục 5: sau `drop(list_a)`, `Rc::strong_count(&tail)` bằng bao nhiêu?
- **Lời giải:** **2**. `list_a` giữ một `Rc::clone(&tail)`, drop `list_a` làm giảm 1 (từ 3 xuống 2). Đuôi vẫn sống vì `tail` và `list_b` còn giữ.

### ❓ Quiz
**Câu 1.** `let b = Rc::clone(&a);`: `b` là gì?
A. Borrower  B. Owner

**Câu 2.** `Rc::clone` có chép chuỗi `"Hello"` không?
A. Có  B. Không, chỉ chép con trỏ + tăng đếm

**Câu 3.** Dữ liệu trong Rc được giải phóng khi nào?
A. Khi `Rc` đầu tiên drop  B. Khi strong count về 0

**Câu 4.** `Rc<Vec<u8>>` gửi sang thread khác được không?
A. Được  B. Không: Rc không Send, dùng Arc

**Câu 5.** `rc.push(1)` với `rc: Rc<Vec<u8>>`?
A. Được  B. E0596: Rc không cho `&mut`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Rc = sở hữu chung |
| 2 | **B** | `Rc::clone` rẻ |
| 3 | **B** | Owner cuối cùng dọn |
| 4 | **B** | Đếm không atomic |
| 5 | **B** | Chỉ Deref, không DerefMut |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `Rc<T>` | Nhiều **owner** cùng một dữ liệu heap · single-thread |
| Tạo / chia sẻ | `Rc::new(v)` · `Rc::clone(&rc)` (rẻ: copy ptr + strong += 1) |
| Giải phóng | Strong về 0 → drop T |
| Bộ nhớ | Stack: 8 B con trỏ · Heap: RcInner { strong, weak, value } |
| Giới hạn | Chỉ đọc (E0596) · không Send (E0277) → đa luồng dùng `Arc` |
| So với C | Đếm tay `ref++`/`free khi 0` → Rc tự động |
| Tiếp theo | Weak, get_mut → Bài 179 · DerefMut, make_mut → Bài 180 · RefCell → Bài 181 |

> 🔑 **Ý quan trọng nhất:** Rc = "ai dùng cuối thì người đó dọn", và việc đếm do Rust làm thay bạn.

---

## Bài 179: `Rc<T>`: Weak and strong count

> Slide: trang 74–77 (đã xem ảnh trang 74, 75, 77).

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Phân biệt **strong** và **weak** reference
- Dùng `Rc::downgrade` và `Weak::upgrade`
- Hiểu thời điểm dữ liệu bị drop và thời điểm vùng RcInner được free
- Dùng `Rc::get_mut` đúng điều kiện
- Biết Weak dùng để làm gì: phá vòng tham chiếu, cache, observer

### 1. Bộ đếm trong RcInner
`RcInner` = `{ strong, weak, value }`. Đây là phần "sổ sách" quản lý vòng đời (slide trang 75):
- **strong > 0** → dữ liệu chắc chắn còn sống.
- `Rc::clone` → strong + 1.
- Strong về **0** → `value` bị **drop ngay** (Drop chạy). Nhưng **khối nhớ** RcInner có thể **còn lại** nếu vẫn còn weak, vì các Weak cần đọc bộ đếm để biết dữ liệu đã chết.

### 2. Strong reference
```rust
let strong_rc = Rc::new(String::from("Hello, Rust!"));   // 1 - 0
let strong_rc_2 = strong_rc.clone();                     // 2 - 0
```

### 3. Weak reference
**Weak** = tham chiếu **không sở hữu**:
- **không** giữ dữ liệu sống;
- **không** dereference trực tiếp được, phải `upgrade()` thành `Rc` trước.

```rust
let weak_ref_1: Weak<String> = Rc::downgrade(&strong_rc);   // 2 - 1
let weak_ref_2 = weak_ref_1.clone();                        // 2 - 2
let strong_rc_3 = weak_ref_1.upgrade();   // Option<Rc<String>> → 3 - 2
```

- `upgrade()` trả `Some(Rc)` nếu strong > 0, ngược lại trả `None`. Upgrade **không tiêu thụ** Weak.
- Drop strong **không** làm đổi weak count.

Weak không in trực tiếp được:

```
error[E0277]: `std::rc::Weak<String>` doesn't implement `std::fmt::Display`
 --> w1.rs:5:20
  |
5 |     println!("{}", w);
  |               --   ^ `std::rc::Weak<String>` cannot be formatted with the default formatter
  |               |
  |               required by this formatting parameter
  |
  = help: the trait `std::fmt::Display` is not implemented for `std::rc::Weak<String>`
```

Cách dùng chuẩn:

```rust
if let Some(upgraded_rc) = weak_ref_1.upgrade() {
    println!("Data is alive: {upgraded_rc}");
} else {
    println!("Data is not alive");
}
```

### 4. ⭐ Dòng thời gian strong/weak
| Bước | strong | weak (`weak_count`) | Dữ liệu | Khối RcInner |
|---|---|---|---|---|
| `Rc::new` | 1 | 0 | sống | cấp phát |
| `clone` | 2 | 0 | sống | |
| `downgrade` + clone weak | 2 | 2 | sống | |
| `upgrade()` → Some | 3 | 2 | sống | |
| drop hết strong | **0** | 2 | **DROP ngay** | **còn** (giữ bộ đếm) |
| `upgrade()` | 0 | 2 | → `None` | |
| drop hết weak | 0 | **0** | | **FREE** |

Output `[5]` chứng minh: `drop Sensor "BME280"` in ra **ngay** khi `drop(s)`, dù Weak `w` vẫn còn.

```
strong>0                 strong=0, weak>0              strong=0, weak=0
┌─────────────┐          ┌─────────────┐
│ strong│weak │          │ strong│weak │               (khối được free)
│ value ✅    │   ──▶    │ value ☠️ đã │      ──▶
└─────────────┘          │ drop        │
                         └─────────────┘
```

> 📝 (bổ sung, nâng cao) Bên trong, std lưu `weak` = số Weak **+ 1** khi còn strong (các strong cùng giữ một weak ngầm). `Rc::weak_count` đã trừ phần ngầm này nên trả về đúng số Weak bạn tạo.

### 5. Sửa dữ liệu: `Rc::get_mut`
Rc không cho sửa trực tiếp. `Rc::get_mut(&mut rc)` trả `Some(&mut T)` **chỉ khi** strong == 1 **và** weak == 0. Đã kiểm chứng: chỉ có một Weak cũng ra `None` (output `[6]`).

| Trạng thái | `get_mut` |
|---|---|
| 1 strong, 0 weak | `Some(&mut T)` ✅ |
| 2 strong | `None` (giá trị không đổi) |
| 1 strong, 1 weak | `None` |
| drop weak → 1 strong, 0 weak | `Some` ✅ |

Các cách khác: `RefCell` (Bài 181) và `Rc::make_mut` (clone-on-write, Bài 180).

### 6. (bổ sung) Weak dùng để làm gì?
**Phá vòng tham chiếu.** Nếu A giữ `Rc<B>` và B giữ `Rc<A>`, strong không bao giờ về 0 và cả hai **leak** vĩnh viễn: Rc không có garbage collector. Quy tắc trong cây:
- cha giữ con bằng `Rc` (sở hữu);
- con giữ cha bằng `Weak` (không sở hữu).

```
          ┌──────── Rc (strong) ───────▶ child
 parent ◀─┼──────── Weak ────────────── child.parent
```

(Ví dụ chạy được cần `RefCell` để gán cha sau khi tạo: xem Bài 181, mục `[6]`.)

Các ứng dụng khác:
- **Observer / registry:** danh sách listener giữ `Weak`; listener đã bị hủy thì `upgrade()` → `None`, bỏ qua (output `[7]`).
- **Cache:** giữ `Weak` tới dữ liệu lớn. Còn ai dùng thì tái sử dụng, không ai dùng thì tự giải phóng (bài tập 1).

### 7. 💡 Embedded và 🆚 C
Weak là một **handle không sở hữu, có thể đã chết, nhưng kiểm tra được**. Trong C không có tương đương an toàn:
- con trỏ tới đối tượng đã free → dangling, UB;
- task handle FreeRTOS sau khi `vTaskDelete` → dùng là hỏng.

Firmware C thường tự làm "handle + generation counter" để kiểm tra handle còn hợp lệ. `Weak::upgrade()` chính là việc kiểm tra đó, có sẵn và an toàn.

### 8. 💻 Code đầy đủ
📄 [projects/s21_179_rc_weak/src/main.rs](../projects/s21_179_rc_weak/src/main.rs) · chạy: `cargo run -q -p s21_179_rc_weak`
```rust
//! Section 21 - Bài 179: Rc<T>: Weak and strong count
//! Chạy: cargo run -q -p s21_179_rc_weak
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::rc::{Rc, Weak};

/// Struct có Drop để thấy dữ liệu bị drop đúng lúc strong về 0
struct Sensor {
    name: &'static str,
}

impl Drop for Sensor {
    fn drop(&mut self) {
        println!("    drop Sensor {:?} (strong vừa về 0)", self.name);
    }
}

fn counts(rc: &Rc<String>) -> String {
    format!("{} - {}", Rc::strong_count(rc), Rc::weak_count(rc))
}

fn main() {
    // ── 1. Strong reference ─────────────────────────────────────────────
    let strong_rc = Rc::new(String::from("Hello, Rust!"));
    println!(
        "[1] Rc::new               strong - weak = {}",
        counts(&strong_rc)
    );
    let strong_rc_2 = strong_rc.clone(); // = Rc::clone(&strong_rc)
    println!(
        "[1] clone                 strong - weak = {}",
        counts(&strong_rc)
    );

    // ── 2. Weak reference: không sở hữu, không giữ dữ liệu sống ────────
    let weak_ref_1: Weak<String> = Rc::downgrade(&strong_rc);
    let weak_ref_2 = weak_ref_1.clone();
    println!(
        "[2] downgrade + clone     strong - weak = {}",
        counts(&strong_rc)
    );
    // println!("{}", weak_ref_1);
    //     ⛔ error[E0277]: `std::rc::Weak<String>` doesn't implement `std::fmt::Display`

    // ── 3. upgrade: Weak → Option<Rc<T>> ────────────────────────────────
    let strong_rc_3 = weak_ref_1.upgrade(); // Some(Rc) → strong +1
    println!(
        "[3] upgrade               strong - weak = {}",
        counts(&strong_rc)
    );
    if let Some(upgraded_rc) = weak_ref_1.upgrade() {
        println!("[3] Data is alive: {upgraded_rc}");
    } else {
        println!("[3] Data is not alive");
    }
    println!("[3] (upgrade không tiêu thụ weak_ref_1, vẫn dùng tiếp được)");

    // ── 4. (bổ sung) Drop hết strong → upgrade trả None ─────────────────
    drop(strong_rc_3);
    drop(strong_rc_2);
    println!(
        "[4] còn 1 strong: Weak::strong_count = {}, Weak::weak_count = {}",
        weak_ref_2.strong_count(),
        weak_ref_2.weak_count()
    );
    drop(strong_rc);
    println!(
        "[4] drop strong cuối: upgrade() = {:?}, Weak::strong_count = {}",
        weak_ref_1.upgrade(),
        weak_ref_1.strong_count()
    );

    // ── 5. (bổ sung) Thời điểm drop dữ liệu vs giải phóng RcInner ──────
    let s = Rc::new(Sensor { name: "BME280" });
    let w = Rc::downgrade(&s);
    println!("[5] trước drop(s): alive = {}", w.upgrade().is_some());
    drop(s); // strong 1 → 0: Sensor bị drop NGAY, dù w còn tồn tại
    println!(
        "[5] sau drop(s): alive = {} (RcInner còn giữ bộ đếm cho w)",
        w.upgrade().is_some()
    );
    drop(w); // weak → 0: RcInner được free (không có gì để in)

    // ── 6. get_mut: chỉ khi strong == 1 VÀ weak == 0 ────────────────────
    let mut rc = Rc::new(5);
    if let Some(r) = Rc::get_mut(&mut rc) {
        *r = 10;
    }
    println!("[6] 1 strong, 0 weak  → get_mut OK, rc = {rc}");

    let strong_2 = rc.clone();
    if let Some(r) = Rc::get_mut(&mut rc) {
        *r = 99;
    }
    println!("[6] 2 strong          → get_mut = None, rc = {rc}");
    drop(strong_2);

    let weak = Rc::downgrade(&rc);
    println!(
        "[6] 1 strong, 1 weak  → get_mut = {:?}",
        Rc::get_mut(&mut rc)
    );
    drop(weak);
    println!(
        "[6] drop weak         → get_mut = {:?}",
        Rc::get_mut(&mut rc)
    );

    // ── 7. (bổ sung) Registry quan sát giữ Weak (không giữ đối tượng sống)
    let display = Rc::new(Sensor { name: "OLED" });
    let led = Rc::new(Sensor { name: "LED" });
    let listeners: Vec<Weak<Sensor>> = vec![Rc::downgrade(&display), Rc::downgrade(&led)];
    drop(led); // LED bị gỡ ở nơi khác
    for l in &listeners {
        match l.upgrade() {
            Some(s) => println!("[7] notify {}", s.name),
            None => println!("[7] listener đã chết → bỏ qua"),
        }
    }
}
```
Output:
```
[1] Rc::new               strong - weak = 1 - 0
[1] clone                 strong - weak = 2 - 0
[2] downgrade + clone     strong - weak = 2 - 2
[3] upgrade               strong - weak = 3 - 2
[3] Data is alive: Hello, Rust!
[3] (upgrade không tiêu thụ weak_ref_1, vẫn dùng tiếp được)
[4] còn 1 strong: Weak::strong_count = 1, Weak::weak_count = 2
[4] drop strong cuối: upgrade() = None, Weak::strong_count = 0
[5] trước drop(s): alive = true
    drop Sensor "BME280" (strong vừa về 0)
[5] sau drop(s): alive = false (RcInner còn giữ bộ đếm cho w)
[6] 1 strong, 0 weak  → get_mut OK, rc = 10
[6] 2 strong          → get_mut = None, rc = 10
[6] 1 strong, 1 weak  → get_mut = None
[6] drop weak         → get_mut = Some(10)
    drop Sensor "LED" (strong vừa về 0)
[7] notify OLED
[7] listener đã chết → bỏ qua
    drop Sensor "OLED" (strong vừa về 0)
```

### 🏋️ Bài tập
**Bài 1:** viết cache bảng hiệu chuẩn: `fn get_or_create(cache: &mut Weak<String>) -> Rc<String>`. Còn ai giữ thì trả lại bản cũ (`cache hit`), hết người giữ thì tạo mới.
- **Lời giải:**
  ```rust
  fn get_or_create(cache: &mut Weak<String>) -> Rc<String> {
      if let Some(rc) = cache.upgrade() {
          println!("[179-1]   cache hit");
          return rc;
      }
      println!("[179-1]   cache miss → tạo mới");
      let rc = Rc::new(String::from("calib-table"));
      *cache = Rc::downgrade(&rc);
      rc
  }
  let mut cache = Weak::new();
  let a = get_or_create(&mut cache);
  let b = get_or_create(&mut cache);
  println!("[179-1] ptr_eq = {}", Rc::ptr_eq(&a, &b));
  drop(a); drop(b);
  let _c = get_or_create(&mut cache);
  ```
  ```
  [179-1]   cache miss → tạo mới
  [179-1]   cache hit
  [179-1] ptr_eq = true
  [179-1]   cache miss → tạo mới
  ```

**Bài 2:** đoán strong - weak tại các mốc A, B, C rồi chạy kiểm tra.
```rust
let x = Rc::new(1);
let w1 = Rc::downgrade(&x);
let y = Rc::clone(&x);
let w2 = w1.clone();
// A
drop(y); drop(w1);
// B
drop(x);
// C: w2.upgrade() = ?
```
- **Lời giải:**
  ```
  [179-2] A: 2 - 2
  [179-2] B: 1 - 1
  [179-2] C: upgrade = None
  ```

### ❓ Quiz
**Câu 1.** Weak có giữ dữ liệu sống không?
A. Có  B. Không

**Câu 2.** `weak.upgrade()` trả kiểu gì?
A. `Rc<T>`  B. `Option<Rc<T>>`

**Câu 3.** Strong = 0, weak = 2: dữ liệu `T` còn không?
A. Còn  B. Đã drop; chỉ khối chứa bộ đếm còn

**Câu 4.** 1 strong + 1 weak: `Rc::get_mut` trả gì?
A. `Some`  B. `None`

**Câu 5.** Cây cha–con: con giữ cha bằng gì để không leak?
A. `Rc`  B. `Weak`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Chỉ strong giữ dữ liệu |
| 2 | **B** | `None` nếu đã chết |
| 3 | **B** | Drop T ngay khi strong = 0 |
| 4 | **B** | Cần 0 weak |
| 5 | **B** | Rc hai chiều = vòng = leak |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Strong | `Rc::clone` · giữ dữ liệu sống · về 0 → drop T |
| Weak | `Rc::downgrade` · không giữ sống · `upgrade()` → `Option<Rc<T>>` |
| Giải phóng | strong 0 → drop dữ liệu · weak 0 → free khối RcInner |
| `get_mut` | Chỉ khi 1 strong **và** 0 weak |
| Dùng Weak | Phá vòng (con → cha) · observer · cache |
| Embedded | Handle có thể chết nhưng kiểm tra được (≠ con trỏ dangling C) |

> 🔑 **Ý quan trọng nhất:** strong = "tôi cần nó sống". Weak = "tôi muốn biết nó còn sống không".

---

## Bài 180: Mutating `Rc<T>`

> Slide: trang 77 (Summary: Mutating 'T' in Rc<T>).

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu trait `Deref` và `DerefMut`, và cách `*x` hoạt động
- Giải thích vì sao Box sửa được qua `*` còn Rc thì không
- Biết 3 cách sửa dữ liệu trong Rc: `get_mut`, `make_mut`, `RefCell`
- Tự viết smart pointer có `Deref` / `DerefMut`

### 1. Box: `Deref` + `DerefMut`
```rust
let mut data = Box::new(50);
println!("{}", *data);   // 50: Deref
*data += 49;             // 99: DerefMut
```

Box cài cả hai trait (xem danh sách "Trait Implementations" của `Box` trong tài liệu std):

| Trait | Signature | `*x` dùng khi |
|---|---|---|
| `Deref` | `type Target; fn deref(&self) -> &Self::Target` | Đọc: `*x` ≡ `*Deref::deref(&x)` |
| `DerefMut` | `fn deref_mut(&mut self) -> &mut Self::Target` | Ghi: `*x = v` ≡ `*DerefMut::deref_mut(&mut x) = v` |

### 2. Rc: **chỉ** `Deref`
```rust
let mut data = Rc::new(50);
println!("{}", *data);   // ✅ 50
*data += 49;             // ⛔
```
```
warning: variable does not need to be mutable
 --> w2.rs:3:9
  |
3 |     let mut data = Rc::new(50);
  |         ----^^^^
  |         |
  |         help: remove this `mut`

error[E0594]: cannot assign to data in an `Rc`
 --> w2.rs:4:5
  |
4 |     *data += 49;
  |     ^^^^^^^^^^^ cannot assign
  |
  = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Rc<i32>`
```

**Rc cố ý không cài `DerefMut`.** Nhiều owner mà ai cũng sửa được thì chính là aliasing: đang duyệt một Vec qua `s1` mà `s2` lại `push` làm Vec cấp phát lại → `s1` trỏ vào vùng đã free. Lỗi này xảy ra **ngay cả trong một thread**. Rc giữ quy tắc "nhiều người đọc **hoặc** một người ghi" bằng cách chỉ cho đọc.

Cảnh báo `mut` cho thấy: `mut` trên **biến** `data` chỉ cho phép gán lại **chính Rc** (`data = Rc::new(..)`) hoặc lấy `&mut data` để truyền vào `get_mut`. Nó **không** làm dữ liệu bên trong sửa được.

### 3. Ba cách sửa dữ liệu trong Rc
| Cách | Điều kiện | Chi phí | Ghi chú |
|---|---|---|---|
| `Rc::get_mut(&mut rc)` | 1 strong **và** 0 weak, nếu không trả `None` | 0 | Bài 179 |
| `Rc::make_mut(&mut rc)` | Luôn được. Nếu đang chia sẻ thì **clone dữ liệu** để rc này có bản riêng | Có thể clone | Cần `T: Clone` |
| `Rc<RefCell<T>>` | Luôn được, kiểm tra mượn lúc chạy | Cờ mượn + kiểm tra | Bài 181 |

```rust
if let Some(v) = Rc::get_mut(&mut data) { *v += 49; }
```

**(bổ sung) `make_mut` = clone-on-write:**
```rust
let mut a = Rc::new(String::from("v1"));
let b = Rc::clone(&a);                         // strong = 2, dùng chung
Rc::make_mut(&mut a).push_str("-patched");     // đang chia sẻ → clone, a có bản riêng
// a = "v1-patched", b = "v1", strong(a) = 1, strong(b) = 1, ptr_eq = false
```

Người giữ `b` vẫn thấy giá trị **cũ**: an toàn, không ai bị "sửa sau lưng".

### 4. (bổ sung) Tự viết smart pointer: `Reg<T>`
Code mục `[5]` có `struct Reg<T> { value, writes }`, cài `Deref` + `DerefMut`, và đếm số lần bị lấy `&mut`:
- `*ctrl |= 1 << 3` gọi `deref_mut` → `writes += 1`;
- `ctrl.count_ones()` là **auto-deref**: `Reg<u32>` không có method `count_ones`, nên compiler tự gọi `deref()` để tìm trên `u32`.

### 5. (bổ sung) Deref coercion
Khi truyền `&X` vào chỗ cần `&Y`, compiler tự gọi `deref` liên tiếp cho tới khi khớp kiểu:

```
&Rc<String>  ──deref──▶  &String  ──deref──▶  &str      ✅ takes_str(&name)
&Box<String> ──deref──▶  &String  ──deref──▶  &str      ✅ takes_str(&boxed)
```

| Kiểu | `Deref` (Target) | `DerefMut` |
|---|---|---|
| `Box<T>` | ✅ `T` | ✅ |
| `Rc<T>` | ✅ `T` | ❌ |
| `Arc<T>` | ✅ `T` | ❌ |
| `RefCell<T>` | ❌ (dùng `borrow()`/`borrow_mut()`) | ❌ |
| `Ref<T>` / `RefMut<T>` (do RefCell trả về) | ✅ / ✅ | ❌ / ✅ |
| `Vec<T>` | ✅ `[T]` | ✅ |
| `String` | ✅ `str` | ✅ |

### 6. 💡 Embedded
"Dùng chung + sửa được" chính là nguồn bug kinh điển trong firmware:
- ISR ghi vào buffer trong khi main loop đang đọc → dữ liệu rách (torn read);
- hai task cùng cập nhật một struct cấu hình.

Trong C, compiler để bạn làm và bạn tự nhớ phải tắt ngắt. Rust **bắt bạn chọn** một cơ chế:
- `RefCell` (một luồng, kiểm tra lúc chạy);
- `critical_section::Mutex<RefCell<T>>` (main + ISR);
- `Mutex` (đa task).

Nếu không chọn, code không compile.

### 7. 💻 Code đầy đủ
📄 [projects/s21_180_mutating_rc/src/main.rs](../projects/s21_180_mutating_rc/src/main.rs) · chạy: `cargo run -q -p s21_180_mutating_rc`
```rust
//! Section 21 - Bài 180: Mutating Rc<T>
//! Chạy: cargo run -q -p s21_180_mutating_rc
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::ops::{Deref, DerefMut};
use std::rc::Rc;

// ── (bổ sung) Smart pointer tự viết: thanh ghi giả ────────────────────
struct Reg<T> {
    value: T,
    writes: u32, // đếm số lần bị ghi
}

impl<T> Reg<T> {
    fn new(value: T) -> Self {
        Reg { value, writes: 0 }
    }
}

impl<T> Deref for Reg<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> DerefMut for Reg<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.writes += 1; // mỗi lần lấy &mut là một lần "ghi"
        &mut self.value
    }
}

fn takes_str(s: &str) -> usize {
    s.len()
}

fn main() {
    // ── 1. Box: Deref + DerefMut ────────────────────────────────────────
    let mut data = Box::new(50);
    println!("[1] Box: *data = {}", *data); // Deref
    *data += 49; // DerefMut
    println!("[1] Box: sau *data += 49 → {}", *data);

    // ── 2. Rc: chỉ Deref ────────────────────────────────────────────────
    let rc_data = Rc::new(50);
    println!("[2] Rc: *rc_data = {}", *rc_data); // Deref OK
    // let mut rc_data = Rc::new(50); *rc_data += 49;
    //     ⛔ error[E0594]: cannot assign to data in an `Rc`
    //        help: trait `DerefMut` is required to modify through a dereference,
    //              but it is not implemented for `Rc<i32>`
    //     (kèm warning: variable does not need to be mutable)

    // ── 3. get_mut (chi tiết ở Bài 179) ─────────────────────────────────
    let mut rc_data = rc_data;
    if let Some(v) = Rc::get_mut(&mut rc_data) {
        *v += 49;
    }
    println!("[3] get_mut khi một mình → {rc_data}");

    // ── 4. (bổ sung) make_mut: clone-on-write ───────────────────────────
    let mut a = Rc::new(String::from("v1"));
    let b = Rc::clone(&a);
    println!(
        "[4] trước make_mut: strong(a) = {}, ptr_eq = {}",
        Rc::strong_count(&a),
        Rc::ptr_eq(&a, &b)
    );
    Rc::make_mut(&mut a).push_str("-patched"); // đang chia sẻ → clone rồi sửa
    println!(
        "[4] sau make_mut:  a = {a}, b = {b}, strong(a) = {}, strong(b) = {}, ptr_eq = {}",
        Rc::strong_count(&a),
        Rc::strong_count(&b),
        Rc::ptr_eq(&a, &b)
    );

    // ── 5. (bổ sung) *x là đường tắt của Deref::deref / DerefMut::deref_mut
    let mut ctrl = Reg::new(0u32);
    *ctrl |= 1 << 3; // = *DerefMut::deref_mut(&mut ctrl) |= ...
    *ctrl |= 1 << 0;
    let read = *ctrl; // = *Deref::deref(&ctrl)
    println!(
        "[5] Reg: value = {read:#06b}, count_ones() = {} (auto-deref method), writes = {}",
        ctrl.count_ones(),
        ctrl.writes
    );

    // ── 6. (bổ sung) Deref coercion: &Rc<String> → &String → &str ───────
    let name = Rc::new(String::from("SPI1"));
    let boxed = Box::new(String::from("I2C0"));
    println!(
        "[6] takes_str(&rc) = {}, takes_str(&boxed) = {}",
        takes_str(&name),
        takes_str(&boxed)
    );
}
```
Output:
```
[1] Box: *data = 50
[1] Box: sau *data += 49 → 99
[2] Rc: *rc_data = 50
[3] get_mut khi một mình → 99
[4] trước make_mut: strong(a) = 2, ptr_eq = true
[4] sau make_mut:  a = v1-patched, b = v1, strong(a) = 1, strong(b) = 1, ptr_eq = false
[5] Reg: value = 0b1001, count_ones() = 2 (auto-deref method), writes = 2
[6] takes_str(&rc) = 4, takes_str(&boxed) = 4
```

### 🏋️ Bài tập
**Bài 1:** bọc `Vec<u8>` thành `struct TxBuf(Vec<u8>)`. Cài `Deref` và `DerefMut` để gọi được `tx.push(..)`, `tx.len()`, `tx[0]` trực tiếp.
- **Lời giải:**
  ```rust
  struct TxBuf(Vec<u8>);
  impl Deref for TxBuf {
      type Target = Vec<u8>;
      fn deref(&self) -> &Vec<u8> { &self.0 }
  }
  impl DerefMut for TxBuf {
      fn deref_mut(&mut self) -> &mut Vec<u8> { &mut self.0 }
  }
  let mut tx = TxBuf(Vec::new());
  tx.push(0xAA);                  // auto-deref → Vec::push
  tx.extend_from_slice(&[1, 2]);
  println!("[180-1] len = {}, first = {:#04x}", tx.len(), tx[0]);
  ```
  ```
  [180-1] len = 3, first = 0xaa
  ```

**Bài 2:** `a = Rc::new(vec![1, 2])`, `b = Rc::clone(&a)`, `w = Rc::downgrade(&a)`. Sau `Rc::make_mut(&mut a).push(3)`, `w.upgrade()` trả về vector nào?
- **Lời giải:** `make_mut` thấy `a` đang chia sẻ nên **clone** ra vùng mới cho `a`. `w` vẫn trỏ vùng **cũ**, là vùng mà `b` đang giữ:
  ```rust
  Rc::make_mut(&mut a).push(3);
  println!("[180-2] a = {a:?}, b = {b:?}, strong(b) = {}, w.upgrade() = {:?}",
      Rc::strong_count(&b), w.upgrade());
  ```
  ```
  [180-2] a = [1, 2, 3], b = [1, 2], strong(b) = 1, w.upgrade() = Some([1, 2])
  ```

### ❓ Quiz
**Câu 1.** `*x = 5` gọi trait nào?
A. `Deref`  B. `DerefMut`

**Câu 2.** `Rc<T>` có cài `DerefMut` không?
A. Có  B. Không

**Câu 3.** `let mut r = Rc::new(1);`: `mut` cho phép gì?
A. Sửa `*r`  B. Gán lại `r` / lấy `&mut r` cho `get_mut`

**Câu 4.** `Rc::make_mut` khi strong = 2 thì làm gì?
A. Panic  B. Trả `None`  C. Clone dữ liệu, rồi trả `&mut` tới bản riêng

**Câu 5.** `fn f(s: &str)` gọi `f(&rc)` với `rc: Rc<String>` được không?
A. Được (deref coercion)  B. Không

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Ghi cần `&mut Target` |
| 2 | **B** | Sở hữu chung → chỉ đọc |
| 3 | **B** | `mut` của biến ≠ `mut` của dữ liệu bên trong |
| 4 | **C** | Clone-on-write |
| 5 | **A** | `&Rc<String>` → `&String` → `&str` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `Deref` / `DerefMut` | `*x` đọc / ghi · cũng là nền của auto-deref và deref coercion |
| Box | Cả hai → `*b += 1` được |
| Rc | Chỉ `Deref` → E0594 khi ghi · cố ý để tránh aliasing |
| Sửa dữ liệu trong Rc | `get_mut` (độc quyền) · `make_mut` (clone-on-write) · `RefCell` (lúc chạy) |
| Coercion | `&Rc<String>` / `&Box<String>` → `&str` tự động |
| Embedded | Rust bắt chọn cơ chế chia sẻ (RefCell / Mutex / critical section) |

> 🔑 **Ý quan trọng nhất:** "chia sẻ" và "sửa" không đi cùng nhau một cách tự do. Muốn có cả hai, bạn phải chọn một cơ chế kiểm soát.

---

## Bài 181: Interior mutability

> Slide: trang 77 (RefCell<T> cho single-thread).

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu **interior mutability** là gì và vì sao cần
- Dùng `Rc<RefCell<T>>` để nhiều owner cùng sửa dữ liệu
- Biết `RefCell` kiểm tra quy tắc mượn **lúc chạy** (vi phạm thì panic)
- Dùng `try_borrow_mut`, `Cell<T>`, và chọn đúng công cụ

### 1. Interior mutability là gì?
**Interior mutability** (khả năng sửa bên trong) là sửa được giá trị dù chỉ có `&` (tham chiếu chia sẻ). Cách làm: bọc giá trị trong một kiểu đặc biệt, kiểu này tự đảm bảo an toàn:

| Kiểu | Phạm vi | Kiểm tra |
|---|---|---|
| `Cell<T>` | 1 thread, `T: Copy` | Không cần (chỉ get/set, không cho mượn) |
| `RefCell<T>` | 1 thread | Quy tắc mượn **lúc chạy** |
| `Mutex<T>`, `RwLock<T>` | Đa thread | Khóa |

`RefCell` chuyển quy tắc "nhiều `&` **hoặc** một `&mut`" từ compile time sang **runtime**. Vi phạm → **panic**, không phải lỗi compile.

### 2. `Rc<RefCell<T>>`: nhiều owner + sửa được
```rust
use std::{cell::RefCell, rc::Rc};
let data = Rc::new(RefCell::new(100));
let owner1 = Rc::clone(&data);
let owner2 = Rc::clone(&data);

*owner1.borrow_mut() += 10;   // ≡ (*owner1).borrow_mut(): auto-deref Rc → RefCell
*owner2.borrow_mut() += 20;
println!("{}", data.borrow());   // 130
```

- `borrow_mut()` trả **`RefMut<T>`**, không phải `&mut T` trực tiếp. `RefMut` cài `DerefMut` nên `*` dùng được. Khi `RefMut` bị drop, "khóa" được trả lại.
- Hai dòng `borrow_mut()` liên tiếp **hợp lệ**: mỗi `RefMut` là **temporary**, drop ở cuối câu lệnh.

```
STACK                    HEAP
data   ┌ptr┐           ┌────────────────────────────────┐
owner1 │ptr├─────────▶ │ strong = 3 │ weak               │
owner2 │ptr┘           │ RefCell {                      │
                       │   borrow_flag: isize  (0 = rảnh,│
                       │      >0 = số borrow(), -1 = mut)│
                       │   value: 130                    │
                       │ }                              │
                       └────────────────────────────────┘
```

### 3. Vi phạm lúc chạy → panic
```rust
let _b1 = owner1.borrow_mut();   // giữ RefMut
*owner2.borrow_mut() += 20;      // 💥 đã có người mượn mut
```

Compile **bình thường**, chạy thì panic. Output thật (`cargo run -q -p s21_181_interior_mutability -- panic`):

```
thread 'main' (8780) panicked at projects\s21_181_interior_mutability\src\main.rs:47:17:
RefCell already borrowed
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

**Quy tắc mượn: compile time vs RefCell**
| Đang có | Muốn `borrow()` | Muốn `borrow_mut()` |
|---|---|---|
| Không gì | ✅ | ✅ |
| N × `borrow()` | ✅ | 💥 panic |
| 1 × `borrow_mut()` | 💥 panic | 💥 panic |

Bảng giống hệt quy tắc `&` / `&mut` (Section 6), chỉ khác **thời điểm** kiểm tra.

**Cách tránh panic:**
- trả "khóa" sớm: `drop(b1)` hoặc đóng scope `{ }` (output `[3]`);
- **(bổ sung)** dùng `try_borrow_mut()` / `try_borrow()`. Hai hàm này trả `Result`, nên xử lý được một cách nhẹ nhàng (output `[2]`: `Err(RefCell already borrowed)`).

### 4. (bổ sung) `Cell<T>`: nhẹ nhất, cho kiểu Copy
```rust
let tick = Cell::new(0u32);
let inc = || tick.set(tick.get() + 1);   // closure chỉ cần &tick
```

- `Cell` **không bao giờ** cho mượn vào bên trong, chỉ chép ra (`get`) hoặc thay (`set`). Vì vậy không cần cờ: `size_of::<Cell<i32>>()` = 4.
- `RefCell<i32>` = 16 byte: cờ `isize` + giá trị + padding (output `[4]`).

### 5. RefCell không dùng được giữa các thread
```
error[E0277]: `RefCell<i32>` cannot be shared between threads safely
   --> c3.rs:5:17
    |
  5 |         s.spawn(|| *c.borrow_mut() += 1);
    |           ----- ^^^^^^^^^^^^^^^^^^^^^^^ `RefCell<i32>` cannot be shared between threads safely
    |           |
    |           required by a bound introduced by this call
    |
    = help: the trait `Sync` is not implemented for `RefCell<i32>`
    = note: if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` instead
```

Cờ mượn không atomic, nên hai thread cùng kiểm tra sẽ cùng thấy "rảnh". Compiler gợi ý `RwLock` / `Mutex`.

### 6. ⭐ Chọn công cụ nào?
| Cần | Dùng |
|---|---|
| Một owner, dữ liệu trên heap | `Box<T>` |
| Nhiều owner, chỉ đọc, 1 thread | `Rc<T>` |
| Sửa qua `&`, 1 thread, kiểu Copy | `Cell<T>` |
| Sửa qua `&`, 1 thread | `RefCell<T>` |
| Nhiều owner **và** sửa, 1 thread | `Rc<RefCell<T>>` |
| Nhiều owner **và** sửa, đa thread | `Arc<Mutex<T>>` / `Arc<RwLock<T>>` |

### 7. (bổ sung) Ví dụ hoàn chỉnh
- **Hai driver ghi chung một log** (`[5]`): `Driver { log: Rc<RefCell<Vec<Reading>>> }`. Method `sample(&self)` chỉ có `&self` nhưng vẫn `push` được vào log.
- **Cây cha–con** (`[6]`), hoàn thiện phần xem trước ở Bài 179:
  - `children: RefCell<Vec<Rc<TreeNode>>>` (cha **sở hữu** con);
  - `parent: RefCell<Weak<TreeNode>>` (con chỉ **tham chiếu** cha).
  - `RefCell` cần để gán `parent` **sau khi** đã tạo node.
  - Kết quả: `branch: strong = 1, weak = 1`, `leaf: strong = 2`, không có vòng strong nên không leak.

### 8. 💡 Embedded: đây chính là mẫu chia sẻ ngoại vi với ISR
Trong `cortex-m` / `esp-hal`, ngoại vi hoặc trạng thái dùng chung giữa `main` và **ngắt** được khai báo:

```rust
// (chỉ minh họa; cần crate critical-section + HAL)
use core::cell::RefCell;
use critical_section::Mutex;

static LED: Mutex<RefCell<Option<Led>>> = Mutex::new(RefCell::new(None));

fn main() {
    let led = Led::new(/* pin */);
    critical_section::with(|cs| LED.borrow(cs).replace(Some(led)));
}

#[interrupt]
fn TIMER0() {
    critical_section::with(|cs| {
        if let Some(led) = LED.borrow(cs).borrow_mut().as_mut() {
            led.toggle();
        }
    });
}
```

- `critical_section::Mutex` đảm bảo chỉ truy cập khi **ngắt bị tắt** (thay cho `Sync`).
- `RefCell` cho phép **sửa** qua tham chiếu `&` của `static`.
- `Option` vì ngoại vi được gán lúc khởi tạo.

🆚 **C:** `volatile Led *g_led;` + `__disable_irq(); ...; __enable_irq();`. Quên tắt ngắt thì compiler vẫn im lặng. Với Rust, không có `cs` (token critical section) thì không gọi được `borrow`.

### 9. 💻 Code đầy đủ
📄 [projects/s21_181_interior_mutability/src/main.rs](../projects/s21_181_interior_mutability/src/main.rs) · chạy: `cargo run -q -p s21_181_interior_mutability` (thêm `-- panic` để xem panic)
```rust
//! Section 21 - Bài 181: Interior mutability
//! Chạy:          cargo run -q -p s21_181_interior_mutability
//! Xem panic:     cargo run -q -p s21_181_interior_mutability -- panic
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Reading {
    sensor: &'static str,
    value: i32,
}

/// (bổ sung) "Driver" giữ log dùng chung
struct Driver {
    name: &'static str,
    log: Rc<RefCell<Vec<Reading>>>,
}

impl Driver {
    fn sample(&self, value: i32) {
        // &self (chỉ đọc) nhưng vẫn ghi được vào log nhờ RefCell
        self.log.borrow_mut().push(Reading {
            sensor: self.name,
            value,
        });
    }
}

/// (bổ sung) Cây cha–con: con giữ Weak tới cha (tiếp nối Bài 179)
#[derive(Debug)]
struct TreeNode {
    name: &'static str,
    parent: RefCell<Weak<TreeNode>>,
    children: RefCell<Vec<Rc<TreeNode>>>,
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("panic") {
        // Vi phạm quy tắc mượn LÚC CHẠY → panic
        let data = Rc::new(RefCell::new(100));
        let owner1 = Rc::clone(&data);
        let owner2 = Rc::clone(&data);
        let _b1 = owner1.borrow_mut(); // giữ RefMut
        *owner2.borrow_mut() += 20; // 💥 panic
        return;
    }

    // ── 1. Rc<RefCell<T>>: nhiều owner + sửa được ───────────────────────
    let data = Rc::new(RefCell::new(100));
    let owner1 = Rc::clone(&data);
    let owner2 = Rc::clone(&data);
    *owner1.borrow_mut() += 10; // RefMut tạm, drop cuối câu lệnh
    *owner2.borrow_mut() += 20;
    println!("[1] data = {}", data.borrow());

    // ── 2. borrow nhiều cùng lúc: OK; try_borrow_mut báo lỗi thay vì panic
    {
        let r1 = data.borrow();
        let r2 = owner1.borrow();
        println!("[2] hai borrow() cùng lúc: {} {}", *r1, *r2);
        match owner2.try_borrow_mut() {
            Ok(mut v) => *v += 1,
            Err(e) => println!("[2] try_borrow_mut khi đang có borrow(): Err({e})"),
        }
    } // r1, r2 drop ở đây
    match owner2.try_borrow_mut() {
        Ok(mut v) => {
            *v += 1;
            println!("[2] sau khi r1, r2 drop: try_borrow_mut OK → {}", *v);
        }
        Err(e) => println!("[2] Err({e})"),
    }

    // ── 3. Sửa lỗi bằng drop sớm ────────────────────────────────────────
    let b1 = owner1.borrow_mut();
    drop(b1); // trả "khóa" trước khi owner2 mượn
    *owner2.borrow_mut() += 1000;
    println!("[3] sau drop(b1): data = {}", data.borrow());

    // ── 4. (bổ sung) Cell<T>: cho kiểu Copy, get/set, không mượn ────────
    let tick = Cell::new(0u32);
    let inc = || tick.set(tick.get() + 1); // closure chỉ cần &tick
    inc();
    inc();
    println!("[4] Cell tick = {}", tick.get());
    println!(
        "[4] size_of: i32 = {}, Cell<i32> = {}, RefCell<i32> = {} (thêm cờ mượn)",
        size_of::<i32>(),
        size_of::<Cell<i32>>(),
        size_of::<RefCell<i32>>()
    );

    // ── 5. (bổ sung) Hai driver ghi chung một log ───────────────────────
    let log = Rc::new(RefCell::new(Vec::new()));
    let temp = Driver {
        name: "temp",
        log: Rc::clone(&log),
    };
    let hum = Driver {
        name: "hum",
        log: Rc::clone(&log),
    };
    temp.sample(25);
    hum.sample(60);
    temp.sample(26);
    println!(
        "[5] log có {} bản ghi, strong = {}",
        log.borrow().len(),
        Rc::strong_count(&log)
    );
    for r in log.borrow().iter() {
        println!("[5]   {:>4}: {}", r.sensor, r.value);
    }

    // ── 6. (bổ sung) Cây cha–con với Weak ───────────────────────────────
    let leaf = Rc::new(TreeNode {
        name: "uart_rx",
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });
    let branch = Rc::new(TreeNode {
        name: "uart",
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });
    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
    println!(
        "[6] cha của {} = {:?}, branch có {} con",
        leaf.name,
        leaf.parent.borrow().upgrade().map(|p| p.name),
        branch.children.borrow().len()
    );
    println!(
        "[6] branch: strong = {}, weak = {} | leaf: strong = {}, weak = {}",
        Rc::strong_count(&branch),
        Rc::weak_count(&branch),
        Rc::strong_count(&leaf),
        Rc::weak_count(&leaf)
    );

    // ── 7. RefCell không chia sẻ được giữa các thread ───────────────────
    // let c = RefCell::new(1);
    // std::thread::scope(|s| { s.spawn(|| *c.borrow_mut() += 1); });
    //     ⛔ error[E0277]: `RefCell<i32>` cannot be shared between threads safely
}
```
Output:
```
[1] data = 130
[2] hai borrow() cùng lúc: 130 130
[2] try_borrow_mut khi đang có borrow(): Err(RefCell already borrowed)
[2] sau khi r1, r2 drop: try_borrow_mut OK → 131
[3] sau drop(b1): data = 1131
[4] Cell tick = 2
[4] size_of: i32 = 4, Cell<i32> = 4, RefCell<i32> = 16 (thêm cờ mượn)
[5] log có 3 bản ghi, strong = 3
[5]   temp: 25
[5]    hum: 60
[5]   temp: 26
[6] cha của uart_rx = Some("uart"), branch có 1 con
[6] branch: strong = 1, weak = 1 | leaf: strong = 2, weak = 0
```

### 🏋️ Bài tập
**Bài 1 (embedded):** hai handler nút bấm (closure `move`) cùng tăng một bộ đếm `Rc<Cell<u32>>`: nút A +1, nút B +10. Nhấn A, B, A.
- **Lời giải:**
  ```rust
  let presses = Rc::new(Cell::new(0u32));
  let p1 = Rc::clone(&presses);
  let p2 = Rc::clone(&presses);
  let on_btn_a = move || p1.set(p1.get() + 1);
  let on_btn_b = move || p2.set(p2.get() + 10);
  on_btn_a(); on_btn_b(); on_btn_a();
  println!("[181-1] presses = {}", presses.get());
  ```
  ```
  [181-1] presses = 12
  ```
  Closure chỉ cần `Fn` (không `FnMut`): `Cell::set` chỉ cần `&`.

**Bài 2:** FIFO `Rc<RefCell<Vec<u8>>>`. Khi đang có người đọc (`borrow()`), lần ghi phải **bỏ qua** chứ không panic. Ghi lại sau khi người đọc xong.
- **Lời giải:**
  ```rust
  let fifo = Rc::new(RefCell::new(Vec::<u8>::new()));
  let reader = fifo.borrow();
  match fifo.try_borrow_mut() {
      Ok(mut f) => f.push(1),
      Err(_) => println!("[181-2] FIFO đang bị đọc → bỏ qua lần ghi này"),
  }
  drop(reader);
  fifo.try_borrow_mut().map(|mut f| f.push(1)).ok();
  println!("[181-2] fifo = {:?}", fifo.borrow());
  ```
  ```
  [181-2] FIFO đang bị đọc → bỏ qua lần ghi này
  [181-2] fifo = [1]
  ```

### ❓ Quiz
**Câu 1.** `RefCell` kiểm tra quy tắc mượn khi nào?
A. Lúc compile  B. Lúc chạy

**Câu 2.** Đang giữ một `borrow()`, gọi `borrow_mut()` thì sao?
A. Lỗi compile  B. Panic "RefCell already borrowed"

**Câu 3.** `*a.borrow_mut() += 1; *a.borrow_mut() += 1;` (hai câu lệnh) có panic không?
A. Có  B. Không: mỗi `RefMut` drop cuối câu lệnh

**Câu 4.** `borrow_mut()` trả kiểu gì?
A. `&mut T`  B. `RefMut<T>`

**Câu 5.** Chia sẻ và sửa dữ liệu giữa nhiều thread thì dùng gì?
A. `Rc<RefCell<T>>`  B. `Arc<Mutex<T>>`

**Câu 6.** Chia sẻ ngoại vi giữa main và ISR trên Cortex-M thường dùng mẫu nào?
A. `static mut`  B. `critical_section::Mutex<RefCell<T>>`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Đánh đổi: linh hoạt hơn nhưng có thể panic |
| 2 | **B** | Đúng quy tắc & / &mut, kiểm tra lúc chạy |
| 3 | **B** | Temporary drop ngay |
| 4 | **B** | Guard trả khóa khi drop |
| 5 | **B** | RefCell không Sync, Rc không Send |
| 6 | **B** | `static mut` gần như luôn sai (edition 2024 còn cấm tạo `&` tới nó) |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Interior mutability | Sửa qua `&` nhờ kiểu bọc: `Cell`, `RefCell`, `Mutex` |
| `RefCell<T>` | `borrow()` → `Ref` · `borrow_mut()` → `RefMut` · kiểm tra lúc chạy, vi phạm → panic |
| Tránh panic | Drop guard sớm / scope · `try_borrow_mut()` → `Result` |
| `Cell<T>` | Kiểu Copy, get/set, 0 overhead |
| Combo | `Rc<RefCell<T>>` (1 thread) · `Arc<Mutex<T>>` (đa thread) |
| Embedded | `critical_section::Mutex<RefCell<Option<T>>>` chia sẻ với ISR |

> 🔑 **Ý quan trọng nhất:** RefCell không bỏ quy tắc mượn, chỉ dời việc kiểm tra sang lúc chạy. Vi phạm thì vẫn bị phạt, bằng panic.

---

## 🏁 Tổng kết Section 21: Smart Pointers and Raw Pointers

| Chủ đề | Nhớ gì |
|---|---|
| Raw pointer | `*const T` / `*mut T` · tạo an toàn, **dereference** cần `unsafe` + `// SAFETY:` · không lifetime, không borrowck · dùng cho FFI, MMIO (`read_volatile`/`write_volatile`) |
| `unsafe` | Chỉ mở 5 thao tác (deref raw, gọi unsafe fn, `static mut`, unsafe trait, union) · **không** tắt borrow checker · edition 2024: thân `unsafe fn` vẫn cần `unsafe {}` |
| `Box<T>` | Một owner, dữ liệu trên heap · stack chỉ 1 con trỏ · tự free (RAII) · move chỉ chép con trỏ |
| `Box<String>` | Move metadata (24 B) lên heap, dữ liệu ký tự đứng yên · 2 lần trỏ → thường dùng `Box<str>` |
| DST / `Sized` | `[T]`, `str`, `dyn Trait` không có cỡ cố định → luôn sau con trỏ (fat pointer 16 B) · generic ngầm `T: Sized`, dùng `?Sized` để nhận DST |
| `Box<[T]>` | Slice sở hữu, cố định, 16 B (không cap) · `into_boxed_slice` ⇄ `into_vec` · trả dữ liệu ra khỏi hàm |
| `Box<dyn Trait>` | Trait object sở hữu · unsized coercion · vtable tĩnh · bắt buộc khi kiểu chọn lúc chạy · `Vec<Box<dyn Trait>>` chứa nhiều kiểu (hoặc enum nếu tập kiểu đóng) |
| Box ↔ raw | `into_raw` (trao quyền, chặn Drop) ↔ `from_raw` (đúng một lần) · `leak` → `&'static mut` · mượn: `&raw mut *b` / `Box::as_mut_ptr`, chỉ hợp lệ khi Box còn sống · trộn `&` cũ với `&mut` mới = UB |
| Kiểu đệ quy | Chứa chính nó → E0072 · cắt vòng bằng `Box`/`Vec`/`Rc` · `Option<Box<Node>>` = 8 B · list dài: Drop dạng vòng lặp |
| `Rc<T>` | Nhiều owner, single-thread · `Rc::clone` rẻ · strong về 0 → drop · chỉ đọc (E0596) · không Send (E0277) |
| Strong / Weak | `downgrade` / `upgrade() → Option` · Weak không giữ sống · data drop khi strong = 0, khối free khi weak = 0 · Weak phá vòng tham chiếu |
| Deref / DerefMut | `*x` đọc/ghi · Box có cả hai, Rc chỉ Deref · `get_mut` (1 strong, 0 weak) · `make_mut` (clone-on-write) · deref coercion `&Rc<String>` → `&str` |
| Interior mutability | `Cell` (Copy) · `RefCell` (kiểm tra lúc chạy, vi phạm panic, `try_borrow_mut`) · `RefCell` không Sync |
| Chọn công cụ | Một owner → `Box` · chia sẻ đọc → `Rc` · chia sẻ + sửa → `Rc<RefCell<T>>` · đa thread → `Arc<Mutex<T>>` |
| Embedded | Box/Rc cần allocator (`embedded-alloc`, `esp-alloc`) · tránh heap: `static`, `heapless`, enum dispatch · ISR: `critical_section::Mutex<RefCell<T>>` · cẩn thận mảng lớn tạo trên stack và Drop đệ quy |

> 🔑 **Ý chính cả section:** raw pointer cho bạn sức mạnh của C, kèm trách nhiệm của C. Smart pointer đóng gói quy tắc quản lý bộ nhớ (một owner, đếm tham chiếu, kiểm tra mượn lúc chạy) để compiler hoặc runtime giữ an toàn thay bạn.

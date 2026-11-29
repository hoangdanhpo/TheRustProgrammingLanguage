# Section 4: What does Rust's memory safety mean? (contd.)

> Phần tiếp theo của [Section 1](section01-introduction.md): xem cụ thể Rust chặn từng loại lỗi bộ nhớ như thế nào.
>
> ⚠️ Slide của Section 4 **không có** trong 3 file PDF của khóa học. Note này soạn từ **transcript**, còn code được viết lại theo mô tả của giảng viên và đã chạy thử.

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 21 | What does Rust's memory safety mean? Part-2 | [Bài 21](#bài-21-buffer-overflow-panic-và-memory-leak) | [s04_21_buffer_overflow_leak](../projects/s04_21_buffer_overflow_leak/src/main.rs) |
| 22 | What does Rust's memory safety mean? Part-3 | [Bài 22](#bài-22-data-race-uninitialized-memory-và-type-confusion) | [s04_22_data_race_type_safety](../projects/s04_22_data_race_type_safety/src/main.rs) |

**Bức tranh chung:**

| Lỗi | C/C++ | Rust (safe) | Bài |
|---|---|---|---|
| Buffer overflow | Undefined behavior | **Panic** lúc chạy (hoặc lỗi compile) | 21 |
| Memory leak | Dễ xảy ra (quên `free`) | **Hiếm**: chỉ khi vòng `Rc` hoặc cố ý | 21 |
| Data race | Lập trình viên tự lo | **Lỗi compile** | 22 |
| Dangling reference giữa các thread | Undefined behavior | **Lỗi compile** | 22 |
| Đọc bộ nhớ chưa khởi tạo | Giá trị rác | **Lỗi compile** | 22 |
| Type confusion | `void*` + ép kiểu thoải mái | **Lỗi compile** | 22 |

---

## Bài 21: Buffer overflow, panic và memory leak

### 1. Buffer overflow là gì?
**Buffer overflow** (tràn bộ đệm) = chương trình **ghi nhiều dữ liệu hơn** kích thước vùng nhớ đã cấp phát cho buffer.

```
buffer: [1][2][3][4][5] │ [biến khác][return address]...
         0  1  2  3  4  │  5 ← ghi vào đây là ĐÈ LÊN vùng nhớ của người khác
```

### 2. C/C++: undefined behavior
- **Chuẩn C/C++ không định nghĩa** điều gì xảy ra khi ghi ra ngoài mảng. Chuẩn ghi rõ đó là **undefined behavior** (UB).
- Compiler như GCC **có thể cảnh báo** lúc compile (khi phân tích được), nhưng **không ngăn** chương trình ghi vào vùng nhớ bất hợp lệ lúc chạy.
- Hậu quả **không đoán trước được**, khác nhau tùy hệ thống và compiler:
  - Ghi đè biến bên cạnh (**data corruption**)
  - Crash: segmentation fault (PC), **HardFault** (ARM Cortex-M)
  - Treo, ra kết quả sai
  - Tệ nhất: **có vẻ chạy đúng**, rồi lỗi ngẫu nhiên lúc khác

> 💡 **Embedded:** đây là nguồn gốc của rất nhiều bug "lúc được lúc không" khi buffer UART/stack bị tràn, đè lên biến toàn cục hoặc làm hỏng stack của task FreeRTOS. Tìm ra được thường mất cả ngày debug.

### 3. Rust: kiểm tra biên lúc chạy → panic
Rust **kiểm tra biên** (bounds checking) mỗi lần truy cập mảng. Thấy index sai thì **panic** ngay, **không bao giờ** đọc hoặc ghi ra ngoài.

```rust
let buffer = [1, 2, 3, 4, 5];           // index hợp lệ: 0..=4
for i in 0..10 {
    println!("buffer[{i}] = {}", buffer[i]);   // i = 5 → panic
}
```
```
buffer[0] = 1
...
buffer[4] = 5

thread 'main' panicked at ...main.rs:34:38:
index out of bounds: the len is 5 but the index is 5
```
Exit code là **101**. Chương trình in được tới phần tử cuối cùng hợp lệ rồi dừng **an toàn**.

> 📝 Nếu index là **hằng số** (`buffer[5]`), compiler bắt luôn lúc compile (Bài 17). Ở đây `i` tính lúc chạy nên được kiểm tra lúc chạy.

### 4. ⭐ Panic ≠ Crash: stack unwinding
| | Crash (C/C++) | Panic (Rust) |
|---|---|---|
| Cách dừng | Đột ngột (segfault, HardFault) | **Có kiểm soát** (graceful termination) |
| Dọn tài nguyên | ❌ Không | ✅ **Stack unwinding**: gọi `drop()` cho mọi biến trên stack |
| Thông báo | Thường không có, hoặc chỉ "Segmentation fault" | Có **file:dòng** + lý do |
| Lỗi có lan ra không | Có thể chạy tiếp với bộ nhớ hỏng | **Không bao giờ** chạy tiếp với truy cập bộ nhớ sai |

**Stack unwinding** (tháo ngăn xếp): khi panic, Rust đi ngược lên từng stack frame và **gọi `drop()`** cho mọi giá trị còn sống (heap memory, file đang mở...), theo **thứ tự ngược** lúc tạo. Đây chính là RAII ở Section 1. Dọn xong mới kết thúc chương trình, nên **không leak, không UB**.

```rust
let _file = Resource("file log.txt");
let _heap = Box::new(Resource("buffer trên heap"));
panic!("lỗi giả lập");
```
```
[3] 🧹 drop(): giải phóng buffer trên heap    ← tạo sau, drop trước
[3] 🧹 drop(): giải phóng file log.txt
```

> 💡 **Embedded:** trên MCU (`#![no_std]`) thường cấu hình `panic = "abort"`: **không unwinding**, mà nhảy vào hàm `#[panic_handler]` do bạn viết (vd tắt motor, ghi log, reset chip). Giống `HardFault_Handler` trong C, nhưng được gọi **có chủ đích** với thông tin lỗi rõ ràng, chứ không phải sau khi bộ nhớ đã hỏng.

### 5. Panic hook + `catch_unwind`: bắt panic, chương trình chạy tiếp
Panic **không nhất thiết** phải kết thúc chương trình:

| Công cụ | Tác dụng |
|---|---|
| `std::panic::set_hook(...)` | Cài **hàm tự viết** chạy **ngay khi** có panic (thay cho thông báo mặc định) |
| `std::panic::catch_unwind(\|\| { ... })` | Bọc đoạn code **có thể panic**. Panic bên trong **không làm dừng chương trình**, mà trả về `Err` |

Ví dụ trong bài giảng: khi panic thì bật cờ toàn cục `FAIL_SAFE_MODE`, rồi chương trình chạy tiếp:
```rust
static FAIL_SAFE_MODE: AtomicBool = AtomicBool::new(false);   // biến toàn cục an toàn đa luồng

panic::set_hook(Box::new(|info| {
    FAIL_SAFE_MODE.store(true, Ordering::SeqCst);
    eprintln!("⚠️  [hook] Panic bắt được: {info}");
    eprintln!("⚠️  [hook] → Chuyển sang FAIL-SAFE MODE");
}));

let result = panic::catch_unwind(|| {    // `|| { ... }` là CLOSURE (hàm ẩn danh, học sau)
    demo_buffer_overflow();              // panic ở đây
});
// ↓ chạy tiếp bình thường
println!("FAIL_SAFE_MODE = {}", FAIL_SAFE_MODE.load(Ordering::SeqCst));   // true
```

Luồng chạy:
```
catch_unwind ──► buffer[5] ──► PANIC ──► hook chạy (bật FAIL_SAFE_MODE)
                                     ──► unwinding (drop)
                                     ──► catch_unwind trả Err
                                     ──► main chạy tiếp ✅
```

🆚 Gần giống `try { } catch (...) { }` của C++ và `std::set_terminate()`. Nhưng trong Rust, `catch_unwind` **không phải** cách xử lý lỗi thông thường (đó là việc của `Result`, học sau). Nó dành cho tình huống đặc biệt: giữ server hoặc thread khác sống khi một phần bị lỗi.

### 6. Memory leak
**Memory leak** (rò rỉ bộ nhớ) = vùng nhớ đã cấp phát **không còn truy cập được** nhưng **chưa được giải phóng** → không ai dùng lại được.

- **Không phải** memory corruption hay UB: chương trình vẫn đúng.
- Nhưng nếu lặp lại trong chương trình **chạy lâu dài** (server, firmware chạy hàng tháng) → **cạn bộ nhớ**.

🆚 **C:** `malloc` mà quên `free`, hoặc `return` sớm trước khi `free` → leak. Rất dễ gặp.

**Rust giảm leak bằng:**
1. **Ownership**: mỗi giá trị có một chủ. Chủ ra khỏi scope → tự `drop` (Section 1).
2. **Smart pointer** (`Box`, `Rc`, `Vec`, `String`...) quản lý heap. Hết scope là tự giải phóng.
3. **Safe Rust không cho dùng raw pointer** để tự `malloc`/`free`.

**Nhưng không ngôn ngữ nào chặn được 100% leak.** Rust vẫn leak trong 2 trường hợp:

**a) Vòng tham chiếu `Rc` (reference cycle):**
```rust
let a = Rc::new(Node { name: "A", .. });
let b = Rc::new(Node { name: "B", next: Some(Rc::clone(&a)) });   // B → A
*a.next.borrow_mut() = Some(Rc::clone(&b));                       // A → B: khép vòng
// strong(A) = 2, strong(B) = 2
```
```
 ┌──────┐  Rc  ┌──────┐
 │  A   │─────►│  B   │      ra khỏi scope: mỗi bên giảm 2 → 1
 │      │◄─────│      │      không bao giờ về 0 → KHÔNG drop → LEAK 💧
 └──────┘  Rc  └──────┘
```
Chạy thử: **không có dòng "drop Node" nào được in ra**.

✅ **Sửa:** một chiều dùng **`Weak`** (con trỏ yếu, không tăng strong count) → count về 0 → drop bình thường (đã thấy ở Section 1).

**b) Leak có chủ đích:**
| Hàm | Tác dụng | Dùng khi |
|---|---|---|
| `std::mem::forget(x)` | Bảo Rust **đừng gọi `drop()`** cho `x` | Chuyển quyền quản lý cho code C (FFI) |
| `Box::leak(Box::new(x))` | Cố ý leak → nhận về `&'static mut` (sống mãi) | Dữ liệu cấu hình sống suốt chương trình |

> 💡 **Embedded:** `Box::leak` / `static` hay dùng để tạo buffer hoặc driver **sống suốt chương trình** (giống biến `static` toàn cục trong C). "Leak" ở đây là cố ý và vô hại vì firmware không bao giờ kết thúc.

### 7. Code đầy đủ
📄 [projects/s04_21_buffer_overflow_leak/src/main.rs](../projects/s04_21_buffer_overflow_leak/src/main.rs)

```rust
//! Section 4 - Bài 21: What does Rust's memory safety mean? Part-2
//!   Buffer overflow → panic · stack unwinding · panic hook + catch_unwind · memory leak
//!
//! Chạy:
//!   cargo run -q -p s04_21_buffer_overflow_leak            → các demo, chương trình chạy tới cuối
//!   cargo run -q -p s04_21_buffer_overflow_leak -- panic   → demo của bài giảng: panic và dừng

use std::cell::RefCell;
use std::panic;
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicBool, Ordering};

/// Biến toàn cục: bật khi có panic (giống cờ fail-safe trong firmware)
static FAIL_SAFE_MODE: AtomicBool = AtomicBool::new(false);

fn main() {
    if std::env::args().nth(1).as_deref() == Some("panic") {
        demo_buffer_overflow(); // panic → chương trình dừng, exit code 101
        println!("Dòng này không bao giờ được in");
        return;
    }

    demo_panic_hook_catch_unwind();
    demo_unwinding_drop();
    demo_memory_leak();
}

// ── 1. Buffer overflow: Rust kiểm tra biên lúc chạy → panic ─────────
fn demo_buffer_overflow() {
    let buffer = [1, 2, 3, 4, 5]; // 5 phần tử: index hợp lệ 0..=4
    let n = buffer.len() * 2; // 10: tính lúc chạy (hằng số thì compiler bắt ngay lúc compile)
    #[allow(clippy::needless_range_loop)] // cố ý duyệt bằng index để gây tràn
    for i in 0..n {
        println!("buffer[{i}] = {}", buffer[i]); // i = 5 → panic: index out of bounds
    }
}

// ── 2. Panic hook + catch_unwind: bắt panic, chương trình chạy tiếp ─
fn demo_panic_hook_catch_unwind() {
    println!("── [2] panic hook + catch_unwind ──");

    // Cài hook: chạy NGAY khi có panic (thay cho thông báo mặc định)
    panic::set_hook(Box::new(|info| {
        FAIL_SAFE_MODE.store(true, Ordering::SeqCst);
        eprintln!("⚠️  [hook] Panic bắt được: {info}");
        eprintln!("⚠️  [hook] → Chuyển sang FAIL-SAFE MODE");
    }));

    // Bọc đoạn code có thể panic trong catch_unwind (nhận vào 1 closure: || { ... })
    let result = panic::catch_unwind(|| {
        demo_buffer_overflow();
    });

    println!(
        "[2] catch_unwind trả về: {}",
        if result.is_err() {
            "Err (đã panic)"
        } else {
            "Ok"
        }
    );
    println!(
        "[2] FAIL_SAFE_MODE = {} → chương trình VẪN CHẠY TIẾP ✅",
        FAIL_SAFE_MODE.load(Ordering::SeqCst)
    );

    let _ = panic::take_hook(); // gỡ hook, trả về hook mặc định
}

// ── 3. Stack unwinding: panic vẫn gọi drop() để dọn tài nguyên ──────
struct Resource(&'static str);

impl Drop for Resource {
    fn drop(&mut self) {
        println!("[3] 🧹 drop(): giải phóng {}", self.0);
    }
}

fn demo_unwinding_drop() {
    println!("── [3] stack unwinding ──");
    panic::set_hook(Box::new(|_| {})); // tắt thông báo panic cho gọn output
    let _ = panic::catch_unwind(|| {
        let _file = Resource("file log.txt");
        let _heap = Box::new(Resource("buffer trên heap"));
        println!("[3] Đã cấp phát 2 tài nguyên, giờ panic...");
        panic!("lỗi giả lập");
    });
    let _ = panic::take_hook();
    println!("[3] Unwinding xong: cả 2 tài nguyên đã được drop (thứ tự ngược lại)");
}

// ── 4. Memory leak: hiếm, nhưng VẪN có thể xảy ra ───────────────────
struct Node {
    name: &'static str,
    next: RefCell<Option<Rc<Node>>>, // Rc = con trỏ đếm tham chiếu (strong)
}

impl Drop for Node {
    fn drop(&mut self) {
        println!("[4] 🧹 drop Node {}", self.name);
    }
}

struct WeakNode {
    name: &'static str,
    next: RefCell<Option<Weak<WeakNode>>>, // Weak = KHÔNG tăng strong count
}

impl Drop for WeakNode {
    fn drop(&mut self) {
        println!("[4] 🧹 drop WeakNode {}", self.name);
    }
}

fn demo_memory_leak() {
    println!("── [4] memory leak ──");

    // 4a. Vòng tham chiếu Rc: A → B → A → không bao giờ về 0 → LEAK
    {
        let a = Rc::new(Node {
            name: "A",
            next: RefCell::new(None),
        });
        let b = Rc::new(Node {
            name: "B",
            next: RefCell::new(Some(Rc::clone(&a))),
        });
        *a.next.borrow_mut() = Some(Rc::clone(&b)); // khép vòng
        println!(
            "[4a] Rc cycle: strong(A) = {}, strong(B) = {}",
            Rc::strong_count(&a),
            Rc::strong_count(&b)
        );
    } // a, b ra khỏi scope: count 2 → 1, KHÔNG về 0 → không có dòng "drop Node" nào!
    println!("[4a] Ra khỏi scope nhưng A, B KHÔNG được drop → memory leak 💧");

    // 4b. Sửa bằng Weak: một chiều dùng Weak → không tạo vòng strong
    {
        let a = Rc::new(WeakNode {
            name: "A",
            next: RefCell::new(None),
        });
        let b = Rc::new(WeakNode {
            name: "B",
            next: RefCell::new(Some(Rc::downgrade(&a))),
        });
        *a.next.borrow_mut() = Some(Rc::downgrade(&b));
        println!(
            "[4b] Weak: strong(A) = {}, weak(A) = {}",
            Rc::strong_count(&a),
            Rc::weak_count(&a)
        );
    } // strong count về 0 → drop bình thường
    println!("[4b] Dùng Weak → không leak ✅");

    // 4c. Leak CÓ CHỦ ĐÍCH
    let forgotten = Resource("Resource bị mem::forget");
    std::mem::forget(forgotten); // bảo Rust: đừng gọi drop() → không có dòng "drop()" nào
    let leaked: &'static mut [u8; 4] = Box::leak(Box::new([0xDE, 0xAD, 0xBE, 0xEF]));
    println!("[4c] mem::forget: không drop · Box::leak → &'static: {leaked:02X?}");
}
```

**Output** `cargo run -q -p s04_21_buffer_overflow_leak` (đã gộp stdout + stderr):
```
── [2] panic hook + catch_unwind ──
buffer[0] = 1
buffer[1] = 2
buffer[2] = 3
buffer[3] = 4
buffer[4] = 5
⚠️  [hook] Panic bắt được: panicked at projects\s04_21_buffer_overflow_leak\src\main.rs:34:38:
index out of bounds: the len is 5 but the index is 5
⚠️  [hook] → Chuyển sang FAIL-SAFE MODE
[2] catch_unwind trả về: Err (đã panic)
[2] FAIL_SAFE_MODE = true → chương trình VẪN CHẠY TIẾP ✅
── [3] stack unwinding ──
[3] Đã cấp phát 2 tài nguyên, giờ panic...
[3] 🧹 drop(): giải phóng buffer trên heap
[3] 🧹 drop(): giải phóng file log.txt
[3] Unwinding xong: cả 2 tài nguyên đã được drop (thứ tự ngược lại)
── [4] memory leak ──
[4a] Rc cycle: strong(A) = 2, strong(B) = 2
[4a] Ra khỏi scope nhưng A, B KHÔNG được drop → memory leak 💧
[4b] Weak: strong(A) = 1, weak(A) = 1
[4] 🧹 drop WeakNode B
[4] 🧹 drop WeakNode A
[4b] Dùng Weak → không leak ✅
[4c] mem::forget: không drop · Box::leak → &'static: [DE, AD, BE, EF]
```

**Output** `cargo run -q -p s04_21_buffer_overflow_leak -- panic` (demo của bài giảng):
```
buffer[0] = 1
buffer[1] = 2
buffer[2] = 3
buffer[3] = 4
buffer[4] = 5

thread 'main' (26616) panicked at projects\s04_21_buffer_overflow_leak\src\main.rs:34:38:
index out of bounds: the len is 5 but the index is 5
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
exit=101
```

---

## Bài 22: Data race, uninitialized memory và type confusion

### 1. Data race là gì?
**Data race** xảy ra khi **đồng thời** có đủ 3 điều kiện:
1. **Hai thread trở lên** truy cập **cùng một vùng nhớ** cùng lúc
2. **Ít nhất một** thread đang **ghi**
3. **Không có đồng bộ** (mutex, lock, atomic)

Hậu quả: hỏng dữ liệu, kết quả sai và **không lặp lại được** (nondeterministic): chạy 10 lần ra 10 kết quả khác nhau.

```
counter = 5
Thread A: đọc 5 ────────────► cộng 1 → ghi 6
Thread B:      đọc 5 ──► cộng 1 → ghi 6
Kết quả: 6  (đúng ra phải là 7) ❌
```

> 💡 **Embedded:** cùng một vấn đề giữa **ISR và main loop**, hoặc giữa **2 task FreeRTOS** cùng sửa một biến toàn cục. Trong C phải tự nhớ `taskENTER_CRITICAL()`, `xSemaphoreTake()`, `__disable_irq()`. Quên một chỗ là có bug.

### 2. C/C++ vs Rust
| | C/C++ | Rust (safe) |
|---|---|---|
| Ai đảm bảo không race? | **Lập trình viên** tự dùng mutex/lock/atomic | **Compiler** kiểm tra |
| Quên đồng bộ | Compile OK → bug lúc chạy | **Lỗi compile** |
| Kết luận | Rất dễ vô tình tạo data race | **Không thể** tạo data race (by design) |

### 3. Ví dụ trong bài giảng: thread mượn dữ liệu của main
```rust
let data = String::from("...");                 // main thread SỞ HỮU data (immutable)
let h1 = thread::spawn(|| println!("{data}"));  // thread 1 chỉ ĐỌC
let h2 = thread::spawn(|| println!("{data}"));  // thread 2 chỉ ĐỌC
```
Có 3 thread: main + 2 thread được tạo (spawn). Mỗi thread chạy một **closure** `|| { ... }` (hàm ẩn danh, học sau). Nhìn thì **hoàn hảo**: dữ liệu immutable, thread chỉ đọc.

**Nhưng** compiler báo lỗi:
```
error[E0373]: closure may outlive the current function,
              but it borrows `data`, which is owned by the current function
```

**Vì sao?** Thread **mượn** (giữ tham chiếu tới) `data` của main. Mà thread có thể chạy **lâu hơn** hàm tạo ra nó, nên tới lúc thread thực sự chạy, `data` có thể **đã bị hủy** → **dangling reference** (tham chiếu treo).

```
main:     tạo data ── spawn T1 ── spawn T2 ── hết hàm, DROP data ✝
T1:                     ...chưa được chạy...           đọc data → 💥 đã chết
```
**Borrow checker** phân tích lifetime của `data` và của thread, thấy thread **có thể sống lâu hơn** → từ chối compile. Trong C/C++ thì compile bình thường và thành UB lúc chạy.

**Cách sửa** (bổ sung, sẽ học kỹ ở phần concurrency):
| Cách | Ý tưởng |
|---|---|
| `Arc` + `move` | Mỗi thread **giữ một phần quyền sở hữu** (`Arc` = `Rc` an toàn đa luồng). Dữ liệu chỉ bị hủy khi thread cuối cùng dùng xong |
| `thread::scope` | Compiler **biết chắc** mọi thread kết thúc **trước** khi ra khỏi scope → cho mượn được |

Khi **nhiều thread cùng ghi**:
```rust
let mut counter = 0;
thread::scope(|s| {
    s.spawn(|| counter += 1);
    s.spawn(|| counter += 1);
});
// ⛔ error[E0499]: cannot borrow `counter` as mutable more than once at a time
```
→ Phải dùng **`Mutex`** (lock trước khi sửa) hoặc **`Atomic`**. Chạy thử 10 thread × 1000 lần `+= 1` → **luôn đúng 10000**.

> 📝 Output cho thấy thứ tự `thread 1` / `thread 2` **thay đổi giữa các lần chạy**. Đó là bình thường: hệ điều hành quyết định thread nào chạy trước. Rust đảm bảo **không có data race**, chứ không đảm bảo thứ tự.

### 4. Không thể đọc bộ nhớ chưa khởi tạo
```rust
let x: i32;
println!("{x}");
// ⛔ error[E0381]: used binding `x` isn't initialized
```
Safe Rust **không có giá trị rác**. Compiler bắt buộc biến phải được khởi tạo trước khi đọc (đã gặp ở Bài 13). Khai báo trước và gán sau thì vẫn được, miễn là **gán trước khi đọc**.

🆚 C: `int x; printf("%d", x);` → in giá trị rác còn sót trên stack (UB).

### 5. Type confusion
**Type confusion** (nhầm kiểu) = chương trình **đọc một vùng nhớ như thể nó chứa kiểu dữ liệu khác** với kiểu thật sự đã lưu.

**Code C trong bài giảng:**
```c
struct Point  { int x;   int y; };
struct Circle { float radius; float area; };

void print_shape(void *shape, int type) {        // void* nhận MỌI loại con trỏ, mất thông tin kiểu
    if (type == 1) {
        struct Circle *c = (struct Circle *)shape;   // ép thành Circle*...
        printf("%f %f\n", c->radius, c->area);
    } else { ... }
}

int main(void) {
    struct Point p = {10, 20};
    print_shape(&p, 1);                          // ❌ truyền Point nhưng bảo là Circle
}
```

Vùng nhớ chứa **2 số `int`** nhưng bị đọc như **2 số `float`**:
```
         4 byte              4 byte
p:  [ 0x0000000A ]      [ 0x00000014 ]
     int 10               int 20
     đọc như float → 1.4e-44   2.8e-44   ← số vô nghĩa
```
`int` và `float` cùng 4 byte, nhưng **cách biểu diễn bit khác hẳn**: `10` là `0x0000000A`, còn `10.0f` là `0x41200000`. C compiler **không kiểm tra** vì `void*` đã xóa thông tin kiểu.

> 💡 **Embedded:** `void*` có mặt khắp nơi trong C embedded: `void *pvParameters` của task FreeRTOS, `void *user_data` trong callback, `memcpy`... Truyền nhầm struct là bug kiểu này.

**Rust:** phải viết hàm riêng cho từng kiểu, và compiler kiểm tra:
```rust
fn print_shape_circle(c: &Circle) { ... }

print_shape_circle(&point);
// ⛔ error[E0308]: mismatched types — expected `&Circle`, found `&Point`

print_shape_circle(&point as &Circle);
// ⛔ error[E0605]: non-primitive cast: `&Point` as `&Circle`
```
`as` **chỉ dùng cho kiểu nguyên thủy** (số, `char`, `bool`...), không ép được giữa các struct hay tham chiếu tới struct.

> 📝 Code mẫu dùng `f32::from_bits()` để **cố ý và an toàn** đọc bit của `10_i32` như `f32`, cho thấy C sẽ in ra gì: `1.4e-44`. Trong Rust, muốn "đọc bit kiểu khác" thì phải gọi hàm **có tên rõ ràng** như vậy, không thể vô tình xảy ra.

### 6. Kiểm tra kiểu nghiêm ngặt: `u8` không tự thành `u32`
```rust
fn process(value: u32) { ... }

let data: u8 = 42;
process(data);
// ⛔ error[E0308]: mismatched types — expected `u32`, found `u8`
//    arguments to this function are incorrect
```
Dù `u8` (1 byte) **chắc chắn vừa** trong `u32` (4 byte), Rust **vẫn không tự đổi**. Phải viết rõ:
```rust
process(data as u32);       // ✅
process(u32::from(data));   // ✅ bổ sung: From chỉ có khi đổi kiểu KHÔNG mất dữ liệu (u8 → u32 có, u32 → u8 không)
```
- C cho phép **ngầm đổi** giữa các kiểu số nguyên → dễ gây bug **cắt bit** (truncation) hoặc **tràn số**.
- Ở Rust, **mọi** chuyển đổi kiểu phải viết rõ. Đây là **quyết định thiết kế cốt lõi** của ngôn ngữ, **không phải lint**, nên **không tắt được** bằng `#[allow(...)]`.

### 7. Code đầy đủ
📄 [projects/s04_22_data_race_type_safety/src/main.rs](../projects/s04_22_data_race_type_safety/src/main.rs) · chạy: `cargo run -q -p s04_22_data_race_type_safety`

```rust
//! Section 4 - Bài 22: What does Rust's memory safety mean? Part-3
//!   Data race · dangling reference giữa các thread · uninitialized memory · type confusion
//!
//! Chạy: cargo run -q -p s04_22_data_race_type_safety
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    demo_threads_borrow();
    demo_data_race_fixed();
    demo_uninitialized();
    demo_type_confusion();
    demo_strict_typing();
}

// ── 1. Thread mượn dữ liệu của main → nguy cơ dangling reference ────
fn demo_threads_borrow() {
    println!("── [1] Thread đọc dữ liệu của main ──");
    let data = String::from("dữ liệu của main thread");

    // Code trong bài giảng (KHÔNG compile):
    // let h1 = thread::spawn(|| println!("{data}"));
    // let h2 = thread::spawn(|| println!("{data}"));
    //     ⛔ error[E0373]: closure may outlive the current function,
    //        but it borrows `data`, which is owned by the current function
    //   → thread có thể chạy LÂU HƠN main, lúc đó `data` đã bị hủy → tham chiếu treo

    // ✅ Cách sửa 1: `move` + Arc — mỗi thread GIỮ một phần quyền sở hữu
    let shared = Arc::new(data);
    let mut handles = vec![];
    for id in 1..=2 {
        let d = Arc::clone(&shared);
        handles.push(thread::spawn(move || {
            println!("[1] thread {id} (Arc): {d}");
        }));
    }
    for h in handles {
        h.join().unwrap(); // đợi thread chạy xong theo thứ tự
    }

    // ✅ Cách sửa 2: thread::scope — compiler biết chắc thread kết thúc TRƯỚC khi ra khỏi scope
    thread::scope(|s| {
        s.spawn(|| println!("[1] thread trong scope đọc: {shared}"));
    });
}

// ── 2. Data race: nhiều thread cùng GHI một biến ─────────────────────
fn demo_data_race_fixed() {
    println!("── [2] Data race → phải đồng bộ ──");
    // let mut counter = 0;
    // thread::scope(|s| {
    //     s.spawn(|| counter += 1);
    //     s.spawn(|| counter += 1);
    // });
    //     ⛔ error[E0499]: cannot borrow `counter` as mutable more than once at a time

    // ✅ Mutex: muốn đọc/ghi phải lock() trước
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..10 {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                *c.lock().unwrap() += 1; // lock → sửa → tự unlock khi hết câu lệnh
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!(
        "[2] Mutex  : 10 thread × 1000 lần += 1 → {}",
        *counter.lock().unwrap()
    );

    // ✅ Atomic: cho biến đơn giản, không cần lock
    let atomic = AtomicU32::new(0);
    thread::scope(|s| {
        for _ in 0..10 {
            s.spawn(|| {
                for _ in 0..1000 {
                    atomic.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!(
        "[2] Atomic : 10 thread × 1000 lần += 1 → {}",
        atomic.load(Ordering::Relaxed)
    );
}

// ── 3. Không thể đọc bộ nhớ chưa khởi tạo ───────────────────────────
fn demo_uninitialized() {
    println!("── [3] Uninitialized memory ──");
    // let x: i32;
    // println!("{x}");
    //     ⛔ error[E0381]: used binding `x` isn't initialized
    #[allow(clippy::needless_late_init)] // cố ý tách khai báo và gán để minh họa
    let x: i32; // khai báo trước, gán sau: được, miễn là gán TRƯỚC khi đọc
    x = 42;
    println!("[3] x = {x}  (Rust không có giá trị rác)");
}

// ── 4. Type confusion ───────────────────────────────────────────────
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug)]
struct Circle {
    radius: f32,
    area: f32,
}

fn print_shape_point(p: &Point) {
    println!("[4] Point  {{ x: {}, y: {} }}", p.x, p.y);
}

fn print_shape_circle(c: &Circle) {
    println!("[4] Circle {{ radius: {}, area: {} }}", c.radius, c.area);
}

fn demo_type_confusion() {
    println!("── [4] Type confusion ──");
    let point = Point { x: 10, y: 20 };
    let circle = Circle {
        radius: 1.5,
        area: 7.07,
    };

    print_shape_point(&point);
    print_shape_circle(&circle);
    // print_shape_circle(&point);
    //     ⛔ error[E0308]: mismatched types — expected `&Circle`, found `&Point`
    // print_shape_circle(&point as &Circle);
    //     ⛔ error[E0605]: non-primitive cast: `&Point` as `&Circle`

    // Code C trong bài giảng đọc 2 số int như thể 2 số float.
    // Để thấy C in ra gì, ta "đọc bit của i32 như f32" một cách CÓ CHỦ ĐÍCH (an toàn):
    println!(
        "[4] Nếu đọc nhầm Point{{10, 20}} thành Circle (như C): radius = {:e}, area = {:e}",
        f32::from_bits(point.x as u32),
        f32::from_bits(point.y as u32)
    );
    println!(
        "[4] Bit của 10_i32 = {:#010X}, bit của 10.0_f32 = {:#010X} → cùng 4 byte, khác hẳn nhau",
        10_i32,
        10.0_f32.to_bits()
    );
}

// ── 5. Kiểm tra kiểu nghiêm ngặt: u8 không tự thành u32 ─────────────
fn process(value: u32) {
    println!("[5] process({value})");
}

fn demo_strict_typing() {
    println!("── [5] Strict typing ──");
    let data: u8 = 42;
    // process(data);
    //     ⛔ error[E0308]: mismatched types — expected `u32`, found `u8`
    //        (dù u8 "vừa" trong u32; đây KHÔNG phải lint, không tắt được bằng #[allow])
    process(data as u32); // ✅ ép kiểu tường minh
    process(u32::from(data)); // ✅ cách "chuẩn" hơn: From — chỉ có khi đổi kiểu không mất dữ liệu
}
```

**Output:**
```
── [1] Thread đọc dữ liệu của main ──
[1] thread 1 (Arc): dữ liệu của main thread
[1] thread 2 (Arc): dữ liệu của main thread
[1] thread trong scope đọc: dữ liệu của main thread
── [2] Data race → phải đồng bộ ──
[2] Mutex  : 10 thread × 1000 lần += 1 → 10000
[2] Atomic : 10 thread × 1000 lần += 1 → 10000
── [3] Uninitialized memory ──
[3] x = 42  (Rust không có giá trị rác)
── [4] Type confusion ──
[4] Point  { x: 10, y: 20 }
[4] Circle { radius: 1.5, area: 7.07 }
[4] Nếu đọc nhầm Point{10, 20} thành Circle (như C): radius = 1.4e-44, area = 2.8e-44
[4] Bit của 10_i32 = 0x0000000A, bit của 10.0_f32 = 0x41200000 → cùng 4 byte, khác hẳn nhau
── [5] Strict typing ──
[5] process(42)
[5] process(42)
```

---

## 🏁 Tổng kết Section 4

| Lỗi | Rust chặn bằng | Khi nào phát hiện |
|---|---|---|
| Buffer overflow | Bounds checking → panic | Compile (index hằng số) / Runtime |
| Memory leak | Ownership + `drop` tự động · `Weak` để phá vòng | (Không chặn 100%: `Rc` cycle, `mem::forget`, `Box::leak`) |
| Dangling reference giữa thread | Borrow checker (`E0373`) | Compile |
| Data race | Borrow checker (`E0499`) + bắt buộc `Mutex` / `Atomic` | Compile |
| Uninitialized memory | Bắt buộc khởi tạo (`E0381`) | Compile |
| Type confusion | Hệ thống kiểu nghiêm ngặt (`E0308`, `E0605`) | Compile |

**Panic ≠ crash:** panic dọn tài nguyên (unwinding) rồi dừng có kiểm soát, và còn có thể bắt lại bằng `set_hook` + `catch_unwind`.

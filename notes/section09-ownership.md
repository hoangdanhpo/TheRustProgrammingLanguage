# Section 9: Ownership

> Slide: `rust-part-1-...pdf` trang 203–218 (mục lục của PDF ghi phần này là "8) Ownership"; số section trên Udemy lớn hơn 1).

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 48 | Ownership, Move, and Copy semantics | [Bài 48](#bài-48-ownership-move-and-copy-semantics) | [s09_48_ownership_move_copy](../projects/s09_48_ownership_move_copy/src/main.rs) |
| 49 | Call by value and Call by reference | [Bài 49](#bài-49-call-by-value-and-call-by-reference) | [s09_49_call_by_value_reference](../projects/s09_49_call_by_value_reference/src/main.rs) |

➡️ [Tổng kết Section 9](#-tổng-kết-section-9-ownership)

---

## Bài 48: Ownership, Move, and Copy semantics

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Nắm 3 quy tắc ownership và cơ chế **drop** thay cho `free`/`delete`
- Phân biệt **Move** (chuyển quyền sở hữu) và **Copy** (sao chép), biết kiểu nào thuộc loại nào
- Hiểu vì sao `array2[1]` với mảng `String` bị lỗi, và vì sao `for s in array` "tiêu thụ" mảng
- Hiểu vì sao **`&T` là Copy** còn **`&mut T` là Move**

### 1. Ownership: ai giữ, người đó dọn
- **Mỗi giá trị có đúng một chủ sở hữu (owner)**, và owner quyết định giá trị sống bao lâu.
  - Ngoại lệ: kiểu đếm tham chiếu `Rc`/`Arc` cho phép **nhiều chủ** (Section 1, học kỹ sau).
- Rust **không có `free` hay `delete`**. Owner **ra khỏi scope** thì compiler **tự chèn lời gọi `drop()`** để giải phóng tài nguyên.
- Mọi thứ được kiểm tra **lúc compile**: không có garbage collector, không tốn chi phí lúc chạy.

```rust
{
    let _guard = Noisy("buffer A");
    let b = Noisy("buffer B");
    let _c = b;               // move: chỉ drop MỘT lần
}   // ← compiler chèn drop() ở đây, thứ tự NGƯỢC lúc tạo
```
```
[7] 🧹 drop buffer B
[7] 🧹 drop buffer A
```

🆚 **So với C/C++:**
| | C | C++ | Rust |
|---|---|---|---|
| Giải phóng | Tự gọi `free()` | `delete` / RAII (`unique_ptr`) | **Tự động** khi owner ra khỏi scope |
| Quên giải phóng | Leak | Leak (nếu dùng con trỏ thô) | Không thể (trừ khi cố ý) |
| Giải phóng 2 lần | Double free (UB) | Double free (UB) | **Không thể**: mỗi giá trị chỉ có 1 owner |
| Dùng sau khi giải phóng | Use-after-free (UB) | UB | **Lỗi compile** |

### 2. Move: chuyển quyền sở hữu
**Move** = chuyển quyền sở hữu từ chủ cũ sang chủ mới. Sau khi move, **chủ cũ không dùng được nữa**, nhờ vậy chặn được lỗi use-after-free.

Move xảy ra khi:
- Gán biến: `let s2 = s1;`
- Truyền vào hàm: `takes(s1);`
- Trả về từ hàm: `let s2 = gives();`

Áp dụng cho **kiểu cấp phát trên heap**, **không implement `Copy`**: `String`, `Vec`, `Box`, struct chứa `String`...

```
let s1 = String::from("hello");     let s2 = s1;   // MOVE
  STACK                HEAP             STACK                HEAP
 s1 ┌─────────┐      ┌─────────┐       s1 ┌─────────┐ ✝ (vô hiệu, không bị drop)
    │ ptr ────┼─────►│ h e l l o│         │  ...    │      ┌─────────┐
    │ len = 5 │      └─────────┘       s2 ┌─────────┐ ┌───►│ h e l l o│  ← heap KHÔNG bị copy
    │ cap = 5 │                           │ ptr ────┼─┘    └─────────┘
    └─────────┘                           │ len = 5 │
                                          │ cap = 5 │  chỉ copy 3 word trên stack
                                          └─────────┘
```
```rust
println!("{s1}");
// ⛔ error[E0382]: borrow of moved value: `s1`
//    move occurs because `s1` has type `String`, which does not implement the `Copy` trait
```

**Move qua hàm** (ví dụ trong bài giảng):
```rust
fn takes_and_gives_back(mut s: String) -> String {
    s.push_str(" world");   // s là chủ (mut) → được sửa
    s                       // move RA ngoài
}
let s1 = String::from("hello");
let s2 = takes_and_gives_back(s1);   // s1 → s (vào hàm) → s2 (ra ngoài)
```
```
s1 ──move──► s (tham số) ──push_str──► "hello world" ──return (move)──► s2
✝ s1 vô hiệu                            (stack frame của hàm bị hủy, heap vẫn còn, s2 giữ)
```

### 3. Copy: sao chép toàn bộ
**Copy** = tạo **bản sao hoàn chỉnh**, cả biến cũ lẫn biến mới đều dùng được.
- Kiểu implement trait **`Copy`** được copy **tự động** khi gán, truyền vào hàm, hoặc trả về.
- Áp dụng cho kiểu **đơn giản, nằm trên stack**: `i32`, `u8`, `f64`, `bool`, `char`...
- Kiểu **ghép** từ toàn kiểu `Copy` cũng có thể là `Copy`: tuple `(i32, bool)`, mảng `[i32; 4]`, struct có `#[derive(Clone, Copy)]` với các field đều là `Copy`.

```rust
let num1 = 36;
let num2 = num1;          // COPY: stack có 2 số 36 riêng biệt
println!("{num1} {num2}"); // ✅ cả hai đều dùng được

#[derive(Debug, Clone, Copy)]
struct Point { x: i32, ok: bool }   // i32 + bool → Copy được
let p2 = p1;                         // COPY

#[derive(Clone, Copy)]
struct Named { name: String }
// ⛔ error[E0204]: the trait `Copy` cannot be implemented for this type
```

> 💡 **Vì sao `String` không Copy?** Copy chỉ chép các byte trên stack. Với `String`, chép `ptr` nghĩa là **2 biến trỏ cùng một vùng heap**, rồi cả 2 cùng `drop`, tức là double free. Muốn có bản sao thật thì gọi `.clone()` một cách tường minh (**deep copy**, tốn chi phí, và bạn **nhìn thấy** chi phí đó trong code).

| Move | Copy |
|---|---|
| `String`, `Vec<T>`, `Box<T>`, `[String; N]`, struct có `String` | `i32`, `f64`, `bool`, `char`, `[i32; N]`, `(i32, bool)`, `&T` |
| Chỉ chép metadata trên stack (nhanh), chủ cũ bị vô hiệu | Chép toàn bộ (vì dữ liệu nhỏ), cả hai đều dùng được |

### 4. Move khi indexing
```rust
let array1 = [5, 6, 7, 8];            // [i32; 4]
let item = array1[1];                 // ✅ COPY số 6 ra

let array2 = [String::from("foo"), String::from("bar"), String::from("bat")];  // [String; 3]
let str_item = array2[1];
// ⛔ error[E0508]: cannot move out of type `[String; 3]`, a non-copy array
//    help: consider borrowing here
let str_item = &array2[1];            // ✅ MƯỢN: str_item: &String
```

**Vì sao Rust cấm?** Nếu cho move `array2[1]` ra ngoài thì:
```
array2: [ "foo" ][  ✝ ?? ][ "bat" ]   ← một phần tử "rỗng" ở giữa mảng
```
Rust sẽ phải **theo dõi từng phần tử** của mảng xem cái nào còn hợp lệ lúc chạy. Mảng mất tính toàn vẹn và dễ sinh bug. Vì vậy Rust **chỉ cho mượn** (`&array2[1]`) hoặc `.clone()`.

> 💡 Quy tắc: index vào cấu trúc chứa dữ liệu heap (mảng `String`, `Vec<String>`, mảng struct...) thì **mượn**, đừng lấy quyền sở hữu.

### 5. `for` loop: by value thì tiêu thụ mảng
```rust
for s in array2 { ... }        // s: String: MOVE từng phần tử → mảng bị "tiêu thụ" hoàn toàn
println!("{:?}", array2);
// ⛔ error[E0382]: borrow of moved value: `array2`
//    help: consider iterating over a slice of the `[String; 2]`'s content to avoid moving into the `for` loop

for s in &array2 { ... }       // ✅ s: &String: chỉ MƯỢN, array2 vẫn dùng được sau vòng lặp
```
Trong vòng lặp, `println!("{s}")` hay `println!("{}", *s)` đều được, vì `println!` tự dereference.

### 6. ⭐ `&T` là Copy, `&mut T` là Move
```rust
let message = String::from("hi");
let ref1 = &message;      // &String
let ref2 = ref1;          // COPY: cả ref1 và ref2 đều dùng được
println!("{}", ref1 == ref2);   // so sánh GIÁ TRỊ (Bài 49)

let mut message = String::from("hi");
let ref1 = &mut message;  // &mut String
let ref2 = ref1;          // MOVE: ref1 hết hiệu lực
println!("{ref1}");
// ⛔ error[E0382]: borrow of moved value: `ref1`
//    move occurs because `ref1` has type `&mut String`, which does not implement the `Copy` trait
```
**Vì sao?** Đây chính là quy tắc **"nhiều người đọc HOẶC một người ghi"** (Bài 29):
- Nhân bản `&T` (thêm người đọc) thì **vô hại**, nên cho Copy.
- Nếu `&mut T` được Copy thì sẽ có **2 người ghi cùng lúc** (data race), nên phải Move.

Tài liệu [`primitive.reference`](https://doc.rust-lang.org/std/primitive.reference.html) (slide trang 212): `&T` implement `Copy`, `Clone`... còn `&mut T` **không có** `Copy`.

### 7. 💻 Code đầy đủ
📄 [projects/s09_48_ownership_move_copy/src/main.rs](../projects/s09_48_ownership_move_copy/src/main.rs) · chạy: `cargo run -q -p s09_48_ownership_move_copy`

```rust
//! Section 9 - Bài 48: Ownership, Move, and Copy semantics
//! Chạy: cargo run -q -p s09_48_ownership_move_copy
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Move (String) vs Copy (i32) ──────────────────────────────
    let s1 = String::from("hello");
    let s2 = s1; // MOVE: quyền sở hữu heap chuyển sang s2, s1 bị vô hiệu
    // println!("{s1}");
    //     ⛔ error[E0382]: borrow of moved value: `s1`
    //        move occurs because `s1` has type `String`, which does not implement the `Copy` trait
    println!("[1] s2 = {s2}");

    let num1 = 36;
    let num2 = num1; // COPY: i32 implement Copy → tạo bản sao trên stack
    println!("[1] num1 = {num1}, num2 = {num2}  (cả hai đều dùng được)");

    // ── 2. Move qua lời gọi hàm và giá trị trả về ───────────────────
    let s1 = String::from("hello");
    let s2 = takes_and_gives_back(s1); // s1 move VÀO hàm, kết quả move RA cho s2
    // println!("{s1}");
    //     ⛔ error[E0382]: borrow of moved value: `s1`
    println!("[2] s2 = {s2}");

    // ── 3. Struct: Copy hay Move tùy các field ──────────────────────
    let p1 = Point { x: 1, ok: true }; // chỉ gồm i32 + bool → derive(Copy) được
    let p2 = p1; // COPY
    println!(
        "[3] p1 = {p1:?}, p2 = {p2:?}  (p1.x = {}, p1.ok = {})",
        p1.x, p1.ok
    );
    // #[derive(Clone, Copy)] struct Named { name: String }
    //     ⛔ error[E0204]: the trait `Copy` cannot be implemented for this type

    // ── 4. Indexing: mảng Copy vs mảng KHÔNG Copy ───────────────────
    let array1 = [5, 6, 7, 8]; // [i32; 4] → phần tử Copy
    let item = array1[1]; // copy số 6 ra
    println!("[4] item = {item}, array1 vẫn nguyên: {array1:?}");

    let array2 = [
        String::from("foo"),
        String::from("bar"),
        String::from("bat"),
    ]; // [String; 3]
    // let str_item = array2[1];
    //     ⛔ error[E0508]: cannot move out of type `[String; 3]`, a non-copy array
    let str_item = &array2[1]; // ✅ MƯỢN thay vì lấy quyền sở hữu — str_item: &String
    println!("[4] str_item = {str_item}");

    // ── 5. for loop: by value (consume) vs by reference (borrow) ────
    let words = [String::from("foo"), String::from("bar")];
    for s in &words {
        // s: &String — chỉ mượn
        print!("[5] {s} ");
    }
    println!("→ sau vòng lặp words vẫn dùng được: {words:?}");
    for s in words {
        // s: String — mỗi phần tử bị MOVE vào s, mảng bị "tiêu thụ"
        print!("[5] {s} ");
    }
    println!();
    // println!("{:?}", words);
    //     ⛔ error[E0382]: borrow of moved value: `words`

    // ── 6. &T là Copy, &mut T là Move ───────────────────────────────
    let message = String::from("hi");
    let ref1 = &message;
    let ref2 = ref1; // COPY tham chiếu bất biến: cả hai vẫn dùng được
    println!(
        "[6] ref1 = {ref1}, ref2 = {ref2}, ref1 == ref2? {}",
        ref1 == ref2
    );

    let mut message = String::from("hi");
    let ref1 = &mut message;
    let ref2 = ref1; // MOVE tham chiếu khả biến: ref1 hết hiệu lực
    ref2.push('!');
    // println!("{ref1}");
    //     ⛔ error[E0382]: borrow of moved value: `ref1`
    //        move occurs because `ref1` has type `&mut String`, which does not implement the `Copy` trait
    println!("[6] ref2 = {ref2}");

    // ── 7. Drop: ra khỏi scope → giải phóng (bổ sung) ───────────────
    {
        let _guard = Noisy("buffer A");
        let b = Noisy("buffer B");
        let _c = b; // move: chỉ drop MỘT lần (không double free)
        println!("[7] sắp ra khỏi scope...");
    } // ← compiler tự chèn drop() ở đây, theo thứ tự ngược
    println!("[7] đã ra khỏi scope");
}

#[allow(clippy::needless_pass_by_value)] // cố ý nhận String để minh họa move vào hàm
fn takes_and_gives_back(mut s: String) -> String {
    println!("[2] trong hàm: {s}");
    s.push_str(" world"); // s là chủ sở hữu (mut) → được sửa
    s // move ra ngoài
}

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    ok: bool,
}

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("[7] 🧹 drop {}", self.0);
    }
}
```

**Output:**
```
[1] s2 = hello
[1] num1 = 36, num2 = 36  (cả hai đều dùng được)
[2] trong hàm: hello
[2] s2 = hello world
[3] p1 = Point { x: 1, ok: true }, p2 = Point { x: 1, ok: true }  (p1.x = 1, p1.ok = true)
[4] item = 6, array1 vẫn nguyên: [5, 6, 7, 8]
[4] str_item = bar
[5] foo [5] bar → sau vòng lặp words vẫn dùng được: ["foo", "bar"]
[5] foo [5] bar 
[6] ref1 = hi, ref2 = hi, ref1 == ref2? true
[6] ref2 = hi!
[7] sắp ra khỏi scope...
[7] 🧹 drop buffer B
[7] 🧹 drop buffer A
[7] đã ra khỏi scope
```

### 🏋️ Bài tập
**Bài 1:** đoạn nào compile được?
```rust
// (a)
let a = [1, 2, 3]; let b = a; println!("{a:?} {b:?}");
// (b)
let v = vec![1, 2, 3]; let w = v; println!("{v:?} {w:?}");
// (c)
let t = (5, 'x', true); let u = t; println!("{t:?} {u:?}");
```
- **Lời giải:** (a) ✅, vì `[i32; 3]` là Copy. (b) ⛔ `E0382`, vì `Vec` là heap nên bị move. (c) ✅, vì tuple gồm toàn kiểu Copy.

**Bài 2 (embedded):** struct cấu hình UART `struct UartConfig { baud: u32, parity: bool, stop_bits: u8 }`. Hàm `fn apply(cfg: UartConfig)` được gọi nhiều lần với cùng `cfg`. Làm sao để không bị lỗi move?
- **Lời giải:** thêm `#[derive(Clone, Copy)]` (các field đều là Copy), hoặc đổi hàm thành `fn apply(cfg: &UartConfig)`. Struct cấu hình nhỏ chỉ gồm số và bool thì **Copy là hợp lý**, giống truyền struct theo giá trị trong C.

**Bài 3:** có `let names = [String::from("a"), String::from("b")];`. Lấy phần tử đầu sao cho `names` vẫn dùng được sau đó.
- **Lời giải:** `let first = &names[0];` (mượn) hoặc `let first = names[0].clone();` (bản sao riêng).

### ❓ Quiz
**Câu 1.** `let n2 = n1;` với `n1: i32`: chuyện gì xảy ra?
A. Move  B. Copy

**Câu 2.** Vì sao `String` không implement `Copy`?
A. Quên implement  B. Copy chỉ chép stack → 2 biến trỏ cùng heap → double free

**Câu 3.** `let x = array_of_strings[0];` báo lỗi gì?
A. `E0382`  B. `E0508 cannot move out of ... a non-copy array`

**Câu 4.** Sau `for s in words { }` (words là `[String; 3]`), `words` thế nào?
A. Vẫn dùng được  B. Bị tiêu thụ, dùng nữa thì lỗi `E0382`

**Câu 5.** `let r2 = r1;` với `r1: &mut String`?
A. Copy  B. Move

**Câu 6.** Struct `{ id: u32, name: String }` có `derive(Copy)` được không?
A. Được  B. Không: `E0204`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `i32` implement Copy |
| 2 | **B** | Phải `.clone()` tường minh để deep copy |
| 3 | **B** | Phải mượn `&array[0]` hoặc `.clone()` |
| 4 | **B** | Dùng `for s in &words` để chỉ mượn |
| 5 | **B** | Đảm bảo chỉ có một người ghi |
| 6 | **B** | Có field `String` không phải Copy |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Ownership | Mỗi giá trị **một chủ** · chủ ra khỏi scope → **drop** tự động · không `free`/`delete` |
| Move | Kiểu heap / không Copy: gán, truyền hàm, return đều **chuyển quyền**, chủ cũ vô hiệu |
| Copy | Kiểu stack đơn giản và kiểu ghép từ chúng: **sao chép**, cả hai đều dùng được |
| Clone | Deep copy **tường minh** `.clone()` |
| Index mảng không Copy | `E0508` → mượn `&arr[i]` |
| `for` | `for x in arr` (tiêu thụ) · `for x in &arr` (mượn) · `for x in &mut arr` (mượn để sửa) |
| Tham chiếu | `&T` **Copy** (nhiều người đọc) · `&mut T` **Move** (một người ghi) |

> 🔑 **Ý quan trọng nhất:** Move là cách Rust chặn **double free** và **use-after-free** ngay lúc compile. Copy chỉ dành cho dữ liệu đủ đơn giản để chép mà không gây nguy hiểm.

---

## Bài 49: Call by value and Call by reference

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Phân biệt **call by value** và **call by reference** trong Rust, và liên hệ với ownership
- Tự viết `find_greatest_value_by_value` / `_by_reference` (bài tập của giảng viên)
- Hiểu **tham chiếu nhiều cấp** `&&i32`, `&&&i32` và cách `println!` tự dereference
- Biết **so sánh tham chiếu là so giá trị**, không phải so địa chỉ

### 1. Hai cách truyền tham số
| | Call by value | Call by reference |
|---|---|---|
| Truyền gì | **Giá trị** (copy, hoặc move nếu không Copy) | **Tham chiếu** `&x` / `&mut x` |
| Sửa trong hàm ảnh hưởng bản gốc? | ❌ Không (sửa bản copy) | `&`: chỉ đọc · `&mut`: ✅ **sửa được bản gốc** |
| Ownership | Copy: giữ nguyên · không Copy: **move vào hàm** | **Không** lấy quyền sở hữu, chỉ mượn |
| Chi phí | Copy toàn bộ dữ liệu vào stack frame của hàm | Chỉ một con trỏ (hoặc fat pointer) |
| C tương đương | `void f(struct S s)` | `void f(const S *s)` / `void f(S *s)` |

**Ví dụ trên slide:**
```rust
let arr = [10, 20, 30, 40, 50];
let max_value = find_greatest_value_by_value(arr);         // copy cả mảng vào hàm
let max_value = find_greatest_value_by_reference(&arr);    // chỉ truyền tham chiếu
```
```
Call by value                               Call by reference
 main()  [10|20|30|40|50]  arr               main()  [10|20|30|40|50]  arr ◄──┐
            │ copy                                                            │
 f()     [10|20|30|40|50]  arr (bản riêng)   f()     [ ptr | len=5 ] arr ────┘ (&[i32])
```

**Lời giải bài tập của giảng viên** (tìm giá trị lớn nhất):
```rust
fn find_greatest_value_by_value(arr: [i32; 5]) -> i32 {
    let mut max = arr[0];
    for n in arr { if n > max { max = n; } }
    max
}

fn find_greatest_value_by_reference(arr: &[i32]) -> i32 {   // slice: nhận mảng MỌI độ dài
    let mut max = arr[0];
    for &n in arr { if n > max { max = n; } }               // pattern &n → n: i32 (Bài 30)
    max
}
```
Thực tế: `arr.iter().max()` làm việc này trong một dòng (trả về `Option`, Bài 31).

> 📝 Đo thật: truyền `[i32; 5]` by value tốn **20 byte**, truyền `&[i32]` tốn **16 byte** (con trỏ + độ dài). Với mảng nhỏ thì gần như ngang nhau. Nhưng với **buffer 1 KB** trên MCU, call by value nghĩa là **copy 1024 byte lên stack** mỗi lần gọi hàm, rất dễ **tràn stack của task RTOS**.

**Sửa dữ liệu trong hàm** (đã chạy thử):
```rust
let mut data = [1, 2, 3];
zero_by_value(data);              // trong hàm: [0, 2, 3] · bên ngoài vẫn [1, 2, 3]
zero_by_mut_reference(&mut data); // bên ngoài thành [0, 2, 3]
```

**Với `String` (không Copy):** call by value thì **move** vào hàm:
```rust
print_len_by_ref(&s);   // mượn → s vẫn dùng được
consume(s);             // move → hàm thành chủ, drop khi hàm kết thúc
println!("{s}");        // ⛔ error[E0382]: borrow of moved value: `s`
```

> 💡 **Quy tắc chọn kiểu tham số** (bổ sung):
> | Hàm cần | Kiểu tham số |
> |---|---|
> | Chỉ đọc | `&T` (`&str`, `&[T]`) |
> | Sửa dữ liệu của người gọi | `&mut T` |
> | Giữ lại / tiêu thụ dữ liệu | `T` (nhận quyền sở hữu) |
> | Kiểu nhỏ, là Copy (`u32`, `bool`, struct cấu hình nhỏ) | `T` |

### 2. Tham chiếu tới tham chiếu
```rust
let a = 42;
let ref1 = &a;      // &i32
let ref2 = &ref1;   // &&i32
let ref3 = &ref2;   // &&&i32
```
```
ref3 ──► ref2 ──► ref1 ──► a = 42
&&&i32   &&i32    &i32     i32
```
- `println!("{ref3}")` in ra **42**: `println!` tự dereference mọi cấp.
- Dereference tường minh: `*ref1`, `**ref2`, `***ref3`, tất cả đều bằng 42.
- Muốn xem **địa chỉ** thì dùng `{:p}` (Bài 28).

🆚 Giống con trỏ nhiều cấp `int **pp` của C, nhưng **không bao giờ NULL hay treo**.

### 3. So sánh tham chiếu: so GIÁ TRỊ
```rust
let x = 42; let x_ref = &x;    // &i32
let y = 42; let y_ref = &y;    // &i32
if x_ref == y_ref { }          // ✅ true: so 42 == 42, KHÔNG so địa chỉ
                               // ≡ if *x_ref == *y_ref
```
Áp dụng cho mọi toán tử so sánh `== != < > <= >=`.

> ⚠️ **Khác C!** Trong C, `if (px == py)` so **địa chỉ**. Trong Rust, `x_ref == y_ref` so **giá trị**. Muốn so địa chỉ phải viết rõ `std::ptr::eq(x_ref, y_ref)` (bổ sung; đã chạy thử → `false` vì `x`, `y` là 2 biến khác nhau).

**Hai vế phải cùng số cấp tham chiếu:**
```rust
let x_ref_2 = &x_ref;          // &&i32
if x_ref == x_ref_2 { }
// ⛔ error[E0277]: can't compare `{integer}` with `&{integer}`
//    help: consider dereferencing here
if x_ref == *x_ref_2 { }       // ✅ &i32 == &i32
```

### 4. 💻 Code đầy đủ
📄 [projects/s09_49_call_by_value_reference/src/main.rs](../projects/s09_49_call_by_value_reference/src/main.rs) · chạy: `cargo run -q -p s09_49_call_by_value_reference`

```rust
//! Section 9 - Bài 49: Call by value and Call by reference
//! Chạy: cargo run -q -p s09_49_call_by_value_reference
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Call by value vs call by reference (ví dụ trên slide) ────
    let arr = [10, 20, 30, 40, 50];

    // Call by value: CẢ MẢNG được copy vào tham số (mảng i32 là Copy)
    let max_value = find_greatest_value_by_value(arr);
    println!("[1] Maximum value by value: {max_value}");

    // Call by reference: chỉ truyền tham chiếu (fat pointer 16 byte), không copy dữ liệu
    let max_value = find_greatest_value_by_reference(&arr);
    println!("[1] Maximum value by reference: {max_value}");
    println!("[1] arr sau 2 lời gọi: {arr:?}  (không đổi)");
    println!(
        "[1] Kích thước truyền vào: by value = {} byte, by reference = {} byte",
        size_of::<[i32; 5]>(),
        size_of::<&[i32]>()
    );

    // ── 2. Sửa trong hàm: by value KHÔNG ảnh hưởng, &mut thì CÓ ──────
    let mut data = [1, 2, 3];
    zero_by_value(data);
    println!("[2] sau zero_by_value:     {data:?}");
    zero_by_mut_reference(&mut data);
    println!("[2] sau zero_by_mut_reference: {data:?}");

    // Với String (không Copy): by value = MOVE quyền sở hữu
    let s = String::from("firmware v1");
    print_len_by_ref(&s); // mượn
    println!("[2] s vẫn dùng được: {s}");
    consume(s); // move
    // println!("{s}");
    //     ⛔ error[E0382]: borrow of moved value: `s`

    // ── 3. Tham chiếu tới tham chiếu ────────────────────────────────
    let a = 42;
    let ref1 = &a; // &i32
    let ref2 = &ref1; // &&i32
    let ref3 = &ref2; // &&&i32
    println!("[3] {ref1} {ref2} {ref3}  (println! tự dereference mọi cấp)");
    println!("[3] {} {} {}", *ref1, **ref2, ***ref3); // dereference tường minh
    println!(
        "[3] kiểu: {}, {}, {}",
        std::any::type_name_of_val(&ref1),
        std::any::type_name_of_val(&ref2),
        std::any::type_name_of_val(&ref3)
    );
    println!("[3] địa chỉ a = {:p}, ref2 trỏ tới ref1 ở {:p}", ref1, ref2);

    // ── 4. So sánh tham chiếu: so GIÁ TRỊ, không so địa chỉ ─────────
    let x = 42;
    let x_ref = &x;
    let y = 42;
    let y_ref = &y;
    if x_ref == y_ref {
        // = *x_ref == *y_ref → 42 == 42
        println!("[4] values are the same");
    }
    println!(
        "[4] cùng địa chỉ? std::ptr::eq = {}",
        std::ptr::eq(x_ref, y_ref)
    ); // muốn so địa chỉ thì phải nói rõ

    let x_ref_2 = &x_ref; // &&i32
    // if x_ref == x_ref_2 { }
    //     ⛔ error[E0277]: can't compare `{integer}` with `&{integer}`
    if x_ref == *x_ref_2 {
        // &i32 == &i32 ✅
        println!("[4] x_ref == *x_ref_2");
    }
}

/// Nhận NGUYÊN MẢNG (bản copy) — bài tập của giảng viên
fn find_greatest_value_by_value(arr: [i32; 5]) -> i32 {
    let mut max = arr[0];
    for n in arr {
        if n > max {
            max = n;
        }
    }
    max
}

/// Nhận THAM CHIẾU tới mảng (slice) — dùng được cho mảng mọi độ dài
fn find_greatest_value_by_reference(arr: &[i32]) -> i32 {
    let mut max = arr[0];
    for &n in arr {
        // pattern &n: lấy luôn giá trị i32 (Bài 30)
        if n > max {
            max = n;
        }
    }
    max
}

fn zero_by_value(mut arr: [i32; 3]) {
    arr[0] = 0; // sửa BẢN COPY
    println!("[2]   trong zero_by_value: {arr:?}");
}

fn zero_by_mut_reference(arr: &mut [i32]) {
    arr[0] = 0; // sửa MẢNG GỐC qua tham chiếu
}

fn print_len_by_ref(s: &str) {
    println!("[2] độ dài (mượn): {}", s.len());
}

#[allow(clippy::needless_pass_by_value)] // cố ý nhận String để minh họa move
fn consume(s: String) {
    println!("[2] consume nhận quyền sở hữu: {s} → drop khi hàm kết thúc");
}
```

**Output** (địa chỉ `{:p}` khác nhau ở mỗi lần chạy):
```
[1] Maximum value by value: 50
[1] Maximum value by reference: 50
[1] arr sau 2 lời gọi: [10, 20, 30, 40, 50]  (không đổi)
[1] Kích thước truyền vào: by value = 20 byte, by reference = 16 byte
[2]   trong zero_by_value: [0, 2, 3]
[2] sau zero_by_value:     [1, 2, 3]
[2] sau zero_by_mut_reference: [0, 2, 3]
[2] độ dài (mượn): 11
[2] s vẫn dùng được: firmware v1
[2] consume nhận quyền sở hữu: firmware v1 → drop khi hàm kết thúc
[3] 42 42 42  (println! tự dereference mọi cấp)
[3] 42 42 42
[3] kiểu: &i32, &&i32, &&&i32
[3] địa chỉ a = 0xc14b9ff76c, ref2 trỏ tới ref1 ở 0xc14b9ff770
[4] values are the same
[4] cùng địa chỉ? std::ptr::eq = false
[4] x_ref == *x_ref_2
```

### 🏋️ Bài tập
**Bài 1:** viết `fn double_all(arr: &mut [i32])` nhân đôi mọi phần tử tại chỗ. Gọi với `[1, 2, 3]` → `[2, 4, 6]`.
- **Lời giải:**
  ```rust
  fn double_all(arr: &mut [i32]) {
      for x in arr.iter_mut() { *x *= 2; }   // hoặc: for x in arr { *x *= 2; }
  }
  let mut a = [1, 2, 3];
  double_all(&mut a);   // [2, 4, 6]
  ```

**Bài 2 (embedded):** hàm tính checksum cho frame UART `[u8; 256]`. Nên khai báo `fn checksum(frame: [u8; 256]) -> u8` hay `fn checksum(frame: &[u8]) -> u8`? Viết hàm (tổng các byte, quay vòng).
- **Lời giải:** dùng `&[u8]`: không copy 256 byte lên stack, và nhận được frame **mọi độ dài**.
  ```rust
  fn checksum(frame: &[u8]) -> u8 {
      let mut sum: u8 = 0;
      for &b in frame { sum = sum.wrapping_add(b); }   // wrapping: cố ý quay vòng (Bài 19)
      sum
  }
  ```

### ❓ Quiz
**Câu 1.** `fn f(mut a: [i32; 3]) { a[0] = 9; }`. Sau `f(arr)`, `arr[0]` có thành 9 không?
A. Có  B. Không, vì hàm sửa bản copy

**Câu 2.** `let r = &&&5; println!("{r}");` in ra gì?
A. Địa chỉ  B. `5`

**Câu 3.** `x_ref == y_ref` (hai `&i32` trỏ tới 2 biến khác nhau cùng giá trị 42)?
A. `false` vì khác địa chỉ  B. `true` vì so giá trị

**Câu 4.** `let a: &i32 = &1; let b: &&i32 = &a; a == b`?
A. `true`  B. Lỗi `E0277` vì khác số cấp tham chiếu

**Câu 5.** Muốn hàm **sửa được** mảng của người gọi thì tham số kiểu gì?
A. `[i32; N]`  B. `&[i32]`  C. `&mut [i32]`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Call by value (mảng i32 là Copy) |
| 2 | **B** | `println!` tự dereference |
| 3 | **B** | Khác C! Muốn so địa chỉ dùng `std::ptr::eq` |
| 4 | **B** | Viết `a == *b` |
| 5 | **C** | `&[i32]` chỉ đọc được |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Call by value | Truyền bản copy (hoặc **move** nếu không Copy), sửa trong hàm không ảnh hưởng người gọi |
| Call by reference | `&x` (đọc) / `&mut x` (sửa bản gốc) · không lấy quyền sở hữu · tiết kiệm stack |
| Chọn tham số | Đọc: `&T` · sửa: `&mut T` · giữ/tiêu thụ: `T` · kiểu nhỏ Copy: `T` |
| Tham chiếu nhiều cấp | `&&i32`, `&&&i32`... · `println!` tự dereference · `{:p}` để xem địa chỉ |
| So sánh tham chiếu | So **giá trị**, không so địa chỉ · cùng số cấp · so địa chỉ: `std::ptr::eq` |

> 🔑 **Ý quan trọng nhất:** trong Rust, "truyền tham chiếu" luôn đi kèm **quy tắc mượn**: `&` nhiều người đọc, `&mut` một người ghi. Nhờ vậy có được tốc độ của con trỏ C mà không có rủi ro.

---

## 🏁 Tổng kết Section 9: Ownership

| Chủ đề | Nhớ gì |
|---|---|
| Quy tắc | Mỗi giá trị **một owner** · owner ra khỏi scope → **drop** (compiler tự chèn) · `Rc`/`Arc` là ngoại lệ (nhiều owner) |
| Move | Kiểu heap / không Copy (`String`, `Vec`, `[String; N]`): gán, truyền, return đều chuyển quyền · chủ cũ dùng → `E0382` |
| Copy | `i32`, `bool`, `char`, `f64`, mảng/tuple/struct toàn Copy · `#[derive(Clone, Copy)]` · struct có `String` không Copy được (`E0204`) |
| Clone | Deep copy tường minh, nhìn thấy chi phí |
| Mảng không Copy | `arr[i]` → `E0508` · dùng `&arr[i]` · `for x in arr` tiêu thụ, `for x in &arr` mượn |
| Tham chiếu | `&T` Copy · `&mut T` Move · so sánh tham chiếu = so giá trị |
| Truyền tham số | Value (copy/move) vs reference (`&` / `&mut`) · đọc thì `&T`, sửa thì `&mut T`, giữ thì `T` |
| So với C | Double free, use-after-free, leak do quên `free` → **không thể xảy ra** trong safe Rust |

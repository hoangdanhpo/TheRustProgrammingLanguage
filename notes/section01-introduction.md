# Section 1: Introduction

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 1 | Introduction | — | — |
| 2 | What does Rust's memory safety mean? Part-1 | [Bài 2](#bài-2-what-does-rusts-memory-safety-mean-part-1) | [s01_02_memory_safety](../projects/s01_02_memory_safety/src/main.rs) |
| 3 | Course repository | [Bài 3](#bài-3-course-repository) | — |
| 4 | Create, Build, Run a Rust program | [Bài 4](#bài-4-create-build-run-a-rust-program) | [s01_04_hello_world](../projects/s01_04_hello_world/src/main.rs) |

---

## Bài 2: What does Rust's memory safety mean? Part-1

> 🧪 **Code mẫu cho từng lỗi** (C lỗi → Rust bị chặn → Rust đúng), chạy: `cargo run -p s01_02_memory_safety -- <số>`
>
> | # | Lỗi | File |
> |---|---|---|
> | 1 | Null pointer | [e1_null_pointer.rs](../projects/s01_02_memory_safety/src/e1_null_pointer.rs) |
> | 2 | Use after free | [e2_use_after_free.rs](../projects/s01_02_memory_safety/src/e2_use_after_free.rs) |
> | 3 | Dangling pointer | [e3_dangling_pointer.rs](../projects/s01_02_memory_safety/src/e3_dangling_pointer.rs) |
> | 4 | Double free | [e4_double_free.rs](../projects/s01_02_memory_safety/src/e4_double_free.rs) |
> | 5 | Buffer overflow | [e5_buffer_overflow.rs](../projects/s01_02_memory_safety/src/e5_buffer_overflow.rs) |
> | 6 | Memory leak | [e6_memory_leak.rs](../projects/s01_02_memory_safety/src/e6_memory_leak.rs) |
> | 7 | Data race | [e7_data_race.rs](../projects/s01_02_memory_safety/src/e7_data_race.rs) |
> | 8 | Uninitialized memory | [e8_uninitialized.rs](../projects/s01_02_memory_safety/src/e8_uninitialized.rs) |
> | 9 | Type confusion | [e9_type_confusion.rs](../projects/s01_02_memory_safety/src/e9_type_confusion.rs) |


**Ý chính:** *"You cannot write code in a way that introduces memory-related errors."*
Trong **safe Rust**, code có lỗi bộ nhớ sẽ **không compile được**.
Rust chuyển trách nhiệm giữ an toàn bộ nhớ từ **lập trình viên** sang **compiler**.

---

### 1. Nhắc lại thuật ngữ C/C++

| Thuật ngữ | Định nghĩa ngắn |
|---|---|
| **Stack** | Vùng nhớ của biến cục bộ. Tự cấp phát khi vào hàm, tự thu hồi khi ra khỏi hàm. Nhanh, kích thước nhỏ. |
| **Heap** | Vùng nhớ cấp phát động lúc chạy (`malloc`/`new`). **Phải tự giải phóng** (`free`/`delete`). |
| **Raw pointer** (con trỏ thô) | Con trỏ thường của C: `int *p`. Chỉ là một địa chỉ, không biết vùng nhớ đó còn hợp lệ hay không. |
| **Dereference** | Truy cập giá trị qua con trỏ: `*p`. |
| **Undefined Behavior (UB)** | Hành vi không xác định: chương trình có thể chạy đúng, sai, crash, hoặc bị khai thác bảo mật. Nguy hiểm nhất vì *lúc test có thể vẫn chạy đúng*. |
| **Destructor** | Hàm của class C++ (`~MyClass()`) **tự động chạy** khi đối tượng hết vòng đời (ra khỏi scope). |
| **RAII** (Resource Acquisition Is Initialization) | Kỹ thuật C++: gắn tài nguyên (bộ nhớ, file, mutex) vào một đối tượng. Constructor xin tài nguyên, **destructor tự trả**. Không cần nhớ gọi `free`. |
| **Smart pointer** | Một đối tượng *bọc* raw pointer và áp dụng RAII: khi smart pointer bị hủy thì nó tự `delete` vùng nhớ. |
| ↳ `std::unique_ptr` | Smart pointer **sở hữu độc quyền**: chỉ 1 chủ, **không copy được**, chỉ **chuyển (move)** được. |
| ↳ `std::shared_ptr` | Smart pointer **sở hữu chung**: đếm số người dùng (reference count). Về 0 thì tự giải phóng. |
| ↳ `std::weak_ptr` | Tham chiếu "yếu" tới `shared_ptr`, không tăng bộ đếm. Dùng để phá vòng tham chiếu. |
| **Move semantics** (`std::move`) | Chuyển quyền sở hữu từ biến này sang biến khác thay vì copy. |
| **Data race** | Nhiều thread cùng truy cập một dữ liệu, ít nhất 1 thread **ghi**, và không có đồng bộ (mutex...). |

> **Tương ứng sang Rust:** `unique_ptr` ≈ `Box<T>` · `shared_ptr` ≈ `Rc<T>` / `Arc<T>` · `weak_ptr` ≈ `Weak<T>` · destructor ≈ trait `Drop`

---

### 2. Mô hình tổng quát: C → C++ → Rust

```
   C                      C++                         Rust
┌──────────────┐     ┌───────────────────┐     ┌────────────────────────┐
│ Lập trình    │     │ Thư viện hỗ trợ:  │     │ Compiler BẮT BUỘC:     │
│ viên tự nhớ: │ ──► │ RAII, smart ptr,  │ ──► │ Ownership + Borrowing  │
│ free, check  │     │ std::optional...  │     │ + Lifetimes            │
│ NULL, length │     │                   │     │                        │
└──────────────┘     └───────────────────┘     └────────────────────────┘
  "Hãy cẩn thận"      "Có công cụ tốt,          "Sai quy tắc thì
                       nhưng dùng hay không      không compile được"
                       là tùy bạn"
```

**Ý tưởng cốt lõi:** Rust **không phát minh lại từ đầu**. Rust lấy các *best practice* của C++ (RAII, unique_ptr, move, mutex...) và biến chúng thành **quy tắc mặc định, được compiler kiểm tra**. Trong safe Rust không thể "lách" chúng.

---

### 3. Ba trụ cột của Rust

```
             ┌─────────────────────────────────────────┐
             │   OWNERSHIP (quyền sở hữu)              │
             │   Mỗi giá trị có ĐÚNG 1 owner.          │
  owner ───► │   Owner ra khỏi scope → tự drop (free). │
             └───────────────┬─────────────────────────┘
                             │ cho người khác "mượn"
             ┌───────────────▼─────────────────────────┐
             │   BORROWING RULES (quy tắc mượn)        │
             │   Tại 1 thời điểm, CHỈ được 1 trong 2:  │
             │    • nhiều &T     (nhiều người ĐỌC)     │
             │    • một  &mut T  (một người GHI)       │
             └───────────────┬─────────────────────────┘
                             │ mượn bao lâu?
             ┌───────────────▼─────────────────────────┐
             │   LIFETIMES (vòng đời)                  │
             │   Reference KHÔNG được sống lâu hơn     │
             │   dữ liệu mà nó trỏ tới.                │
             └─────────────────────────────────────────┘
```

| Trụ cột | Giải quyết | Giống trong C++ |
|---|---|---|
| **Ownership** | Double free, memory leak, use after free | `unique_ptr` + RAII, nhưng **bắt buộc** cho mọi giá trị |
| **Borrowing rules** | Data race, dangling pointer | Ý tưởng "nhiều reader *hoặc* 1 writer" của read-write lock, nhưng kiểm tra **lúc compile** |
| **Lifetimes** | Dangling reference | C++ **không có** cơ chế tương đương |

---

### 4. Từng lỗi: C/C++ bị gì → C/C++ fix ra sao → Rust giải quyết thế nào

#### 4.1 Null pointer dereference
- ❌ **C/C++:** Con trỏ nào cũng có thể là `NULL`. Đọc `*p` khi `p == NULL` thì crash (trên MCU có thể là HardFault).
- 🔧 **Cách fix của C/C++:** luôn `if (p != NULL)`. C++ có reference `&` và `std::optional`.
  ⚠️ *Hạn chế:* quên check thì compiler vẫn cho qua; `*opt` khi optional rỗng vẫn là UB.
- ✅ **Rust:** **không có NULL**. Reference luôn hợp lệ. Giá trị "có thể không có" phải dùng `Option<T>` (`Some(v)` / `None`), và compiler **bắt** xử lý cả hai trường hợp.

<details>
<summary>🧪 <b>Code mẫu: e1_null_pointer.rs</b> (bấm để mở) · chạy: <code>cargo run -p s01_02_memory_safety -- 1</code></summary>

> Nguồn: [e1_null_pointer.rs](../projects/s01_02_memory_safety/src/e1_null_pointer.rs)

```rust
/// Trả về vị trí của `target`, hoặc `None` nếu không có.
/// Nhìn kiểu trả về là biết ngay: hàm này CÓ THỂ không có kết quả.
fn find(arr: &[i32], target: i32) -> Option<usize> {
    for (i, &value) in arr.iter().enumerate() {
        if value == target {
            return Some(i);
        }
    }
    None
}

pub fn run() {
    let arr = [10, 20, 30, 40, 50];

    // ⛔ Không dùng thẳng Option như một con số được:
    // let pos = find(&arr, 30);
    // let next = pos + 1;
    //     error[E0369]: cannot add `{integer}` to `Option<usize>`

    // ⛔ Không có reference "rỗng": biến phải được gán trước khi dùng
    // let r: &i32;
    // println!("{}", *r);
    //     error[E0381]: used binding `r` isn't initialized

    // ✅ Cách 1: match — xử lý đầy đủ cả 2 trường hợp
    for target in [30, 99] {
        match find(&arr, target) {
            Some(i) => println!("[match]     tìm thấy {target} ở vị trí {i}"),
            None => println!("[match]     không có {target} trong mảng"),
        }
    }

    // ✅ Cách 2: if let — chỉ quan tâm khi có giá trị
    if let Some(i) = find(&arr, 50) {
        println!("[if let]    50 ở vị trí {i}");
    }

    // ✅ Cách 3: dùng giá trị mặc định khi không có
    let pos = find(&arr, 99).unwrap_or(999);
    println!("[unwrap_or] vị trí của 99 = {pos} (999 là giá trị mặc định khi không tìm thấy)");
}
```

</details>

#### 4.2 Use after free & 4.3 Dangling pointer
Đây là ví dụ C trong bài:
```c
int* original_ptr = (int*)malloc(sizeof(int));
*original_ptr = 42;
int* copied_ptr = original_ptr;   // copy con trỏ
free_memory(original_ptr);        // free (có thể gán original_ptr = NULL)
use_pointer(copied_ptr);          // 💥 UB: copied_ptr vẫn trỏ vào vùng nhớ đã free
```
```
Trước free:                         Sau free:
original_ptr ──┐                    original_ptr ──► NULL
               ├──► [ 42 ] heap     copied_ptr   ──► [ ??? ]  ← DANGLING!
copied_ptr   ──┘                                     (vùng nhớ đã trả lại)
```
- ❌ **C/C++:** Nhiều con trỏ cùng trỏ một vùng nhớ, không ai biết vùng nhớ đã bị free.
- 🔧 **Cách fix của C/C++:** gán `NULL` sau `free`. **Nhưng chỉ NULL được 1 bản copy**, còn `copied_ptr` vẫn treo, như ví dụ trên.
  C++ dùng `unique_ptr`, nhưng vẫn lấy được raw pointer/reference (`.get()`, `*ptr`), và những cái đó vẫn có thể treo.
- ✅ **Rust:** **Borrow checker** theo dõi ai đang mượn dữ liệu. Không thể giải phóng khi còn người đang mượn:
  ```rust
  let original_ptr = Box::new(42);
  let copied_ptr = &original_ptr;   // mượn
  drop(original_ptr);               // ❌ E0505: cannot move out of `original_ptr` because it is borrowed
  println!("{}", copied_ptr);
  ```
  **Lifetimes** đảm bảo reference không sống lâu hơn dữ liệu, nên cũng không thể trả về reference tới biến cục bộ.

> 💡 Mẹo C: `void free_memory(int *p) { free(p); p = NULL; }` chỉ NULL **bản copy cục bộ** của `p`. Muốn NULL biến của caller phải truyền `int **p`.

<details>
<summary>🧪 <b>Code mẫu: e2_use_after_free.rs</b> (bấm để mở) · chạy: <code>cargo run -p s01_02_memory_safety -- 2</code></summary>

> Nguồn: [e2_use_after_free.rs](../projects/s01_02_memory_safety/src/e2_use_after_free.rs)

```rust
/// Hàm nhận QUYỀN SỞ HỮU `s`. Khi hàm kết thúc, `s` bị giải phóng.
fn consume(s: String) {
    println!("[consume] nhận \"{s}\" rồi giải phóng nó khi hàm kết thúc");
}

/// Hàm chỉ MƯỢN `s` (dấu &), không giải phóng nó.
fn borrow(s: &str) {
    println!("[borrow]  chỉ mượn \"{s}\", chủ vẫn giữ nguyên");
}

pub fn run() {
    let name = String::from("Danh"); // cấp phát trên heap

    // ⛔ Dùng sau khi giải phóng:
    // drop(name);              // giải phóng (giống free)
    // println!("{name}");
    //     error[E0382]: borrow of moved value: `name`

    // ✅ Chỉ cho mượn → dùng tiếp thoải mái
    borrow(&name);
    borrow(&name);

    // ✅ Chuyển quyền sở hữu vào hàm → sau đó `name` không còn dùng được
    consume(name);
    // println!("{name}");      // ⛔ E0382: `name` đã chuyển (move) vào consume()

    println!("[run]     compiler đảm bảo không ai dùng `name` sau khi nó bị free");
}
```

</details>

<details>
<summary>🧪 <b>Code mẫu: e3_dangling_pointer.rs</b> (bấm để mở) · chạy: <code>cargo run -p s01_02_memory_safety -- 3</code></summary>

> Nguồn: [e3_dangling_pointer.rs](../projects/s01_02_memory_safety/src/e3_dangling_pointer.rs)

```rust
/// ✅ Muốn trả dữ liệu tạo trong hàm ra ngoài → trả về chính giá trị (chuyển quyền sở hữu),
/// KHÔNG trả về reference tới biến cục bộ.
#[allow(clippy::let_and_return)] // cố ý tách `let` ra để thấy rõ biến cục bộ được trả về
fn make_greeting() -> String {
    let s = String::from("Xin chào");
    s // chuyển quyền sở hữu ra ngoài, không bị free
}

pub fn run() {
    // --- Ví dụ 1: giải phóng khi đang bị mượn (slide) ---
    let original_ptr = Box::new(42);
    let copied_ptr = &original_ptr;
    // drop(original_ptr);
    // println!("{copied_ptr}");
    //     error[E0505]: cannot move out of `original_ptr` because it is borrowed
    println!("[box]      copied_ptr = {copied_ptr}");

    // --- Ví dụ 2: reference sống lâu hơn dữ liệu (LIFETIMES) ---
    // let r;
    // {
    //     let x = 5;
    //     r = &x;
    // }                        // x bị giải phóng ở đây
    // println!("{r}");         // r trỏ vào x đã chết
    //     error[E0597]: `x` does not live long enough
    let x = 5;
    let r = &x; // ✅ x sống lâu hơn r
    println!("[lifetime] r = {r}");

    // --- Ví dụ 3: Vec cấp phát lại bộ nhớ (giống C++ ở trên) ---
    let mut v = vec![1, 2, 3];
    // let first = &v[0];
    // v.push(4);               // có thể cấp phát lại → first sẽ treo
    // println!("{first}");
    //     error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
    v.push(4);
    let first = &v[0]; // ✅ mượn SAU khi đã thay đổi xong
    println!("[vec]      first = {first}, v = {v:?}");

    // --- Ví dụ 4: trả về giá trị thay vì reference tới biến cục bộ ---
    let g = make_greeting();
    println!("[return]   {g}");
}
```

</details>

#### 4.4 Double free
- ❌ **C/C++:** `free(p)` hai lần (thường do 2 chỗ cùng nghĩ mình là chủ) làm hỏng heap allocator.
- 🔧 **Cách fix của C/C++:** gán `NULL` sau free (`free(NULL)` không làm gì); C++ `unique_ptr` cấm copy nên chỉ 1 chủ.
  ⚠️ *Hạn chế:* sau `std::move(a)`, `a` vẫn dùng được (lúc này nó là `nullptr`), nên lại quay về lỗi null.
- ✅ **Rust:** **Ownership**: 1 giá trị có đúng 1 owner. Khi gán `let b = a;` thì quyền sở hữu **chuyển (move)** sang `b`, và **dùng lại `a` là lỗi compile**. Chỉ owner cuối cùng drop, **đúng 1 lần**.

<details>
<summary>🧪 <b>Code mẫu: e4_double_free.rs</b> (bấm để mở) · chạy: <code>cargo run -p s01_02_memory_safety -- 4</code></summary>

> Nguồn: [e4_double_free.rs](../projects/s01_02_memory_safety/src/e4_double_free.rs)

```rust
use std::rc::Rc;

/// Một "buffer" giả lập, in ra khi được cấp phát / giải phóng để ta quan sát.
struct Buffer {
    name: String,
}

impl Buffer {
    fn new(name: &str) -> Buffer {
        println!("  📦 cấp phát {name}");
        Buffer {
            name: name.to_string(),
        }
    }
}

/// `Drop` giống destructor C++: tự chạy khi owner ra khỏi scope.
impl Drop for Buffer {
    fn drop(&mut self) {
        println!("  🗑️  giải phóng {}", self.name);
    }
}

/// `Clone` = copy sâu: tạo một vùng nhớ MỚI, độc lập.
impl Clone for Buffer {
    fn clone(&self) -> Buffer {
        Buffer::new(&format!("{} (bản copy)", self.name))
    }
}

pub fn run() {
    // --- Ví dụ 1: MOVE — chuyển quyền sở hữu ---
    println!("[move] let b = a;");
    {
        let a = Buffer::new("A");
        let b = a; // quyền sở hữu chuyển từ a sang b, KHÔNG copy dữ liệu

        // drop(a);
        //     error[E0382]: use of moved value: `a`
        // drop(b);
        // drop(b);
        //     error[E0382]: use of moved value: `b`   (free 2 lần cũng bị chặn)

        println!("  đang dùng {}", b.name);
    } // ← chỉ b là owner → giải phóng ĐÚNG 1 LẦN
    println!();

    // --- Ví dụ 2: CLONE — muốn 2 bản thật sự thì copy sâu ---
    println!("[clone] let b = a.clone();");
    {
        let a = Buffer::new("B");
        let b = a.clone(); // 2 vùng nhớ riêng biệt → 2 owner riêng
        println!("  có {} và {}", a.name, b.name);
    } // ← mỗi bản được giải phóng 1 lần (thứ tự ngược với lúc tạo)
    println!();

    // --- Ví dụ 3: Rc — nhiều chủ cùng chia sẻ 1 vùng nhớ (≈ shared_ptr) ---
    println!("[rc] nhiều owner dùng chung");
    {
        let a = Rc::new(Buffer::new("C"));
        println!("  số owner = {}", Rc::strong_count(&a));
        {
            let b = Rc::clone(&a); // KHÔNG copy dữ liệu, chỉ tăng bộ đếm
            println!("  số owner = {} (thêm b)", Rc::strong_count(&b));
        } // b hết scope → bộ đếm giảm, chưa giải phóng
        println!("  số owner = {} (b đã hết scope)", Rc::strong_count(&a));
    } // ← bộ đếm về 0 → giải phóng ĐÚNG 1 LẦN
}
```

</details>

#### 4.5 Buffer overflow
- ❌ **C/C++:** `arr[10]` trên mảng 5 phần tử vẫn chạy, ghi đè lên vùng nhớ khác (stack, biến khác...).
- 🔧 **Cách fix của C/C++:** tự kiểm tra độ dài, dùng `strncpy`/`snprintf`; C++ dùng `std::array`, `vector::at()`.
  ⚠️ *Hạn chế:* `operator[]` vẫn không kiểm tra.
- ✅ **Rust:** mảng/slice **luôn mang theo độ dài**. Truy cập ngoài phạm vi thì **panic** (dừng chương trình có kiểm soát) thay vì âm thầm ghi đè bộ nhớ. Nên dùng iterator (`for x in arr`) để không phải dùng index.
  *(Lưu ý: kiểm tra này diễn ra **lúc chạy**, không phải lúc compile. Sẽ học ở bài sau.)*

<details>
<summary>🧪 <b>Code mẫu: e5_buffer_overflow.rs</b> (bấm để mở) · chạy: <code>cargo run -p s01_02_memory_safety -- 5</code></summary>

> Nguồn: [e5_buffer_overflow.rs](../projects/s01_02_memory_safety/src/e5_buffer_overflow.rs)

```rust
use std::hint::black_box;

/// Slice `&[i32]` = con trỏ + độ dài (fat pointer). Hàm luôn biết arr dài bao nhiêu,
/// khác với C phải truyền thêm tham số `len`.
fn sum(arr: &[i32]) -> i32 {
    let mut total = 0;
    for x in arr {
        // ✅ Dùng iterator: không cần index → không thể vượt ra ngoài
        total += x;
    }
    total
}

pub fn run() {
    let arr = [1, 2, 3, 4, 5];

    // ⛔ Index cố định, compiler biết trước là sai:
    // println!("{}", arr[10]);
    //     error: this operation will panic at runtime

    println!(
        "[len]      arr có {} phần tử, tổng = {}",
        arr.len(),
        sum(&arr)
    );

    // ✅ Cách an toàn: .get() trả về Option, không bao giờ panic
    let i = black_box(10); // black_box: giả lập giá trị chỉ biết lúc chạy
    match arr.get(i) {
        Some(v) => println!("[get]      arr[{i}] = {v}"),
        None => println!("[get]      arr[{i}] không tồn tại → None"),
    }

    // Index sai lúc chạy → PANIC. Ta "bắt" panic lại ở đây chỉ để quan sát.
    // (Thông báo "panicked at ... index out of bounds" bên dưới là CỐ Ý.)
    let result = std::panic::catch_unwind(|| arr[i]);
    if result.is_err() {
        println!("[panic]    arr[{i}] → chương trình dừng có kiểm soát, bộ nhớ không bị ghi đè");
    }

    // ✅ Chuỗi trong Rust tự quản lý độ dài, không có strcpy tràn buffer
    let mut s = String::with_capacity(8);
    s.push_str("chuoi dai hon 8 ky tu"); // tự cấp phát thêm khi cần
    println!("[string]   \"{s}\" (dài {} byte)", s.len());
}
```

</details>

#### 4.6 Memory leak (*mostly avoided*)
- ❌ **C/C++:** `malloc` mà quên `free`.
- 🔧 **Cách fix của C/C++:** dùng valgrind/sanitizer để dò; C++ dùng RAII/smart pointer.
- ✅ **Rust:** RAII là **mặc định**, nên owner ra khỏi scope là tự free.
  ⚠️ Rust **không cam kết 100%**: vẫn leak được nếu tạo vòng tham chiếu `Rc` (A trỏ B, B trỏ A), hoặc cố ý gọi `Box::leak`, `mem::forget`. Leak không gây UB nên Rust coi nó là "safe".

<details>
<summary>🧪 <b>Code mẫu: e6_memory_leak.rs</b> (bấm để mở) · chạy: <code>cargo run -p s01_02_memory_safety -- 6</code></summary>

> Nguồn: [e6_memory_leak.rs](../projects/s01_02_memory_safety/src/e6_memory_leak.rs)

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Res(&'static str);

impl Drop for Res {
    fn drop(&mut self) {
        println!("  🗑️  giải phóng {}", self.0);
    }
}

/// Return sớm vẫn giải phóng đúng — khác với ví dụ C ở trên.
fn handle(error: bool) {
    let _buf = Res("buf");
    if error {
        println!("  lỗi → return sớm");
        return; // ← _buf vẫn tự được giải phóng
    }
    println!("  xử lý xong");
}

/// Node có con trỏ MẠNH (Rc) tới node khác.
struct Node {
    name: &'static str,
    next: RefCell<Option<Rc<Node>>>, // RefCell: cho phép sửa bên trong Rc (học sau)
}

/// Node có con trỏ YẾU (Weak) tới node khác — không giữ node kia sống.
struct WeakNode {
    name: &'static str,
    next: RefCell<Option<Weak<WeakNode>>>,
}

impl Drop for Node {
    fn drop(&mut self) {
        println!("  🗑️  giải phóng Node {}", self.name);
    }
}

impl Drop for WeakNode {
    fn drop(&mut self) {
        println!("  🗑️  giải phóng WeakNode {}", self.name);
    }
}

pub fn run() {
    println!("[raii] return sớm:");
    handle(true);
    println!("[raii] chạy bình thường:");
    handle(false);

    // ⚠️ LEAK: A → B và B → A bằng Rc. Bộ đếm không bao giờ về 0.
    println!("\n[rc cycle] A ⇄ B bằng Rc (con trỏ mạnh):");
    {
        let a = Rc::new(Node {
            name: "A",
            next: RefCell::new(None),
        });
        let b = Rc::new(Node {
            name: "B",
            next: RefCell::new(None),
        });
        *a.next.borrow_mut() = Some(Rc::clone(&b));
        *b.next.borrow_mut() = Some(Rc::clone(&a));
        println!(
            "  số owner: A = {}, B = {}",
            Rc::strong_count(&a),
            Rc::strong_count(&b)
        );
    }
    println!("  → KHÔNG có dòng 'giải phóng' nào: A và B bị LEAK!");

    // ✅ Fix: một chiều dùng Weak (≈ std::weak_ptr), không tăng bộ đếm
    println!("\n[weak] B → A bằng Weak thay vì Rc:");
    {
        let a = Rc::new(WeakNode {
            name: "A",
            next: RefCell::new(None),
        });
        let b = Rc::new(WeakNode {
            name: "B",
            next: RefCell::new(None),
        });
        *b.next.borrow_mut() = Some(Rc::downgrade(&a)); // con trỏ yếu
        println!(
            "  số owner: A = {}, B = {}",
            Rc::strong_count(&a),
            Rc::strong_count(&b)
        );
    }
    println!("  → cả hai đều được giải phóng ✅");
}
```

</details>

#### 4.7 Data race
- ❌ **C/C++:** 2 thread (hoặc main loop + ISR trên MCU) cùng ghi một biến global, cho ra kết quả sai ngẫu nhiên và rất khó debug.
- 🔧 **Cách fix của C/C++:** `mutex`, `atomic`, tắt interrupt.
  ⚠️ *Hạn chế:* không có gì **bắt** bạn lock trước khi truy cập.
- ✅ **Rust:** Borrowing rules ("nhiều reader **hoặc** 1 writer") áp dụng cả giữa các thread. `Mutex<T>` **bọc luôn dữ liệu**, nên phải lock mới lấy được dữ liệu ra. Biến global mutable (`static mut`) chỉ dùng được trong `unsafe`.

<details>
<summary>🧪 <b>Code mẫu: e7_data_race.rs</b> (bấm để mở) · chạy: <code>cargo run -p s01_02_memory_safety -- 7</code></summary>

> Nguồn: [e7_data_race.rs](../projects/s01_02_memory_safety/src/e7_data_race.rs)

```rust
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

// ⛔ Biến global mutable như trong C:
// static mut COUNTER: u32 = 0;
// fn inc() { COUNTER += 1; }
//     error[E0133]: use of mutable static is unsafe and requires unsafe block

pub fn run() {
    // ⛔ Hai thread cùng ghi một biến không có bảo vệ:
    // let mut counter = 0;
    // thread::scope(|s| {
    //     s.spawn(|| counter += 1);
    //     s.spawn(|| counter += 1);
    // });
    //     error[E0499]: cannot borrow `counter` as mutable more than once at a time

    // ✅ Cách 1: Mutex — dữ liệu nằm BÊN TRONG mutex
    let counter = Mutex::new(0u32);
    thread::scope(|s| {
        // thread::scope: các thread chắc chắn kết thúc trước khi ra khỏi khối này
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..1000 {
                    let mut value = counter.lock().unwrap(); // lock → mới lấy được dữ liệu
                    *value += 1;
                } // ← hết scope → tự unlock (RAII), không thể quên unlock
            });
        }
    });
    println!("[mutex]  4 thread × 1000 = {}", counter.lock().unwrap());

    // ✅ Cách 2: Atomic — thao tác "đọc-cộng-ghi" không thể bị chen ngang
    let atomic = AtomicU32::new(0);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..1000 {
                    atomic.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!(
        "[atomic] 4 thread × 1000 = {}",
        atomic.load(Ordering::Relaxed)
    );
}
```

</details>

#### 4.8 Uninitialized memory access
- ❌ **C/C++:** `int x; printf("%d", x);` in ra giá trị rác.
- 🔧 **Cách fix của C/C++:** bật `-Wall`, luôn khởi tạo; C++ dùng constructor, `int x{};`.
- ✅ **Rust:** dùng biến chưa khởi tạo là **lỗi compile** (`E0381`).

<details>
<summary>🧪 <b>Code mẫu: e8_uninitialized.rs</b> (bấm để mở) · chạy: <code>cargo run -p s01_02_memory_safety -- 8</code></summary>

> Nguồn: [e8_uninitialized.rs](../projects/s01_02_memory_safety/src/e8_uninitialized.rs)

```rust
fn read_sensor() -> i32 {
    25
}

pub fn run() {
    let sensor_ok = std::env::args().count() < 100; // giả lập giá trị chỉ biết lúc chạy

    // ⛔ Chỉ gán trong 1 nhánh:
    // let x: i32;
    // if sensor_ok {
    //     x = read_sensor();
    // }
    // println!("{x}");
    //     error[E0381]: used binding `x` is possibly-uninitialized

    // ✅ Cách 1: `if` trong Rust là BIỂU THỨC → trả về giá trị, phải có đủ 2 nhánh
    let x = if sensor_ok { read_sensor() } else { -1 };
    println!("[if expr] x = {x}");

    // ✅ Cách 2: khai báo trước cũng được, miễn MỌI nhánh đều gán
    #[allow(clippy::needless_late_init)] // cố ý viết kiểu khai báo trước để minh họa
    let y: i32;
    if sensor_ok {
        y = read_sensor();
    } else {
        y = 0;
    }
    println!("[assign]  y = {y}");

    // ✅ Mảng phải có giá trị khởi tạo: [giá_trị; số_phần_tử]
    let buf = [0u8; 16];
    println!("[array]   buf = {buf:?}");
}
```

</details>

#### 4.9 Type confusion
- ❌ **C/C++:** ép kiểu sai qua `void*`, `union`, cast kiểu C (`(Foo*)p`), khiến bộ nhớ bị đọc theo kiểu sai.
- 🔧 **Cách fix của C/C++:** dùng `static_cast`/`dynamic_cast`, `std::variant`.
- ✅ **Rust:** không có ép kiểu ngầm. `enum` là "union có gắn nhãn" và `match` kiểm tra đúng loại. Các cách ép kiểu nguy hiểm (`transmute`, deref raw pointer) chỉ được dùng trong `unsafe`.

<details>
<summary>🧪 <b>Code mẫu: e9_type_confusion.rs</b> (bấm để mở) · chạy: <code>cargo run -p s01_02_memory_safety -- 9</code></summary>

> Nguồn: [e9_type_confusion.rs](../projects/s01_02_memory_safety/src/e9_type_confusion.rs)

```rust
/// Tương đương struct + union + kind ở trên, nhưng không thể đọc nhầm.
enum Value {
    Int(i32),
    Float(f32),
    Text(String),
}

fn describe(v: &Value) -> String {
    // match bắt buộc xử lý MỌI variant.
    // Bỏ 1 nhánh → error[E0004]: non-exhaustive patterns: `Value::Text(_)` not covered
    match v {
        Value::Int(i) => format!("Int   = {i}"),
        Value::Float(f) => format!("Float = {f}"),
        Value::Text(s) => format!("Text  = \"{s}\""),
    }
}

pub fn run() {
    // ⛔ Không gán ngầm giữa các kiểu:
    // let x: i32 = 3.5;
    //     error[E0308]: mismatched types

    let values = [
        Value::Int(42),
        Value::Float(3.5),
        Value::Text("hello".to_string()),
    ];
    for v in &values {
        println!("[enum]  {}", describe(v));
    }

    // ✅ Muốn đổi kiểu phải viết RÕ bằng `as` → người đọc code thấy ngay
    let big: i32 = 300;
    let small = big as u8; // 300 không vừa u8 → bị cắt còn 300 - 256 = 44
    let f = 3.99_f32 as i32; // float → int: cắt phần thập phân
    println!("[as]    300 as u8 = {small}, 3.99 as i32 = {f}");

    // ✅ Chuyển đổi an toàn: báo lỗi thay vì âm thầm cắt
    match u8::try_from(big) {
        Ok(v) => println!("[try]   {big} → u8 = {v}"),
        Err(_) => println!("[try]   {big} không vừa u8 → trả về lỗi"),
    }
}
```

</details>

---

### 5. Tổng kết một bảng

| Lỗi | C/C++ fix bằng | Hạn chế của C/C++ | Rust giải quyết bằng | Kiểm tra lúc |
|---|---|---|---|---|
| Null deref | check `NULL`, `optional` | quên check | `Option<T>` | compile |
| Use after free / Dangling | gán `NULL`, smart ptr | copy con trỏ vẫn treo | Borrow checker + Lifetimes | compile |
| Double free | `unique_ptr` | dùng lại sau `move` | Ownership + move | compile |
| Buffer overflow | check độ dài, `.at()` | `[]` không check | Slice mang độ dài | **runtime** (panic) |
| Memory leak | RAII | quên dùng RAII | RAII mặc định (`Drop`) | *mostly* |
| Data race | mutex, atomic | không bắt buộc lock | Borrowing + `Mutex<T>` + `Send`/`Sync` | compile |
| Uninitialized | `-Wall`, khởi tạo | chỉ là warning | Lỗi compile | compile |
| Type confusion | cast an toàn hơn | cast C vẫn được phép | Không cast ngầm, `enum` + `match` | compile |

---

### 6. `Box<T>`: cấp phát heap và tự giải phóng (ví dụ trong bài)
```rust
fn f(data: u32) {
    let heap_value = Box::new(data); // heap_value (stack) ───► data (heap)
} // compiler tự chèn drop(heap_value) → giải phóng heap, giống destructor C++
```
- Xem trên **Rust Playground** → nút `...` → **MIR**: sẽ thấy lời gọi `drop(...)` do compiler tự thêm.
- Raw pointer (`*const T`, `*mut T`) vẫn có, nhưng chỉ dereference được trong khối `unsafe`.

### 7. `Option<T>` (nhắc nhanh)
```rust
enum Option<T> { None, Some(T) }   // có (Some) hoặc không có (None)

match x {
    Some(v) => println!("có: {v}"),
    None    => println!("không có"),
} // bỏ quên nhánh None → lỗi compile
```
`Option<&T>` có cùng kích thước với một con trỏ: compiler dùng giá trị 0 để biểu diễn `None`, nên **không tốn thêm bộ nhớ** (đáng chú ý với embedded).

### Thuật ngữ sẽ học kỹ ở các section sau
`Option`, `Result`, reference (`&`, `&mut`), ownership, move, borrow, lifetime, smart pointer (`Box`, `Rc`, `Arc`), trait `Drop`, `Send`/`Sync`, `unsafe`.

---

## Bài 3: Course repository
- Repo chính thức của khóa: <https://github.com/niekiran/Rust>, đã clone về `D:\04_Study\Rust\niekiran-Rust`
  - `examples/`: code mẫu theo bài (`hello_world_001`, `print_002`, ...)
  - `solutions/`: lời giải bài tập `exercise-diy-*` (tự làm trước rồi mới xem!)
  - 3 file PDF slide của khóa
- Cập nhật bản mới: `git pull` trong thư mục đó.

---

## Bài 4: Create, Build, Run a Rust program

### 1. Cài Rust
- Vào trang chủ **rust-lang.org** → *Install* → tải `rustup-init.exe` (Windows 64-bit) → chọn option **1** (default).
- `rustup` cài các thành phần: **`rustc`** (compiler), **`cargo`** (package manager), **standard library**, **docs**.
- Kiểm tra: `cargo --version`, `rustc --version`

> ⚙️ Máy này dùng toolchain **GNU** (`stable-x86_64-pc-windows-gnu`) vì chưa cài Visual Studio Build Tools. Xem [00-setup.md](00-setup.md).

### 2. Cargo là gì?
**Cargo** là package manager chính thức của Rust, tương tự **npm** (JavaScript), **pip** (Python), **gem** (Ruby).

Cargo dùng để:
- **Tạo project:** `cargo new`
- **Build và chạy code:** `cargo build`, `cargo run`
- **Quản lý dependency** (thư viện bên ngoài, gọi là *crate*), khai báo trong `Cargo.toml`
- **Publish** library crate lên registry **crates.io**

> 💡 Với dân C/embedded: Cargo ≈ **Make/CMake + trình quản lý thư viện** gộp làm một. Không cần tự viết Makefile.

### 3. Tạo project mới
```sh
cargo new hello_world_001
```
```
hello_world_001/
├── Cargo.toml      # "manifest": tên, version, edition, dependencies
├── .gitignore
└── src/
    └── main.rs     # source code: binary crate, chứa hàm main
```
Sau khi build có thêm:
```
├── Cargo.lock      # ghi lại chính xác phiên bản các dependency
└── target/
    ├── debug/hello_world_001.exe     # cargo build
    └── release/hello_world_001.exe   # cargo build --release
```

| Thuật ngữ | Nghĩa |
|---|---|
| **Crate** | Đơn vị biên dịch nhỏ nhất của Rust (≈ một chương trình hoặc một thư viện). |
| **Binary crate** | Crate build ra **file chạy được** (`.exe`), bắt buộc có hàm `main` (entry point). File gốc: `src/main.rs`. |
| **Library crate** | Crate build ra **thư viện** cho crate khác dùng, không có `main`. File gốc: `src/lib.rs`. Tạo bằng `cargo new --lib`. |
| **Package** | Thư mục có `Cargo.toml`, chứa 1 hoặc nhiều crate. |

### 4. Giải phẫu Hello World
```rust
fn main() {
    println!("Hello, World!");
}
```
| Thành phần | Ý nghĩa |
|---|---|
| `fn` | Từ khóa khai báo hàm |
| `main` | Tên hàm |
| `()` | Danh sách tham số (ở đây rỗng) |
| `{` … `}` | Bắt đầu … kết thúc thân hàm |
| `println!(...)` | Macro in ra màn hình |
| `;` | Kết thúc statement: **bắt buộc** |

- **`main`** là **entry point**: chương trình bắt đầu chạy từ đây (giống `int main()` trong C).
- **`println!`**: dấu **`!`** cho biết đây là **macro**, không phải hàm. Macro này in ra **stdout** và **tự xuống dòng** (giống `printf("...\n")`).
- **Thụt lề** không bắt buộc (khác Python, vì Rust dùng `{ }`), nhưng quy ước là **4 dấu cách, không dùng Tab**. `cargo fmt` sẽ tự format theo chuẩn này.

### 5. Build & Run
| Lệnh | Tác dụng | Output |
|---|---|---|
| `cargo build` | Build bản **debug**: compile nhanh, có debug info, chưa tối ưu | `target/debug/` |
| `cargo run` | Build (nếu code thay đổi) **rồi chạy luôn** | |
| `cargo build --release` | Build bản **release**: tối ưu hiệu năng, dùng khi phát hành | `target/release/` |
| `cargo check` | Chỉ kiểm tra lỗi, không tạo file chạy, **nhanh nhất** | |

> 💡 Giống `-O0 -g` (debug) và `-O2`/`-O3` (release) khi build C bằng gcc.

### 6. Ba cách chạy code trong VS Code
1. **Terminal** (`` Ctrl+` ``): gõ `cargo run`. Repo này là workspace nên gõ `cargo run -p <tên_crate>`.
2. **Code Runner** (extension của Jun Han): bấm nút **▶ Run Code** góc phải trên hoặc `Ctrl+Alt+N`.
   *(Repo này đã cấu hình Code Runner chạy bằng `cargo run` thay vì `rustc`, để không sinh `main.exe` lẫn trong `src/`.)*
3. **rust-analyzer**: bấm chữ **`▶ Run | Debug`** hiện ngay trên dòng `fn main()`. Chọn *Debug* để đặt breakpoint (cần extension CodeLLDB).

Ngoài ra có thể chạy online trên **Rust Playground** (<https://play.rust-lang.org>), tiện để thử nhanh các đoạn code ngắn.

### 7. Extension VS Code dùng trong khóa (đã cài)
| Extension | Dùng để |
|---|---|
| **rust-analyzer** | **Bắt buộc**: gợi ý code, báo lỗi ngay khi gõ, go-to-definition, nút Run/Debug |
| **Code Runner** | Nút ▶ chạy nhanh |
| **Rust Syntax** | Tô màu cú pháp đẹp hơn |
| **CodeLLDB** | Debug: breakpoint, xem biến |
| **Even Better TOML** | Tô màu cho `Cargo.toml` |
| **Dependi** | Hiện version mới nhất của dependency trong `Cargo.toml` (thay cho extension "crates" đã ngừng phát triển) |

> Bài giảng có nhắc extension pack **"rust" của 1YiB**. Pack này chỉ gom rust-analyzer + crates + Rust Syntax, mà các extension đó đã cài riêng ở trên rồi, nên không cần cài thêm.

### 8. Các biến thể của `println!` (giới thiệu, học kỹ ở bài sau)
| Macro | In ra đâu | Xuống dòng? | Ghi chú |
|---|---|---|---|
| `print!` | stdout | ❌ | In nhiều thứ trên cùng 1 dòng |
| `println!` | stdout | ✅ | Hay dùng nhất |
| `eprint!` / `eprintln!` | **stderr** | ❌ / ✅ | Dùng cho thông báo lỗi |
| `format!` | **không in**, trả về `String` | | Giống `sprintf` trong C |
| `write!` / `writeln!` | ghi vào **buffer** | ❌ / ✅ | Giống `snprintf` vào buffer, rất hay dùng trong embedded (ghi ra UART) |

```rust
use std::fmt::Write; // cần cho write! vào String

fn main() {
    print!("Hello, ");                // không xuống dòng
    println!("World!");               // Hello, World!
    eprintln!("Lỗi: file not found"); // in ra stderr
    let s = format!("{} + {} = {}", 1, 2, 1 + 2); // s = "1 + 2 = 3"
    let mut buf = String::new();
    write!(buf, "temp={}C", 25).unwrap();          // buf = "temp=25C"
}
```
- Dấu `!` cho biết đó là **macro**. Các macro này có sẵn trong standard library.
- **`{}`** là *placeholder*: chỗ để chèn giá trị vào, giống `%d`/`%s` của `printf`, nhưng **tự nhận kiểu**.

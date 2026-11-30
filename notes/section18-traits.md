# Section 18: Traits

> ⚠️ Tên section đang **đặt tạm**, bạn xác nhận lại trên Udemy giúp nhé.
> Slide: `rust-part-2-Section-13-Vectors-to-Section-20-Closures.pdf`, trang 172–207 (mục "19) Traits" trong PDF).
>
> Trước đây ta đã gặp trait mà chưa gọi tên chính thức:
> - `Mul`, `Add`, `Div` của phép toán: [Bài 13](section03-variables-datatypes.md), [Bài 19](section03-variables-datatypes.md)
> - `Display` / `Debug` khi in: [Bài 17](section03-variables-datatypes.md)
> - `PartialEq` / `PartialOrd`: [Bài 36](section07-decision-making.md), [Bài 84](section14-vectors-hashmaps.md)
> - `Default`, `From`
> - Trait bound cơ bản: [Section 16: Generics](section16-generics.md)

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 116 | Traits: introduction | [Bài 116](#bài-116-traits-giới-thiệu) | [s18_116_traits_intro](../projects/s18_116_traits_intro/src/main.rs) |
| 117 | Associated types of a Trait | [Bài 117](#bài-117-associated-types-of-a-trait) | [s18_117_associated_types](../projects/s18_117_associated_types/src/main.rs) |
| 118 | Exercise: Implementing Display trait part-1 | [Bài 118](#bài-118-exercise-implementing-display-trait-part-1) | [s18_118_display_trait](../exercises/s18_118_display_trait/src/main.rs) |
| 119 | Exercise: Implementing Display trait part-2 | [Bài 119](#bài-119-exercise-implementing-display-trait-part-2) | ↑ cùng crate |
| 120 | Exercise: Implementing Display trait part-3 | [Bài 120](#bài-120-exercise-implementing-display-trait-part-3-lời-giải) | ↑ cùng crate |
| 121 | Trait bounds | [Bài 121](#bài-121-trait-bounds) | [s18_121_trait_bounds](../projects/s18_121_trait_bounds/src/main.rs) |
| 122 | Trait objects and Virtual table | [Bài 122](#bài-122-trait-objects-and-virtual-table) | [s18_122_trait_objects_vtable](../projects/s18_122_trait_objects_vtable/src/main.rs) |
| 123 | Boxing the DST | [Bài 123](#bài-123-boxing-the-dst) | [s18_123_box_dyn](../projects/s18_123_box_dyn/src/main.rs) |
| 124 | Memory layout of Box<dyn Trait> | [Bài 124](#bài-124-memory-layout-of-boxdyn-trait) | [s18_124_box_dyn_layout](../projects/s18_124_box_dyn_layout/src/main.rs) |

➡️ [Tổng kết Section 18](#-tổng-kết-section-18-traits)

---

## Bài 116: Traits: giới thiệu

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu trait là **hợp đồng** (interface) mà một kiểu cam kết thực hiện
- Định nghĩa trait, implement cho struct, gọi qua `&dyn Trait` (đa hình lúc chạy)
- Dùng **cài đặt mặc định** và **ghi đè** (override)
- Liên hệ với vtable trong C và `virtual` trong C++

### 1. Interface là gì?
- **Interface** = bản thiết kế (blueprint) / hợp đồng: "**bạn phải có những method này**, còn làm thế nào thì tôi không quan tâm".
- Nhờ đó ta **lập trình theo interface**: code chỉ biết "một con vật biết kêu", không cần biết đó là chó hay mèo. Đây gọi là **đa hình** (polymorphism).
- Lợi ích (slide trang 179):
  - **Loose coupling**: các thành phần ít phụ thuộc nhau.
  - **Linh hoạt, dễ mở rộng**: thêm kiểu mới mà không sửa code cũ.

**C++** (slide trang 177):
```cpp
class Animal { public: virtual void make_sound() = 0; };       // pure virtual = interface
class Dog : public Animal { public: void make_sound() { std::cout << "Bark!\n"; } };
class Cat : public Animal { public: void make_sound() { std::cout << "Meow!\n"; } };

Animal* a1 = new Dog();
a1->make_sound();     // "Bark!": hàm được chọn theo kiểu THẬT của đối tượng lúc chạy
```

### 2. Trait trong Rust
```rust
trait Animal {
    fn make_sound(&self);          // chỉ có CHỮ KÝ
}

struct Dog;                        // unit struct
impl Animal for Dog {
    fn make_sound(&self) { println!("Woof-woof!"); }
}
struct Cat;
impl Animal for Cat {
    fn make_sound(&self) { println!("Meow!"); }
}

fn produce_sound(animal: &dyn Animal) {   // trait object
    animal.make_sound();
}
produce_sound(&Dog);   // Woof-woof!
produce_sound(&Cat);   // Meow!
```
- `&self` trong chữ ký là **bắt buộc** để đó là **method** (gọi được bằng `x.method()` và qua trait object). Thiếu `self` thì trait không dùng được với `dyn`:
  ```
  error[E0038]: the trait `Animal` is not dyn compatible
  help: consider turning `make_sound` into a method by giving it a `&self` argument
  ```
- `&dyn Animal` = **trait object**: "tham chiếu tới **một kiểu nào đó** implement `Animal`". `dyn` = **dynamic dispatch**: hàm nào chạy được quyết định **lúc chạy**.

### 3. Cài đặt mặc định và ghi đè
Thêm 2 method vào trait. Nếu kiểu implement không viết đủ:
```
error[E0046]: not all trait items implemented, missing: `set_age`, `get_age`
```
Cách giải quyết: cho method **thân mặc định** ngay trong trait:
```rust
trait Animal {
    fn make_sound(&self);
    fn set_age(&mut self, _age: u8) { println!("This feature is not supported"); }
    fn get_age(&self) -> u8 { println!("This feature is not supported"); 0 }
}
```
- `_age`: tham số không dùng, đặt `_` ở đầu để khỏi bị warning `unused variable`.
- **Dog ghi đè** `set_age` / `get_age` (lưu tuổi thật). **Cat giữ mặc định**. Kết quả chạy: `Dog age = 5`, còn Cat in "This feature is not supported" và trả `0`.
- Cài đặt của kiểu **luôn ưu tiên** hơn cài đặt mặc định (slide trang 183).

`Dog::default()`:
```
error[E0599]: no associated function or constant named `default` found for struct `Dog`
help: items from traits can only be used if the trait is implemented and in scope
```
Sửa bằng `#[derive(Default)]`: compiler tự implement trait `Default`, mọi field nhận giá trị mặc định (`u8` → 0).

### 4. ⭐ So với C: trait object = vtable
Trong C embedded, "interface" là **struct chứa con trỏ hàm**, giống `file_operations` của Linux hay `ops` của driver HAL:
```c
typedef struct {
    void (*make_sound)(const void *self);      // ← vtable
} AnimalVTable;

typedef struct { const void *self; const AnimalVTable *vt; } AnimalRef;   // ← giống &dyn Animal

void produce_sound(AnimalRef a) { a.vt->make_sound(a.self); }
```
**`&dyn Animal` chính là cặp đó**: **fat pointer** gồm **con trỏ dữ liệu + con trỏ vtable**. Đã đo:
| | Kích thước |
|---|---|
| `&Dog` | **8 byte** (1 con trỏ) |
| `&dyn Animal` | **16 byte** (data ptr + vtable ptr) |

Khác biệt là Rust **tự tạo vtable** và **kiểm tra kiểu** lúc compile. Trong C, gán nhầm hàm hay ép nhầm `void*` thì không ai báo. Chi tiết ở [Bài 122](#bài-122-trait-objects-and-virtual-table).

### 5. Static vs dynamic dispatch (xem trước)
```rust
fn produce_sound(animal: &dyn Animal) { ... }          // dynamic: qua vtable lúc chạy
fn produce_sound_static<T: Animal>(animal: &T) { ... } // static: compiler tạo bản riêng cho Dog, Cat
```
- Static dispatch: nhanh, có thể inline, nhưng mỗi kiểu một bản code (Section 16).
- Dynamic dispatch: một bản code, chậm hơn một chút (thêm một lần gọi gián tiếp), và cho phép **trộn nhiều kiểu** trong cùng danh sách `Vec<Box<dyn Animal>>` ([Bài 123](#bài-123-boxing-the-dst)).

- Muốn gọi method của một trait thì trait đó phải **có trong scope** (`use`). Ví dụ `FromStr` ở [Bài 98](section15-error-handling.md).

> 💡 **Embedded: `embedded-hal`.** Toàn bộ hệ sinh thái driver Rust cho MCU dựa trên trait:
> - `embedded-hal` định nghĩa `OutputPin`, `I2c`, `SpiBus`, `DelayNs`... (hợp đồng).
> - HAL của từng chip (STM32, nRF, ESP32, RP2040) **implement** các trait này.
> - Driver cảm biến viết **một lần**, generic theo `I2C: I2c`, chạy trên **mọi** chip.
>
> Trong code mẫu, `trait Sensor { fn read(&mut self) -> Result<f32, String>; }` có 2 cảm biến giả lập (một chạy tốt, một luôn lỗi `I2C NACK`). Hàm `log_all` chỉ biết `dyn Sensor`, không phụ thuộc phần cứng cụ thể.

### 6. 💻 Code đầy đủ
📄 [projects/s18_116_traits_intro/src/main.rs](../projects/s18_116_traits_intro/src/main.rs) · chạy: `cargo run -q -p s18_116_traits_intro`
```rust
//! Section 18 - Bài 116: Traits — giới thiệu
//! Chạy: cargo run -q -p s18_116_traits_intro
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── 1. Trait = "hợp đồng": danh sách method mà kiểu phải có ─────────
trait Animal {
    fn make_sound(&self); // chỉ có CHỮ KÝ, không có thân

    // Method có thân = cài đặt MẶC ĐỊNH, kiểu nào không tự viết thì dùng cái này
    fn set_age(&mut self, _age: u8) {
        // `_age`: không dùng tham số → tránh warning unused variable
        println!("    (set_age) This feature is not supported");
    }
    fn get_age(&self) -> u8 {
        println!("    (get_age) This feature is not supported");
        0
    }
}

#[derive(Default)] // tạo sẵn Dog::default() → age = 0
struct Dog {
    age: u8,
}

#[derive(Default)]
struct Cat {
    _age: u8, // Cat không dùng age → đặt tên `_age` cho khỏi warning
}

impl Animal for Dog {
    fn make_sound(&self) {
        println!("    Woof-woof!");
    }
    // Dog GHI ĐÈ (override) 2 method mặc định
    fn set_age(&mut self, age: u8) {
        self.age = age;
    }
    fn get_age(&self) -> u8 {
        self.age
    }
}

impl Animal for Cat {
    fn make_sound(&self) {
        println!("    Meow!");
    }
    // Cat dùng set_age / get_age MẶC ĐỊNH
}

// Thiếu method khi không có cài đặt mặc định:
//   ⛔ error[E0046]: not all trait items implemented, missing: `set_age`, `get_age`
// Dog::default() khi chưa #[derive(Default)]:
//   ⛔ error[E0599]: no associated function or constant named `default` found for struct `Dog`

// ── 2. Trait object: &dyn Animal → dynamic dispatch lúc chạy ─────────
fn produce_sound(animal: &dyn Animal) {
    animal.make_sound(); // gọi qua vtable: hàm nào chạy tùy kiểu THẬT của đối tượng
}

// Bổ sung: static dispatch — compiler tạo 1 bản hàm riêng cho mỗi kiểu
fn produce_sound_static<T: Animal>(animal: &T) {
    animal.make_sound();
}

// ── 3. Embedded: trait = hợp đồng giữa driver và phần cứng ──────────
trait Sensor {
    fn name(&self) -> &str;
    fn read(&mut self) -> Result<f32, String>;
}

struct MockTempSensor {
    value: f32,
}

struct MockFaultySensor;

impl Sensor for MockTempSensor {
    fn name(&self) -> &str {
        "TMP117"
    }
    fn read(&mut self) -> Result<f32, String> {
        self.value += 0.5; // giả lập nhiệt độ tăng dần
        Ok(self.value)
    }
}

impl Sensor for MockFaultySensor {
    fn name(&self) -> &str {
        "BROKEN"
    }
    fn read(&mut self) -> Result<f32, String> {
        Err(String::from("I2C NACK"))
    }
}

/// Code ứng dụng chỉ biết "một Sensor nào đó" — không phụ thuộc phần cứng cụ thể
fn log_all(sensors: &mut [Box<dyn Sensor>]) {
    for s in sensors.iter_mut() {
        match s.read() {
            Ok(v) => println!("    {:<7} → {v:.1} °C", s.name()),
            Err(e) => println!("    {:<7} → lỗi: {e}", s.name()),
        }
    }
}

fn main() {
    println!("[1] Dynamic dispatch qua &dyn Animal:");
    produce_sound(&Dog::default());
    produce_sound(&Cat::default());

    println!("[2] Default method vs override:");
    let mut my_dog = Dog::default();
    let mut my_cat = Cat::default();
    my_dog.set_age(5);
    println!("    Dog age = {}", my_dog.get_age());
    my_cat.set_age(3);
    println!("    Cat age = {}", my_cat.get_age());

    println!("[3] Static dispatch <T: Animal>:");
    produce_sound_static(&my_dog);
    produce_sound_static(&my_cat);

    println!("[4] Danh sách nhiều kiểu khác nhau: Vec<Box<dyn Animal>>");
    let zoo: Vec<Box<dyn Animal>> = vec![Box::new(Dog::default()), Box::new(Cat::default())];
    for a in &zoo {
        a.make_sound();
    }

    println!(
        "[5] size_of::<&Dog>() = {} byte · size_of::<&dyn Animal>() = {} byte (data ptr + vtable ptr)",
        size_of::<&Dog>(),
        size_of::<&dyn Animal>()
    );

    println!("[6] Embedded: driver qua trait Sensor");
    let mut sensors: Vec<Box<dyn Sensor>> = vec![
        Box::new(MockTempSensor { value: 24.0 }),
        Box::new(MockFaultySensor),
    ];
    log_all(&mut sensors);
    log_all(&mut sensors);
}
```
**Output:**
```
[1] Dynamic dispatch qua &dyn Animal:
    Woof-woof!
    Meow!
[2] Default method vs override:
    Dog age = 5
    (set_age) This feature is not supported
    (get_age) This feature is not supported
    Cat age = 0
[3] Static dispatch <T: Animal>:
    Woof-woof!
    Meow!
[4] Danh sách nhiều kiểu khác nhau: Vec<Box<dyn Animal>>
    Woof-woof!
    Meow!
[5] size_of::<&Dog>() = 8 byte · size_of::<&dyn Animal>() = 16 byte (data ptr + vtable ptr)
[6] Embedded: driver qua trait Sensor
    TMP117  → 24.5 °C
    BROKEN  → lỗi: I2C NACK
    TMP117  → 25.0 °C
    BROKEN  → lỗi: I2C NACK
```

### 🏋️ Bài tập
**Bài 1:** thêm `struct Cow;` implement `Animal` với tiếng `"Moo!"`, dùng `set_age`/`get_age` mặc định, rồi đưa vào `Vec<Box<dyn Animal>>`.
- **Lời giải:** `struct Cow; impl Animal for Cow { fn make_sound(&self) { println!("Moo!"); } }` rồi `zoo.push(Box::new(Cow));`. **Không cần sửa** `produce_sound` hay vòng lặp. Đây chính là "mở rộng mà không sửa code cũ".

**Bài 2 (embedded):** định nghĩa `trait Led { fn on(&mut self); fn off(&mut self); fn toggle(&mut self) { /* mặc định */ } }`. Viết `struct MockLed { state: bool }` chỉ implement `on`/`off`, và `toggle` mặc định gọi `on` hoặc `off`.
- **Lời giải:** trait cần thêm `fn is_on(&self) -> bool;`, rồi `fn toggle(&mut self) { if self.is_on() { self.off() } else { self.on() } }`. Cài đặt mặc định được phép gọi **các method khác của trait**.

### ❓ Quiz
**Câu 1.** Trait giống khái niệm nào của C++?  A. Template  B. Interface / class có hàm thuần ảo
**Câu 2.** Thiếu method (không có mặc định) khi `impl` thì sao?  A. Chạy, gọi thì panic  B. `E0046`
**Câu 3.** `size_of::<&dyn Animal>()` trên máy 64-bit?  A. 8  B. 16
**Câu 4.** `Dog::default()` cần gì?  A. `#[derive(Default)]` hoặc `impl Default`  B. Không cần gì
**Câu 5.** Kiểu implement viết lại method có mặc định thì bản nào chạy?  A. Bản của kiểu  B. Bản mặc định

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Hợp đồng gồm các method |
| 2 | **B** | Kiểm tra lúc compile |
| 3 | **B** | Data ptr + vtable ptr |
| 4 | **A** | `E0599` nếu thiếu |
| 5 | **A** | Override |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Trait | Hợp đồng: danh sách method mà kiểu phải có · `trait X { fn f(&self); }` · `impl X for T` |
| Mặc định | Method có thân trong trait · kiểu có thể ghi đè |
| `&dyn Trait` | Trait object, fat pointer (data + vtable), dynamic dispatch |
| `<T: Trait>` | Static dispatch (xem Section 16) |
| Embedded | `embedded-hal`: driver viết một lần, chạy mọi chip |

> 🔑 **Ý quan trọng nhất:** trait là cách Rust làm **vtable của C** một cách an toàn: compiler tự tạo và kiểm tra.

---

## Bài 117: Associated types of a Trait

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Khai báo **associated type** (`type Weight;`) và dùng `Self::Weight`
- Phân biệt associated type với **type alias**
- Dùng trait object có associated type: `&dyn Animal<Weight = u8>`

### 1. Type alias: đặt tên mới cho kiểu có sẵn
```rust
type Byte = u8;
type Point = (i32, i32);
let a: Byte = 255;
let origin: Point = (0, 0);
```
🆚 C: `typedef uint8_t Byte;`. Chỉ là **tên khác**, không tạo kiểu mới.

### 2. ⭐ Associated type: "chỗ trống về kiểu" trong trait
```rust
trait Animal {
    type Weight;                                       // mỗi kiểu implement tự điền
    fn set_weight(&mut self, weight: Self::Weight);    // Self = kiểu đang implement
    fn get_weight(&self) -> Self::Weight;
    fn set_age(&mut self, age: u8);                    // tuổi: luôn u8, cố định
    fn get_age(&self) -> u8;
}

impl Animal for Dog { type Weight = u8;  ... }         // Dog cân theo kg nguyên
impl Animal for Cat { type Weight = f32; ... }         // Cat cân chính xác tới phần lẻ
```
- Trait **không biết** kiểu cụ thể, nên viết `Self::Weight`: "kiểu Weight **của kiểu đang implement**".
- Tên associated type dùng **PascalCase**.
- Trong trait, `type` **khai báo associated type**, không phải type alias.

### 3. Trait object phải chỉ rõ associated type
| Code | Kết quả |
|---|---|
| `fn produce_sound(animal: &dyn Animal)` | ⛔ `error[E0191]: the value of the associated type 'Weight' in 'Animal' must be specified` |
| `&dyn Animal<Weight = f32>`, truyền `&dog` | ⛔ `error[E0271]: type mismatch resolving '<Dog as Animal>::Weight == f32'` |
| `&dyn Animal<Weight = u8>`, truyền `&dog` | ✅ |
| `fn produce_sound<W>(animal: &dyn Animal<Weight = W>)` | ✅ nhận cả Dog lẫn Cat |
| `fn describe<A: Animal>(animal: &A)` | ✅ cách phổ biến nhất (static dispatch) |

**Vì sao?** Vtable của `dyn Animal` phải biết kiểu trả về của `get_weight`. `u8` và `f32` khác nhau, nên `dyn Animal<Weight = u8>` và `dyn Animal<Weight = f32>` là **hai kiểu trait object khác nhau**.

### 4. Associated type vs generic trên trait (bổ sung)
| | `trait Animal { type Weight; }` | `trait Animal<W> { ... }` |
|---|---|---|
| Mỗi kiểu implement được | **Đúng 1 lần** (1 Weight duy nhất) | **Nhiều lần** (`Animal<u8>`, `Animal<f32>` cho cùng Dog) |
| Khi dùng | Không cần ghi kiểu: `dog.get_weight()` | Có thể phải chỉ rõ `W` |

Ví dụ kinh điển là **`Iterator`**: mỗi iterator sinh ra **đúng một loại** phần tử:
```rust
impl Iterator for Counter {
    type Item = u32;
    fn next(&mut self) -> Option<Self::Item> { ... }
}
// Counter { n: 0 }.collect() → [1, 2, 3]
```
`Mul` ở [Bài 121](#bài-121-trait-bounds) cũng có associated type `Output`.

**Ràng buộc trên associated type:** `type Sample: Copy + Display;`. Kiểu nào điền `String` vào thì báo `error[E0277]: the trait bound 'String: Copy' is not satisfied`.

🆚 **So với C:** không có khái niệm tương đương. Gần nhất là `void *data` + trường `size_t elem_size` để nói kích thước, và **không** có kiểm tra kiểu.

> 💡 **Embedded:**
> ```rust
> trait AdcChannel { type Sample: Copy + Display; fn read(&mut self) -> Self::Sample; }
> impl AdcChannel for Adc12Bit { type Sample = u16; ... }   // 0..4095
> impl AdcChannel for Adc24Bit { type Sample = i32; ... }   // có dấu, 24-bit
> ```
> Hàm `sample_twice<C: AdcChannel>` trả `(C::Sample, C::Sample)`: compiler biết chính xác kiểu cho từng ADC. Trait trong `embedded-hal` dùng associated type cho lỗi: `type Error` (trait `ErrorType`), nên mỗi HAL tự định nghĩa kiểu lỗi của mình.

### 5. 💻 Code đầy đủ
📄 [projects/s18_117_associated_types/src/main.rs](../projects/s18_117_associated_types/src/main.rs) · chạy: `cargo run -q -p s18_117_associated_types`
```rust
//! Section 18 - Bài 117: Associated types of a Trait
//! Chạy: cargo run -q -p s18_117_associated_types
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::fmt::Display;

// ── 1. Type alias: đặt tên mới cho kiểu có sẵn ──────────────────────
type Byte = u8;
type Point = (i32, i32);

// ── 2. Trait có associated type ─────────────────────────────────────
trait Animal {
    type Weight; // "chỗ trống" về kiểu — mỗi kiểu implement tự điền
    fn make_sound(&self);
    fn set_weight(&mut self, weight: Self::Weight); // Self = kiểu đang implement
    fn get_weight(&self) -> Self::Weight;
    fn set_age(&mut self, age: u8);
    fn get_age(&self) -> u8;
}

#[derive(Default)]
struct Dog {
    weight: u8,
    age: u8,
}

#[derive(Default)]
struct Cat {
    weight: f32,
    age: u8,
}

impl Animal for Dog {
    type Weight = u8; // Dog cân theo kg nguyên
    fn make_sound(&self) {
        println!("    Woof-woof!");
    }
    fn set_weight(&mut self, weight: u8) {
        self.weight = weight;
    }
    fn get_weight(&self) -> u8 {
        self.weight
    }
    fn set_age(&mut self, age: u8) {
        self.age = age;
    }
    fn get_age(&self) -> u8 {
        self.age
    }
}

impl Animal for Cat {
    type Weight = f32; // Cat cân chính xác tới phần lẻ
    fn make_sound(&self) {
        println!("    Meow!");
    }
    fn set_weight(&mut self, weight: f32) {
        self.weight = weight;
    }
    fn get_weight(&self) -> f32 {
        self.weight
    }
    fn set_age(&mut self, age: u8) {
        self.age = age;
    }
    fn get_age(&self) -> u8 {
        self.age
    }
}

// ── 3. Trait object với associated type: phải chỉ rõ Weight ─────────
// fn produce_sound(animal: &dyn Animal) {}
//     ⛔ error[E0191]: the value of the associated type `Weight` in `Animal` must be specified
fn produce_sound_u8(animal: &dyn Animal<Weight = u8>) {
    animal.make_sound();
}
// produce_sound_f32(&dog) với fn(animal: &dyn Animal<Weight = f32>)
//     ⛔ error[E0271]: type mismatch resolving `<Dog as Animal>::Weight == f32`

/// Generic trên Weight → nhận mọi loại Animal (vẫn là dyn)
fn produce_sound<W>(animal: &dyn Animal<Weight = W>) {
    animal.make_sound();
}

/// Cách phổ biến hơn: static dispatch
fn describe<A: Animal>(animal: &A)
where
    A::Weight: Display, // ràng buộc thêm cho associated type
{
    println!(
        "    tuổi {}, nặng {}",
        animal.get_age(),
        animal.get_weight()
    );
}

// ── 4. Bổ sung: Iterator — ví dụ kinh điển của associated type ───────
struct Counter {
    n: u32,
}

impl Iterator for Counter {
    type Item = u32; // mỗi kiểu iterator có ĐÚNG MỘT kiểu phần tử
    fn next(&mut self) -> Option<Self::Item> {
        if self.n < 3 {
            self.n += 1;
            Some(self.n)
        } else {
            None
        }
    }
}

// ── 5. Embedded: ADC trả về kiểu mẫu khác nhau ──────────────────────
trait AdcChannel {
    type Sample: Copy + Display; // ràng buộc ngay trên associated type
    fn read(&mut self) -> Self::Sample;
}

struct Adc12Bit;
struct Adc24Bit;

impl AdcChannel for Adc12Bit {
    type Sample = u16; // 0..4095
    fn read(&mut self) -> u16 {
        2048
    }
}

impl AdcChannel for Adc24Bit {
    type Sample = i32; // có dấu, 24-bit
    fn read(&mut self) -> i32 {
        -1_234_567
    }
}

fn sample_twice<C: AdcChannel>(ch: &mut C) -> (C::Sample, C::Sample) {
    (ch.read(), ch.read())
}

fn main() {
    let a: Byte = 255;
    let origin: Point = (0, 0);
    println!("[1] type alias: a: Byte = {a}, origin: Point = {origin:?}");

    let mut my_dog = Dog::default();
    let mut my_cat = Cat::default();
    my_dog.set_weight(10);
    my_dog.set_age(2);
    my_cat.set_weight(4.5);
    my_cat.set_age(3);

    println!("[2] produce_sound_u8 (chỉ nhận Weight = u8):");
    produce_sound_u8(&my_dog);
    println!("[3] produce_sound<W> (nhận mọi Weight):");
    produce_sound(&my_dog);
    produce_sound(&my_cat);
    println!("[4] describe<A: Animal> (static dispatch):");
    describe(&my_dog);
    describe(&my_cat);

    let v: Vec<u32> = Counter { n: 0 }.collect();
    println!("[5] Counter (Iterator, Item = u32) → {v:?}");

    let (x, y) = sample_twice(&mut Adc12Bit);
    let (p, q) = sample_twice(&mut Adc24Bit);
    println!("[6] Adc12Bit → ({x}, {y}) : u16 · Adc24Bit → ({p}, {q}) : i32");
}
```
**Output:**
```
[1] type alias: a: Byte = 255, origin: Point = (0, 0)
[2] produce_sound_u8 (chỉ nhận Weight = u8):
    Woof-woof!
[3] produce_sound<W> (nhận mọi Weight):
    Woof-woof!
    Meow!
[4] describe<A: Animal> (static dispatch):
    tuổi 2, nặng 10
    tuổi 3, nặng 4.5
[5] Counter (Iterator, Item = u32) → [1, 2, 3]
[6] Adc12Bit → (2048, 2048) : u16 · Adc24Bit → (-1234567, -1234567) : i32
```

### 🏋️ Bài tập
**Bài 1:** viết `trait Storage { type Key; fn get(&self, k: Self::Key) -> Option<u32>; }`, với `ArrayStore` dùng `Key = usize` và `NamedStore` dùng `Key = &'static str`.
- **Lời giải:**
  ```rust
  impl Storage for ArrayStore { type Key = usize; fn get(&self, k: usize) -> Option<u32> { self.0.get(k).copied() } }
  impl Storage for NamedStore { type Key = &'static str; fn get(&self, k: &'static str) -> Option<u32> { if k == "temp" { Some(25) } else { None } } }
  ```

**Bài 2:** viết iterator `Countdown { n: u8 }` đếm ngược tới 1.
- **Lời giải:** `impl Iterator for Countdown { type Item = u8; fn next(&mut self) -> Option<u8> { if self.n == 0 { None } else { self.n -= 1; Some(self.n + 1) } } }` → `Countdown { n: 3 }.collect::<Vec<_>>() == [3, 2, 1]`.

### ❓ Quiz
**Câu 1.** `Self::Weight` nghĩa là?  A. Một kiểu cố định  B. Kiểu Weight do kiểu đang implement chọn
**Câu 2.** `&dyn Animal` khi Animal có `type Weight`?  A. OK  B. `E0191`
**Câu 3.** Một kiểu implement `Iterator` được mấy lần?  A. 1 (một `Item`)  B. Tùy ý
**Câu 4.** `type Byte = u8;` có tạo kiểu mới không?  A. Có  B. Không, chỉ là tên khác

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | |
| 2 | **B** | Phải chỉ rõ `Weight = ...` |
| 3 | **A** | Associated type: đúng 1 |
| 4 | **B** | Giống `typedef` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Type alias | `type Byte = u8;` = tên khác (`typedef`) |
| Associated type | `type X;` trong trait · `Self::X` · mỗi impl điền **1** kiểu |
| Trait object | `dyn Trait<X = T>` phải chỉ rõ (`E0191`, `E0271`) |
| Ví dụ chuẩn | `Iterator::Item`, `Mul::Output`, `embedded-hal` `Error` |

> 🔑 **Ý quan trọng nhất:** associated type để mỗi kiểu **tự chọn một kiểu liên quan** (kiểu phần tử, kiểu lỗi, kiểu mẫu) mà trait vẫn dùng chung được.

---

## Bài 118: Exercise: Implementing Display trait part-1

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu vì sao `{}` không in được struct, và vì sao `Display` **không derive** được
- Biết chữ ký `fmt` của trait `Display`, cùng `Formatter` và `fmt::Result`
- Phân biệt `Debug` và `Display`

### 1. Đề bài (slide trang 190)
In struct `Dog` bằng **`{}`**:
```rust
struct Dog { weight: u8, age: u8, name: String }
let my_dog = Dog { weight: 2, age: 2, name: "Bow Wow".to_string() };
println!("{}", my_dog);
```
```
error[E0277]: `Dog` doesn't implement `std::fmt::Display`
   = note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead
```
Kết quả mong muốn (slide trang 197):
```
  Dog details
Age     :        2
Weight  :       10
Name    :    Nacho
```

### 2. `Display` không derive được
```rust
#[derive(Display)]
// ⛔ error: cannot find derive macro `Display` in this scope
//    help: consider implementing `Display` for your type manually
```
| | `Debug` (`{:?}`) | `Display` (`{}`) |
|---|---|---|
| Dành cho | **Lập trình viên** debug | **Người dùng cuối** |
| Derive được? | ✅ `#[derive(Debug)]` | ❌ phải tự viết |
| Vì sao | Chỉ cần in đủ các field là xong | "Đẹp" thế nào là **tùy ứng dụng**, compiler không đoán được |

### 3. Trait `Display` (module `std::fmt`)
Module `std::fmt` có nhiều trait định dạng: `Display`, `Debug`, `Binary` (`{:b}`), `LowerHex` (`{:x}`), `Octal`... Đây chính là các specifier ở [Bài 9](section02-prints.md).
```rust
pub trait Display {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result;
}
```
- **`Formatter`**: struct vừa **chứa các tùy chọn định dạng** (width, precision, fill, align...) vừa là **đích ghi** dữ liệu. Có nhiều method: `width()`, `precision()`, `alternate()`, `pad()`, `write_str()`, `debug_struct()`...
- **`fmt::Result`** = `Result<(), fmt::Error>`: type alias **riêng của module `fmt`** (tương tự `io::Result` ở [Section 15](section15-error-handling.md)).
- Implement `Display` thì **tự động** có `.to_string()`, nhờ blanket impl `impl<T: Display + ?Sized> ToString for T`.

### 4. Kế hoạch (làm ở bài sau)
```rust
use std::fmt;
impl fmt::Display for Dog {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // ghi nội dung vào f
    }
}
```

🆚 **So với C:** không có cách nào làm `printf("%s", dog)` in được struct. Phải tự viết `void dog_to_string(char *buf, size_t n, const Dog *d)` rồi gọi `snprintf`. Rust gắn cách in **vào chính kiểu dữ liệu**, nên mọi macro (`println!`, `format!`, `write!`) đều dùng được.

> 💡 **Embedded:** `core::fmt` (cùng `Display`, `write!`) có sẵn trong `no_std`, không cần heap. Có thể `write!` vào buffer cố định (`heapless::String<N>`) hoặc thẳng vào UART nếu UART implement `fmt::Write` (Bài 119–120).

### ❓ Quiz
**Câu 1.** `#[derive(Display)]` có được không?  A. Có  B. Không
**Câu 2.** `fmt::Result` là gì?  A. `Result<(), fmt::Error>`  B. `Result<String, ()>`
**Câu 3.** Implement `Display` thì được miễn phí method nào?  A. `to_string()`  B. `clone()`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Đã chạy thử |
| 2 | **A** | Alias của module `fmt` |
| 3 | **A** | Blanket impl `ToString` |

---

## Bài 119: Exercise: Implementing Display trait part-2

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Viết `impl fmt::Display` đầu tiên, tránh lỗi `fmt::Result<()>`
- Hiểu `Formatter` là đích ghi, và `write!` ghi vào đâu
- Căn giữa / trái / phải với ký tự lấp đầy

### 1. Khung implement
```rust
use std::fmt;     // trait nằm ở module khác → dùng đường dẫn fmt::Display

impl fmt::Display for Dog {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        Ok(())     // tạm thời chưa in gì, nhưng đã compile được
    }
}
```
Giảng viên viết nhầm `fmt::Result<()>`:
```
error[E0107]: type alias takes 0 generic arguments but 1 generic argument was supplied
   help: remove the unnecessary generics
```
`fmt::Result` **đã cố định** là `Result<(), fmt::Error>`, nên không nhận thêm tham số. Khác với `io::Result<T>`, vốn cần `T`.

### 2. `Formatter`: ai tạo ra nó?
**Bạn không bao giờ tự tạo `Formatter`.** Các macro định dạng tạo nó rồi truyền `&mut Formatter` vào `fmt` của bạn:
```
println!("{}", dog) ──► tạo Formatter (đích = stdout, các tùy chọn từ "{}") ──► Dog::fmt(&dog, &mut f)
format!("{}", dog)  ──► Formatter (đích = một String mới)
write!(file, "{}", dog) ──► Formatter (đích = file)
```

### 3. `write!(đích, "...", args)`
Ghi dữ liệu đã định dạng vào **một đích bất kỳ**:
| Đích | Cần trait |
|---|---|
| `Formatter` (trong `fmt`) | Có sẵn |
| `String` | `use std::fmt::Write;`, nếu thiếu: ⛔ `error[E0599]: cannot write into 'String'` · help: trait `Write` ... is not in scope |
| File, stdout, socket | `std::io::Write` |

### 4. Căn chỉnh tiêu đề
```rust
write!(f, "{:^16}", "Dog details")    // căn giữa trong 16 ký tự
write!(f, "{:#^16}", "Dog details")   // dùng '#' làm ký tự lấp đầy
```
Đã chạy thử: `[  Dog details   ]` · `[##Dog details###]` (16) · `[###Dog details###]` (17).

Phần dư lẻ được dồn sang **bên phải**: 16 − 11 = 5 ký tự → 2 bên trái, 3 bên phải.

| Ký hiệu | Ý nghĩa |
|---|---|
| `<` | Căn trái |
| `^` | Căn giữa |
| `>` | Căn phải |
| `#^16` | Ký tự lấp đầy `#`, căn giữa, rộng 16 |
| `.2` | Độ chính xác (số chữ số thập phân) |

### 5. ⚠️ Bẫy: gọi chính mình trong `Display` (bổ sung)
```rust
impl fmt::Display for Dog {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self)       // ← "{}" lại gọi Dog::fmt → gọi lại chính nó...
    }
}
```
Compile **bình thường**, nhưng chạy thì: `thread 'main' has overflowed its stack` (đã chạy thử). Bên trong `fmt`, chỉ được in **từng field** (`self.name`, `self.age`...), không in `self`.

### 6. Đề cho phần tự làm
In ra đúng dạng sau. Phần lời giải đầy đủ ở [Bài 120](#bài-120-exercise-implementing-display-trait-part-3-lời-giải):
```
  Dog details
Age            2
Weight        10
Name       Nacho
```
Gợi ý: mỗi dòng gồm nhãn **căn trái** và giá trị **căn phải**. Dùng `writeln!` để xuống dòng.

---

## Bài 120: Exercise: Implementing Display trait part-3 (lời giải)

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Viết hoàn chỉnh `Display` với `writeln!` và `?`
- Nhận **width từ người gọi** (`{:15}`) bằng `f.width()`
- Dùng width động `{:<w$}` và tham số đặt tên `w = w * 2`

### 1. Lời giải của giảng viên
```rust
impl fmt::Display for Dog {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let Some(w) = f.width() {
            // người gọi có chỉ định width, vd println!("{:15}", dog)
            writeln!(f, "{:^w$}", "Dog details", w = w * 2)?;
            writeln!(f, "{:<w$}{:>w$}", "Age", self.age)?;
            writeln!(f, "{:<w$}{:>w$}", "Weight", self.weight)?;
            writeln!(f, "{:<w$}{:>w$}", "Name", self.name)
        } else {
            writeln!(f, "{:^17}", "Dog details")?;
            writeln!(f, "{:<8}{:>8}", "Age", self.age)?;
            writeln!(f, "{:<8}{:>8}", "Weight", self.weight)?;
            writeln!(f, "{:<8}{:>8}", "Name", self.name)
        }
    }
}
```
- **`writeln!`** = `write!` + xuống dòng.
- **`?`** sau mỗi dòng: `writeln!` trả `fmt::Result`. Nếu lỗi thì **trả về ngay** (Section 15). Kiểu lỗi trùng với kiểu trả về của `fmt`, nên `?` dùng được trực tiếp.
- Dòng cuối **không có `?` và `;`**: đó là giá trị trả về.
- `{:<8}{:>8}`: nhãn căn trái trong 8 ký tự, giá trị căn phải trong 8 ký tự.

### 2. Width động: `f.width()` và `w$`
- `f.width()` → `Option<usize>`: có giá trị khi người gọi viết `{:15}`, còn `{}` thì là `None`.
- Width lấy từ biến **phải có `$`**: `{:<w$}`. Viết thiếu `$` là lỗi:
  ```
  println!("[{:<w}]", "a");
  ⛔ error: unknown format trait `w`
  ```
- Tham số đặt tên trong macro: `w = w * 2` (header rộng gấp đôi để cân với 2 cột).

**Kết quả thật:**
```
println!("{dog}")                    println!("{dog:15}")
   Dog details                                Dog details
Age            2                     Age                          2
Weight        10                     Weight                      10
Name       Nacho                     Name                     Nacho
```

### 3. Bảng cú pháp format spec (tổng hợp [Bài 6](section02-prints.md), [Bài 9](section02-prints.md))
```
{ [tham_số] : [fill][align][sign][#][0][width][.precision][type] }
     │          │     │     │    │  │    │         │          └ ? x X b o e
     │          │     │     │    │  │    │         └ .2   hoặc .* (lấy từ tham số)
     │          │     │     │    │  │    └ 8   hoặc w$ (tên) hoặc 1$ (vị trí)
     │          │     │     │    │  └ đệm số 0
     │          │     │     │    └ dạng thay thế (0x, pretty debug)
     │          │     │     └ + luôn in dấu
     │          │     └ < ^ >
     │          └ ký tự lấp đầy
     └ 0, 1 (vị trí) hoặc tên
```
Đã chạy thử: `{:<w$}` (w = 10) → `[a         ]` · `{:<1$}` (width lấy từ tham số thứ 1 = 7) → `[b      ]` · `{:.*}` (độ chính xác 2 lấy từ tham số) → `[3.14]`.

### 4. Bổ sung (đánh dấu rõ: ngoài bài giảng)
- **`Display` cho enum**, dùng `f.pad(s)` để **tôn trọng width/fill/align** của người gọi: `[Nắng] [     Mưa] [***Nắng***]`.
- **Log cảm biến dạng cột** (`SensorReading`): `|#01   24.6C OK |`, `|#12   -3.2C ERR|`. Rộng cố định, nên log UART đọc dễ.
- **UART giả lập implement `fmt::Write`**: chỉ cần viết `write_str`, và `write!(uart, "T={:.1}\r\n", 24.56)` gửi ra các byte `[54, 3D, 32, 34, 2E, 36, 0D, 0A]`.

> 💡 **Embedded:** trên MCU, struct UART implement `core::fmt::Write`, nên `write!(uart, ...)` chạy được **không cần heap**. Màn hình **LCD 16x2** chính là trường hợp "width = 16": `{:<10}{:>6}` cho một dòng `"Temp      25.3C"` vừa khít.

### 5. 💻 Code đầy đủ (Bài 118–120)
📄 [exercises/s18_118_display_trait/src/main.rs](../exercises/s18_118_display_trait/src/main.rs) · chạy: `cargo run -q -p s18_118_display_trait`
```rust
//! Section 18 - Bài 118–120: Exercise — Implementing Display trait for user defined structure
//! Chạy: cargo run -q -p s18_118_display_trait
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::fmt; // trait Display nằm trong module std::fmt

struct Dog {
    weight: u8,
    age: u8,
    name: String,
}

// ── Lời giải của giảng viên (Bài 120) ──────────────────────────────
impl fmt::Display for Dog {
    // fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result<()>
    //     ⛔ error[E0107]: type alias takes 0 generic arguments but 1 generic argument was supplied
    //        (fmt::Result đã là Result<(), fmt::Error>)
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let Some(w) = f.width() {
            // Người gọi có chỉ định width, vd println!("{:15}", dog)
            writeln!(f, "{:^w$}", "Dog details", w = w * 2)?;
            writeln!(f, "{:<w$}{:>w$}", "Age", self.age)?;
            writeln!(f, "{:<w$}{:>w$}", "Weight", self.weight)?;
            writeln!(f, "{:<w$}{:>w$}", "Name", self.name)
        } else {
            // Mặc định: cột rộng 8
            writeln!(f, "{:^17}", "Dog details")?;
            writeln!(f, "{:<8}{:>8}", "Age", self.age)?;
            writeln!(f, "{:<8}{:>8}", "Weight", self.weight)?;
            writeln!(f, "{:<8}{:>8}", "Name", self.name)
        }
    }
}

// ── Bổ sung: Display cho dữ liệu cảm biến (log UART dạng cột) ──────
struct SensorReading {
    id: u8,
    temp_c: f32,
    ok: bool,
}

impl fmt::Display for SensorReading {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let status = if self.ok { "OK" } else { "ERR" };
        write!(f, "#{:02} {:>6.1}C {:<3}", self.id, self.temp_c, status)
    }
}

// ── Bổ sung: enum cũng implement Display được ──────────────────────
enum WeatherCondition {
    Sunny,
    Rainy,
}

impl fmt::Display for WeatherCondition {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let s = match self {
            WeatherCondition::Sunny => "Nắng",
            WeatherCondition::Rainy => "Mưa",
        };
        f.pad(s) // pad tôn trọng width/fill/align của người gọi
    }
}

// ── Bổ sung: "UART" giả lập implement fmt::Write → dùng được write!() ─
struct UartWriter {
    tx: Vec<u8>, // trên MCU: ghi vào thanh ghi TX
}

impl fmt::Write for UartWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.tx.extend_from_slice(s.as_bytes());
        Ok(())
    }
}

fn main() {
    let dog = Dog {
        weight: 10,
        age: 2,
        name: "Nacho".to_string(),
    };

    // println!("{}", dog) khi CHƯA implement Display:
    //     ⛔ error[E0277]: `Dog` doesn't implement `std::fmt::Display`
    //        note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead

    println!("[A] println!(\"{{dog}}\"):");
    print!("{dog}");
    println!("[B] println!(\"{{dog:15}}\"):");
    print!("{dog:15}");

    let s = dog.to_string(); // Display → có sẵn to_string() (blanket impl ToString)
    println!("[C] to_string() có {} dòng", s.lines().count());

    println!("[D] Bổ sung — log cảm biến:");
    for r in [
        SensorReading {
            id: 1,
            temp_c: 24.56,
            ok: true,
        },
        SensorReading {
            id: 12,
            temp_c: -3.2,
            ok: false,
        },
    ] {
        println!("    |{r}|");
    }

    println!(
        "[E] Bổ sung — enum + f.pad(): [{}] [{:>8}] [{:*^10}]",
        WeatherCondition::Sunny,
        WeatherCondition::Rainy,
        WeatherCondition::Sunny
    );

    use std::fmt::Write as _; // cần trait Write trong scope để gọi write! trên UartWriter / String
    let mut uart = UartWriter { tx: Vec::new() };
    write!(uart, "T={:.1}\r\n", 24.56).unwrap();
    println!("[F] Bổ sung — UART TX bytes: {:02X?}", uart.tx);
}
```
**Output:**
```
[A] println!("{dog}"):
   Dog details   
Age            2
Weight        10
Name       Nacho
[B] println!("{dog:15}"):
         Dog details          
Age                          2
Weight                      10
Name                     Nacho
[C] to_string() có 4 dòng
[D] Bổ sung — log cảm biến:
    |#01   24.6C OK |
    |#12   -3.2C ERR|
[E] Bổ sung — enum + f.pad(): [Nắng] [     Mưa] [***Nắng***]
[F] Bổ sung — UART TX bytes: [54, 3D, 32, 34, 2E, 36, 0D, 0A]
```

### 🏋️ Bài tập
**Bài 1:** implement `Display` cho `struct Point { x: i32, y: i32 }` in dạng `(x, y)`. Nếu người gọi dùng `{:#}` (alternate) thì in `Point { x = .., y = .. }`.
- **Lời giải:**
  ```rust
  impl fmt::Display for Point {
      fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
          if f.alternate() { write!(f, "Point {{ x = {}, y = {} }}", self.x, self.y) }
          else { write!(f, "({}, {})", self.x, self.y) }
      }
  }
  ```

**Bài 2 (embedded):** viết một dòng cho LCD 16 ký tự: nhãn căn trái, giá trị căn phải với 1 chữ số thập phân.
- **Lời giải:** `format!("{:<10}{:>6.1}", "Temp", 25.34)` → `"Temp        25.3"` (đúng 16 ký tự).

### ❓ Quiz
**Câu 1.** `fmt::Result<()>`?  A. OK  B. `E0107`
**Câu 2.** `f.width()` trả về gì khi gọi `println!("{}", dog)`?  A. `Some(0)`  B. `None`
**Câu 3.** `{:<w}` (thiếu `$`)?  A. OK  B. `unknown format trait 'w'`
**Câu 4.** `write!(f, "{}", self)` trong `Display`?  A. In đúng  B. Đệ quy vô hạn, tràn stack
**Câu 5.** `?` sau `writeln!` để làm gì?  A. Trả về ngay nếu lỗi  B. Bỏ qua lỗi

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Alias không nhận tham số |
| 2 | **B** | Không chỉ định width |
| 3 | **B** | Đã chạy thử |
| 4 | **B** | Đã chạy: stack overflow |
| 5 | **A** | Section 15 |

### 📌 Tóm tắt (Bài 118–120)
| Chủ đề | Nhớ gì |
|---|---|
| Display | `impl fmt::Display for T { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result }` · không derive được |
| Formatter | Do macro tạo · vừa là đích ghi vừa chứa tùy chọn (`width`, `fill`, `alternate`...) |
| Ghi | `write!` / `writeln!` + `?` · `f.pad()` tôn trọng width của người gọi |
| Width động | `{:<w$}` + `w = ...` · `{:<1$}` · `{:.*}` |
| Bẫy | Không in `self` trong `fmt` (tràn stack) |
| Miễn phí | `.to_string()` |

> 🔑 **Ý quan trọng nhất:** `Display` gắn **cách hiển thị** vào kiểu dữ liệu, nên mọi macro (`println!`, `format!`, `write!` ra UART) đều dùng được.

---

## Bài 121: Trait bounds

> Phần cơ bản (`T: PartialOrd + Copy`, `where`) đã có ở [Section 16: Generics](section16-generics.md). Bài này tập trung vào phần mới.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Đọc hiểu chuỗi lỗi khi dùng toán tử trên generic, và sửa bằng bound đúng
- Dùng bound có associated type (`Mul<Output = T>`), `where`, bound trên từng method
- Dùng `impl Trait` ở tham số và kiểu trả về

### 1. Từ lỗi tới bound đúng (ví dụ `Rectangle<T>`)
```rust
struct Rectangle<T> { width: T, height: T }
impl<T> Rectangle<T> { fn area(&self) -> T { self.width * self.height } }
```
| Bước | Bound | Lỗi |
|---|---|---|
| 1 | (không có) | ⛔ `error[E0369]: cannot multiply 'T' by 'T'`: không phải kiểu nào cũng nhân được (vd `String`) |
| 2 | `T: Mul<Output = T>` | ⛔ `error[E0507]: cannot move out of 'self.width' which is behind a shared reference` |
| 3 | `T: Mul<Output = T> + Copy` | ✅ |

**Bước 2:** trait `Mul` (slide trang 199–200):
```rust
trait Mul<Rhs = Self> {
    type Output;                              // associated type (Bài 117)
    fn mul(self, rhs: Rhs) -> Self::Output;   // nhận self THEO GIÁ TRỊ
}
```
- Phải ghi `Output = T` để kết quả nhân **cũng là `T`** (đúng kiểu trả về của `area`).
- `mul(self, ...)` **lấy giá trị**, mà `&self` chỉ cho mượn `self.width`, nên không move được. Thêm **`Copy`** để copy ra, hoặc đổi thành `fn area(self)` để lấy luôn quyền sở hữu.

**Trait bound = bộ lọc**: thu hẹp `T` xuống các kiểu **có đủ khả năng** cần dùng.

### 2. Cú pháp `where`
```rust
impl<T> Rectangle<T>
where
    T: Mul<Output = T> + Copy,      // dấu phẩy cuối dòng được phép
{
    fn area(&self) -> T { self.width * self.height }
}
```

### 3. Bound trên từng `impl` / method
```rust
impl<T: Display> Rectangle<T> {
    fn describe(&self) -> String { ... }   // chỉ có khi T: Display
}
```
`Rectangle<String>` vẫn **tạo được**, có `describe()`, nhưng **không có** `area()`:
```
r_s.area();
⛔ error[E0599]: the method `area` exists for struct `Rectangle<String>`, but its trait bounds were not satisfied
```

### 4. `impl Trait` (bổ sung)
```rust
fn show(x: impl Display) -> String { ... }     // = fn show<T: Display>(x: T)
fn status_text(ok: bool) -> impl Display { ... } // "trả về một kiểu nào đó có Display"
```

### 5. Đường dẫn trait (slide trang 206)
- Trait trong **prelude** (`Clone`, `Copy`, `PartialOrd`, `Iterator`...) dùng thẳng tên.
- Trait ở module khác: `impl std::fmt::Display for X`, hoặc `use std::fmt;` rồi `impl fmt::Display`. Đường dẫn đầy đủ giúp **phân biệt** khi hai module có trait **cùng tên** (vd `std::fmt::Write` và `std::io::Write`).

🆚 **So với C/C++:** C **không có** cơ chế ràng buộc kiểu cho macro hay `void*`. C++ có **concepts** (C++20): `template<typename T> requires std::integral<T>`, tương đương trait bound. Trước C++20, lỗi template rất dài và khó đọc.

> 💡 **Embedded:**
> ```rust
> fn average<T>(samples: &[T]) -> T
> where T: Copy + Add<Output = T> + Div<Output = T> + From<u8>
> ```
> Chạy được cho cả `u16` (ADC) và `f32`: kết quả `505` và `25`. ⚠️ Với `u16`, tổng có thể **tràn** (bản debug sẽ panic), nên thực tế cộng bằng `u32`.
>
> Driver generic `struct Bme280<I2C: embedded_hal::i2c::I2c> { i2c: I2C }`: bound đảm bảo đối tượng truyền vào **thật sự** có `write_read`.

### 6. 💻 Code đầy đủ
📄 [projects/s18_121_trait_bounds/src/main.rs](../projects/s18_121_trait_bounds/src/main.rs) · chạy: `cargo run -q -p s18_121_trait_bounds`
```rust
//! Section 18 - Bài 121: Trait bounds
//! Chạy: cargo run -q -p s18_121_trait_bounds
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::fmt::Display;
use std::ops::{Add, Div, Mul};

struct Rectangle<T> {
    width: T,
    height: T,
}

// impl<T> Rectangle<T> { fn area(&self) -> T { self.width * self.height } }
//     ⛔ error[E0369]: cannot multiply `T` by `T`
// impl<T: Mul<Output = T>> Rectangle<T> { ... }
//     ⛔ error[E0507]: cannot move out of `self.width` which is behind a shared reference
impl<T> Rectangle<T>
where
    T: Mul<Output = T> + Copy, // T nhân được (kết quả cũng là T) VÀ copy được
{
    fn area(&self) -> T {
        self.width * self.height
    }
}

// Method có bound RIÊNG: chỉ tồn tại khi T: Display
impl<T: Display> Rectangle<T> {
    fn describe(&self) -> String {
        format!("{} x {}", self.width, self.height)
    }
}

/// Cách khác không cần Copy: lấy luôn quyền sở hữu (self)
fn area_consume<T: Mul<Output = T>>(r: Rectangle<T>) -> T {
    r.width * r.height
}

/// impl Trait ở vị trí tham số = đường tắt cho <T: Display>
fn show(x: impl Display) -> String {
    format!("<{x}>")
}

/// Trả về impl Trait: "một kiểu nào đó có Display", người gọi không cần biết cụ thể
fn status_text(ok: bool) -> impl Display {
    if ok { "OK" } else { "FAIL" }
}

/// Embedded: trung bình cho mọi kiểu số
fn average<T>(samples: &[T]) -> T
where
    T: Copy + Add<Output = T> + Div<Output = T> + From<u8>,
{
    let mut sum = T::from(0);
    for &s in samples {
        sum = sum + s; // ⚠️ với u16, tổng có thể TRÀN (debug: panic)
    }
    sum / T::from(samples.len() as u8)
}

fn main() {
    let r_int = Rectangle {
        width: 4,
        height: 5,
    };
    let r_f = Rectangle {
        width: 2.5,
        height: 4.0,
    };
    println!("[1] area i32 = {}, area f64 = {}", r_int.area(), r_f.area());
    println!("[1] describe = {}", r_int.describe());

    let r_s = Rectangle {
        width: String::from("a"),
        height: String::from("b"),
    };
    // r_s.area();
    //     ⛔ error[E0599]: the method `area` exists for struct `Rectangle<String>`, but its trait bounds were not satisfied
    println!(
        "[2] Rectangle<String> vẫn tạo được, có describe = {}",
        r_s.describe()
    );

    println!(
        "[3] area_consume = {}",
        area_consume(Rectangle {
            width: 3,
            height: 7
        })
    );
    println!(
        "[4] show(42) = {}, show(\"hi\") = {}, status = {}",
        show(42),
        show("hi"),
        status_text(true)
    );

    let adc: [u16; 4] = [500, 510, 490, 520];
    let temps: [f32; 3] = [24.5, 25.0, 25.5];
    println!(
        "[5] average u16 = {}, average f32 = {}",
        average(&adc),
        average(&temps)
    );
}
```
**Output:**
```
[1] area i32 = 20, area f64 = 10
[1] describe = 4 x 5
[2] Rectangle<String> vẫn tạo được, có describe = a x b
[3] area_consume = 21
[4] show(42) = <42>, show("hi") = <hi>, status = OK
[5] average u16 = 505, average f32 = 25
```

### 🏋️ Bài tập
**Bài 1:** viết `fn largest<T>(v: &[T]) -> T` trả phần tử lớn nhất. Cần bound gì?
- **Lời giải:** `where T: PartialOrd + Copy` (so sánh + copy ra). Thân hàm: `let mut m = v[0]; for &x in v { if x > m { m = x; } } m`.

**Bài 2:** thêm cho `Rectangle<T>` method `perimeter` chỉ khi `T: Add<Output = T> + Copy`.
- **Lời giải:** `impl<T: Add<Output = T> + Copy> Rectangle<T> { fn perimeter(&self) -> T { self.width + self.width + self.height + self.height } }`.

### ❓ Quiz
**Câu 1.** Vì sao cần `Output = T` trong `Mul<Output = T>`?  A. Để kết quả nhân là `T`  B. Không cần
**Câu 2.** Vì sao cần thêm `Copy`?  A. `mul(self)` lấy giá trị, mà ta chỉ có `&self`  B. Cho nhanh
**Câu 3.** `Rectangle<String>.area()`?  A. Lỗi `E0599`, bound không thỏa  B. Panic
**Câu 4.** `fn f(x: impl Display)` tương đương?  A. `fn f<T: Display>(x: T)`  B. `fn f(x: &dyn Display)`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Associated type |
| 2 | **A** | `E0507` |
| 3 | **A** | Đã chạy thử |
| 4 | **A** | Static dispatch |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Bound | Lọc `T` theo khả năng: `T: Mul<Output = T> + Copy` |
| Chuỗi lỗi | `E0369` (thiếu trait) → `E0507` (cần Copy) → `E0599` (bound không thỏa khi gọi) |
| `where` | Tách bound cho dễ đọc |
| Theo method | `impl<T: Display>` riêng → method chỉ có khi thỏa |
| `impl Trait` | Tham số = generic · kiểu trả về = "một kiểu nào đó" |

> 🔑 **Ý quan trọng nhất:** đọc lỗi compiler, **thêm đúng trait mà nó yêu cầu**. Bound chính là danh sách "khả năng cần có".

---

## Bài 122: Trait objects and Virtual table

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu vì sao `Vec<dyn Shape>` không được, còn `Vec<&dyn Shape>` thì được
- Vẽ được fat pointer và vtable
- So sánh static và dynamic dispatch, và hiểu vtable của Rust khác C++ ở đâu

### 1. Bài toán: một danh sách chứa nhiều kiểu hình
```rust
trait Shape { fn area(&self) -> f64; }
struct Circle { radius: f64 }               // radius 3.0
struct Rectangle { width: f64, height: f64 } // 4 x 5
```
| Thử | Kết quả |
|---|---|
| `vec![circle, rectangle]` | ⛔ `E0308 mismatched types`: Vec chỉ chứa **một kiểu** |
| `vec![&circle, &rectangle]` | ⛔ `E0308`: `&Circle` khác `&Rectangle` |
| `let v: Vec<dyn Shape>` | ⛔ `error[E0277]: the size for values of type 'dyn Shape' cannot be known at compilation time` |
| `let v: Vec<&dyn Shape> = vec![&circle, &rectangle];` | ✅ |

**Vì sao `dyn Shape` không biết kích thước?** `dyn Shape` = "**bất kỳ** kiểu nào implement Shape". `Circle` 8 byte, `Rectangle` 16 byte, nên kích thước **không cố định**. Đây là **DST** (Dynamically Sized Type). Vec cần mỗi phần tử **cùng kích thước**.

**Giải pháp:** đặt `dyn Shape` **sau một con trỏ**. Con trỏ luôn có kích thước cố định. `&Circle` được **tự động ép** thành `&dyn Shape` (unsizing coercion).

### 2. ⭐ Fat pointer và vtable
```
 vec_of_shapes (stack)            heap buffer của Vec: các &dyn Shape (16 byte mỗi cái)
 ┌──────────┐        ┌────────────────────────────┬────────────────────────────┐
 │ ptr ─────┼──────► │ data ptr │ vtable ptr      │ data ptr │ vtable ptr      │
 │ len = 2  │        └────┬─────┴──────┬──────────┴────┬─────┴──────┬──────────┘
 │ cap      │             │            │               │            │
 └──────────┘             ▼            │               ▼            │
               circle {radius: 3.0}    │     rectangle {4.0, 5.0}   │
               (8 byte, trên stack)    │     (16 byte, trên stack)  │
                                       ▼                            ▼
                    vtable <Circle as Shape>          vtable <Rectangle as Shape>   (.rodata / Flash)
                    ┌──────────────────────┐          ┌──────────────────────┐
                    │ drop_in_place        │          │ drop_in_place        │
                    │ size  = 8            │          │ size  = 16           │
                    │ align = 8            │          │ align = 8            │
                    │ area  → Circle::area │          │ area  → Rect::area   │
                    └──────────────────────┘          └──────────────────────┘
```
Đo thật: `&Circle` = **8 byte**, `&dyn Shape` = **16 byte**. Bài giảng nói "4 + 4 byte" là trên máy 32-bit. `size_of_val` qua `&dyn` đọc **size từ vtable**: circle = 8, rectangle = 16.

**Khi gọi `shape.area()`** (dynamic dispatch):
```
1. đọc vtable ptr từ fat pointer
2. lấy con trỏ hàm `area` trong vtable
3. gọi hàm đó, truyền data ptr làm &self
```
Mỗi cặp **(kiểu, trait)** có **đúng một vtable**: tạo lúc compile, nằm trong vùng read-only (Flash trên MCU).

### 3. ⭐ So sánh với C và C++
**C (tự viết tay):**
```c
struct shape_ops { double (*area)(const void *self); };              // vtable
struct shape     { const struct shape_ops *ops; const void *self; }; // ≈ &dyn Shape
double a = s.ops->area(s.self);
```
Rust tạo ra **chính xác** cấu trúc này, nhưng tự động và kiểm tra kiểu.

**C++ vs Rust: vptr nằm ở đâu?**
| | C++ `virtual` | Rust `dyn Trait` |
|---|---|---|
| Con trỏ vtable nằm ở | **Bên trong mỗi object** (vptr ẩn) | **Trong con trỏ** (fat pointer) |
| `sizeof(Circle)` | 8 + 8 (vptr) = 16 | **8**: không có gì ẩn |
| Dùng kiểu không qua `dyn` | Vẫn mang vptr | **Không tốn gì** |
| Biến kiểu có sẵn thành trait object | Phải thiết kế trước (kế thừa) | Kiểu nào implement trait cũng được |

### 4. Static vs dynamic dispatch
| | Static `<T: Shape>` | Dynamic `&dyn Shape` |
|---|---|---|
| Quyết định | Lúc compile (monomorphization, [Bài 105](section16-generics.md)) | Lúc chạy (vtable) |
| Tốc độ | Nhanh nhất, inline được | Thêm một lần gọi gián tiếp |
| Code sinh ra | Một bản cho **mỗi** kiểu (tốn Flash) | **Một** bản + một vtable mỗi kiểu |
| Trộn nhiều kiểu trong 1 danh sách | ❌ | ✅ |

### 5. Dyn-compatibility (bổ sung)
Không phải trait nào cũng làm trait object được. Ví dụ trait có method trả về `Self`:
```rust
trait Cloner { fn dup(&self) -> Self; }
fn f(x: &dyn Cloner) {}
// ⛔ error[E0038]: the trait `Cloner` is not dyn compatible
```
Lý do: qua `dyn`, compiler không biết `Self` là kiểu nào, nên không biết kích thước giá trị trả về. Method generic cũng gây ra vấn đề tương tự.

> 💡 **Embedded:**
> - **Bảng driver / HAL ops** trong C = vtable, và trong Rust là `&dyn Trait`.
> - Đánh đổi Flash: `dyn` thì **một bản code + vtable mỗi kiểu**, còn generic thì **một bản code cho mỗi kiểu**. Firmware nhiều kiểu cảm biến mà Flash ít thì `dyn` có thể nhỏ hơn.
> - **Logger** nhận `&mut dyn core::fmt::Write`: cùng code log, đích có thể là UART, RTT hay buffer. Code mẫu ghi vào `String`.

### 6. 💻 Code đầy đủ
📄 [projects/s18_122_trait_objects_vtable/src/main.rs](../projects/s18_122_trait_objects_vtable/src/main.rs) · chạy: `cargo run -q -p s18_122_trait_objects_vtable`
```rust
//! Section 18 - Bài 122: Trait objects and Virtual table
//! Chạy: cargo run -q -p s18_122_trait_objects_vtable
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

trait Shape {
    fn area(&self) -> f64;
}

struct Circle {
    radius: f64,
}

struct Rectangle {
    width: f64,
    height: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

fn print_area(shape: &dyn Shape) {
    println!("    area = {:.2}", shape.area()); // dynamic dispatch qua vtable
}

// Bổ sung: trait KHÔNG dyn-compatible
// trait Cloner { fn dup(&self) -> Self; }
// fn f(x: &dyn Cloner) {}
//     ⛔ error[E0038]: the trait `Cloner` is not dyn compatible

/// Logger nhận BẤT KỲ đích ghi nào: String, UART, RTT...
fn log_line(out: &mut dyn std::fmt::Write, msg: &str) {
    let _ = writeln!(out, "[LOG] {msg}");
}

fn main() {
    let circle = Circle { radius: 3.0 };
    let rectangle = Rectangle {
        width: 4.0,
        height: 5.0,
    };

    // let v = vec![circle, rectangle];       ⛔ error[E0308]: mismatched types
    // let v = vec![&circle, &rectangle];     ⛔ error[E0308]: mismatched types
    // let v: Vec<dyn Shape> = Vec::new();
    //     ⛔ error[E0277]: the size for values of type `dyn Shape` cannot be known at compilation time

    let vec_of_shapes: Vec<&dyn Shape> = vec![&circle, &rectangle]; // &Circle → &dyn Shape
    println!("[1] Vec<&dyn Shape>:");
    for shape in &vec_of_shapes {
        print_area(*shape);
    }

    println!(
        "[2] size_of: Circle = {}, Rectangle = {}, &Circle = {}, &dyn Shape = {}",
        size_of::<Circle>(),
        size_of::<Rectangle>(),
        size_of::<&Circle>(),
        size_of::<&dyn Shape>()
    );
    println!(
        "[2] size_of_val qua &dyn (đọc từ vtable): circle = {}, rectangle = {}",
        size_of_val(vec_of_shapes[0]),
        size_of_val(vec_of_shapes[1])
    );
    println!(
        "[2] data ptr: circle @ {:p}, rectangle @ {:p} (trỏ vào biến trên stack)",
        vec_of_shapes[0] as *const dyn Shape as *const u8,
        vec_of_shapes[1] as *const dyn Shape as *const u8
    );

    let mut buf = String::new();
    log_line(&mut buf, "boot ok");
    log_line(&mut buf, "sensor ready");
    print!("[3] &mut dyn Write → String:\n{buf}");
}
```
**Output:**
```
[1] Vec<&dyn Shape>:
    area = 28.27
    area = 20.00
[2] size_of: Circle = 8, Rectangle = 16, &Circle = 8, &dyn Shape = 16
[2] size_of_val qua &dyn (đọc từ vtable): circle = 8, rectangle = 16
[2] data ptr: circle @ 0xb1475ff3b8, rectangle @ 0xb1475ff3c0 (trỏ vào biến trên stack)
[3] &mut dyn Write → String:
[LOG] boot ok
[LOG] sensor ready
```

### 🏋️ Bài tập
**Bài 1:** thêm `struct Triangle { base: f64, height: f64 }` vào danh sách, rồi tính **tổng diện tích**.
- **Lời giải:** implement `Shape` (`0.5 * base * height`), thêm `&triangle` vào Vec, rồi `let total: f64 = vec_of_shapes.iter().map(|s| s.area()).sum();`.

**Bài 2:** trait `Shape` có thêm `fn scaled(&self, k: f64) -> Self;`. Có dùng `&dyn Shape` được nữa không? Sửa thế nào?
- **Lời giải:** **không** (`E0038`). Sửa bằng cách thêm `where Self: Sized` vào method đó: `fn scaled(&self, k: f64) -> Self where Self: Sized;`. Method này khi đó **không gọi được qua `dyn`**, nhưng trait vẫn dyn-compatible.

### ❓ Quiz
**Câu 1.** Vì sao `Vec<dyn Shape>` không được?  A. `dyn Shape` không biết kích thước (DST)  B. Trait không đặt trong Vec được
**Câu 2.** `size_of::<&dyn Shape>()` (64-bit)?  A. 8  B. 16
**Câu 3.** Vtable nằm ở đâu?  A. Trong mỗi object  B. Vùng read-only, một vtable cho mỗi (kiểu, trait)
**Câu 4.** `size_of::<Circle>()` có thêm vptr như C++ không?  A. Có  B. Không, vẫn 8
**Câu 5.** Trait có `fn dup(&self) -> Self` làm `dyn` được không?  A. Có  B. Không (`E0038`)

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | 8 hay 16 byte? |
| 2 | **B** | Data ptr + vtable ptr |
| 3 | **B** | |
| 4 | **B** | vptr nằm trong con trỏ |
| 5 | **B** | Không biết kích thước `Self` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| DST | `dyn Trait` không có kích thước cố định → luôn đặt sau con trỏ (`&dyn`, `Box<dyn>`) |
| Fat pointer | Data ptr + vtable ptr (16 byte) |
| Vtable | Mỗi (kiểu, trait) một vtable: drop, size, align, các method |
| Gọi | Đọc vtable → lấy con trỏ hàm → gọi với data ptr |
| So C++ | vptr nằm trong **con trỏ**, không nằm trong object |

> 🔑 **Ý quan trọng nhất:** `&dyn Trait` = cặp `(void *self, const ops *vtable)` mà dân C vẫn tự viết, nhưng được compiler tạo ra và kiểm tra.

---

## Bài 123: Boxing the DST

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Phân biệt `Vec<&dyn Shape>` (mượn) và `Vec<Box<dyn Shape>>` (sở hữu)
- Hiểu `Box<T>`: smart pointer đặt dữ liệu lên heap, tự giải phóng
- Biết các cách thay thế khi không có heap (enum dispatch)

### 1. `Vec<&dyn Shape>` chỉ **mượn**
Bản gốc vẫn dùng được sau vòng lặp: `circle.radius` in ra `1` (đã chạy). Nhưng mọi tham chiếu phải **sống ngắn hơn** biến gốc.

### 2. `Box<T>`: đặt giá trị lên heap
```rust
let a = Box::new(10);    // 10 nằm trên HEAP, a: Box<i32> nằm trên stack
```
- `Box` (module `std::boxed`) là **smart pointer**:
  - giữ con trỏ thô bên trong (không lộ ra ngoài);
  - **tự giải phóng** khi hết scope, không cần `free`/`delete`;
  - **một chủ sở hữu** duy nhất, tuân theo quy tắc ownership và borrowing.
- **Kích thước Box luôn cố định** (hình ảnh: cái hộp đặt trên sàn, đồ to hay nhỏ thì cái hộp vẫn vậy):

| Kiểu | Kích thước (đo thật) |
|---|---|
| `Box<i32>` | **8** byte (1 con trỏ) |
| `Box<dyn Shape>` | **16** byte (fat: data + vtable) |
| `Box<[u8]>` | **16** byte (fat: data + len) |

### 3. ⭐ `Vec<Box<dyn Shape>>`: **sở hữu** các trait object
```rust
let vec_of_shapes: Vec<Box<dyn Shape>> = vec![Box::new(c2), Box::new(r2)];
println!("{}", c2.radius);
// ⛔ error[E0382]: borrow of moved value: `c2`   (c2 đã bị move vào Box)
```
Gọi method: `shape.area()` tự deref (hoặc `(*shape).area()`).

**Hai cách duyệt:**
```rust
// Bài giảng: hàm nhận Box theo giá trị → LẤY quyền sở hữu, Vec bị tiêu thụ
fn print_area(shape: Box<dyn Shape>) { ... }
for shape in vec_of_shapes { print_area(shape); }   // mỗi Box drop ngay sau khi in

// Bổ sung, tốt hơn: chỉ mượn → Vec còn nguyên
fn print_area_ref(shape: &dyn Shape) { ... }
for shape in &vec_of_shapes { print_area_ref(shape.as_ref()); }   // hoặc &**shape
```
Output thật với `Drop` in ra lúc giải phóng:
```
    area = 28.27
    🧹 drop Circle(r = 3)          ← drop ngay khi print_area kết thúc
    area = 20.00
    🧹 drop Rectangle(4 x 5)
```

🆚 **So với C/C++:**
| | C | C++ | Rust |
|---|---|---|---|
| Cấp phát | `malloc` | `std::make_unique<Circle>()` | `Box::new(circle)` |
| Đa hình | `void *` + struct ops | `std::unique_ptr<Shape>` + `virtual` | `Box<dyn Shape>` |
| Giải phóng | **Tự** `free` (dễ quên hoặc free 2 lần) | Tự động | Tự động |
| Dùng sau khi move | Không ai cấm | `unique_ptr` thành null, dùng thì UB | **Lỗi compile** `E0382` |

> 💡 **Embedded:** `Box` cần **heap** (crate `alloc` + global allocator). `no_std` không có allocator thì dùng:
> - `&dyn Trait` trỏ tới các biến `static` / mảng,
> - hoặc **enum dispatch**, thường được ưu tiên trên MCU:
>   ```rust
>   enum AnyShape { Circle(Circle), Rect(Rectangle) }
>   impl AnyShape { fn area(&self) -> f64 { match self { AnyShape::Circle(c) => c.area(), AnyShape::Rect(r) => r.area() } } }
>   ```
>   Không heap, không vtable, `size_of::<AnyShape>()` = **24** (lớn nhất + tag), chứa được trong một mảng thường.

Bố cục bộ nhớ chi tiết của `Vec<Box<dyn Shape>>` ở [Bài 124](#bài-124-memory-layout-of-boxdyn-trait).

### 4. 💻 Code đầy đủ
📄 [projects/s18_123_box_dyn/src/main.rs](../projects/s18_123_box_dyn/src/main.rs) · chạy: `cargo run -q -p s18_123_box_dyn`
```rust
//! Section 18 - Bài 123: Boxing the DST
//! Chạy: cargo run -q -p s18_123_box_dyn
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

trait Shape {
    fn area(&self) -> f64;
}

struct Circle {
    radius: f64,
}

struct Rectangle {
    width: f64,
    height: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

impl Drop for Circle {
    fn drop(&mut self) {
        println!("    🧹 drop Circle(r = {})", self.radius);
    }
}

impl Drop for Rectangle {
    fn drop(&mut self) {
        println!("    🧹 drop Rectangle({} x {})", self.width, self.height);
    }
}

/// Bài giảng: nhận Box theo giá trị → LẤY quyền sở hữu, drop khi hàm kết thúc
fn print_area(shape: Box<dyn Shape>) {
    println!("    area = {:.2}", shape.area()); // tự deref; (*shape).area() cũng được
}

/// Bổ sung: chỉ mượn → Vec không bị tiêu thụ
fn print_area_ref(shape: &dyn Shape) {
    println!("    area = {:.2}", shape.area());
}

// Bổ sung: enum dispatch — không cần heap (hợp với MCU)
enum AnyShape {
    Circle(Circle),
    Rect(Rectangle),
}

impl AnyShape {
    fn area(&self) -> f64 {
        match self {
            AnyShape::Circle(c) => c.area(),
            AnyShape::Rect(r) => r.area(),
        }
    }
}

fn main() {
    // ── 1. Vec<&dyn Shape> chỉ MƯỢN ─────────────────────────────────
    let circle = Circle { radius: 1.0 };
    let rectangle = Rectangle {
        width: 2.0,
        height: 3.0,
    };
    let borrowed: Vec<&dyn Shape> = vec![&circle, &rectangle];
    println!("[1] Vec<&dyn Shape> (mượn):");
    for s in &borrowed {
        print_area_ref(*s);
    }
    println!("[1] circle.radius vẫn dùng được: {}", circle.radius);

    // ── 2. Box<T>: đặt giá trị lên heap ─────────────────────────────
    let a = Box::new(10);
    println!(
        "[2] Box::new(10) = {a}, heap @ {:p} · size_of::<Box<i32>>() = {}",
        &*a,
        size_of::<Box<i32>>()
    );
    println!(
        "[2] size_of: Box<dyn Shape> = {}, Box<[u8]> = {} (fat pointer)",
        size_of::<Box<dyn Shape>>(),
        size_of::<Box<[u8]>>()
    );

    // ── 3. Vec<Box<dyn Shape>>: SỞ HỮU các trait object ────────────
    let c2 = Circle { radius: 3.0 };
    let r2 = Rectangle {
        width: 4.0,
        height: 5.0,
    };
    let vec_of_shapes: Vec<Box<dyn Shape>> = vec![Box::new(c2), Box::new(r2)];
    // println!("{}", c2.radius);
    //     ⛔ error[E0382]: borrow of moved value: `c2`
    println!("[3] duyệt bằng tham chiếu (Vec còn nguyên):");
    for shape in &vec_of_shapes {
        print_area_ref(shape.as_ref()); // hoặc &**shape
    }
    println!("[3] duyệt theo giá trị như bài giảng (Vec bị tiêu thụ, mỗi Box drop sau khi in):");
    for shape in vec_of_shapes {
        print_area(shape);
    }

    // ── 4. Enum dispatch: không heap, không vtable ──────────────────
    let shapes = [
        AnyShape::Circle(Circle { radius: 0.5 }),
        AnyShape::Rect(Rectangle {
            width: 1.0,
            height: 1.0,
        }),
    ];
    println!(
        "[4] enum dispatch: {:.2}, {:.2} · size_of::<AnyShape>() = {}",
        shapes[0].area(),
        shapes[1].area(),
        size_of::<AnyShape>()
    );
    println!("[5] hết main → drop các biến còn lại:");
}
```
**Output** (địa chỉ thay đổi mỗi lần chạy):
```
[1] Vec<&dyn Shape> (mượn):
    area = 3.14
    area = 6.00
[1] circle.radius vẫn dùng được: 1
[2] Box::new(10) = 10, heap @ 0x17a63338ee0 · size_of::<Box<i32>>() = 8
[2] size_of: Box<dyn Shape> = 16, Box<[u8]> = 16 (fat pointer)
[3] duyệt bằng tham chiếu (Vec còn nguyên):
    area = 28.27
    area = 20.00
[3] duyệt theo giá trị như bài giảng (Vec bị tiêu thụ, mỗi Box drop sau khi in):
    area = 28.27
    🧹 drop Circle(r = 3)
    area = 20.00
    🧹 drop Rectangle(4 x 5)
[4] enum dispatch: 0.79, 1.00 · size_of::<AnyShape>() = 24
[5] hết main → drop các biến còn lại:
    🧹 drop Circle(r = 0.5)
    🧹 drop Rectangle(1 x 1)
    🧹 drop Rectangle(2 x 3)
    🧹 drop Circle(r = 1)
```

### 🏋️ Bài tập
**Bài 1:** viết `fn make_shape(kind: &str) -> Box<dyn Shape>` trả `Circle` khi `kind == "circle"`, còn lại trả `Rectangle`.
- **Lời giải:** `fn make_shape(kind: &str) -> Box<dyn Shape> { if kind == "circle" { Box::new(Circle { radius: 1.0 }) } else { Box::new(Rectangle { width: 1.0, height: 2.0 }) } }`. Hai nhánh trả **hai kiểu khác nhau**, và đó là lý do phải dùng `Box<dyn>`.

**Bài 2:** đổi `Vec<Box<dyn Shape>>` sang enum dispatch cho firmware không có heap.
- **Lời giải:** như `AnyShape` ở trên: `let shapes = [AnyShape::Circle(..), AnyShape::Rect(..)];` (mảng tĩnh, không heap).

### ❓ Quiz
**Câu 1.** `size_of::<Box<i32>>()`?  A. 4  B. 8
**Câu 2.** `Vec<Box<dyn Shape>>` sở hữu hay mượn?  A. Sở hữu  B. Mượn
**Câu 3.** `for s in vec { print_area(s) }` với `print_area(s: Box<dyn Shape>)`: dùng `vec` sau đó được không?  A. Được  B. Không, đã bị tiêu thụ
**Câu 4.** MCU không có heap thì thay `Box<dyn>` bằng gì?  A. Enum dispatch / `&dyn` tới static  B. Không có cách

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Một con trỏ |
| 2 | **A** | Box là chủ sở hữu |
| 3 | **B** | Duyệt theo giá trị |
| 4 | **A** | |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `Box<T>` | Smart pointer, dữ liệu trên heap, tự giải phóng, một chủ sở hữu |
| `Box<dyn Trait>` | Sở hữu trait object · fat pointer 16 byte |
| Mượn hay sở hữu | `Vec<&dyn T>` (mượn) / `Vec<Box<dyn T>>` (sở hữu) |
| Duyệt | `for s in &v { f(s.as_ref()) }` để giữ Vec |
| Không heap | Enum dispatch |

> 🔑 **Ý quan trọng nhất:** `Box<dyn Trait>` = `std::unique_ptr<Base>` của C++, nhưng dùng sau khi move là lỗi compile.

---

## Bài 124: Memory layout of Box<dyn Trait>

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu mô hình trong bài giảng, và **bố cục thật** của Rust (đã đo)
- Biết vì sao Rust đặt con trỏ vtable trong **con trỏ** chứ không trong **object**

### 1. Mô hình trong bài giảng
Giảng viên vẽ mỗi `Box::new(circle)` / `Box::new(rectangle)` như một vùng heap chứa **cả dữ liệu lẫn vtable pointer**:
- Circle: 8 byte dữ liệu + 4 byte vptr = 12
- Rectangle: 16 + 4 = 20

Từ đó kết luận: `dyn Shape` là DST (12 hay 20, không cố định), còn **Box thì cố định**. Cú pháp ép kiểu tường minh: `Box::new(circle) as Box<dyn Shape>`.

> ⚠️ Kết luận "**DST thay đổi, Box cố định**" là **đúng**. Nhưng hình vẽ **đặt vptr bên trong object** là cách của **C++**. Rust **không** làm vậy. Các con số đo thật bên dưới cho thấy điều này.

### 2. ⭐ Bố cục thật của Rust (đã đo)
| Đo | Kết quả | Ý nghĩa |
|---|---|---|
| `size_of::<Circle>()` | **8** | Chỉ có `radius`, **không** có vptr ẩn |
| `size_of::<Rectangle>()` | **16** | |
| `size_of::<Box<Circle>>()` | **8** | Con trỏ mỏng (kiểu đã biết) |
| `size_of::<Box<dyn Shape>>()` | **16** | **Fat pointer**: data ptr + vtable ptr |
| `size_of_val(&*boxed_circle)` | **8** | Vùng heap của Circle chỉ 8 byte, size đọc **từ vtable** |
| `size_of_val(&*boxed_rect)` | **16** | |
| Buffer của `Vec<Box<dyn Shape>>` (2 phần tử) | 2 × 16 = **32** byte | Mỗi phần tử là một fat pointer |

```
 Stack                    Heap: buffer của Vec              Heap: các vùng cấp phát riêng
 vec_of_shapes            (phần tử 16 byte, cách nhau 0x10)
 ┌───────────┐            ┌──────────────┬──────────────┐
 │ ptr ──────┼──────────► │ data ptr ────┼──────────────┼──► [ radius = 3.0 ]            8 byte
 │ len = 2   │  @..bd70   │ vtable ptr ─┐│              │
 │ cap = 2   │            ├─────────────┼┼──────────────┤
 └───────────┘  @..bd80   │ data ptr ───┼┼──────────────┼──► [ width 4.0 | height 5.0 ] 16 byte
                          │ vtable ptr ┐││              │
                          └────────────┼┼┴──────────────┘
                                       │└──► vtable <Circle as Shape>     (.rodata / Flash)
                                       │     [drop_in_place | size=8  | align=8 | area]
                                       └───► vtable <Rectangle as Shape>
                                             [drop_in_place | size=16 | align=8 | area]
```
Địa chỉ thật (một lần chạy): phần tử 0 @ `…bd70` → dữ liệu @ `…4ea0` (8 byte); phần tử 1 @ `…bd80` → dữ liệu @ `…cc90` (16 byte). Hai vùng heap riêng, và **không có vptr** trong đó.

### 3. Vì sao Rust chọn fat pointer?
| Lý do | Giải thích |
|---|---|
| **Không tốn bộ nhớ cho mỗi object** | Một mảng 1000 `Circle` vẫn là 8000 byte. C++ sẽ thêm 1000 vptr (8000 byte nữa) |
| **Kiểu nào cũng thành trait object được** | Không cần thiết kế trước. `i32` cũng có thể là `&dyn Display` |
| **Dùng tĩnh thì không tốn gì** | Cùng một `Circle`, dùng trực tiếp thì không có vptr |
| **Một kiểu, nhiều trait** | `&dyn Shape` và `&dyn Debug` của cùng object trỏ tới **hai vtable khác nhau** |

Đánh đổi: con trỏ to gấp đôi (16 byte thay vì 8).

> 💡 **Embedded:** struct dùng cho **thanh ghi** hay **gói tin** không bao giờ bị nhét vptr ẩn vào (khác C++ khi class có `virtual`). Bố cục `#[repr(C)]` vẫn đúng như khai báo, kể cả khi kiểu đó implement trait và được dùng qua `dyn`.

### 4. 💻 Code đầy đủ
📄 [projects/s18_124_box_dyn_layout/src/main.rs](../projects/s18_124_box_dyn_layout/src/main.rs) · chạy: `cargo run -q -p s18_124_box_dyn_layout`
```rust
//! Section 18 - Bài 124: Memory layout of Box<dyn Trait>
//! Chạy: cargo run -q -p s18_124_box_dyn_layout

trait Shape {
    fn area(&self) -> f64;
}

struct Circle {
    radius: f64,
}

struct Rectangle {
    width: f64,
    height: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

fn data_ptr(b: &dyn Shape) -> *const u8 {
    b as *const dyn Shape as *const u8 // bỏ phần vtable, chỉ giữ địa chỉ dữ liệu
}

fn main() {
    let boxed_circle = Box::new(Circle { radius: 3.0 }) as Box<dyn Shape>; // ép kiểu tường minh
    let boxed_rect: Box<dyn Shape> = Box::new(Rectangle {
        width: 4.0,
        height: 5.0,
    });

    // ── 1. Kích thước: Box<dyn> là fat pointer, dữ liệu KHÔNG chứa vptr ─
    println!(
        "[1] size_of: Circle = {}, Rectangle = {} (không có vptr ẩn bên trong)",
        size_of::<Circle>(),
        size_of::<Rectangle>()
    );
    println!(
        "[1] size_of::<Box<Circle>>() = {}, size_of::<Box<dyn Shape>>() = {} (data ptr + vtable ptr)",
        size_of::<Box<Circle>>(),
        size_of::<Box<dyn Shape>>()
    );
    println!(
        "[1] size_of_val(&*boxed_circle) = {}, size_of_val(&*boxed_rect) = {} (đọc từ vtable)",
        size_of_val(&*boxed_circle),
        size_of_val(&*boxed_rect)
    );

    // ── 2. Vec<Box<dyn Shape>>: buffer chứa các fat pointer 16 byte ───
    let vec_of_shapes: Vec<Box<dyn Shape>> = vec![boxed_circle, boxed_rect];
    println!(
        "[2] Vec buffer @ {:p}, len {} × {} byte = {} byte",
        vec_of_shapes.as_ptr(),
        vec_of_shapes.len(),
        size_of::<Box<dyn Shape>>(),
        vec_of_shapes.len() * size_of::<Box<dyn Shape>>()
    );
    for (i, s) in vec_of_shapes.iter().enumerate() {
        println!(
            "[2]   phần tử {i} @ {:p} → dữ liệu heap riêng @ {:p} ({} byte), area = {:.2}",
            s,
            data_ptr(s.as_ref()),
            size_of_val(s.as_ref()),
            s.area()
        );
    }

    // ── 3. Cùng kiểu → dùng chung một vtable (so phần metadata) ─────
    let c1: Box<dyn Shape> = Box::new(Circle { radius: 1.0 });
    let c2: Box<dyn Shape> = Box::new(Circle { radius: 2.0 });
    let r1: Box<dyn Shape> = Box::new(Rectangle {
        width: 1.0,
        height: 1.0,
    });
    println!(
        "[3] 2 Circle khác dữ liệu? {} · cùng kích thước theo vtable? {} · Circle vs Rectangle kích thước: {} vs {}",
        data_ptr(c1.as_ref()) != data_ptr(c2.as_ref()),
        size_of_val(c1.as_ref()) == size_of_val(c2.as_ref()),
        size_of_val(c1.as_ref()),
        size_of_val(r1.as_ref())
    );
}
```
**Output** (địa chỉ thay đổi mỗi lần chạy):
```
[1] size_of: Circle = 8, Rectangle = 16 (không có vptr ẩn bên trong)
[1] size_of::<Box<Circle>>() = 8, size_of::<Box<dyn Shape>>() = 16 (data ptr + vtable ptr)
[1] size_of_val(&*boxed_circle) = 8, size_of_val(&*boxed_rect) = 16 (đọc từ vtable)
[2] Vec buffer @ 0x15de7f2bd70, len 2 × 16 byte = 32 byte
[2]   phần tử 0 @ 0x15de7f2bd70 → dữ liệu heap riêng @ 0x15de7f24ea0 (8 byte), area = 28.27
[2]   phần tử 1 @ 0x15de7f2bd80 → dữ liệu heap riêng @ 0x15de7f2cc90 (16 byte), area = 20.00
[3] 2 Circle khác dữ liệu? true · cùng kích thước theo vtable? true · Circle vs Rectangle kích thước: 8 vs 16
```

### 🏋️ Bài tập
**Bài 1:** `Vec<Box<dyn Shape>>` có 100 Circle và 100 Rectangle. Tính tổng bộ nhớ heap (bỏ qua overhead của allocator).
- **Lời giải:** buffer của Vec = 200 × 16 = **3200** byte. Dữ liệu = 100 × 8 + 100 × 16 = **2400** byte. Tổng **5600** byte. Vtable nằm trong `.rodata`, không tính vào heap.

**Bài 2:** cũng 200 hình đó nhưng dùng enum dispatch `[AnyShape; 200]` (24 byte mỗi phần tử). Tốn bao nhiêu, nằm ở đâu?
- **Lời giải:** 200 × 24 = **4800** byte, **không heap** (stack hoặc static). Ít hơn và không phân mảnh, nhưng mỗi phần tử tốn bằng kiểu **lớn nhất**.

### ❓ Quiz
**Câu 1.** Trong Rust, vtable pointer nằm ở đâu?  A. Trong vùng heap của object  B. Trong fat pointer (`Box<dyn>` / `&dyn`)
**Câu 2.** `size_of_val(&*boxed_circle)`?  A. 8  B. 16
**Câu 3.** Phần tử của `Vec<Box<dyn Shape>>` rộng bao nhiêu?  A. 8  B. 16
**Câu 4.** Kết luận "DST thay đổi, Box cố định" có đúng không?  A. Đúng  B. Sai

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Đã đo: Circle vẫn 8 byte |
| 2 | **A** | Chỉ có radius |
| 3 | **B** | Fat pointer |
| 4 | **A** | Hình vẽ khác thực tế nhưng kết luận đúng |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `Box<dyn T>` | Fat pointer 16 byte (data + vtable), nằm ở nơi chứa Box (stack / buffer Vec) |
| Heap của object | **Chỉ** dữ liệu (Circle 8, Rectangle 16), không có vptr |
| Vtable | `.rodata`, một cho mỗi (kiểu, trait): drop, size, align, method |
| So C++ | C++: vptr **trong object** · Rust: vptr **trong con trỏ** |

> 🔑 **Ý quan trọng nhất:** trong Rust, **dữ liệu không biết mình đang được dùng đa hình**. Toàn bộ thông tin "đa hình" nằm trong **con trỏ**.

---

## 🏁 Tổng kết Section 18: Traits

| Chủ đề | Nhớ gì |
|---|---|
| Trait | Tập chữ ký method mà kiểu nào cài đặt cũng phải định nghĩa (≈ interface / lớp thuần ảo C++ / struct con trỏ hàm của C) · `trait T { fn m(&self); }` + `impl T for MyType { .. }` |
| Default method | Trait có thể cài sẵn thân hàm, kiểu cài đặt được ghi đè · thiếu method bắt buộc → `E0046` |
| Associated type | `type Weight;` + `Self::Weight`: mỗi kiểu cài đặt chọn **một** kiểu cụ thể (như `Iterator::Item`) · dùng làm trait object phải chỉ rõ `dyn Animal<Weight = f32>` |
| `Display` | Không derive được, phải tự `impl fmt::Display` với `fn fmt(&self, f: &mut Formatter) -> fmt::Result` · có `Display` là có luôn `to_string()` · `f.width()`, `{:<w$}`, `writeln!(f, ..)?` · đừng gọi `{}` với `self` bên trong (tràn stack) |
| Trait bound | `T: Mul<Output = T> + Copy` / mệnh đề `where` · method chỉ tồn tại khi bound thỏa (`E0599` nếu không) · trait ngoài prelude cần `use` đường dẫn |
| Trait object | `dyn Trait` là DST (không biết kích thước) → phải nằm sau con trỏ: `&dyn Trait`, `Box<dyn Trait>` · cho phép chứa nhiều kiểu khác nhau trong một `Vec` |
| Fat pointer + vtable | `&dyn` / `Box<dyn>` = con trỏ dữ liệu + con trỏ vtable (16 byte trên 64-bit) · vtable mỗi kiểu một bảng trong `.rodata` (drop, size, align, method) · **vptr nằm trong con trỏ, không nằm trong object** (khác C++) |
| Tĩnh vs động | Generic `T: Trait` (chọn hàm lúc compile, có thể inline, binary lớn hơn) vs `dyn Trait` (qua vtable lúc chạy, linh hoạt, gọn code) |
| Embedded | Trait của embedded-hal (`OutputPin`, `I2c`) là "hợp đồng" giữa driver và HAL · `core::fmt` dùng được trên `no_std` · không có heap thì thay `Box<dyn>` bằng `&dyn` hoặc enum gom các kiểu |

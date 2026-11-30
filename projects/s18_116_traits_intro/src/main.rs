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

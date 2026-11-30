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

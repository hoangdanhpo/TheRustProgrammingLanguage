//! Section 16 - Bài 107: Generic structs and Enums
//! Chạy: cargo run -q -p s16_107_generic_struct_enum
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::fmt::Display;

// ── 1. Struct generic một tham số ───────────────────────────────────
#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}
// Point { x: 5, y: 4.0 }
//     ⛔ error[E0308]: mismatched types — x, y cùng là T nên phải cùng kiểu

// ── 2. Struct hai tham số ────────────────────────────────────────────
#[derive(Debug)]
struct Pair2<T, U> {
    first: T,
    second: U,
}

// ── 3. Method: impl<T> + impl cụ thể (slide trang 139) ──────────────
#[derive(Debug)]
struct Pair<T> {
    x: T,
    y: T,
    label: String, // field cụ thể, không generic
}

// impl Pair<T> { ... }
//     ⛔ error[E0425]: cannot find type `T` in this scope  → phải viết impl<T>
impl<T> Pair<T> {
    fn new(x: T, y: T, label: &str) -> Self {
        Pair {
            x,
            y,
            label: String::from(label),
        }
    }
    fn get_label(&self) -> &str {
        &self.label
    }
    fn set_label(&mut self, new_label: &str) {
        self.label = String::from(new_label);
    }
    fn first(&self) -> &T {
        &self.x // trả &T → KHÔNG cần T: Copy
    }
}

impl<T: Copy> Pair<T> {
    // fn get_first(&self) -> T { self.x }  không có bound Copy:
    //     ⛔ error[E0507]: cannot move out of `self.x` which is behind a shared reference
    fn get_first(&self) -> T {
        self.x // T: Copy → copy ra được
    }
}

impl<T: Display> Pair<T> {
    fn show(&self) -> String {
        format!("{}: ({}, {})", self.label, self.x, self.y) // chỉ có khi T: Display
    }
}

impl Pair<i32> {
    fn sum(&self) -> i32 {
        self.x + self.y // chỉ có cho Pair<i32>
    }
}

impl Pair<String> {
    // fn get_first(self) -> String  → ⛔ error[E0592]: duplicate definitions with name `get_first`
    fn get_first_string(self) -> String {
        self.x
    }
}

// ── 4. Self vs self ─────────────────────────────────────────────────
impl<T: PartialOrd + Copy> Point<T> {
    fn origin_like(x: T) -> Self {
        Self { x, y: x } // Self = Point<T>
    }
    fn larger(&self, other: &Self) -> T {
        // self = instance, &Self = &Point<T>
        if self.x > other.x { self.x } else { other.x }
    }
}

// ── 5. Enum generic (slide trang 141) ───────────────────────────────
enum MyEnum<T> {
    A(T),
    B(T),
}

impl<T> MyEnum<T> {
    fn get(&self) -> &T {
        match self {
            MyEnum::A(t) => t,
            MyEnum::B(t) => t,
        }
    }
    fn set(&mut self, t: T) {
        match self {
            MyEnum::A(x) => *x = t,
            MyEnum::B(x) => *x = t,
        }
    }
}

// ── 6. Embedded (bổ sung): Measurement<T> + const generics ──────────
#[derive(Debug)]
struct Measurement<T> {
    value: T,
    timestamp: u32,
}

struct RingBuffer<T, const N: usize> {
    buf: [T; N],
    head: usize,
    len: usize,
}

impl<T: Copy + Default, const N: usize> RingBuffer<T, N> {
    fn new() -> Self {
        Self {
            buf: [T::default(); N],
            head: 0,
            len: 0,
        }
    }
    fn push(&mut self, x: T) {
        self.buf[(self.head + self.len) % N] = x;
        if self.len < N {
            self.len += 1;
        } else {
            self.head = (self.head + 1) % N; // đầy → ghi đè phần tử cũ nhất
        }
    }
    fn oldest(&self) -> Option<T> {
        (self.len > 0).then(|| self.buf[self.head])
    }
}

fn main() {
    // 1
    let p_int = Point { x: 5, y: 10 };
    let p_f = Point { x: 1.5, y: 4.0 };
    let p_u8 = Point::<u8> { x: 5, y: 10 }; // turbofish ép T = u8
    println!("[1] {p_int:?} {p_f:?} {p_u8:?}  (p_int.y = {})", p_int.y);
    println!(
        "[1] size_of Point<u8> = {}, Point<i32> = {}, Point<f64> = {}",
        size_of::<Point<u8>>(),
        size_of::<Point<i32>>(),
        size_of::<Point<f64>>()
    );

    // 2
    let pr = Pair2 {
        first: 5,
        second: "hi",
    };
    println!("[2] {pr:?} → first = {}, second = {}", pr.first, pr.second);

    // 3
    let mut p = Pair::new(3, 4, "pair-int");
    p.set_label("toạ độ");
    println!(
        "[3] label = {}, get_first = {}, first = {}, sum = {}, show = {}",
        p.get_label(),
        p.get_first(),
        p.first(),
        p.sum(),
        p.show()
    );
    let ps = Pair::new("a".to_string(), "b".to_string(), "pair-string");
    println!("[3] Pair<String>.first() = {}", ps.first());
    // ps.get_first();
    //     ⛔ error[E0599]: the method `get_first` exists for struct `Pair<String>`, but its trait bounds were not satisfied
    println!(
        "[3] Pair<String>.get_first_string() = {}",
        ps.get_first_string()
    );

    // 4
    let a = Point::origin_like(7);
    let b = Point { x: 9, y: 0 };
    println!(
        "[4] origin_like(7) = {a:?}, a.larger(&b) = {}",
        a.larger(&b)
    );

    // 5
    let mut e1 = MyEnum::A(5);
    let e2 = MyEnum::B("hello");
    let e3 = MyEnum::<u8>::A(5);
    println!("[5] e1.get() = {}, e2.get() = {}", e1.get(), e2.get());
    e1.set(10);
    println!(
        "[5] e1.get() after set() = {}, e3: MyEnum<u8> = {}",
        e1.get(),
        e3.get()
    );

    // 6
    let raw = Measurement {
        value: 2048_u16,
        timestamp: 1000,
    };
    let mv = Measurement {
        value: 1648.6_f32,
        timestamp: 1000,
    };
    println!(
        "[6] {raw:?} ({} byte) | {mv:?} ({} byte)",
        size_of::<Measurement<u16>>(),
        size_of::<Measurement<f32>>()
    );
    println!(
        "[6] t = {} ms: raw = {} → {} mV",
        raw.timestamp, raw.value, mv.value
    );
    let mut rb: RingBuffer<u16, 4> = RingBuffer::new();
    for s in [10, 20, 30, 40, 50] {
        rb.push(s);
    }
    println!(
        "[6] RingBuffer<u16, 4> sau 5 lần push: oldest = {:?}, len = {}, {} byte",
        rb.oldest(),
        rb.len,
        size_of::<RingBuffer<u16, 4>>()
    );
}

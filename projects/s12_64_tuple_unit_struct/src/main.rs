//! Section 12 - Bài 64: Tuple struct and Unit struct
//! Chạy: cargo run -q -p s12_64_tuple_unit_struct
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::mem::size_of;

// ── 1. Tuple struct: tuple CÓ TÊN, field không tên ───────────────────
#[derive(Debug)]
struct Point(i32, i32, i32);

#[derive(Debug)]
struct Size(i32, i32, i32); // CÙNG kiểu field với Point nhưng là kiểu KHÁC

fn print_point(p: Point) {
    println!("[2] print_point: ({}, {}, {})", p.0, p.1, p.2);
}

fn print_tuple(t: (i32, i32, i32)) {
    println!("[2] print_tuple: {t:?}");
}

// ── 3. Newtype: bọc 1 giá trị để có KIỂU RIÊNG (chống nhầm đơn vị) ───
#[derive(Debug, Clone, Copy)]
struct Millivolts(u32);
#[derive(Debug, Clone, Copy)]
struct Milliamps(u32);

fn set_dac_output(v: Millivolts) {
    println!("[3] DAC ← {} mV", v.0);
}

// ── 4. Unit struct: không có field nào ───────────────────────────────
#[derive(Debug)]
struct Marker;

// ── 5. Truyền struct bằng &mut để sửa ────────────────────────────────
#[derive(Debug)]
struct Person {
    name: String,
    age: u8,
}

fn update_person_age(person: &mut Person, age: u8) {
    person.age = age; // dấu chấm tự deref
    // (*person).age = age;   ← cũng đúng, nhưng không cần
}

fn main() {
    // ── 1. Tạo & truy cập bằng .0 .1 .2 ──────────────────────────────
    let origin = Point(0, 0, 0);
    println!("[1] origin = {origin:?}, origin.0 = {}", origin.0);
    let Point(x, y, z) = Point(1, 2, 3); // destructuring
    println!("[1] destructure: x={x}, y={y}, z={z}");

    // ── 2. Type safety: Point ≠ Size dù cùng (i32, i32, i32) ─────────
    let size = Size(10, 20, 30);
    print_point(Point(1, 2, 3));
    // print_point(size);
    //     ⛔ error[E0308]: mismatched types — expected `Point`, found `Size`
    print_tuple((size.0, size.1, size.2)); // tuple thường: tuple nào cùng dạng cũng nhận
    print_tuple((7, 8, 9));

    // ── 3. Newtype: không truyền nhầm mA vào chỗ cần mV ───────────────
    let vref = Millivolts(3300);
    let load = Milliamps(120);
    set_dac_output(vref);
    // set_dac_output(load);
    //     ⛔ error[E0308]: mismatched types — expected `Millivolts`, found `Milliamps`
    println!(
        "[3] load = {} mA · size_of Millivolts = {} = size_of u32 = {} → zero-cost",
        load.0,
        size_of::<Millivolts>(),
        size_of::<u32>()
    );

    // ── 4. Unit struct: kích thước 0 ─────────────────────────────────
    let m = Marker;
    println!("[4] {m:?}, size_of::<Marker>() = {}", size_of::<Marker>());

    // ── 5. &mut struct ───────────────────────────────────────────────
    let mut p = Person {
        name: String::from("Kiran"),
        age: 36,
    };
    update_person_age(&mut p, 40);
    println!("[5] {} → age = {}", p.name, p.age);
}

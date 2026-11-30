//! Section 12 - Bài 62: Is struct 'move' or 'copy'?
//! Chạy: cargo run -q -p s12_62_struct_move_copy
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// Một số field chỉ được đọc qua {:?}; rustc BỎ QUA derive(Debug) khi phân tích code chết
// → cảnh báo "field is never read". Tắt cho file demo này.
#![allow(dead_code)]

// ── Struct có field String → không thể Copy ──────────────────────────
#[derive(Debug, Clone)] // Debug: in bằng {:?} · Clone: cho phép .clone()
struct Person {
    name: String,
    age: u32,
    address: String,
}
// #[derive(Clone, Copy)] struct Person { name: String, ... }
//     ⛔ error[E0204]: the trait `Copy` cannot be implemented for this type

// ── Struct chỉ gồm i32 → derive được Copy ────────────────────────────
#[derive(Debug, Clone, Copy)] // Copy BẮT BUỘC đi kèm Clone
struct Point {
    x: i32,
    y: i32,
}
// #[derive(Debug, Copy)] struct Point { ... }
//     ⛔ error[E0277]: the trait bound `Point: Clone` is not satisfied

// ── Struct KHÔNG derive gì: mặc định là MOVE ─────────────────────────
#[derive(Debug)]
struct PointMove {
    x: i32,
    y: i32,
}

/// Hàm "constructor" — field init shorthand: tên biến == tên field
fn create_point(x: i32, y: i32) -> Point {
    Point { x, y } // thay cho Point { x: x, y: y }
}

fn main() {
    // ── 1. Khởi tạo field từ biến + shorthand ────────────────────────
    let temp_name = String::from("Alice");
    let p1 = Person {
        name: temp_name, // tên biến khác tên field → phải ghi `name: temp_name`
        age: 25,
        address: String::from("123 Main St"),
    };
    let name = String::from("Bob");
    let age = 30;
    let address = String::from("42 Rust Rd");
    let p2 = Person { name, age, address }; // shorthand
    println!("[1] {} / {}", p1.name, p2.name);
    println!("[1] create_point(3, 4) = {:?}", create_point(3, 4));

    // ── 2. In struct: {} cần Display, {:?} cần Debug ─────────────────
    // println!("{}", p1);
    //     ⛔ error[E0277]: `Person` doesn't implement `std::fmt::Display`
    // (không có #[derive(Debug)]) println!("{:?}", p1);
    //     ⛔ error[E0277]: `Person` doesn't implement `Debug`
    //        help: consider annotating `Person` with `#[derive(Debug)]`
    println!("[2] {{:?}}  → {p1:?}");
    println!("[2] {{:#?}} → {p1:#?}");

    // ── 3. Move một field String → struct bị "partially moved" ───────
    let p3 = p1.clone(); // clone để còn dùng p1 ở dưới
    let n = p3.name; // String bị MOVE ra khỏi p3
    println!("[3] n = {n}, p3.age vẫn dùng được = {}", p3.age);
    // println!("{:?}", p3);
    //     ⛔ error[E0382]: borrow of partially moved value: `p3`
    let name_1 = p1.name.clone(); // clone field → p1 còn nguyên
    println!("[3] name_1 = {name_1}, p1 vẫn nguyên: {}", p1.name);

    // ── 4. Gán struct: mặc định là MOVE (kể cả khi mọi field là Copy) ─
    let a = PointMove { x: 1, y: 2 };
    let b = a; // MOVE
    // println!("{:?}", a);
    //     ⛔ error[E0382]: borrow of moved value: `a`
    //        move occurs because `a` has type `PointMove`, which does not implement the `Copy` trait
    println!("[4] PointMove: chỉ còn b = {b:?}");

    // ── 5. derive(Clone, Copy) → gán là COPY ─────────────────────────
    let pt1 = Point { x: 10, y: 20 };
    let pt2 = pt1; // COPY (bitwise), pt1 vẫn dùng được
    #[allow(clippy::clone_on_copy)] // cố ý: clippy nhắc kiểu Copy thì không cần .clone()
    let pt3 = pt1.clone(); // Clone tường minh — với i32 thì kết quả như Copy
    println!("[5] pt1 = {pt1:?}, pt2 = {pt2:?}, pt3 = {pt3:?}");

    // ── 6. Person không Copy → muốn có bản thứ 2 phải .clone() ───────
    let user = p1.clone(); // deep copy: cấp phát heap mới cho các String
    // (không derive Clone) let user = p1.clone();
    //     ⛔ error[E0599]: no method named `clone` found for struct `Person`
    println!(
        "[6] p1.name ở {:p}, user.name ở {:p} → 2 vùng heap khác nhau",
        p1.name.as_ptr(),
        user.name.as_ptr()
    );
    let moved = p1; // move: không cấp phát gì, chỉ chuyển quyền sở hữu
    println!("[6] moved = {} (p1 đã bị move)", moved.name);
}

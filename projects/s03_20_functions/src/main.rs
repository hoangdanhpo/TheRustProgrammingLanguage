//! Section 3 - Bài 20: Writing a Function in Rust
//! Chạy: cargo run -q -p s03_20_functions
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Hàm không tham số, không trả về ──────────────────────────
    say_todo(); // gọi hàm: tên + () + ;
    // ✅ say_todo() được định nghĩa ở DƯỚI main nhưng vẫn gọi được: không cần prototype

    // ── 2. Tham số: BẮT BUỘC ghi kiểu ───────────────────────────────
    print_kg(4.0);
    // print_kg(4);
    //     ⛔ error[E0308]: mismatched types — expected `f64`, found integer
    let kg = 4; // i32
    print_kg(kg as f64); // ✅ ép kiểu cho khớp

    // ── 3. Trả về giá trị ───────────────────────────────────────────
    println!(
        "[3] kg_to_grams_verbose(2.5) = {}",
        kg_to_grams_verbose(2.5)
    );
    println!("[3] kg_to_grams_return(2.5)  = {}", kg_to_grams_return(2.5));
    println!("[3] kg_to_grams(2.5)         = {}", kg_to_grams(2.5));

    // ── 4. Statement vs Expression ──────────────────────────────────
    let y = {
        let x = 3; // statement (có ;) → không có giá trị
        x + 1 // expression (không ;) → giá trị của cả khối { }
    };
    println!("[4] y = {y}");
    #[allow(clippy::let_unit_value)] // cố ý gán () vào biến chỉ để in ra xem
    let unit = say_nothing(); // hàm không trả gì → trả về () (unit)
    println!("[4] say_nothing() trả về {unit:?}");

    // ── 5. Không có overloading — nhưng được trùng tên ở module khác ─
    module_1::kg_to_grams(1.0);
    module_2::kg_to_grams(1);

    // ── 6. Nhiều tham số ────────────────────────────────────────────
    let s = concatenate_strings("Hello, ", "Rust!");
    println!("[6] concatenate_strings = {s}");

    // Ví dụ trên slide
    greet("Ram");
    let greeting = greet_string("Ram");
    println!("[6] greet_string = {greeting}");

    // Không có tham số mặc định
    // greet("Ram", "Hi");     → nếu greet có 1 tham số
    // ⛔ error[E0061]: this function takes 1 argument but 2 arguments were supplied

    // ── 7. Trả về &str từ 2 tham số &str → cần lifetime (học sau) ───
    println!(
        "[7] find_biggest_string = {}",
        find_biggest_string("apple", "watermelon")
    );

    // ── 8. Tham số `mut` ────────────────────────────────────────────
    let n = 5;
    println!("[8] add_ten({n}) = {}, n vẫn = {n}", add_ten(n));
}

// ════════════════════════════════════════════════════════════════════

/// Không tham số, không trả về: không cần `void` như C
fn say_todo() {
    println!("[1] TODO");
}

/// Mỗi tham số phải ghi `tên: kiểu`
fn print_kg(in_kg: f64) {
    println!("[2] in_kg = {in_kg}");
}
// fn print_kg(in_kg) { }
//     ⛔ error: expected one of `:`, `@`, or `|`, found `)`

/// Cách 1: dài dòng — biến tạm + return
#[allow(clippy::needless_return)] // giữ như bài giảng; clippy khuyên bỏ `return` ở dòng cuối
fn kg_to_grams_verbose(in_kg: f64) -> f64 {
    let grams = in_kg * 1000.0;
    return grams;
}

/// Cách 2: return thẳng biểu thức (có `return` → phải có `;`)
#[allow(clippy::needless_return)]
fn kg_to_grams_return(in_kg: f64) -> f64 {
    return in_kg * 1000.0;
    // return (in_kg * 1000.0);
    //     ⚠️ warning: unnecessary parentheses around `return` value
    // in_kg * 1000
    //     ⛔ error[E0277]: cannot multiply `f64` by `{integer}`
}

/// Cách 3 (chuẩn Rust): biểu thức cuối KHÔNG có `;` → tự động là giá trị trả về
fn kg_to_grams(in_kg: f64) -> f64 {
    in_kg * 1000.0
    // in_kg * 1000.0;   ← thêm ; là thành statement
    //     ⛔ error[E0308]: mismatched types — expected `f64`, found `()`
    //        help: remove this semicolon to return this value
}

fn say_nothing() {}

// fn kg_to_grams(in_kg: i32) -> i32 { in_kg * 1000 }
//     ⛔ error[E0428]: the name `kg_to_grams` is defined multiple times

mod module_1 {
    pub fn kg_to_grams(in_kg: f64) {
        // thiếu `pub` → error[E0603]: function `kg_to_grams` is private
        println!("[5] module_1::kg_to_grams({in_kg}) = {}", in_kg * 1000.0);
    }
}

mod module_2 {
    pub fn kg_to_grams(in_kg: i32) {
        println!("[5] module_2::kg_to_grams({in_kg}) = {}", in_kg * 1000);
    }
}

/// &str + &str → String
fn concatenate_strings(first: &str, second: &str) -> String {
    first.to_string() + second // không `return`, không `;`
}

fn greet(name: &str) {
    println!("[6] Hello, {}!", name);
}

fn greet_string(name: &str) -> String {
    format!("Hello, {}!", name)
}

// Không có <'a> → ⛔ error[E0106]: missing lifetime specifier
// fn find_biggest_string(first: &str, second: &str) -> &str { ... }
/// Bản đã sửa bằng lifetime `'a` (sẽ học ở phần Lifetime)
fn find_biggest_string<'a>(first: &'a str, second: &'a str) -> &'a str {
    if first.len() > second.len() {
        first // không `;` → giá trị của nhánh if
    } else {
        second
    }
}

/// `mut` ở tham số: hàm được sửa bản COPY của nó, biến bên ngoài không đổi
fn add_ten(mut x: i32) -> i32 {
    x += 10;
    x
}

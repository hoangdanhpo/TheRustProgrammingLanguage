//! Section 12 - Bài 61: Creating and Initializing a struct
//! Chạy: cargo run -q -p s12_61_struct_basics
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::mem::{align_of, size_of};

// ── 1. Định nghĩa struct (named-field struct) ───────────────────────
// Tên struct: UpperCamelCase · tên field: snake_case
// Mỗi field: `tên: kiểu,` — kiểu BẮT BUỘC, không suy luận
// Sau dấu `}` KHÔNG có `;`
struct Person {
    name: String,
    age: u32,
    address: String,
}
// struct Person { name, age: u32 }
//     ⛔ error: expected `:`, found `,`          (thiếu kiểu)
// struct Person { age: u32 };
//     ⛔ error: expected item, found `;`

// ── Embedded: gom dữ liệu cảm biến thành một kiểu ────────────────────
struct SensorData {
    id: u8,
    temperature: f32,
    timestamp: u32,
}

// ── Bố cục bộ nhớ: Rust tự sắp xếp lại field, #[repr(C)] giữ đúng thứ tự C ─
#[allow(dead_code)] // chỉ dùng để đo kích thước
struct LayoutRust {
    a: u8,
    b: u32,
    c: u8,
}

#[allow(dead_code)]
#[repr(C)] // bố cục GIỐNG HỆT struct C: dùng cho FFI, map thanh ghi
struct LayoutC {
    a: u8,
    b: u32,
    c: u8,
}

fn main() {
    // ── 2. Tạo instance: PHẢI khởi tạo đủ MỌI field, bằng TÊN ─────────
    let person = Person {
        name: String::from("Alice"),
        age: 25,
        address: String::from("123 Main St"),
    };
    // let p = Person { name: String::from("A"), age: 1 };
    //     ⛔ error[E0063]: missing field `address` in initializer of `Person`
    // let p = Person { String::from("A"), 25, String::from("x") };
    //     ⛔ error: expected one of `,`, `:`, or `}` — không khởi tạo theo vị trí

    // ── 3. Truy cập field bằng dấu chấm ──────────────────────────────
    println!("[3] Name: {}", person.name);
    println!("[3] Age: {}", person.age);
    println!("[3] Address: {}", person.address);

    // Thứ tự field khi khởi tạo KHÔNG quan trọng
    let user = Person {
        age: 36,
        address: String::from("Bengaluru"),
        name: "Kiran".to_string(),
    };
    println!("[3] {} ({} tuổi) — {}", user.name, user.age, user.address);

    // ── 4. Mutability: theo CẢ instance, không theo từng field ───────
    let mut user = user; // let mut → MỌI field đều sửa được
    user.age += 1;
    println!("[4] Sinh nhật: {} tuổi", user.age);
    // let p = Person { ... }; p.age = 2;
    //     ⛔ error[E0594]: cannot assign to `p.age`, as `p` is not declared as mutable
    // struct Person { mut age: u32 }
    //     ⛔ error: expected `(`, found `age`   (không có `mut` cho từng field)

    // ── 5. Embedded: SensorData ──────────────────────────────────────
    let reading = SensorData {
        id: 3,
        temperature: 26.5,
        timestamp: 120_000,
    };
    println!(
        "[5] sensor #{} = {:.1} °C @ {} ms",
        reading.id, reading.temperature, reading.timestamp
    );

    // ── 6. Kích thước & padding ──────────────────────────────────────
    println!(
        "[6] {{u8, u32, u8}}: Rust = {} byte, #[repr(C)] = {} byte (align {})",
        size_of::<LayoutRust>(),
        size_of::<LayoutC>(),
        align_of::<LayoutC>()
    );
    println!(
        "[6] size_of::<Person>() = {} byte (2 String × 24 + u32 + padding)",
        size_of::<Person>()
    );
    println!(
        "[6] size_of::<SensorData>() = {} byte",
        size_of::<SensorData>()
    );
}

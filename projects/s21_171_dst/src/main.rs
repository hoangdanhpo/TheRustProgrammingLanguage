//! Section 21 - Bài 171: Using Dynamically Sized Type (DST)
//! Chạy: cargo run -q -p s21_171_dst
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::fmt::{Debug, Display};

fn main() {
    // ── 1. Kiểu có kích thước cố định (Sized) ───────────────────────────
    let array1 = [1, 2, 3, 4]; // [i32; 4]
    println!(
        "[1] i32 = {} B, [i32; 4] = {} B, bool = {} B, char = {} B",
        size_of::<i32>(),
        size_of::<[i32; 4]>(),
        size_of::<bool>(),
        size_of::<char>()
    );

    // ── 2. [i32] là DST → phải đứng sau một con trỏ ─────────────────────
    // let slice: [i32] = array1[0..=2];
    //     ⛔ error[E0277]: the size for values of type `[i32]` cannot be known at compilation time
    //        help: consider borrowing here: `&[i32]`
    let slice: &[i32] = &array1[0..=2]; // slice reference = fat pointer
    println!("[2] slice = {slice:?}");
    println!(
        "[2] size_of_val(slice) = {} B (dữ liệu, biết lúc chạy), size_of::<&[i32]>() = {} B",
        size_of_val(slice),
        size_of::<&[i32]>()
    );

    // ── 3. (bổ sung) Bảng kích thước con trỏ: mỏng vs béo ───────────────
    println!("[3] &i32          = {} B (thin)", size_of::<&i32>());
    println!("[3] &[i32]        = {} B (ptr + len)", size_of::<&[i32]>());
    println!("[3] &str          = {} B (ptr + len)", size_of::<&str>());
    println!(
        "[3] Box<[i32]>    = {} B (ptr + len)",
        size_of::<Box<[i32]>>()
    );
    println!(
        "[3] &dyn Display  = {} B (ptr + vtable)",
        size_of::<&dyn Display>()
    );

    // ── 4. (bổ sung) str cũng là DST ────────────────────────────────────
    let s: &str = "UART"; // str nằm trong .rodata, &str là fat pointer
    let owned = String::from("SPI"); // String: Sized (ptr, len, cap)
    println!(
        "[4] size_of_val(\"UART\") = {}, size_of::<String>() = {}",
        size_of_val(s),
        size_of::<String>()
    );

    // ── 5. (bổ sung) ?Sized: generic nhận được cả DST ───────────────────
    // fn print<T: Debug>(x: &T)  → print(&array1[..]) lỗi
    //     ⛔ error[E0277]: the size for values of type `[{integer}]` cannot be known at compilation time
    //        help: consider relaxing the implicit `Sized` restriction: `T: Debug + ?Sized`
    print_any(&array1[..]); // T = [i32]
    print_any("hello"); // T = str
    print_any(&owned); // T = String (Sized vẫn được)
    print_any(&42); // T = i32

    // ── 6. (bổ sung) Bộ đệm nhận: hàm nhận &[u8] làm việc với mọi độ dài
    let rx_small: [u8; 4] = [0x12, 0x34, 0x56, 0x78];
    let rx_big: [u8; 64] = std::array::from_fn(|i| i as u8);
    println!(
        "[6] checksum 4 B = {:#04x}, 64 B = {:#04x}",
        checksum(&rx_small),
        checksum(&rx_big)
    );
}

fn print_any<T: Debug + ?Sized>(x: &T) {
    println!("[5] {:?} (size_of_val = {} B)", x, size_of_val(x));
}

/// Kiểu HAL: nhận slice thay vì mảng cố định → dùng cho buffer bất kỳ độ dài
fn checksum(buf: &[u8]) -> u8 {
    buf.iter().fold(0u8, |acc, &b| acc.wrapping_add(b))
}

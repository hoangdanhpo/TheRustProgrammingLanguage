//! Section 22 - Bài 191: Using different fragment specifiers (macro_example_2)
//! Chạy: cargo run -q -p s22_191_macro_example2
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

mod utils; // vẫn phải khai báo module để file utils.rs được biên dịch

struct Point {
    x: i32,
    y: i32,
    z: i32,
}

// (bổ sung) Embedded: dump thanh ghi để debug
struct UartRegs {
    cr1: u32,
    sr: u32,
    brr: u32,
}

fn main() {
    let point = Point {
        x: 10,
        y: 20,
        z: 30,
    };

    println!("[1] show! (ident . ident):");
    show!(point.x, point.y, point.z);

    println!("[2] show_expr! (expr) — in cả biểu thức:");
    show_expr!(point.x, point.y);

    println!("[3] crate::show! cũng gọi được (macro nằm ở gốc crate):");
    crate::show!(point.z);

    println!("[4] show_any! (2 rule):");
    let speed = 120;
    show_any!(point.x);
    show_any!(speed);

    print!("[5] ");
    show_struct!(point { x, y, z });

    let regs = UartRegs {
        cr1: 0x200C,
        sr: 0x00C0,
        brr: 0x0683,
    };
    println!("[6] dump thanh ghi UART:");
    show!(regs.cr1, regs.sr, regs.brr);
}
// Nếu utils.rs KHÔNG có #[macro_export] (và không có #[macro_use] mod utils;):
//     ⛔ error: cannot find macro `show` in this scope
//        help: have you added the `#[macro_use]` on the module/import?

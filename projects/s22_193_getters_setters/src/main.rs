//! Section 22 - Bài 193: Generating getters and setters of a structure
//! Chạy: cargo run -q -p s22_193_getters_setters
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.
//! Crate này dùng dependency `paste = "1"` (xem Cargo.toml).

mod struct_utils;

// ── 1. Struct + new() do macro bài 192 sinh ra ──────────────────────
make_struct_with_new!(
    struct Point {
        x: i32,
        y: i32,
        z: i32,
    }
);

// ── 2. getter/setter: truyền LẠI định nghĩa struct (macro chỉ sinh impl) ─
generate_getters!(
    struct Point {
        x: i32,
        y: i32,
        z: i32,
    }
);
generate_setters!(
    struct Point {
        x: i32,
        y: i32,
        z: i32,
    }
);
// Nếu viết thẳng `pub fn get_$field(...)` (không có paste!):
//     ⛔ error: missing parameters for function definition
//     ⛔ error: expected one of `->`, `<`, `where`, or `{`, found identifier `x`

// ── 3. (bổ sung) Gộp tất cả trong một macro — embedded config ───────
make_data_struct!(
    #[derive(Debug)]
    struct UartConfig {
        baud: u32,
        parity: bool,
    }
);

fn main() {
    let mut p = Point::new(1, 2, 3);
    println!(
        "[1] get_x = {}, get_y = {}, get_z = {}",
        p.get_x(),
        p.get_y(),
        p.get_z()
    );
    p.set_x(100);
    p.set_y(2_000);
    p.set_z(-7);
    println!(
        "[2] sau set: x = {}, y = {}, z = {}",
        p.get_x(),
        p.get_y(),
        p.get_z()
    );

    let mut cfg = UartConfig::new(9_600, false);
    cfg.set_baud(115_200);
    cfg.set_parity(true);
    println!(
        "[3] {cfg:?} → get_baud = {}, get_parity = {}",
        cfg.get_baud(),
        cfg.get_parity()
    );
}

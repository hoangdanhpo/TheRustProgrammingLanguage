//! Section 22 - Bài 183: Writing declarative macros
//! Chạy: cargo run -q -p s22_183_declarative_macros
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ⚠️ Macro phải được ĐỊNH NGHĨA TRƯỚC chỗ dùng trong file (textual scope).
// early!();
//     ⛔ error: cannot find macro `early` in this scope

// ── 1. Macro đơn giản nhất: 1 rule, matcher rỗng ───────────────────
macro_rules! hello_world {
    () => {
        println!("Hello, world!");
    };
}

// ── 2. Nhiều rule: thử lần lượt từ trên xuống ───────────────────────
macro_rules! greet {
    () => {
        println!("[2] rule 1: không có token");
    };
    (fw) => {
        println!("[2] rule 2: đúng token `fw`");
    };
    (boot now) => {
        println!("[2] rule 3: đúng 2 token `boot now`");
    };
}

// ── 3. Hygiene: biến bên trong macro không "rò" ra ngoài ────────────
macro_rules! make_x {
    () => {
        let x = 10; // x này thuộc "ngữ cảnh macro"
        println!("[3] trong macro: x = {x}");
    };
}

// ── 4. Embedded: macro log khởi động ────────────────────────────────
macro_rules! log_boot {
    () => {
        println!("[4] [BOOT] clock ok, uart ok, gpio ok");
    };
}

fn main() {
    // [1] Gọi macro: tên + `!` + delimiter
    hello_world!();
    hello_world![];
    hello_world! {}
    // hello_world();
    //     ⛔ error[E0423]: cannot find function `hello_world` in this scope
    //        help: use `!` to invoke the macro
    // hello_world!(1);
    //     ⛔ error: no rules expected `1`

    // [2] Rule nào khớp thì rule đó được dùng
    greet!();
    greet!(fw);
    greet!(boot now);

    // [3] Hygiene
    let x = 1;
    make_x!();
    println!("[3] ngoài macro: x = {x} (không bị macro ghi đè)");

    // [4]
    log_boot!();
}

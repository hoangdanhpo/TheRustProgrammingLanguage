//! Section 22 - Bài 186: Writing a rule of the declarative macro
//! Chạy: cargo run -q -p s22_186_macro_rule_binding
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── 1. Rule có metavariable: $name:literal ──────────────────────────
macro_rules! hello {
    () => {
        println!("[1] Hello, world!");
    };
    // $name = metavariable, literal = fragment specifier
    ($name:literal) => {
        println!("[1] Hello, {}", $name); // $name: THAY THẾ (substitution)
    };
    // Bài tập của giảng viên: 2 tên (dấu `,` là token phải khớp y hệt)
    ($n1:literal, $n2:literal) => {
        println!("[1] Hello, {} and {}", $n1, $n2);
    };
}
// Nếu viết `name` (thiếu $) trong transcriber:
//     ⛔ error[E0425]: cannot find value `name` in this scope

// ── 2. ident thay vì literal ───────────────────────────────────────
macro_rules! hello_ident {
    ($name:ident) => {
        println!("[2] Hello, {} (ident → stringify!)", stringify!($name));
    };
}

// ── 3. literal nhận những gì? ──────────────────────────────────────
macro_rules! lit {
    ($x:literal) => {
        println!("[3] {:<10} -> {:?}", stringify!($x), $x);
    };
}

// ── 4. Thứ tự rule: rule tổng quát đặt TRƯỚC sẽ "nuốt" hết ──────────
macro_rules! bad_order {
    ($x:tt) => {
        "catch-all $x:tt"
    };
    (fw) => {
        "rule (fw)"
    };
}
macro_rules! good_order {
    (fw) => {
        "rule (fw)"
    };
    ($x:tt) => {
        "catch-all $x:tt"
    };
}

// ── 5. Embedded: log với tiền tố ghép lúc compile ──────────────────
macro_rules! log {
    ($msg:literal) => {
        println!(concat!("[5] [FW] ", $msg))
    };
}

fn main() {
    hello!();
    hello!("kiran");
    hello!("kiran", "rust");
    // hello!(kiran);
    //     ⛔ error: no rules expected `kiran`

    hello_ident!(kiran);

    lit!("str");
    lit!('c');
    lit!(42);
    lit!(2.5);
    lit!(true);
    lit!(b"ab");
    lit!(-1);

    println!("[4] bad_order!(fw)  = {}", bad_order!(fw));
    println!("[4] good_order!(fw) = {}", good_order!(fw));
    println!("[4] good_order!(x)  = {}", good_order!(x));

    log!("boot ok");
}

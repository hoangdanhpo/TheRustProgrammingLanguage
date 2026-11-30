//! Section 22 - Bài 187: Writing a rule of the declarative macro contd.
//! Chạy: cargo run -q -p s22_187_two_names

// ── 1. Mỗi số lượng tham số = một rule (không mở rộng được) ─────────
macro_rules! hello {
    () => {
        println!("[1] Hello, world!");
    };
    ($name1:literal) => {
        println!("[1] Hello, {}", $name1);
    };
    ($name1:literal, $name2:literal) => {
        println!("[1] Hello, {} and {}", $name1, $name2);
    };
}

// ── 2. (xem trước) Một rule cho mọi số lượng: repetition ────────────
macro_rules! hello_all {
    ($( $name:literal ),*) => {
        $( println!("[2] Hello, {}", $name); )*
    };
}

fn main() {
    hello!();
    hello!("kiran");
    hello!("kiran", "rust");
    // hello!("a", "b", "c");  ⛔ error: no rules expected `,` — chưa có rule 3 tham số

    hello_all!("a", "b", "c", "d");
}

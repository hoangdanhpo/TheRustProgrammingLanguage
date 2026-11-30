//! Section 22 - Bài 184: Writing declarative macros contd.
//! Chạy: cargo run -q -p s22_184_macro_expand
//! Xem code sau khi mở rộng (cần cài): cargo expand -p s22_184_macro_expand
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

macro_rules! hello_world {
    () => {
        // Cặp { } dưới đây là của TRANSCRIBER — được dán nguyên vào chỗ gọi
        {
            println!("Hello, world!");
        };
    };
}

macro_rules! hello {
    () => {
        println!("[2] Hello, world!");
    };
    // ⚠️ `name` ở đây là TOKEN cụ thể `name`, không phải tham số!
    (name) => {
        println!("[2] rule (name): chỉ khớp khi gọi đúng hello!(name)");
    };
}

fn main() {
    // [1] Mở rộng tại chỗ (in-place expansion)
    print!("[1] ");
    hello_world!();

    // [2]
    hello!();
    hello!(name);
    // hello(kiran);
    //     ⛔ error[E0423]: cannot find function `hello` in this scope
    //        (+ E0425: cannot find value `kiran`) — help: use `!` to invoke the macro
    // hello!(kiran);
    //     ⛔ error: no rules expected `kiran`
    //        no rules expected this token in macro call
}

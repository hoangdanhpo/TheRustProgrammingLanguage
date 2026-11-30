//! Section 22 - Bài 194: About macro hygiene
//! Chạy: cargo run -q -p s22_194_macro_hygiene
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── 1. Biến cục bộ trong macro KHÔNG đè biến của người gọi ──────────
macro_rules! test {
    () => {
        let x = 10;
        println!("[1] x inside macro = {}", x);
    };
}

// ── 2. Item (fn/struct) KHÔNG hygienic: gọi 2 lần → trùng tên ───────
macro_rules! test_function {
    () => {
        fn hello() {
            println!("[2] hello");
        }
    };
}
test_function!();
// test_function!();
//     ⛔ error[E0428]: the name `hello` is defined multiple times

// ── 3. Chiều ngược lại: macro KHÔNG thấy biến cục bộ của người gọi ──
// macro_rules! use_y { () => { println!("{}", y); }; }
//     ⛔ error[E0425]: cannot find value `y` in this scope
//        help: ... not accessible due to macro hygiene
// → Muốn dùng thì TRUYỀN tên vào (cố ý "phá" hygiene):
macro_rules! print_var {
    ($v:ident) => {
        println!("[3] {} = {}", stringify!($v), $v);
    };
}
macro_rules! make_var {
    ($name:ident) => {
        let $name = 0; // ident đến từ người gọi → người gọi dùng được
    };
}

// ── 4. Hàm trong macro được tìm ở NƠI GỌI (call-site) ──────────────
macro_rules! call_helper {
    () => {
        helper()
    };
}
fn helper() -> &'static str {
    "helper() của crate gốc"
}
mod other {
    pub fn run() -> &'static str {
        fn helper() -> &'static str {
            "helper() cục bộ trong other::run"
        }
        call_helper!()
    }
}

// ── 5. Label cũng hygienic ─────────────────────────────────────────
// macro_rules! brk { () => { break 'outer; }; }
//     ⛔ error[E0426]: use of undeclared label `'outer`

// ── 6. swap! an toàn kể cả khi người gọi có biến `tmp` ──────────────
macro_rules! swap {
    ($a:ident, $b:ident) => {
        let tmp = $a;
        $a = $b;
        $b = tmp;
    };
}

// ── 7. Tránh trùng item: bọc trong module do người gọi đặt tên ──────
macro_rules! make_handler {
    ($module:ident, $msg:literal) => {
        mod $module {
            pub fn handler() -> &'static str {
                $msg
            }
        }
    };
}
make_handler!(uart_isr, "UART RX interrupt");
make_handler!(timer_isr, "TIMER0 overflow");

// swap! cố ý viết tay (minh họa hygiene với biến tmp) — thực tế dùng std::mem::swap
#[allow(clippy::manual_swap)]
fn main() {
    let x = 42;
    test!();
    println!("[1] x = {}", x);

    hello();

    let speed = 120;
    print_var!(speed);
    make_var!(counter);
    println!("[3] counter (do macro tạo) = {counter}");

    println!("[4] ở gốc: {}", call_helper!());
    println!("[4] trong other::run: {}", other::run());

    let mut tmp = 1;
    let mut other_val = 2;
    swap!(tmp, other_val);
    println!("[6] sau swap!: tmp = {tmp}, other_val = {other_val}");

    println!("[7] {} | {}", uart_isr::handler(), timer_isr::handler());
}

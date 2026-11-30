//! Section 22 - Bài 190: About fragment specifiers
//! Chạy: cargo run -q -p s22_190_fragment_specifiers
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── 1. literal → expr ───────────────────────────────────────────────
macro_rules! hello_lit {
    ($( $name:literal ),+ $(,)?) => {
        $( println!("[1] literal: {}", $name); )+
    };
}
// hello_lit!(1 + 2, 3 + 4);  ⛔ error: no rules expected `+`

macro_rules! hello {
    ($( $name:expr ),+ $(,)?) => {
        $( println!("[1] expr: {}", $name); )+
    };
}

// ── 2. expr là MỘT nút AST "đóng gói" (như có ngoặc) ────────────────
macro_rules! double {
    ($e:expr) => {
        $e * 2
    };
}
// Theo follow-set: sau $e:expr chỉ được `=>`, `,` hoặc `;`
// macro_rules! bad { ($e:expr + $f:expr) => {}; }
//     ⛔ error: `$e:expr` is followed by `+`, which is not allowed for `expr` fragments

// ── 3. ident: tạo hàm theo tên người gọi ────────────────────────────
macro_rules! make_getter {
    ($name:ident, $val:expr) => {
        fn $name() -> u32 {
            $val
        }
    };
}
make_getter!(speed, 120);
make_getter!(temperature, 36);
// make_getter!(1 + 2, 0);  ⛔ error: no rules expected `1` (cần ident)

// ── 4. ty: tạo buffer theo kiểu ─────────────────────────────────────
macro_rules! make_buffer {
    ($t:ty, $n:expr) => {{
        let buf: [$t; $n] = [<$t>::default(); $n];
        println!(
            "[4] [{}; {}] → {} byte",
            stringify!($t),
            $n,
            std::mem::size_of_val(&buf)
        );
        buf
    }};
}

// ── 5. tt: chuyển tiếp token tùy ý (kiểu log!/defmt) ────────────────
macro_rules! my_log {
    ($($arg:tt)*) => {
        println!("[5] [LOG] {}", format_args!($($arg)*))
    };
}

// ── 6. block và pat ─────────────────────────────────────────────────
macro_rules! retry {
    ($times:expr, $body:block) => {{
        let mut ok = false;
        for attempt in 1..=$times {
            if $body {
                println!("[6] retry: thành công ở lần {attempt}");
                ok = true;
                break;
            }
        }
        ok
    }};
}
macro_rules! is_match {
    ($val:expr, $p:pat) => {
        matches!($val, $p)
    };
}

// ── 7. Embedded (mock): register!(TÊN, kiểu, địa chỉ) ───────────────
#[allow(non_snake_case)] // tên hàm viết hoa theo tên thanh ghi trong datasheet
mod regs {
    use std::sync::atomic::{AtomicU32, Ordering};
    // "bộ nhớ" giả lập cho thanh ghi — chạy được trên PC (không đụng địa chỉ thật)
    pub static MEM: AtomicU32 = AtomicU32::new(0);
    macro_rules! register {
        ($name:ident, $t:ty, $addr:literal) => {
            pub mod $name {
                pub const ADDR: usize = $addr;
                pub fn write(v: $t) {
                    super::MEM.store(v as u32, super::Ordering::SeqCst);
                }
                pub fn read() -> $t {
                    super::MEM.load(super::Ordering::SeqCst) as $t
                }
            }
        };
    }
    register!(GPIOA_ODR, u32, 0x4800_0014);
}

fn main() {
    hello_lit!(1, 2, 3, 4);
    hello!(1 + 2, 3 + 4, 99 + 1);
    hello!("a", "b", "c",); // literal cũng là expr; $(,)? cho phép dấu phẩy cuối

    println!(
        "[2] double!(1 + 2) = {} (C: #define DOUBLE(x) x*2 → 5)",
        double!(1 + 2)
    );

    println!(
        "[3] speed() = {}, temperature() = {}",
        speed(),
        temperature()
    );

    let b = make_buffer!(u8, 16);
    let w = make_buffer!(u32, 4);
    println!("[4] b[0] = {}, w.len() = {}", b[0], w.len());

    let id = 7;
    my_log!("sensor {} = {:.1} C", id, 25.456);

    let mut n = 0;
    let ok = retry!(5, {
        n += 1;
        n == 3
    });
    println!("[6] ok = {ok}, n = {n}");
    println!("[6] is_match!(5, 1..=9) = {}", is_match!(5, 1..=9));
    println!(
        "[6] is_match!(Some(12), Some(1..=9)) = {}",
        is_match!(Some(12), Some(1..=9))
    );

    regs::GPIOA_ODR::write(0b1010);
    println!(
        "[7] GPIOA_ODR @ {:#010x} = {:#06b}",
        regs::GPIOA_ODR::ADDR,
        regs::GPIOA_ODR::read()
    );
}

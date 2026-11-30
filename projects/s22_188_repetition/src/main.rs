//! Section 22 - Bài 188: Writing repetition pattern
//! Chạy: cargo run -q -p s22_188_repetition
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── 1. Repetition: $( ... ) separator quantifier ────────────────────
macro_rules! hello {
    ($( $name:literal ),+) => {
        $( println!("[1] Hello, {}", $name); )+
    };
}

// ── 2. Lời giải bài tập: repetition CHỈ cho 3+ tham số ──────────────
macro_rules! greet {
    () => {
        println!("[2] (rule 0) Hello, world!");
    };
    ($n1:literal) => {
        println!("[2] (rule 1) Hello, {}", $n1);
    };
    ($n1:literal, $n2:literal) => {
        println!("[2] (rule 2) Hello, {} and {}", $n1, $n2);
    };
    // 2 tham số đầu bắt riêng + ít nhất 1 tham số nữa ⇒ tối thiểu 3
    ($n1:literal, $n2:literal, $( $rest:literal ),+) => {
        println!("[2] (rule 3+) Hello, {}", $n1);
        println!("[2] (rule 3+) Hello, {}", $n2);
        $( println!("[2] (rule 3+) Hello, {}", $rest); )+
    };
}

// ── 3. `?` cho dấu phẩy cuối tùy chọn ───────────────────────────────
macro_rules! hello_trailing {
    ($( $name:literal ),+ $(,)?) => {
        $( println!("[3] Hello, {}", $name); )+
    };
}

// ── 4. Separator vs terminator ──────────────────────────────────────
macro_rules! sep {
    ($( $x:expr );*) => { [$($x),*].len() }; // ; NGĂN CÁCH: a; b; c
}
macro_rules! term {
    ($( $x:expr; )*) => { [$($x),*].len() }; // ; KẾT THÚC mỗi phần tử: a; b; c;
}

// ── 5. Macro thực tế: my_vec! và sum! ──────────────────────────────
macro_rules! my_vec {
    () => { Vec::new() };
    ($( $x:expr ),+ $(,)?) => {{
        let mut v = Vec::new();
        $( v.push($x); )+
        v
    }};
}
macro_rules! sum {
    ($( $x:expr ),* $(,)?) => { 0 $( + $x )* };
}

// ── 6. Embedded (mock): cấu hình nhiều chân GPIO một lần ────────────
#[derive(Debug)]
struct Pin {
    name: &'static str,
    output: bool,
}
impl Pin {
    fn new(name: &'static str) -> Self {
        Pin {
            name,
            output: false,
        }
    }
    fn into_output(mut self) -> Self {
        self.output = true;
        self
    }
}
macro_rules! init_outputs {
    ($( $pin:ident ),+ $(,)?) => {
        [ $( Pin::new(stringify!($pin)).into_output() ),+ ]
    };
}

fn main() {
    hello!("a", "b", "c");
    // hello!();  ⛔ error: unexpected end of macro invocation (dùng `+` nên cần ≥ 1)

    greet!();
    greet!("a");
    greet!("a", "b");
    greet!("a", "b", "c", "d");

    hello_trailing!("x", "y",);
    // hello!("a", "b",);
    //     ⛔ error: unexpected end of macro invocation — rule không có $(,)?

    println!("[4] sep!(1; 2; 3)   = {}", sep!(1; 2; 3));
    println!("[4] term!(1; 2; 3;) = {}", term!(1; 2; 3;));

    let v: Vec<i32> = my_vec![10, 20, 30];
    let empty: Vec<u8> = my_vec![];
    println!("[5] my_vec! = {v:?}, rỗng = {empty:?}");
    println!(
        "[5] sum!(1, 2, 3, 4) = {}, sum!() = {}",
        sum!(1, 2, 3, 4),
        sum!()
    );

    let pins = init_outputs!(PA0, PA1, PA5);
    for p in &pins {
        println!("[6] {} output = {}", p.name, p.output);
    }
}

//! Section 22 - Bài 182: Introduction (macro & metaprogramming)
//! Chạy: cargo run -q -p s22_182_macro_intro
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── 1. Macro sinh code: tương đương #define DEFINE_VEC(T) của C ─────
// C dùng `vec_##T` để ghép tên; macro_rules! (std) KHÔNG ghép được định danh,
// nên ta truyền luôn tên struct mới làm tham số.
macro_rules! define_vec {
    ($name:ident, $t:ty) => {
        #[derive(Debug, Default)]
        struct $name {
            data: Vec<$t>,
        }

        impl $name {
            fn push(&mut self, x: $t) {
                self.data.push(x);
            }
            fn len(&self) -> usize {
                self.data.len()
            }
        }
    };
}

define_vec!(VecI32, i32); // sinh ra struct VecI32 { data: Vec<i32> } + impl
define_vec!(VecU8, u8); // sinh ra struct VecU8  { data: Vec<u8> }  + impl

// ── 2. square!: macro làm việc trên TOKEN/AST, không phải text ──────
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

fn next(counter: &mut i32) -> i32 {
    *counter += 1;
    *counter
}

fn main() {
    // [1] Dùng các struct do macro sinh ra
    let mut a = VecI32::default();
    a.push(-5);
    a.push(7);
    let mut b = VecU8::default();
    b.push(0xAB);
    println!("[1] {a:?} (len = {})", a.len());
    println!("[1] {b:?} (len = {})", b.len());

    // [2] square!(1 + 2): $x là MỘT biểu thức → (1 + 2) * (1 + 2) = 9
    //     C: #define SQUARE(x) x*x → SQUARE(1+2) = 1+2*1+2 = 5
    println!("[2] square!(1 + 2) = {}", square!(1 + 2));

    // [2] square!(next(..)) — biểu thức được CHÉP 2 lần → gọi next() 2 lần!
    //     (giống bẫy SQUARE(a++) của C — macro Rust vẫn chép token, chỉ là chép theo cây)
    let mut c = 0;
    let s = square!(next(&mut c));
    println!("[2] square!(next(&mut c)) = {s}, c = {c} (next() bị gọi 2 lần)");

    // [3] Các macro đã dùng trong khóa học
    let v = vec![1, 2, 3]; // vec!
    let msg = format!("{} phần tử", v.len()); // format!
    println!("[3] vec! = {v:?}, format! = {msg}"); // println!
    assert_eq!(v.len(), 3); // assert_eq!
    println!("[3] assert_eq! ok");
    // println!("{} {}", v.len());
    //     ⛔ error: 2 positional arguments in format string, but there is 1 argument

    // [4] Thông tin do build.rs "nướng" vào lúc biên dịch
    println!("[4] BUILD_INFO = {}", env!("BUILD_INFO"));
    println!(
        "[4] Package = {} v{}",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION")
    );
}

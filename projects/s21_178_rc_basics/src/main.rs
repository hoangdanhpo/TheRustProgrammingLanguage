//! Section 21 - Bài 178: Rc<T>
//! Chạy: cargo run -q -p s21_178_rc_basics
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::rc::Rc;

/// Struct có Drop để thấy dữ liệu chỉ bị giải phóng khi owner CUỐI cùng biến mất
#[derive(Debug)]
struct Config {
    baud: u32,
}

impl Drop for Config {
    fn drop(&mut self) {
        println!("    drop Config {{ baud: {} }}", self.baud);
    }
}

// (bổ sung) Hai list dùng chung một đuôi
#[derive(Debug)]
enum List {
    Cons(i32, Rc<List>),
    Nil,
}

impl List {
    fn sum(&self) -> i32 {
        match self {
            List::Cons(v, rest) => v + rest.sum(),
            List::Nil => 0,
        }
    }
}

fn main() {
    // ── 1. Nhắc lại: một owner, nhiều borrower ─────────────────────────
    let s = String::from("Hello, world!");
    let s1 = s; // move: s hết hiệu lực
    let (r1, r2) = (&s1, &s1); // borrower, không sống lâu hơn s1
    println!("[1] {r1} / {r2}");

    // ── 2. Rc: nhiều OWNER cùng một dữ liệu heap ───────────────────────
    let s1 = Rc::new(String::from("Hello, world!"));
    println!("[2] sau Rc::new      strong = {}", Rc::strong_count(&s1));
    let s2 = Rc::clone(&s1); // chỉ copy con trỏ + tăng đếm
    println!("[2] sau clone s2     strong = {}", Rc::strong_count(&s1));
    {
        let s3 = Rc::clone(&s1);
        println!(
            "[2] sau clone s3     strong = {}, weak = {}",
            Rc::strong_count(&s3),
            Rc::weak_count(&s3)
        );
    } // s3 drop → strong giảm
    println!("[2] s3 ra khỏi scope strong = {}", Rc::strong_count(&s1));

    println!("[2] Rc::ptr_eq(&s1, &s2) = {}", Rc::ptr_eq(&s1, &s2));
    println!(
        "[2] Rc::as_ptr: s1 → {:p}, s2 → {:p}",
        Rc::as_ptr(&s1),
        Rc::as_ptr(&s2)
    );
    println!(
        "[2] chuỗi byte ở {:p} (cùng một chỗ cho mọi owner)",
        s2.as_ptr()
    );
    println!(
        "[2] size_of::<Rc<String>>() = {} B",
        size_of::<Rc<String>>()
    );

    // ── 3. Rc chỉ cho đọc ──────────────────────────────────────────────
    // s1.push_str("!");
    //     ⛔ error[E0596]: cannot borrow data in an `Rc` as mutable
    println!(
        "[3] đọc được: len = {}, upper = {}",
        s1.len(),
        s1.to_uppercase()
    );

    // ── 4. Không gửi Rc sang thread khác được ──────────────────────────
    // std::thread::spawn(move || println!("{s1}"));
    //     ⛔ error[E0277]: `Rc<String>` cannot be sent between threads safely

    // ── 5. Weak, get_mut, make_mut → xem Bài 179, 180 ────────────────

    // ── 6. (bổ sung) Thứ tự drop: dữ liệu sống tới owner cuối cùng ─────
    let uart_cfg = Rc::new(Config { baud: 115_200 });
    let driver_a = Rc::clone(&uart_cfg);
    let driver_b = Rc::clone(&uart_cfg);
    println!("[6] 3 owner, baud = {}", driver_a.baud);
    drop(uart_cfg);
    println!(
        "[6] drop uart_cfg → strong = {}",
        Rc::strong_count(&driver_a)
    );
    drop(driver_a);
    println!(
        "[6] drop driver_a → strong = {}",
        Rc::strong_count(&driver_b)
    );
    println!("[6] drop driver_b ...");
    drop(driver_b);
    println!("[6] (Config đã được giải phóng ở trên)");

    // ── 7. (bổ sung) Hai list dùng chung đuôi ──────────────────────────
    let tail = Rc::new(List::Cons(3, Rc::new(List::Cons(4, Rc::new(List::Nil)))));
    let list_a = List::Cons(1, Rc::clone(&tail));
    let list_b = List::Cons(2, Rc::clone(&tail));
    println!("[7] list_a = {list_a:?}");
    println!("[7] list_b = {list_b:?}");
    println!(
        "[7] tail strong = {}, sum(a) = {}, sum(b) = {}",
        Rc::strong_count(&tail),
        list_a.sum(),
        list_b.sum()
    );
}

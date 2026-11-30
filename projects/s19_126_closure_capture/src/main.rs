//! Section 19 - Bài 126: Closure capturing environment
//! Chạy: cargo run -q -p s19_126_closure_capture
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::mem::size_of_val;
use std::thread;

struct Point {
    x: i32,
    y: i32,
}

fn main() {
    // ── 0. Hàm thường KHÔNG capture được biến bên ngoài ─────────────
    let outer = 10;
    // fn inner() -> i32 { outer + 1 }
    //     ⛔ error[E0434]: can't capture dynamic environment in a fn item
    //        help: use the `|| { ... }` closure form instead
    let inner = || outer + 1; // ✅ closure thì được
    println!("[0] inner() = {}", inner());

    // ── 1. Không capture gì ─────────────────────────────────────────
    let add = |a: i32, b: i32| a + b;
    println!(
        "[1] add(2, 3) = {}, size = {} byte",
        add(2, 3),
        size_of_val(&add)
    );

    // ── 2. Capture CHỈ ĐỌC → mượn &x ────────────────────────────────
    let x = 10;
    let print = || println!("[2] x = {x}");
    print();
    print();
    println!(
        "[2] vẫn đọc x được bên ngoài: {x}, size_of_val(&print) = {} byte (= 1 reference)",
        size_of_val(&print)
    );

    // ── 3. Capture ĐỂ SỬA → mượn &mut x, closure phải là `mut` ──────
    let mut x = 10;
    let mut inc = || {
        // let inc = ...   (thiếu mut)
        //   ⛔ error[E0596]: cannot borrow `inc` as mutable, as it is not declared as mutable
        x += 1;
        println!("[3] x = {x}");
    };
    inc(); // 11
    inc(); // 12
    // println!("{x}");   ← nếu đặt GIỮA hai lần gọi inc():
    //   ⛔ error[E0502]: cannot borrow `x` as immutable because it is also borrowed as mutable
    println!(
        "[3] sau khi closure dùng xong: x = {x}, size = {} byte",
        size_of_val(&inc)
    );

    // ── 4. move: closure SỞ HỮU giá trị (sống lâu hơn scope gốc) ────
    let mut print;
    let x_outer = {
        let mut x = 10;
        // print = || { x += 1; ... };   (không move)
        //   ⛔ error[E0597]: `x` does not live long enough
        print = move || {
            x += 1; // sửa BẢN SAO của closure (i32 là Copy)
            println!("[4] closure's x = {x}");
        };
        x // x gốc vẫn còn vì i32 Copy
    };
    print(); // 11
    print(); // 12
    println!(
        "[4] x gốc = {x_outer}, size_of_val(&print) = {} byte (= 1 i32)",
        size_of_val(&print)
    );

    // ── 5. move với String → biến gốc KHÔNG dùng được nữa ──────────
    let mut s = String::from("10");
    let mut append = move || {
        s.push('1');
        println!("[5] closure's s = {s}");
    };
    append();
    append();
    // println!("{s}");
    //   ⛔ error[E0382]: borrow of moved value: `s` — value moved into closure here
    println!(
        "[5] size_of_val(&append) = {} byte (= 1 String: ptr + len + cap)",
        size_of_val(&append)
    );

    // ── 6. FnOnce: closure "tiêu thụ" biến đã capture → gọi 1 lần ───
    let mut s = String::from("10");
    let consume = || {
        s.push('1');
        s // trả s RA NGOÀI → di chuyển s khỏi closure
    };
    let owned = consume();
    // consume();
    //   ⛔ error[E0382]: use of moved value: `consume`
    //      note: closure cannot be invoked more than once because it moves the variable `s` out of its environment
    println!("[6] consume() trả về {owned:?}");

    // ── 7. Rust 2021+: chỉ capture FIELD được dùng (disjoint capture) ─
    let mut p = Point { x: 1, y: 2 };
    let mut move_x = || p.x += 10; // chỉ mượn &mut p.x, không mượn cả p
    let y_ref = &p.y; // vẫn mượn p.y được cùng lúc
    move_x();
    println!("[7] p.x = {}, p.y (qua y_ref) = {y_ref}", p.x);

    // ── 8. Embedded/RTOS: thread mới BẮT BUỘC move ──────────────────
    let sensor_id = 7_u8;
    let samples = [120_u16, 130, 128];
    let handle = thread::spawn(move || {
        // thread có thể sống lâu hơn main → phải sở hữu dữ liệu
        let sum: u32 = samples.iter().map(|&v| u32::from(v)).sum();
        format!(
            "[8] sensor {sensor_id}: avg = {}",
            sum / samples.len() as u32
        )
    });
    println!("{}", handle.join().unwrap());
}

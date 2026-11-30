//! Section 19 - Bài 132: Memory layout of the program (Box<dyn Fn> trong struct)
//! Chạy: cargo run -q -p s19_132_closure_layout
//!
//! Địa chỉ in ra mỗi lần chạy sẽ KHÁC nhau (ASLR) — chỉ quan tâm vùng nhớ & quan hệ trỏ tới.

use std::mem::{align_of_val, size_of, size_of_val};

/// `+ 'a`: cho phép closure MƯỢN biến cục bộ (không có `+ 'a` thì mặc định là `+ 'static`)
struct MyStruct<'a> {
    val: i32,
    action: Box<dyn Fn(i32) -> i32 + 'a>,
}

fn main() {
    let y = 10;

    // ── 1. Closure mượn y (KHÔNG move) ─────────────────────────────
    // Nếu MyStruct dùng `Box<dyn Fn(i32) -> i32>` (không + 'a):
    //   ⛔ error[E0597]: `y` does not live long enough
    //      note: due to object lifetime defaults, `Box<dyn Fn(i32) -> i32>` actually means `Box<(dyn Fn(i32) -> i32 + 'static)>`
    let closure = Box::new(|x| x * y); // Box<closure> → heap chứa &y
    println!(
        "[1] closure capture &y: size_of_val(&*closure) = {} byte (1 reference)",
        size_of_val(&*closure)
    );
    let s = MyStruct {
        val: 10,
        action: closure, // MOVE Box vào s.action
    };
    // closure(2);
    //   ⛔ error[E0382]: borrow of moved value: `closure`
    println!("[1] (s.action)(10) = {}", (s.action)(10));

    // ── 2. Bố cục bộ nhớ thật ──────────────────────────────────────
    println!(
        "[2] size_of::<MyStruct<'static>>() = {} byte = val (4) + padding (4) + fat pointer (16)",
        size_of::<MyStruct<'static>>()
    );
    println!(
        "[2] size_of::<Box<dyn Fn(i32) -> i32>>() = {} byte (data ptr + vtable ptr)",
        size_of::<Box<dyn Fn(i32) -> i32>>()
    );
    println!(
        "[2] size_of::<Box<i32>>() = {} byte (thin pointer)",
        size_of::<Box<i32>>()
    );

    // Lấy 2 nửa của fat pointer: data_ptr và vtable_ptr
    let fat: *const dyn Fn(i32) -> i32 = &*s.action;
    let (data_ptr, vtable_ptr): (*const u8, *const u8) = unsafe { std::mem::transmute(fat) };
    println!("[2] &y               = {:p}   (STACK)", &y);
    println!(
        "[2] &s               = {:p}   (STACK: s nằm trên stack)",
        &s
    );
    println!("[2] data_ptr         = {data_ptr:p}   (HEAP: nơi lưu &y của closure)");
    println!("[2] vtable_ptr       = {vtable_ptr:p}   (.rodata: bảng hàm của kiểu closure)");
    let stored_ref: &&i32 = unsafe { &*(data_ptr as *const &i32) };
    println!(
        "[2] heap chứa reference trỏ tới {:p} → giá trị {} (chính là y)",
        *stored_ref, **stored_ref
    );
    println!(
        "[2] vtable cho biết: size = {}, align = {}",
        size_of_val(&*s.action),
        align_of_val(&*s.action)
    );

    // ── 3. Có `move`: heap chứa CHÍNH giá trị y (i32) ───────────────
    let s_move = MyStruct {
        val: 10,
        action: Box::new(move |x| x * y),
    };
    println!(
        "[3] closure move y: size_of_val(&*s_move.action) = {} byte (1 i32), (s_move.action)(10) = {}",
        size_of_val(&*s_move.action),
        (s_move.action)(10)
    );

    // ── 4. Closure không capture: KHÔNG cấp phát heap (size 0) ─────
    let s_zero = MyStruct {
        val: 1,
        action: Box::new(|x| x + 1),
    };
    println!(
        "[4] closure không capture: size_of_val(&*s_zero.action) = {} byte → Box không cần heap",
        size_of_val(&*s_zero.action)
    );
    let _ = (s.val, s_move.val, s_zero.val);
}

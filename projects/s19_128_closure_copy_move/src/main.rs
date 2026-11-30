//! Section 19 - Bài 128: Behaviour of closure variables (copy / move / clone)
//! Chạy: cargo run -q -p s19_128_closure_copy_move
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

/// Kiểm tra lúc COMPILE: nếu T không phải Copy → lỗi compile
fn assert_copy<T: Copy>(_: &T) {}
/// Kiểm tra lúc COMPILE: nếu T không phải Clone → lỗi compile
fn assert_clone<T: Clone>(_: &T) {}

#[derive(Debug)]
struct NoClone(u8); // KHÔNG derive Clone

fn main() {
    // ── 1. Closure chỉ MƯỢN (&x) → Copy ─────────────────────────────
    let x = 10;
    let closure = || println!("[1] x = {x}");
    let c1 = closure; // COPY (không move)
    let c2 = closure;
    c1();
    c2();
    closure(); // vẫn dùng được
    assert_copy(&closure);

    // ── 2. Closure mượn &mut → KHÔNG Copy → gán là MOVE ──────────────
    let mut y = 10;
    let mut closure = || {
        y += 1;
        println!("[2] y = {y}");
    };
    closure();
    let mut c1 = closure; // MOVE: closure không dùng được nữa
    c1();
    // closure();
    //   ⛔ error[E0382]: borrow of moved value: `closure`
    //      note: closure cannot be moved more than once as it is not `Copy` due to moving the variable `y` out of its environment
    // (tương tự: let r = &mut y; let r2 = r;  → r bị move, vì &mut không Copy)

    // ── 3. String: mượn → Copy; move → chỉ Clone ────────────────────
    let s = "10".to_string();
    let borrow_s = || println!("[3] borrow: s = {s}");
    let c1 = borrow_s; // closure chỉ giữ &String → Copy
    c1();
    borrow_s();

    let own_s = move || println!("[3] move: s = {s}");
    // let c1 = own_s; own_s();
    //   ⛔ error[E0382]: borrow of moved value: `own_s`
    //      help: consider cloning the value if the performance cost is acceptable
    let c1 = own_s.clone(); // closure sở hữu String (Clone) → closure cũng Clone
    c1();
    own_s();
    assert_clone(&own_s);
    // assert_copy(&own_s);
    //   ⛔ error[E0277]: the trait bound `String: Copy` is not satisfied in `{closure@...}`

    // ── 4. move với i32 → closure sở hữu i32 (Copy) → closure Copy ──
    let n = 5;
    let own_n = move || n * 2;
    let c1 = own_n;
    println!("[4] c1() = {}, own_n() = {}", c1(), own_n());
    assert_copy(&own_n);

    // ── 5. move kiểu không Clone → closure không Clone ──────────────
    let dev = NoClone(0x48);
    let own_dev = move || println!("[5] device = {dev:?}");
    // assert_clone(&own_dev);
    //   ⛔ error[E0277]: the trait bound `NoClone: Clone` is not satisfied in `{closure@...}`
    own_dev();

    // ⚠️ Disjoint capture (Rust 2021+): chỉ dùng FIELD dev2.0 (u8) → closure chỉ capture u8 → Copy!
    let dev2 = NoClone(0x68);
    let only_field = move || dev2.0;
    assert_copy(&only_field);
    println!(
        "[5] only_field() = {:#X} (closure Copy vì chỉ capture u8)",
        only_field()
    );
}

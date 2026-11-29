//! Section 6 - Bài 29: Borrow, Borrower and Referent
//! Chạy: cargo run -q -p s06_29_borrowing
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Immutable borrow ─────────────────────────────────────────
    let num1 = 50; // referent
    let ref_of_num1 = &num1; // borrow operation · ref_of_num1 = borrower
    println!("[1] *ref_of_num1 = {}", *ref_of_num1);

    // ── 2. Referent mut nhưng borrow immutable → vẫn chỉ đọc ────────
    let mut num1 = 50;
    let r_read = &num1;
    // *r_read = 100;
    //     ⛔ error[E0594]: cannot assign to `*r_read`, which is behind a `&` reference
    println!("[2] r_read = {r_read} (chỉ đọc được)");

    // ── 3. Mutable borrow: &mut ─────────────────────────────────────
    let r_write = &mut num1; // kiểu &mut i32
    *r_write = 100; // sửa referent qua reference
    println!("[3] sau *r_write = 100 → num1 = {num1}");

    // ── 4. Không thể &mut một biến immutable ────────────────────────
    let fixed = 32;
    // let r = &mut fixed;
    //     ⛔ error[E0596]: cannot borrow `fixed` as mutable, as it is not declared as mutable
    println!("[4] fixed = {fixed}");

    // ── 5. Nhiều immutable borrow cùng lúc: OK (nhiều người đọc) ─────
    let num = 32;
    let ref1 = &num; // 1st borrow
    let ref2 = &num; // 2nd borrow
    print_value(&num); // 3rd borrow (hàm cũng "mượn")
    println!("[5] ref1 = {}, ref2 = {}", *ref1, *ref2);

    // ── 6. Kiểu của borrow ──────────────────────────────────────────
    let mut n = 10;
    {
        let r1 = &n;
        println!("[6] r1: {}", type_of(&r1));
    }
    let r2 = &mut n;
    println!("[6] r2: {}", type_of(&r2));
    *r2 += 1;

    // ── 7. Quy tắc "single write OR multiple read" ──────────────────
    let mut num1 = 50;
    // (a) 2 mutable borrow:
    // let ref1 = &mut num1;
    // let ref2 = &mut num1;
    // *ref1 += 1; *ref2 = 200;
    //     ⛔ error[E0499]: cannot borrow `num1` as mutable more than once at a time
    //
    // (b) &mut rồi & mà &mut còn dùng sau đó:
    // let ref1 = &mut num1;
    // let ref2 = &num1;
    // *ref1 += 1; println!("{ref2}");
    //     ⛔ error[E0502]: cannot borrow `num1` as immutable because it is also borrowed as mutable
    //
    // (c) & rồi &mut mà & còn dùng sau đó:
    // let ref1 = &num1;
    // let ref2 = &mut num1;
    // *ref2 = 200; println!("{ref1}");
    //     ⛔ error[E0502]: cannot borrow `num1` as mutable because it is also borrowed as immutable

    // ✅ (d) Giống (c) nhưng ref1 KHÔNG dùng lại → compile được (NLL: borrow hết hạn ở lần dùng cuối)
    let ref1 = &num1;
    println!("[7] ref1 = {ref1}  ← lần dùng CUỐI của ref1, borrow kết thúc ở đây");
    let ref2 = &mut num1; // OK: không còn ai đang đọc
    *ref2 = 200;
    println!("[7] num1 = {num1}");

    // ✅ (e) Các &mut nối tiếp nhau (không chồng lấn) → OK
    let a = &mut num1;
    *a += 1;
    let b = &mut num1;
    *b += 1;
    println!("[7] sau 2 lần &mut nối tiếp: num1 = {num1}");
}

/// Hàm cũng "mượn" num dạng chỉ đọc
fn print_value(arg: &i32) {
    println!("[5] print_value: {}", *arg);
}

fn type_of<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}

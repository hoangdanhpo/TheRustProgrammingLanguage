//! Section 21 - Bài 169: Smart Pointer Box<T>
//! Chạy: cargo run -q -p s21_169_box_basics
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

/// Struct có Drop để thấy rõ thời điểm Box giải phóng bộ nhớ
struct Frame {
    id: u8,
}

impl Drop for Frame {
    fn drop(&mut self) {
        println!("[5]   drop Frame {} (heap được giải phóng)", self.id);
    }
}

fn main() {
    // ── 1. Box::new: cấp phát i32 trên heap ─────────────────────────────
    let mut p: Box<i32> = Box::new(100);
    println!("[1] p = {p}, *p = {}", *p); // Display tự deref
    println!("[1] heap address (giá trị của p) = {:p}", p);
    println!("[1] stack address (của biến p)   = {:p}", &p);

    // let p = Box::new(100); *p = 200;
    //     ⛔ error[E0594]: cannot assign to `*p`, as `p` is not declared as mutable
    *p = 200; // sửa giá trị trên heap
    println!("[1] sau *p = 200 → p = {p}");

    // ── 2. Box::new(val) copy giá trị (i32 là Copy) ─────────────────────
    let val = 100;
    let mut q = Box::new(val);
    *q += 1;
    println!("[2] val = {val}, *q = {q}");

    // ── 3. Kích thước: Box chỉ là 1 con trỏ trên stack ──────────────────
    println!(
        "[3] size_of::<Box<i32>>() = {} byte, size_of::<i32>() = {} byte",
        size_of::<Box<i32>>(),
        size_of::<i32>()
    );
    println!(
        "[3] size_of::<Option<Box<i32>>>() = {} byte (niche: Box không bao giờ null)",
        size_of::<Option<Box<i32>>>()
    );

    // ── 4. (bổ sung) Move một Box: chỉ chép 8 byte con trỏ ─────────────
    let big = Box::new([7u8; 1024]); // 1 KB trên heap
    let addr_before = format!("{:p}", big);
    let moved = big; // move: dữ liệu heap KHÔNG bị copy
    println!(
        "[4] địa chỉ heap trước/sau move giống nhau: {}",
        addr_before == format!("{:p}", moved)
    );
    // println!("{}", big[0]);
    //     ⛔ error[E0382]: borrow of moved value: `big`

    // ── 5. (bổ sung) Drop tự động khi ra khỏi scope ─────────────────────
    {
        let _f = Box::new(Frame { id: 1 });
        println!("[5] trong scope, Frame 1 đang sống trên heap");
    }
    println!("[5] đã ra khỏi scope");
    let f2 = Box::new(Frame { id: 2 });
    drop(f2); // giải phóng sớm
    println!("[5] sau drop(f2)");

    // (bổ sung) Box::into_raw / from_raw / leak → xem Bài 175
}

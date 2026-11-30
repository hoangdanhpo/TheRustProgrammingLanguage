//! Section 21 - Bài 176: Borrow of Box<T>
//! Chạy: cargo run -q -p s21_176_borrow_box
//!
//! Các dòng ⛔ là code KHÔNG compile được, ⚠️ là code compile được nhưng UB — chỉ để đọc.

fn main() {
    // ── 1. Mượn nội dung Box thành raw pointer (Box vẫn sở hữu) ─────────
    let mut boxed_int = Box::new(100);

    let immutable_raw_ptr = &*boxed_int as *const i32; // Box → i32 → &i32 → *const i32
    // SAFETY: boxed_int còn sống, chưa có ghi nào sau khi lấy con trỏ.
    unsafe {
        println!("[1] *immutable_raw_ptr = {}", *immutable_raw_ptr);
    }

    let mutable_raw_ptr = &mut *boxed_int as *mut i32; // &mut i32 → *mut i32
    // SAFETY: boxed_int còn sống; chỉ truy cập qua mutable_raw_ptr ở đây.
    unsafe {
        *mutable_raw_ptr = 200;
        println!("[1] *mutable_raw_ptr = {}", *mutable_raw_ptr);
    }
    println!("[1] boxed_int vẫn sở hữu: {boxed_int}");

    // ⚠️ Thứ tự trong video: đọc lại immutable_raw_ptr SAU khi đã tạo &mut và ghi
    //    unsafe { println!("{}", *immutable_raw_ptr); }
    //    → compile được, nhưng là UB theo mô hình aliasing (Miri sẽ báo):
    //      &mut *boxed_int mới tạo đã "vô hiệu hóa" con trỏ suy ra từ & cũ.

    // ── 2. Cách đúng: suy ra mọi con trỏ từ MỘT *mut ────────────────────
    let p: *mut i32 = &raw mut *boxed_int;
    let q: *const i32 = p; // *mut → *const: cùng "gốc"
    // SAFETY: p, q cùng nguồn; boxed_int còn sống; không có &/&mut nào xen giữa.
    unsafe {
        *p = 300;
        println!("[2] ghi qua p, đọc qua q = {}", *q);
    }

    // Hoặc dùng API có sẵn (ổn định trên toolchain này)
    let p2 = Box::as_mut_ptr(&mut boxed_int);
    // SAFETY: như trên.
    unsafe {
        *p2 += 1;
    }
    println!("[2] Box::as_mut_ptr → boxed_int = {boxed_int}");

    // ── 3. unsafe KHÔNG tắt borrow checker ─────────────────────────────
    // let mut x = 5;
    // unsafe { let a = &mut x; let b = &mut x; *a += 1; *b += 1; }
    //     ⛔ error[E0499]: cannot borrow `x` as mutable more than once at a time
    //     (kèm warning: unnecessary `unsafe` block)

    // ── 4. Con trỏ mượn sống không lâu hơn Box ─────────────────────────
    // ⚠️ let dangling;
    //    { let b = Box::new(5); dangling = &*b as *const i32; } // b drop → free
    //    unsafe { *dangling }  → use-after-free = UB
    let value = {
        let b = Box::new(5);
        let ptr = &*b as *const i32;
        // SAFETY: b còn sống trong khối này.
        unsafe { *ptr } // đọc XONG rồi mới để b drop
    };
    println!("[4] đọc trong scope của Box: {value}");

    // ── 5. (bổ sung) Gửi buffer của Box cho "driver C" trong thời gian gọi
    let mut rx: Box<[u8]> = vec![0u8; 8].into_boxed_slice();
    let n = fake_c_driver_read(rx.as_mut_ptr(), rx.len());
    println!("[5] driver ghi {n} byte: {:?}", &rx[..n]);
}

/// Giả lập hàm C `size_t uart_read(uint8_t *buf, size_t cap)`
fn fake_c_driver_read(buf: *mut u8, cap: usize) -> usize {
    let n = cap.min(4);
    for i in 0..n {
        // SAFETY: i < n <= cap, buf trỏ tới vùng cap byte còn sống trong lúc gọi.
        unsafe { buf.add(i).write(0xA0 + i as u8) };
    }
    n
}

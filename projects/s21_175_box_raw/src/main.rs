//! Section 21 - Bài 175: Converting Box<T> into raw pointers and vice versa
//! Chạy: cargo run -q -p s21_175_box_raw
//!
//! Các dòng ⛔ là code KHÔNG compile được, ⚠️ là code compile được nhưng UB — chỉ để đọc.

/// Struct có Drop để thấy khi nào bộ nhớ thật sự được giải phóng
struct Sensor {
    id: u8,
}

impl Drop for Sensor {
    fn drop(&mut self) {
        println!("    drop Sensor {}", self.id);
    }
}

// ── (bổ sung) API kiểu C: opaque handle create/inc/free ──────────────
pub struct Counter {
    value: u32,
}

/// Giống `xQueueCreate`: cấp phát và trả handle cho phía C
#[unsafe(no_mangle)]
pub extern "C" fn counter_new() -> *mut Counter {
    Box::into_raw(Box::new(Counter { value: 0 }))
}

/// # Safety
/// `c` phải là handle từ `counter_new` và chưa bị `counter_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn counter_inc(c: *mut Counter) -> u32 {
    // SAFETY: theo hợp đồng ở trên.
    let c = unsafe { &mut *c };
    c.value += 1;
    c.value
}

/// Giống `vQueueDelete`: lấy lại quyền sở hữu rồi drop
///
/// # Safety
/// `c` phải là handle từ `counter_new`, chỉ được free ĐÚNG MỘT LẦN.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn counter_free(c: *mut Counter) {
    if c.is_null() {
        return;
    }
    // SAFETY: theo hợp đồng ở trên.
    drop(unsafe { Box::from_raw(c) });
}

fn main() {
    // ── 1. into_raw: Box → *mut T (Rust thôi quản lý bộ nhớ) ────────────
    let boxed_int = Box::new(100);
    let addr_box = format!("{:p}", boxed_int);
    let raw_ptr: *mut i32 = Box::into_raw(boxed_int); // boxed_int đã bị move
    println!("[1] box ở {addr_box}, raw_ptr = {raw_ptr:p}");
    // SAFETY: raw_ptr đến từ into_raw, còn hợp lệ.
    unsafe {
        *raw_ptr += 1;
        println!("[1] *raw_ptr = {}", *raw_ptr);
    }

    // ── 2. from_raw: *mut T → Box (Rust quản lý lại, tự free) ───────────
    let const_ptr = raw_ptr as *const i32;
    // unsafe { let _b = Box::from_raw(const_ptr); }
    //     ⛔ error[E0308]: mismatched types — expected raw pointer `*mut _`, found raw pointer `*const i32`
    // SAFETY: const_ptr thực chất là raw_ptr từ into_raw; chỉ from_raw MỘT lần.
    unsafe {
        let b = Box::from_raw(const_ptr as *mut i32);
        println!("[2] lấy lại Box: {b} ở {:p} → sẽ free khi ra khỏi khối", b);
    }
    // ⚠️ println!("{}", unsafe { *raw_ptr });   → use-after-free = UB (đừng chạy!)
    // ⚠️ unsafe { Box::from_raw(raw_ptr) };      → double free = UB

    // ── 3. into_raw chặn Drop cho tới khi from_raw ──────────────────────
    println!("[3] into_raw Sensor 1...");
    let p = Box::into_raw(Box::new(Sensor { id: 1 }));
    println!("[3] (chưa thấy drop — bộ nhớ đang 'mồ côi')");
    // SAFETY: p đến từ into_raw, from_raw đúng một lần.
    unsafe {
        println!("[3] đọc qua raw: id = {}", (*p).id);
        drop(Box::from_raw(p));
    }
    println!("[3] sau from_raw + drop");

    // ── 4. (bổ sung) Box::leak → &'static mut T ─────────────────────────
    let cfg: &'static mut Sensor = Box::leak(Box::new(Sensor { id: 9 }));
    cfg.id = 10;
    println!("[4] leaked Sensor id = {} (không bao giờ drop)", cfg.id);

    // ── 5. Vec<T> → Box<[T]> (xem thêm Bài 172) ─────────────────────────
    let vec_of_i32 = vec![10; 100];
    let boxed_i32: Box<[i32]> = vec_of_i32.into_boxed_slice();
    println!(
        "[5] boxed_i32: len = {}, sum = {}",
        boxed_i32.len(),
        boxed_i32.iter().sum::<i32>()
    );

    // ── 6. (bổ sung) Box<[T]> → fat raw pointer *mut [T] ───────────────
    let buf: Box<[u8]> = vec![1, 2, 3, 4].into_boxed_slice();
    let fat: *mut [u8] = Box::into_raw(buf);
    println!(
        "[6] size_of::<*mut [u8]>() = {} B (ptr + len), size_of::<*mut u8>() = {} B",
        size_of::<*mut [u8]>(),
        size_of::<*mut u8>()
    );
    let (c_ptr, c_len) = (fat as *mut u8, fat.len()); // dạng (uint8_t*, size_t) cho C
    println!("[6] gửi cho C: ptr = {c_ptr:p}, len = {c_len}");
    // SAFETY: fat đến từ into_raw của Box<[u8]>; trả lại đúng một lần.
    drop(unsafe { Box::from_raw(fat) });

    // ── 7. (bổ sung) Opaque handle, gọi như phía C sẽ gọi ───────────────
    let h = counter_new();
    // SAFETY: h từ counter_new, free đúng một lần ở cuối.
    unsafe {
        counter_inc(h);
        counter_inc(h);
        println!("[7] counter = {}", counter_inc(h));
        counter_free(h);
    }
}

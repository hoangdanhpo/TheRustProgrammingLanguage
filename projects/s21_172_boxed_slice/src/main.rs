//! Section 21 - Bài 172: Box<[T]>
//! Chạy: cargo run -q -p s21_172_boxed_slice
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    let array1 = [1, 2, 3, 4, 5, 6];

    // ── 1. Borrowed slice &[T]: không sở hữu, trỏ vào array1 ────────────
    let borrowed: &[i32] = &array1[0..=2];
    println!(
        "[1] borrowed = {borrowed:?}, trỏ vào array1? {}",
        borrowed.as_ptr() == array1.as_ptr()
    );

    // ── 2. Owned slice Box<[T]>: COPY dữ liệu lên heap ──────────────────
    let s1: Box<[i32]> = Box::from(&array1[0..=5]);
    println!(
        "[2] s1 = {s1:?}, trỏ vào array1? {} (đã copy lên heap)",
        s1.as_ptr() == array1.as_ptr()
    );

    // Cách 2: slice → Vec → Box<[T]>
    let s1b: Box<[i32]> = array1[0..=2].to_vec().into_boxed_slice();
    println!("[2] s1b = {s1b:?}");

    // ── 3. Sub-slice của s1: owned (copy) vs borrowed (mượn) ────────────
    let owned_sub: Box<[i32]> = s1[0..=1].to_vec().into_boxed_slice(); // cấp phát mới
    let s2: &[i32] = &s1[3..=4]; // mượn một đoạn trong heap của s1
    println!("[3] owned_sub = {owned_sub:?}, s2 = {s2:?}");
    println!(
        "[3] s2 nằm trong khối heap của s1? {}",
        s2.as_ptr() == s1[3..].as_ptr()
    );

    // ── 4. (bổ sung) Kích thước: Box<[T]> không có capacity ─────────────
    println!(
        "[4] size_of: Vec<i32> = {}, Box<[i32]> = {}, &[i32] = {}",
        size_of::<Vec<i32>>(),
        size_of::<Box<[i32]>>(),
        size_of::<&[i32]>()
    );
    let mut v = Vec::with_capacity(16);
    v.extend_from_slice(&[10, 20, 30]);
    println!("[4] v: len = {}, cap = {}", v.len(), v.capacity());
    let frozen: Box<[i32]> = v.into_boxed_slice(); // capacity co về đúng len
    println!("[4] frozen = {frozen:?}, len = {}", frozen.len());
    // frozen.push(40);
    //     ⛔ error[E0599]: no method named `push` found for struct `Box<[i32]>` in the current scope
    let mut again: Vec<i32> = frozen.into_vec(); // muốn thêm phần tử thì đổi lại Vec
    again.push(40);
    println!("[4] again = {again:?}");

    // ── 5. (bổ sung) Các cách khác tạo Box<[T]> ─────────────────────────
    let from_vec: Box<[u8]> = vec![1, 2, 3].into();
    let collected: Box<[u32]> = (1..=4).map(|x| x * x).collect();
    println!("[5] from_vec = {from_vec:?}, collected = {collected:?}");

    // ── 6. (bổ sung) Trả về dữ liệu tạo trong hàm: cần OWNED ────────────
    // fn first_three() -> &'static [i32] { let v = vec![1,2,3,4]; &v[0..3] }
    //     ⛔ error[E0515]: cannot return value referencing local variable `v`
    let top = top_n(&[9, 3, 7, 1, 8], 3);
    println!("[6] top_n = {top:?}");

    // ── 7. (bổ sung) Bộ đệm RX độ dài đọc từ cấu hình lúc chạy ──────────
    let rx_len = read_rx_len_from_config();
    let mut rx_buf: Box<[u8]> = vec![0u8; rx_len].into_boxed_slice();
    rx_buf[0] = 0x7E; // ghi như mảng bình thường
    println!(
        "[7] rx_buf: len = {}, rx_buf[0] = {:#04x}, sum = {}",
        rx_buf.len(),
        rx_buf[0],
        rx_buf.iter().map(|&b| u32::from(b)).sum::<u32>()
    );
}

/// Trả về n phần tử lớn nhất — dữ liệu mới tạo nên trả về Box<[i32]> (owned)
fn top_n(data: &[i32], n: usize) -> Box<[i32]> {
    let mut v = data.to_vec();
    v.sort_unstable_by(|a, b| b.cmp(a));
    v.truncate(n);
    v.into_boxed_slice()
}

fn read_rx_len_from_config() -> usize {
    256 // giả lập: đọc từ flash/EEPROM
}

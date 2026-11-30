//! Section 14 - Bài 80: Vector methods: drain(), extract_if()
//! Chạy: cargo run -q -p s14_80_vec_drain
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

/// Hàm đặt tên, dùng làm điều kiện lọc (bài giảng)
fn greater_than_5(e: &mut i32) -> bool {
    *e > 5
}

fn main() {
    // ── 1. drain(range): xóa một đoạn, trả về iterator các phần tử bị xóa ─
    let mut v = vec![1, 2, 3, 4, 5];
    let cap = v.capacity();
    v.drain(1..3); // bỏ qua iterator → vẫn xóa
    println!(
        "[1] drain(1..3) → {v:?} (len {}, cap {cap} → {})",
        v.len(),
        v.capacity()
    );

    // ── 2. Chuyển một phần sang Vec khác ────────────────────────────
    let mut v = vec![1, 2, 3, 4, 5];
    let mut v_new = Vec::new();
    v_new.extend(v.drain(1..3));
    println!("[2] v = {v:?}, v_new = {v_new:?}");

    // ── 3. Lấy ra tất cả: drain(..) ─────────────────────────────────
    let mut queue = vec!["a", "b", "c"];
    for e in queue.drain(..) {
        print!("[3] {e} ");
    }
    println!("→ queue rỗng: {queue:?}");

    // ── 4. extract_if: lấy ra các phần tử THỎA điều kiện ─────────────
    // Bài giảng (cũ, nightly):
    //   #![feature(extract_if)]
    //   let c1: Vec<i32> = numbers.extract_if(greater_than_5).collect();
    // Trên Rust stable hiện tại:
    //   ⛔ error[E0554]: `#![feature]` may not be used on the stable release channel
    //   warning: the feature `extract_if` has been stable since 1.87.0 and no longer requires an attribute
    //   ⛔ error[E0061]: this method takes 2 arguments but 1 argument was supplied
    // → Từ Rust 1.87: extract_if(RANGE, điều_kiện)
    let mut numbers = vec![1, 7, 3, 9, 6, 2];
    let c1: Vec<i32> = numbers.extract_if(.., greater_than_5).collect();
    println!("[4] extract_if(.., greater_than_5) → lấy ra {c1:?}, còn lại {numbers:?}");

    let mut numbers = vec![1, 7, 3, 9, 6, 2];
    let c2: Vec<i32> = numbers.extract_if(.., |e| *e > 5).collect(); // closure
    println!("[4] closure |e| *e > 5      → lấy ra {c2:?}, còn lại {numbers:?}");

    let mut numbers = vec![1, 7, 3, 9, 6, 2];
    let c3: Vec<i32> = numbers.extract_if(2.., |e| *e > 5).collect(); // chỉ xét từ index 2
    println!("[4] extract_if(2.., ..)     → lấy ra {c3:?}, còn lại {numbers:?}");

    // ── 5. retain: cách cổ điển (giữ lại, KHÔNG trả về phần bị xóa) ──
    let mut numbers = vec![1, 7, 3, 9, 6, 2];
    numbers.retain(|e| *e <= 5);
    println!("[5] retain(|e| *e <= 5) → {numbers:?}");

    // ── 6. split_off / truncate ─────────────────────────────────────
    let mut s = vec![1, 2, 3, 4, 5];
    let tail = s.split_off(3); // Vec MỚI chứa [3..]
    println!("[6] split_off(3): s = {s:?}, tail = {tail:?}");

    // ── 7. Embedded: buffer nhận UART — parse xong 1 frame thì drain ─
    let mut rx: Vec<u8> = b"AT+OK\r\nAT+RDY\r\nAT".to_vec();
    while let Some(pos) = rx.iter().position(|&b| b == b'\n') {
        let frame: Vec<u8> = rx.drain(..=pos).collect(); // lấy cả '\n'
        println!(
            "[7] frame: {:?} · còn trong buffer: {:?}",
            String::from_utf8_lossy(&frame).trim_end(),
            String::from_utf8_lossy(&rx)
        );
    }
}

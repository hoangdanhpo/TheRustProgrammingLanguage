//! Section 14 - Bài 85: VecDeque
//! Chạy: cargo run -q -p s14_85_vecdeque
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::collections::VecDeque; // không có sẵn trong prelude

fn main() {
    // ── 1. push_back / push_front ───────────────────────────────────
    let mut vd: VecDeque<i32> = VecDeque::with_capacity(6);
    vd.push_back(1);
    vd.push_back(2);
    vd.push_back(3);
    println!(
        "[1] push_back 1,2,3 → {vd:?} · as_slices = {:?}",
        vd.as_slices()
    );
    vd.push_front(4);
    vd.push_front(5);
    println!(
        "[1] push_front 4,5   → {vd:?} · as_slices = {:?} · cap = {}",
        vd.as_slices(),
        vd.capacity()
    );

    // ── 2. Index được, slice theo range thì không ───────────────────
    println!("[2] vd[3] = {} (index LOGIC)", vd[3]);
    // let s = &vd[0..2];
    //     ⛔ error[E0308]: mismatched types — expected `usize`, found `Range<{integer}>`
    // vd[10] → panic (index out of bounds)
    println!("[2] vd.get(10) = {:?} (an toàn)", vd.get(10));
    println!("[2] range(1..3) = {:?}", vd.range(1..3).collect::<Vec<_>>());

    // ── 3. Vượt capacity → tự lớn lên ───────────────────────────────
    for x in 6..=9 {
        vd.push_back(x);
    }
    println!(
        "[3] sau 4 push_back nữa: {vd:?} · len {} · cap {}",
        vd.len(),
        vd.capacity()
    );

    // ── 4. pop_front / pop_back → Option ────────────────────────────
    println!(
        "[4] pop_front = {:?}, pop_back = {:?} → {vd:?}",
        vd.pop_front(),
        vd.pop_back()
    );

    // ── 5. make_contiguous: dồn về 1 slice liên tục ─────────────────
    let mut ring: VecDeque<i32> = VecDeque::with_capacity(4);
    ring.extend([1, 2, 3]);
    ring.pop_front();
    ring.push_back(4);
    ring.push_back(5); // vòng qua đầu buffer
    println!("[5] trước: {ring:?} · as_slices = {:?}", ring.as_slices());
    let s = ring.make_contiguous();
    println!("[5] make_contiguous() → {s:?}");
    println!("[5] sau:   as_slices = {:?}", ring.as_slices());

    // ── 6. Bổ sung: rotate, iter, drain ─────────────────────────────
    let mut r: VecDeque<char> = "ABCDE".chars().collect();
    r.rotate_left(2);
    println!("[6] rotate_left(2) → {r:?}");
    let drained: Vec<char> = r.drain(..2).collect();
    println!("[6] drain(..2) = {drained:?}, còn {r:?}");

    // ── 7. Embedded ─────────────────────────────────────────────────
    // UART RX FIFO: ISR push_back, main loop pop_front
    let mut rx_fifo: VecDeque<u8> = VecDeque::with_capacity(16);
    for &b in b"AT\r\n" {
        rx_fifo.push_back(b); // "ISR"
    }
    print!("[7] main loop đọc FIFO:");
    while let Some(b) = rx_fifo.pop_front() {
        print!(" {b:#04X}");
    }
    println!();

    // Cửa sổ trượt N = 3 mẫu gần nhất
    let mut window: VecDeque<u16> = VecDeque::with_capacity(3);
    for sample in [100, 110, 120, 200, 210] {
        window.push_back(sample);
        if window.len() > 3 {
            window.pop_front();
        }
        let avg = window.iter().sum::<u16>() / window.len() as u16;
        println!("[7] mẫu {sample:3} → window {window:?}, trung bình {avg}");
    }
}

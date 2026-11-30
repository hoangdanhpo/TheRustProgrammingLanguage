//! Section 10 - Bài 53: while and while let loops
//! Chạy: cargo run -q -p s10_53_while

use std::collections::VecDeque;

fn main() {
    // ── 1. while: lặp khi điều kiện (bool) còn đúng ──────────────────
    let mut numbers = [23, 34, 5, 6, 7, 88];
    let mut i = 0;
    #[allow(clippy::needless_range_loop)] // giữ như bài giảng để so sánh với for
    while i < numbers.len() {
        if numbers[i] < 10 {
            numbers[i] = 0;
        }
        i += 1; // QUÊN dòng này → lặp vô hạn
    }
    println!("[1] while (<10 → 0): {numbers:?}");

    // ── 2. while khi KHÔNG biết trước số vòng: chờ một điều kiện ─────
    let mut water_level = 0; // giả lập cảm biến mực nước
    let mut seconds = 0;
    while water_level < 100 {
        // "water_level_not_full"
        water_level += 30; // bơm thêm (thực tế: giá trị đọc từ cảm biến / ISR)
        seconds += 1;
    }
    println!("[2] Bồn đầy sau {seconds} lần kiểm tra (mức = {water_level})");

    // ── 3. Rust không có do-while → loop + break ─────────────────────
    let mut attempts = 0;
    loop {
        attempts += 1; // thân lặp chạy ÍT NHẤT 1 lần
        if attempts >= 3 {
            break;
        }
    }
    println!("[3] do-while giả lập: chạy {attempts} lần");

    // ── 4. while let: lặp khi pattern còn khớp ───────────────────────
    let arr = [1, 2, 3, 4, 5, 6];
    let mut it = arr.iter();
    let (mut even, mut odd) = (0, 0);
    #[allow(clippy::while_let_on_iterator)] // giữ như bài giảng; clippy khuyên `for n in it`
    while let Some(n) = it.next() {
        // next() trả Some(&n) → khớp, chạy thân · trả None → dừng
        if n % 2 == 0 {
            even += 1;
        } else {
            odd += 1;
        }
    }
    println!("[4] {arr:?}: {even} số chẵn, {odd} số lẻ");

    // Embedded: rút hết dữ liệu trong FIFO (ring buffer) của UART
    let mut rx_fifo: VecDeque<u8> = VecDeque::from(*b"AT\r\n");
    print!("[4] FIFO:");
    while let Some(byte) = rx_fifo.pop_front() {
        // hết byte → pop_front() trả None → dừng
        print!(" {byte:#04X}");
    }
    println!("  (FIFO rỗng: {})", rx_fifo.is_empty());

    // ── 5. loop làm EXPRESSION + label: kiểm tra mảng có số âm ───────
    for numbers in [[1, 2, 3, 4], [1, -2, 3, 4]] {
        // Clippy báo LỖI `never_loop`: loop này luôn break ngay vòng đầu → chỉ dùng loop
        // để có `break 'outer GIÁ_TRỊ` (bài giảng nói rõ: cách này chưa idiomatic)
        #[allow(clippy::never_loop)]
        let message = 'outer: loop {
            for n in numbers {
                if n < 0 {
                    break 'outer "Invalid array";
                }
            }
            break 'outer "Valid array";
        };
        println!("[5] {numbers:?} → {message}");
    }
    // Cách gọn (bổ sung, học sau): numbers.iter().any(|&n| n < 0)
}

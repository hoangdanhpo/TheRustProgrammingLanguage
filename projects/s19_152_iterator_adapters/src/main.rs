//! Section 19 - Bài 152: Commonly used iterator adapters
//! Chạy: cargo run -q -p s19_152_iterator_adapters
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::collections::HashMap;

fn double(x: &i32) -> i32 {
    x * 2
}

fn main() {
    let numbers = vec![1, 2, 3, 4, 5];

    // ── 1. map: kiểu truyền thống vs iterator ───────────────────────
    let mut doubled_loop = Vec::new();
    for number in &numbers {
        doubled_loop.push(number * 2);
    }
    let doubled: Vec<_> = numbers.iter().map(|&n| n * 2).collect(); // không cần mut
    println!("[1] for + push = {doubled_loop:?} · map + collect = {doubled:?}");
    // let doubled = numbers.iter().map(|&n| n * 2).collect();
    //     ⛔ error[E0283]: type annotations needed — note: the type must implement `FromIterator<i32>`
    // let mut doubled: Vec<_> = ...collect();
    //     ⚠️ warning: variable does not need to be mutable

    let by_fn = numbers.iter().map(double).collect::<Vec<i32>>(); // hàm đặt tên + turbofish
    println!("[1] map(double) + turbofish = {by_fn:?}");

    // collect vào kiểu khác
    let word: String = ['r', 'u', 's', 't'].iter().collect();
    let table: HashMap<&str, i32> = [("temp", 25), ("hum", 60)].into_iter().collect();
    let sum_sq: i32 = numbers.iter().map(|n| n * n).filter(|n| n % 2 == 1).sum();
    println!(
        "[1] String = {word:?} · HashMap có {} khóa · tổng bình phương lẻ = {sum_sq}",
        table.len()
    );

    // ── 2. Bổ sung: tour nhanh các adaptor khác ─────────────────────
    let v = [10, 20, 30, 40, 50];
    println!(
        "[2] filter(>25)       = {:?}",
        v.iter().filter(|&&x| x > 25).collect::<Vec<_>>()
    );
    println!(
        "[2] enumerate         = {:?}",
        v.iter().enumerate().take(2).collect::<Vec<_>>()
    );
    println!(
        "[2] zip               = {:?}",
        v.iter().zip(['a', 'b']).collect::<Vec<_>>()
    );
    println!(
        "[2] skip(3)           = {:?}",
        v.iter().skip(3).collect::<Vec<_>>()
    );
    println!(
        "[2] take(2)           = {:?}",
        v.iter().take(2).collect::<Vec<_>>()
    );
    println!(
        "[2] chain             = {:?}",
        v[..2].iter().chain(&v[3..]).collect::<Vec<_>>()
    );
    println!(
        "[2] rev               = {:?}",
        v.iter().rev().collect::<Vec<_>>()
    );
    println!(
        "[2] flat_map          = {:?}",
        [[1, 2], [3, 4]]
            .iter()
            .flat_map(|r| r.iter())
            .collect::<Vec<_>>()
    );
    println!(
        "[2] take_while(<35)   = {:?}",
        v.iter().take_while(|&&x| x < 35).collect::<Vec<_>>()
    );
    println!(
        "[2] skip_while(<35)   = {:?}",
        v.iter().skip_while(|&&x| x < 35).collect::<Vec<_>>()
    );
    let mut p = v.iter().peekable();
    // println!("{:?} {:?} {:?}", p.peek(), p.next(), p.peek());
    //     ⛔ error[E0499]: cannot borrow `p` as mutable more than once at a time
    //        (peek() trả &: còn mượn p trong khi next() cần &mut p)
    let first_peek = p.peek().copied();
    let next = p.next();
    let second_peek = p.peek().copied();
    println!("[2] peekable: peek = {first_peek:?}, next = {next:?}, peek = {second_peek:?}");

    // ── 3. Embedded ─────────────────────────────────────────────────
    let raw: [u16; 4] = [0, 1024, 2048, 4095];
    let mv: Vec<u32> = raw.iter().map(|&r| r as u32 * 3300 / 4095).collect();
    let frame = [0x01u8, 0x10, 0x20, 0x30];
    let checksum = frame.iter().fold(0u8, |acc, &b| acc ^ b); // XOR checksum
    println!("[3] ADC → mV = {mv:?} · XOR checksum = {checksum:#04X}");
}

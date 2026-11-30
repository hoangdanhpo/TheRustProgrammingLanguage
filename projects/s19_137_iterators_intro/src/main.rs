//! Section 19 - Bài 137: Introduction to Iterators
//! Chạy: cargo run -q -p s19_137_iterators_intro
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[allow(clippy::while_let_on_iterator)] // cố ý viết while let để thấy dạng "bóc vỏ" của for
fn main() {
    // ── 1. for trên array: ngầm gọi into_iter() ─────────────────────
    let arr = [1, 2, 3, 4, 5];
    print!("[1] for e in arr:");
    for e in arr {
        // = for e in arr.into_iter() → e: i32 (THEO GIÁ TRỊ)
        print!(" {e}");
    }
    println!(" · arr vẫn dùng được (i32 là Copy): {arr:?}");

    // ── 2. Array String: theo giá trị → bị MOVE ─────────────────────
    let names = [String::from("UART"), String::from("SPI")];
    print!("[2] for e in names.iter():");
    for e in names.iter() {
        // e: &String — chỉ mượn
        print!(" {e}");
    }
    println!(" · names vẫn còn: {names:?}");
    // for e in names { ... }  rồi println!("{names:?}");
    //     ⛔ error[E0382]: borrow of moved value: `names`
    //        `names` moved due to this implicit call to `.into_iter()`
    for e in names {
        // lấy luôn quyền sở hữu từng String
        let owned: String = e;
        print!("[2] sở hữu: {owned} ");
    }
    println!();

    // ── 3. Ba cách lặp: T / &T / &mut T ─────────────────────────────
    let mut samples = [100, 200, 300];
    for s in &samples {
        // = samples.iter() → &i32
        print!("[3] &{s} ");
    }
    for s in &mut samples {
        // = samples.iter_mut() → &mut i32
        *s /= 10; // sửa tại chỗ
    }
    println!("→ sau &mut: {samples:?}");
    // for e in arr.iter() { *e += 1; }
    //     ⛔ error[E0594]: cannot assign to `*e`, which is behind a `&` reference

    // ── 4. Vòng for "bóc vỏ": IntoIterator + while let next() ───────
    let mut it = IntoIterator::into_iter([10, 20, 30]);
    print!("[4] while let Some(e) = it.next():");
    while let Some(e) = it.next() {
        print!(" {e}");
    }
    println!();

    // ── 5. Gọi next() bằng tay: Some(..) rồi None ───────────────────
    let v = ['a', 'b'];
    let mut it = v.iter();
    println!(
        "[5] next() = {:?}, {:?}, {:?}, {:?}",
        it.next(),
        it.next(),
        it.next(),
        it.next()
    );

    // ── 6. Embedded ─────────────────────────────────────────────────
    let mut dma_buf = [512u16, 498, 530, 470];
    // let peak = dma_buf.iter().max();  ← peak: Option<&u16> vẫn MƯỢN dma_buf...
    // for s in dma_buf.iter_mut() { .. } println!("{peak:?}");
    //     ⛔ error[E0502]: cannot borrow `dma_buf` as mutable because it is also borrowed as immutable
    let peak = dma_buf.iter().max().copied(); // .copied(): lấy GIÁ TRỊ ra → hết mượn
    for s in dma_buf.iter_mut() {
        // *s = *s * 3300 / 4095;  → 512 * 3300 TRÀN u16: panic 'attempt to multiply with overflow' (Bài 19)
        *s = (u32::from(*s) * 3300 / 4095) as u16; // nhân trong u32 rồi mới thu về u16
    }
    println!("[6] peak = {peak:?} · sau khi đổi mV: {dma_buf:?}");
}

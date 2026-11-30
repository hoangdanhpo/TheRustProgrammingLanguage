//! Section 14 - Bài 82: Vector methods: split() and friends
//! Chạy: cargo run -q -p s14_82_vec_split
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    let v = vec![1, 2, 3, 7, 11, 4, 3, 67, 8, 2];

    // ── 1. split_at: 2 slice MƯỢN từ cùng 1 buffer ───────────────────
    let (left, right) = v.split_at(3);
    println!("[1] split_at(3) → {left:?} | {right:?}");

    // ── 2. split(điều kiện): cắt tại phần tử thỏa (bỏ phần tử đó) ─────
    let vec_of_ss: Vec<&[i32]> = v.split(|e| e % 2 == 0).collect(); // &i32 % 2: Rem tự xử lý
    println!("[2] split(chẵn) → {vec_of_ss:?}");
    for (i, part) in vec_of_ss.iter().enumerate() {
        println!("[2]   rổ #{i}: {part:?}");
    }

    // ── 3. splitn / rsplit / rsplitn ────────────────────────────────
    let n2: Vec<&[i32]> = v.splitn(2, |e| e % 2 == 0).collect();
    println!("[3] splitn(2, chẵn) → {n2:?}");
    let r: Vec<&[i32]> = v.rsplit(|e| e % 2 == 0).collect();
    println!("[3] rsplit(chẵn)    → {r:?}");
    let rn: Vec<&[i32]> = v.rsplitn(2, |e| e % 2 == 0).collect();
    println!("[3] rsplitn(2, chẵn) → {rn:?}");

    // ── 4. split_off: Vec MỚI, sở hữu riêng ─────────────────────────
    let mut a = vec![10, 20, 30, 40, 50];
    let b = a.split_off(2);
    println!(
        "[4] split_off(2): a = {a:?} @ {:p}, b = {b:?} @ {:p} (2 buffer khác nhau)",
        a.as_ptr(),
        b.as_ptr()
    );

    // ── 5. split_at_mut: 2 slice &mut không chồng nhau ───────────────
    let mut buf = vec![0u8; 8];
    // let x = &mut buf[..4];
    // let y = &mut buf[4..];
    //     ⛔ error[E0499]: cannot borrow `buf` as mutable more than once at a time
    //        help: use `.split_at_mut(position)` to obtain two mutable non-overlapping sub-slices
    let (front, back) = buf.split_at_mut(4);
    front.fill(0xAA); // ví dụ: DMA ghi nửa đầu
    back.fill(0x55); // CPU xử lý nửa sau
    println!("[5] double buffer: {buf:02X?}");

    // ── 6. split_first / split_last / chunks ────────────────────────
    if let Some((first, rest)) = v.split_first() {
        println!("[6] split_first → {first} | {rest:?}");
    }
    if let Some((last, rest)) = v.split_last() {
        println!("[6] split_last  → {last} | {rest:?}");
    }
    let empty: Vec<i32> = vec![];
    println!("[6] split_first trên Vec rỗng → {:?}", empty.split_first());

    // ── 7. Embedded: tách dòng UART + header/payload ────────────────
    let rx = b"TEMP=25\nHUM=60\nPRES=1013\n";
    for line in rx.split(|&b| b == b'\n').filter(|l| !l.is_empty()) {
        println!("[7] dòng: {:?}", String::from_utf8_lossy(line));
    }
    let packet = [0xA5u8, 0x03, 0x10, 0x20, 0x30];
    let (header, payload) = packet.split_at(2);
    println!("[7] header = {header:02X?}, payload = {payload:02X?}");
}

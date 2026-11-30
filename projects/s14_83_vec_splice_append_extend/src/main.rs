//! Section 14 - Bài 83: Vector methods: splice(), append(), extend()
//! Chạy: cargo run -q -p s14_83_vec_splice_append_extend
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. splice: thay một đoạn bằng dữ liệu khác ──────────────────
    let mut temps = vec![25.1, 25.3, 25.2, -99.0, -99.0, -99.0, 25.4, 25.6];
    let backup_readings = vec![25.2, 25.3, 25.3];
    temps.splice(3..6, backup_readings); // backup_readings bị MOVE
    println!("[1] splice(3..6, backup) → {temps:?}");
    // println!("{backup_readings:?}");  ⛔ error[E0382]: borrow of moved value: `backup_readings`

    let mut t2 = vec![1, 2, 3, 0, 0, 0, 0, 8];
    let backup = vec![4, 5, 6];
    let removed: Vec<i32> = t2.splice(3..=6, backup.iter().copied()).collect(); // backup vẫn dùng được
    println!("[1] splice(3..=6, 3 phần tử) → {t2:?}, đã xóa {removed:?}, backup còn {backup:?}");

    let mut t3 = vec![1, 2, 3, 0, 0, 0, 7];
    t3.splice(3..6, [4, 5]); // xóa 3, chèn 2
    println!("[1] splice(3..6, [4, 5]) → {t3:?}");

    // ── 2. append: chuyển HẾT từ vec2 sang vec1, vec2 rỗng nhưng còn sống ─
    let mut vec1 = vec![1, 2, 3];
    let mut vec2 = vec![4, 5, 6];
    let cap2 = vec2.capacity();
    vec1.append(&mut vec2);
    println!(
        "[2] append → vec1 = {vec1:?}, vec2 = {vec2:?} (len {}, cap {cap2} → {})",
        vec2.len(),
        vec2.capacity()
    );

    // ── 3. extend: thêm từ BẤT KỲ iterator nào ──────────────────────
    let mut v = vec![1, 2, 3];
    v.extend(4..=6); // range
    v.extend([7, 8, 9]); // array
    let arr = [10, 11, 12];
    v.extend(&arr[0..2]); // slice &i32 → copy (i32 là Copy)
    println!("[3] extend range/array/slice → {v:?}");

    let vec_a = vec![100, 200];
    v.extend(vec_a.iter()); // mượn → vec_a còn nguyên
    println!("[3] extend(vec_a.iter()) → vec_a vẫn còn: {vec_a:?}");
    v.extend(vec_a); // MOVE cả Vec
    // println!("{vec_a:?}");
    //     ⛔ error[E0382]: borrow of moved value: `vec_a`
    println!("[3] sau extend(vec_a): len = {}", v.len());

    // ── 4. extend_from_slice: cho kiểu Clone (vd String) ─────────────
    let mut names = vec![String::from("UART")];
    let more = [String::from("SPI"), String::from("I2C")];
    names.extend_from_slice(&more); // clone từng phần tử
    println!("[4] extend_from_slice → {names:?}, more vẫn còn: {more:?}");

    // ── 5. Embedded ─────────────────────────────────────────────────
    let mut acc: Vec<u8> = Vec::with_capacity(16);
    for dma_chunk in [[1u8, 2, 3, 4], [5, 6, 7, 8]] {
        acc.extend_from_slice(&dma_chunk); // gom các nửa buffer DMA
    }
    println!("[5] accumulator = {acc:?}");
    let mut outgoing: Vec<&str> = Vec::with_capacity(8);
    let mut batch = vec!["PKT1", "PKT2"];
    outgoing.append(&mut batch); // batch rỗng nhưng giữ capacity → dùng lại cho lượt sau
    batch.push("PKT3");
    println!("[5] outgoing = {outgoing:?}, batch dùng lại = {batch:?}");
}

//! Section 14 - Bài 76: Vector indexing
//! Chạy: cargo run -q -p s14_76_vec_indexing
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Cấp phát lại: as_ptr() trước/sau khi vượt capacity ───────
    let mut v: Vec<String> = Vec::with_capacity(4);
    for s in ["one", "two", "three", "four"] {
        v.push(s.to_string());
    }
    let p1 = v.as_ptr(); // *const String: raw pointer (giống const T* trong C)
    v.push("Another string".to_string()); // phần tử thứ 5 > capacity 4
    let p2 = v.as_ptr();
    println!(
        "[1] cap 4: {p1:p} → sau push thứ 5: {p2:p} · đổi địa chỉ? {} (cap mới = {})",
        p1 != p2,
        v.capacity()
    );

    let mut big: Vec<String> = Vec::with_capacity(20);
    for s in ["one", "two", "three", "four"] {
        big.push(s.to_string());
    }
    let q1 = big.as_ptr();
    big.push("Another string".to_string());
    println!(
        "[1] cap 20: đổi địa chỉ sau push thứ 5? {}",
        q1 != big.as_ptr()
    );

    // ── 2. Bộ nhớ Vec<String>: 2 tầng heap ──────────────────────────
    println!(
        "[2] v (stack) @ {:p} → buffer header @ {:p} → bytes của v[0] @ {:p}",
        &v,
        v.as_ptr(),
        v[0].as_ptr()
    );

    // ── 3. Vec là move, không Copy ──────────────────────────────────
    let nums = vec![1, 2, 3];
    let nums2 = nums.clone(); // deep copy
    let moved = nums; // move
    println!("[3] moved = {moved:?}, nums2 (clone) = {nums2:?}");
    // println!("{nums:?}");
    //     ⛔ error[E0382]: borrow of moved value: `nums`
    //        move occurs because `nums` has type `Vec<i32>`, which does not implement the `Copy` trait

    // ── 4. Index: v[i] ──────────────────────────────────────────────
    let x = moved[0]; // i32 là Copy → copy ra
    println!("[4] moved[0] = {x}");
    // moved[10] → panic: index out of bounds: the len is 3 but the index is 10
    // let s = v[0];
    //     ⛔ error[E0507]: cannot move out of index of `Vec<String>`
    //        help: consider borrowing here
    let s = &v[0]; // mượn
    println!("[4] &v[0] = {s:?}");

    // ── 5. get / get_mut: an toàn, trả Option ───────────────────────
    let mut data = vec![1, 2, 3];
    if let Some(value) = data.get(1) {
        println!("[5] get(1) = {value}");
    }
    if let Some(x) = data.get_mut(2) {
        *x = 30; // cần `let mut data`
    }
    println!("[5] sau get_mut(2) = 30: {data:?}");
    println!(
        "[5] get(100) = {:?} · first() = {:?} · last() = {:?}",
        data.get(100),
        data.first(),
        data.last()
    );

    // ── 6. Lấy String ra khỏi Vec một cách an toàn ──────────────────
    let taken = std::mem::take(&mut v[0]); // để lại "" ở vị trí 0
    let replaced = std::mem::replace(&mut v[1], "TWO".to_string());
    let removed = v.remove(2); // dịch các phần tử sau lên — O(n)
    let swapped = v.swap_remove(0); // lấy phần tử cuối lấp chỗ — O(1), đổi thứ tự
    println!(
        "[6] take = {taken:?}, replace = {replaced:?}, remove(2) = {removed:?}, swap_remove(0) = {swapped:?} → v = {v:?}"
    );

    // ── 7. Embedded: ring buffer — index quay vòng, không bao giờ tràn ─
    let mut ring = vec![0u16; 4];
    let mut head = 0;
    for sample in [100, 200, 300, 400, 500, 600] {
        ring[head] = sample;
        head = (head + 1) % ring.len(); // Bài 19
    }
    println!("[7] ring = {ring:?}, head = {head}");
}

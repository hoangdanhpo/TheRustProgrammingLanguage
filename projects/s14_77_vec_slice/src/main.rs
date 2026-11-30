//! Section 14 - Bài 77: Slice of a vector
//! Chạy: cargo run -q -p s14_77_vec_slice
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

/// Nhận &[i32]: dùng được cho slice của Vec, của array, và cả &Vec (deref coercion)
fn bar(s: &[i32]) {
    let second = s.get(1); // get là method của SLICE, không riêng gì Vec (get(0) → clippy khuyên first())
    println!(
        "    bar: {s:?} (len {}), get(1) = {second:?}, get(9) = {:?}",
        s.len(),
        s.get(9)
    );
}

/// &mut [i32]: sửa phần tử qua slice
fn double_first(s: &mut [i32]) {
    if let Some(x) = s.get_mut(0) {
        *x *= 2;
    }
}

// fn sum(v: &Vec<i32>) -> i32
//     🔧 clippy ptr_arg: writing `&Vec` instead of `&[_]` involves a new object where a slice will do

fn main() {
    // ── 1. Slice của Vec ────────────────────────────────────────────
    let vector = vec![10, 20, 30, 40, 50];
    let s = &vector[1..4]; // [20, 30, 40]
    let s_incl = &vector[1..=4]; // [20, 30, 40, 50]
    let whole = &vector[..];
    println!(
        "[1] &vector[1..4] = {s:?} · [1..=4] = {s_incl:?} · [..] = {whole:?} · kiểu: {}",
        std::any::type_name_of_val(&s)
    );
    println!(
        "[1] s trỏ vào heap của vector? {} (s.as_ptr() == &vector[1])",
        std::ptr::eq(s.as_ptr(), &vector[1])
    );

    // ── 2. Cùng kiểu &[i32] dù nguồn là Vec hay array ────────────────
    let arr = [1, 2, 3, 4, 5];
    let s2 = &arr[1..4];
    println!(
        "[2] &arr[1..4] = {s2:?} · kiểu: {}",
        std::any::type_name_of_val(&s2)
    );
    bar(&vector[1..4]);
    bar(&arr[1..4]);
    bar(&vector); // &Vec<i32> → &[i32]

    // ── 3. &mut slice: sửa Vec qua slice ────────────────────────────
    let mut m = vec![1, 2, 3, 4];
    double_first(&mut m[2..]);
    println!("[3] sau double_first(&mut m[2..]): {m:?}");

    // ── 4. Giữ slice rồi push: không được ───────────────────────────
    // let s = &m[0..2];
    // m.push(5);              // push có thể realloc → s trỏ vào vùng nhớ cũ
    // println!("{s:?}");
    //     ⛔ error[E0502]: cannot borrow `m` as mutable because it is also borrowed as immutable
    // &vector[1..10] → panic: range end index 10 out of range for slice of length 5

    // ── 5. Bổ sung: split_at, chunks, windows ───────────────────────
    let samples: Vec<u16> = (1..=10).map(|x| x * 100).collect();
    let (head, tail) = samples.split_at(3);
    println!("[5] split_at(3) → {head:?} | {tail:?}");
    for (i, chunk) in samples.chunks(4).enumerate() {
        println!("[5] chunks(4) #{i}: {chunk:?}"); // khối cuối có thể ngắn hơn
    }
    let averages: Vec<u16> = samples
        .windows(3)
        .map(|w| w.iter().sum::<u16>() / 3)
        .collect();
    println!("[5] trung bình trượt windows(3): {averages:?}");
}

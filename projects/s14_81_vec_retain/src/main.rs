//! Section 14 - Bài 81: Vector methods: retain(), retain_mut()
//! Chạy: cargo run -q -p s14_81_vec_retain

fn retain_positive(x: &i32) -> bool {
    *x > 0
}

fn modify_positives(x: &mut i32) -> bool {
    if *x > 0 {
        *x += 10;
        true
    } else {
        false
    }
}

fn main() {
    // ── 1. retain với hàm đặt tên ───────────────────────────────────
    let mut numbers = vec![-3, 1, -2, 2, 0, 3];
    let cap = numbers.capacity();
    numbers.retain(retain_positive);
    println!(
        "[1] retain(retain_positive) → {numbers:?} (len {}, cap {cap} → {})",
        numbers.len(),
        numbers.capacity()
    );

    // ── 2. retain với closure: x là &i32 → phải *x ──────────────────
    let mut numbers = vec![-3, 1, -2, 2, 0, 3];
    numbers.retain(|x| *x > 0);
    println!("[2] retain(|x| *x > 0)  → {numbers:?}");
    let mut numbers = vec![-3, 1, -2, 2, 0, 3];
    numbers.retain(|&x| x > 0); // pattern &x bóc tham chiếu (Bài 30, 58)
    println!("[2] retain(|&x| x > 0)  → {numbers:?}");

    // ── 3. retain_mut: vừa lọc vừa SỬA (&mut T) ─────────────────────
    let mut numbers = vec![-3, 1, -2, 2, 0, 3];
    numbers.retain_mut(modify_positives);
    println!("[3] retain_mut(modify_positives) → {numbers:?}");
    let mut numbers = vec![-3, 1, -2, 2, 0, 3];
    numbers.retain_mut(|x| {
        if *x > 0 {
            *x += 10;
            true
        } else {
            false
        }
    });
    println!("[3] retain_mut(closure)          → {numbers:?}");

    // ── 4. Bài tập của giảng viên ───────────────────────────────────
    let mut words: Vec<&str> = vec!["cat", "elephant", "dog", "giraffe", "ant", "monkey"];
    words.retain(|w| w.len() < 6);
    println!("[4a] Vec<&str>, giữ len < 6 → {words:?}");

    let mut animals: Vec<String> = ["cat", "elephant", "dog", "giraffe", "ant", "kangaroo"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    animals.retain_mut(|w| {
        if w.len() > 6 {
            let len = w.len();
            w.push_str(&format!(":{len}"));
            true
        } else {
            false
        }
    });
    println!("[4b] Vec<String>, giữ len > 6 và thêm \":len\" → {animals:?}");

    // ── 5. retain vs filter().collect() ─────────────────────────────
    let original = vec![5, -1, 8, -7];
    let positives: Vec<i32> = original.iter().copied().filter(|x| *x > 0).collect();
    println!("[5] filter().collect() → Vec MỚI {positives:?}, original vẫn còn {original:?}");

    // ── 6. Embedded ─────────────────────────────────────────────────
    let mut adc: Vec<u16> = vec![512, 4095, 498, 0, 530, 4095, 505];
    adc.retain(|&s| (100..4000).contains(&s)); // bỏ mẫu bão hòa / mất kết nối
    println!("[6] ADC hợp lệ: {adc:?}");

    // (id, số lần thử lại còn lại): mỗi tick giảm 1, hết lượt thì bỏ
    let mut retries: Vec<(u8, u8)> = vec![(1, 2), (2, 0), (3, 1)];
    for tick in 1..=3 {
        retries.retain_mut(|(_, left)| {
            if *left == 0 {
                false // hết lượt → xóa khỏi danh sách
            } else {
                *left -= 1;
                true
            }
        });
        println!("[6] tick {tick}: pending = {retries:?}");
    }
}

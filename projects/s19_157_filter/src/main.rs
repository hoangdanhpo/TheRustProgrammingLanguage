//! Section 19 - Bài 157: filter()
//! Chạy: cargo run -q -p s19_157_filter

#[allow(dead_code)] // y chỉ được đọc qua Debug
#[derive(Debug, Clone)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];

    // ── 1. filter: GIỮ phần tử thỏa điều kiện, KHÔNG đổi kiểu ────────
    let evens = numbers.iter().filter(|x| **x % 2 == 0); // x: &&i32
    print!("[1] for trên filter:");
    for e in evens {
        print!(" {e}");
    }
    println!();
    let v1: Vec<&i32> = numbers.iter().filter(|&&x| x % 2 == 0).collect(); // pattern bóc 2 lớp
    let v2: Vec<i32> = numbers.iter().copied().filter(|x| x % 2 == 0).collect();
    let v3: Vec<i32> = numbers
        .clone()
        .into_iter()
        .filter(|&x| x % 2 == 0)
        .collect(); // x: &i32
    println!("[1] iter → {v1:?} (Vec<&i32>) · copied → {v2:?} · into_iter → {v3:?}");

    // ── 2. Struct: truy cập field tự deref qua && ───────────────────
    let points = [
        Point { x: 1, y: 9 },
        Point { x: 7, y: 2 },
        Point { x: 3, y: 4 },
    ];
    let left: Vec<&Point> = points.iter().filter(|p| p.x < 5).collect(); // không cần (**p).x
    println!("[2] x < 5 → {left:?}");

    // ── 3. String: 3 cách và chi phí ────────────────────────────────
    let strings = vec![
        String::from("UART"),
        String::from("ETHERNET"),
        String::from("SPI"),
    ];
    let short_ref: Vec<&String> = strings.iter().filter(|s| s.len() < 5).collect();
    let short_clone: Vec<String> = strings.iter().filter(|s| s.len() < 5).cloned().collect();
    println!("[3] iter (mượn) → {short_ref:?} · cloned (copy heap) → {short_clone:?}");
    let short_owned: Vec<String> = strings.into_iter().filter(|s| s.len() < 5).collect();
    println!("[3] into_iter (tiêu thụ strings) → {short_owned:?}");

    // ── 4. Bổ sung: filter_map, count, partition, retain ────────────
    let raw = ["12", "abc", "7", "-3", "x9"];
    let nums: Vec<i32> = raw.iter().filter_map(|s| s.parse::<i32>().ok()).collect();
    let cnt = numbers.iter().filter(|x| **x > 2).count();
    let (small, big): (Vec<i32>, Vec<i32>) = numbers.iter().partition(|x| **x <= 3);
    let mut keep = numbers.clone();
    keep.retain(|x| x % 3 == 0); // tại chỗ (Bài 81)
    println!(
        "[4] filter_map(parse) = {nums:?} · count(>2) = {cnt} · partition(≤3) = {small:?} | {big:?} · retain(%3) = {keep:?}"
    );

    // ── 5. Embedded ─────────────────────────────────────────────────
    let samples = [512u16, 4096, 498, 65535, 530];
    let valid: Vec<u16> = samples.iter().copied().filter(|&s| s <= 4095).collect();
    let alarms = [("OVERTEMP", true), ("LOWBATT", false), ("DOOR", true)];
    let active: Vec<&str> = alarms
        .iter()
        .filter(|(_, on)| *on)
        .map(|(name, _)| *name)
        .collect();
    println!("[5] mẫu ADC hợp lệ = {valid:?} · cảnh báo đang bật = {active:?}");
}

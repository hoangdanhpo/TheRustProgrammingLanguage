//! Section 19 - Bài 154: collect()
//! Chạy: cargo run -q -p s19_154_collect
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::collections::{BTreeMap, HashMap, HashSet};

fn main() {
    // ── 1. Phải chỉ rõ kiểu đích ────────────────────────────────────
    let words = ["rust", "c", "embedded"];
    let v: Vec<String> = words.iter().map(|w| w.to_uppercase()).collect(); // annotate biến
    let v2 = words.iter().map(|w| w.len()).collect::<Vec<_>>(); // turbofish, `_` = tự suy ra
    println!("[1] {v:?} · {v2:?}");
    // let x = words.iter().collect();
    //     ⛔ error[E0283]: type annotations needed

    // ── 2. Vec tuple → HashMap / BTreeMap ───────────────────────────
    let vec_of_tuples = vec![("apple", 3), ("banana", 5), ("cherry", 7)];
    let fruits_map: HashMap<_, _> = vec_of_tuples.clone().into_iter().collect();
    let sorted: BTreeMap<&str, i32> = vec_of_tuples.into_iter().collect();
    println!(
        "[2] HashMap có {} khóa, banana = {:?} · BTreeMap (sắp xếp) = {sorted:?}",
        fruits_map.len(),
        fruits_map.get("banana")
    );

    // ── 3. char → String ────────────────────────────────────────────
    let chars = vec!['h', 'e', 'l', 'l', 'o'];
    let s1: String = chars.iter().collect(); // String: FromIterator<&char>
    let s2: String = chars.into_iter().collect(); // String: FromIterator<char>
    let s3: String = ["AT", "+", "RST"].iter().copied().collect(); // từ các &str
    println!("[3] {s1} · {s2} · {s3}");

    // ── 4. collect TIÊU THỤ iterator ────────────────────────────────
    let it = [1, 2, 3].iter().map(|x| x * 2);
    let once: Vec<i32> = it.collect();
    // let twice: Vec<i32> = it.collect();
    //     ⛔ error[E0382]: use of moved value: `it`
    println!("[4] {once:?}");

    // ── 5. Bổ sung: HashSet, Result/Option, unzip ───────────────────
    let unique: HashSet<i32> = [3, 1, 3, 2, 1].into_iter().collect();
    let mut u: Vec<_> = unique.into_iter().collect();
    u.sort();
    println!("[5] HashSet loại trùng → {u:?}");

    let ok: Result<Vec<i32>, _> = ["1", "2", "3"].iter().map(|s| s.parse::<i32>()).collect();
    let bad: Result<Vec<i32>, _> = ["1", "x", "3"].iter().map(|s| s.parse::<i32>()).collect();
    let some: Option<Vec<i32>> = [Some(1), Some(2)].into_iter().collect();
    let none: Option<Vec<i32>> = [Some(1), None].into_iter().collect();
    println!("[5] Result: {ok:?} · {bad:?} (dừng ở lỗi đầu tiên)");
    println!("[5] Option: {some:?} · {none:?}");

    let (names, ages): (Vec<&str>, Vec<u8>) = [("An", 20), ("Bình", 30)].into_iter().unzip();
    println!("[5] unzip → {names:?} {ages:?}");

    let mut acc = vec![0];
    acc.extend([1, 2].iter()); // thêm vào Vec CÓ SẴN (collect thì tạo mới)
    println!("[5] extend → {acc:?}");

    // ── 6. Embedded: parse các trường số của câu NMEA ───────────────
    let nmea = "$GPXXX,12,34,56";
    let fields: Result<Vec<u8>, _> = nmea.split(',').skip(1).map(|f| f.parse::<u8>()).collect();
    let broken: Result<Vec<u8>, _> = "$GPXXX,12,ZZ,56"
        .split(',')
        .skip(1)
        .map(|f| f.parse::<u8>())
        .collect();
    println!("[6] {fields:?} · câu hỏng → {broken:?}");
}

//! Section 11 - Bài 59: Exercise-diy-9 — Sắp xếp tuple (fruit-name, price, quantity)
//!
//! Ưu tiên: fruit-name > price > quantity (tăng dần).
//! Chạy:      cargo run -q -p s11_59_diy9_sort_tuples
//! Chạy test: cargo test -p s11_59_diy9_sort_tuples

type Fruit<'a> = (&'a str, i32, i32);

/// Lời giải theo gợi ý của đề: bubble sort + so sánh tuple + slice::swap()
fn bubble_sort(fruits_data: &mut [Fruit]) {
    let len = fruits_data.len(); // khung đề dùng `len` nhưng chưa khai báo
    // vòng ngoài: số lượt duyệt
    for _ in 0..len {
        // vòng trong: so sánh cặp kề nhau, sai thứ tự thì đổi chỗ
        for i in 0..len - 1 {
            if fruits_data[i] > fruits_data[i + 1] {
                // so sánh tuple theo thứ tự từ điển (Bài 56)
                fruits_data.swap(i, i + 1);
            }
        }
    }
}

/// Bổ sung: bubble sort tối ưu — bỏ phần cuối đã đúng chỗ + dừng sớm
fn bubble_sort_optimized(data: &mut [Fruit]) -> usize {
    let mut passes = 0;
    let len = data.len();
    for pass in 0..len {
        let mut swapped = false;
        for i in 0..len - 1 - pass {
            // sau mỗi lượt, phần tử lớn nhất đã "nổi" về cuối
            if data[i] > data[i + 1] {
                data.swap(i, i + 1);
                swapped = true;
            }
        }
        passes += 1;
        if !swapped {
            break; // không đổi chỗ lần nào → đã sắp xong
        }
    }
    passes
}

fn input() -> [Fruit<'static>; 7] {
    [
        ("Mango-us", 50, 80),
        ("Mango-uk", 50, 80),
        ("Orange", 19, 80),
        ("Blackberry", 20, 90),
        ("Blueberry", 17, 91),
        ("Blueberry", 17, 93),
        ("Blueberry", 21, 85),
    ]
}

fn main() {
    let mut fruits_data = input();
    bubble_sort(&mut fruits_data);
    for f in &fruits_data {
        println!("{f:?}");
    }

    let mut opt = input();
    let passes = bubble_sort_optimized(&mut opt);
    println!("--- bản tối ưu: {passes} lượt thay vì {} lượt", opt.len());

    let mut idiomatic = input();
    idiomatic.sort(); // tuple (&str, i32, i32) có Ord → sort() trực tiếp
    println!("--- sort() cho cùng kết quả? {}", idiomatic == fruits_data);

    let mut by_price = input();
    by_price.sort_by_key(|f| f.1); // chỉ theo giá (stable: giá bằng nhau giữ thứ tự cũ) · tương đương sort_by(|a, b| a.1.cmp(&b.1))
    println!("--- sort_by_key giá: {:?}", by_price.map(|f| (f.0, f.1)));

    println!(
        "--- \"Mango-uk\" < \"Mango-us\"? {} ('k' = {:#X} < 's' = {:#X}) · \"apple\" < \"Banana\"? {} ('a' = {:#X} > 'B' = {:#X})",
        "Mango-uk" < "Mango-us",
        b'k',
        b's',
        "apple" < "Banana",
        b'a',
        b'B'
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXPECTED: [Fruit<'static>; 7] = [
        ("Blackberry", 20, 90),
        ("Blueberry", 17, 91),
        ("Blueberry", 17, 93),
        ("Blueberry", 21, 85),
        ("Mango-uk", 50, 80),
        ("Mango-us", 50, 80),
        ("Orange", 19, 80),
    ];

    #[test]
    fn bubble_sort_matches_expected_output() {
        let mut d = input();
        bubble_sort(&mut d);
        assert_eq!(EXPECTED, d);
    }

    #[test]
    fn optimized_and_std_sort_agree() {
        let mut a = input();
        let mut b = input();
        bubble_sort_optimized(&mut a);
        b.sort();
        assert_eq!(a, b);
        assert_eq!(EXPECTED, a);
    }

    #[test]
    fn already_sorted_needs_one_pass() {
        let mut d = EXPECTED;
        assert_eq!(1, bubble_sort_optimized(&mut d));
    }
}

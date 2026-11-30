//! Section 13 - Bài 73: Option<T> Usage
//! Bài tập: trả về chuỗi DÀI NHẤT trong mảng — None nếu mảng rỗng.
//!
//! Chạy:      cargo run -q -p s13_73_option_usage
//! Chạy test: cargo test -p s13_73_option_usage

/// Bản bài giảng.
/// `<'a>`: chuỗi trả về "sống" cùng các chuỗi trong mảng đầu vào (lifetime — học sau).
/// Không có 'a:
///   ⛔ error[E0106]: missing lifetime specifier
///      help: this function's return type contains a borrowed value, but the signature
///            does not say which one of `strings`'s 2 lifetimes it is borrowed from
fn find_biggest_item<'a>(strings: &[&'a str]) -> Option<&'a str> {
    let mut longest: Option<&str> = None;
    // Bỏ `: Option<&str>`:
    //   ⛔ error[E0282]: type annotations needed for `Option<_>`
    //      (vì .unwrap().len() được gọi khi compiler chưa biết T)
    for item in strings {
        // `||` short-circuit: is_none() đúng → KHÔNG chạy vế phải → unwrap() an toàn
        if longest.is_none() || item.len() > longest.unwrap().len() {
            longest = Some(item);
        }
    }
    longest
}

/// Cách "idiomatic" (xem trước iterator) — CHÚ Ý: khi bằng nhau trả về phần tử CUỐI
fn find_biggest_item_iter<'a>(strings: &[&'a str]) -> Option<&'a str> {
    strings.iter().max_by_key(|s| s.len()).copied()
}

/// Embedded: thiết bị BLE có RSSI mạnh nhất (RSSI âm, càng gần 0 càng mạnh)
fn strongest_device(scan: &[(u8, i8)]) -> Option<(u8, i8)> {
    let mut best: Option<(u8, i8)> = None;
    for &(addr, rssi) in scan {
        match best {
            Some((_, best_rssi)) if best_rssi >= rssi => {} // giữ nguyên
            _ => best = Some((addr, rssi)),
        }
    }
    best
}

fn main() {
    // ── 1. Mảng có dữ liệu ─────────────────────────────────────────
    let strings = ["Apple", "Banana", "Kiwi", "Mango"]; // [&str; 4] → tự thành &[&str]
    let biggest_item = find_biggest_item(&strings);
    println!("[1] biggest_item = {biggest_item:?}");
    println!("[1] unwrap() = {}", biggest_item.unwrap()); // chắc chắn có → unwrap OK

    // ── 2. Mảng rỗng → None ────────────────────────────────────────
    let empty: [&str; 0] = []; // phải ghi kiểu: `let empty = [];` → error[E0282]
    let biggest_item = find_biggest_item(&empty);
    println!("[2] biggest_item = {biggest_item:?}");
    // biggest_item.unwrap()
    //     → panic: called `Option::unwrap()` on a `None` value

    // ── 3. Xử lý an toàn ───────────────────────────────────────────
    match biggest_item {
        Some(v) => println!("[3] match: longest = {v}"),
        None => println!("[3] match: array is empty"),
    }
    if let Some(v) = find_biggest_item(&strings) {
        println!("[3] if let: longest = {v}");
    } else {
        println!("[3] if let: array is empty");
    }
    println!(
        "[3] unwrap_or: {}",
        find_biggest_item(&empty).unwrap_or("none")
    );
    print_longest(&strings);
    print_longest(&empty);

    // ── 4. Khi có nhiều chuỗi dài bằng nhau ────────────────────────
    let ties = ["Kiwi", "Pear", "Fig"];
    println!(
        "[4] ties {ties:?}: loop → {:?}, max_by_key → {:?}",
        find_biggest_item(&ties),
        find_biggest_item_iter(&ties)
    );

    // ── 5. Embedded: thiết bị BLE mạnh nhất ────────────────────────
    let scan = [(0x11, -80), (0x22, -45), (0x33, -60)];
    println!("[5] strongest = {:?}", strongest_device(&scan));
    println!("[5] empty scan → {:?}", strongest_device(&[]));
}

/// let-else: lấy giá trị ra, hoặc return sớm
fn print_longest(strings: &[&str]) {
    let Some(v) = find_biggest_item(strings) else {
        println!("[3] let-else: nothing to print");
        return;
    };
    println!("[3] let-else: longest = {v}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_array_returns_none() {
        assert_eq!(None, find_biggest_item(&[]));
    }

    #[test]
    fn single_item_returns_it() {
        assert_eq!(Some("Kiwi"), find_biggest_item(&["Kiwi"]));
    }

    #[test]
    fn normal_case_returns_longest() {
        assert_eq!(
            Some("Banana"),
            find_biggest_item(&["Apple", "Banana", "Kiwi", "Mango"])
        );
    }

    #[test]
    fn ties_loop_returns_first_iter_returns_last() {
        let ties = ["Kiwi", "Pear", "Fig"];
        assert_eq!(Some("Kiwi"), find_biggest_item(&ties));
        assert_eq!(Some("Pear"), find_biggest_item_iter(&ties));
    }

    #[test]
    fn strongest_device_cases() {
        assert_eq!(None, strongest_device(&[]));
        assert_eq!(
            Some((0x22, -45)),
            strongest_device(&[(0x11, -80), (0x22, -45), (0x33, -60)])
        );
    }
}

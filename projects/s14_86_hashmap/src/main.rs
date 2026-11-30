//! Section 14 - Bài 86: HashMap and its methods part-1
//! Chạy: cargo run -q -p s14_86_hashmap
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::collections::{BTreeMap, HashMap}; // HashMap KHÔNG có sẵn trong prelude → phải `use`

fn main() {
    // ── 1. Tạo HashMap và insert ────────────────────────────────────
    let mut fruit_prices = HashMap::new(); // kiểu chưa biết...
    fruit_prices.insert("apple", 1.20); // ...tới đây: HashMap<&str, f64>
    fruit_prices.insert("banana", 0.50);
    fruit_prices.insert("cherry", 2.50);
    println!(
        "[1] {} phần tử, kiểu: {}",
        fruit_prices.len(),
        type_of(&fruit_prices)
    );
    // fruit_prices.insert("kiwi", 3);
    //     ⛔ error[E0308]: mismatched types — expected floating-point number, found integer
    // fruit_prices.insert(5, 2.0);
    //     ⛔ error[E0308]: mismatched types — expected `&str`, found integer

    // insert trả về Option<giá trị CŨ>
    let old = fruit_prices.insert("apple", 1.30); // ghi đè
    let none = fruit_prices.insert("kiwi", 3.00); // key mới
    println!("[1] insert(apple, 1.30) → {old:?}, insert(kiwi, 3.00) → {none:?}");

    // ── 2. Truy cập: get() an toàn vs [] có thể panic ───────────────
    let apple_price = fruit_prices.get("apple").unwrap_or(&0.0); // get → Option<&f64>
    println!("[2] get(\"apple\")  = {apple_price}");
    let orange = fruit_prices.get("orange").copied().unwrap_or(0.0); // copied(): Option<&f64> → Option<f64>
    println!("[2] get(\"orange\") → None → unwrap_or(0.0) = {orange}");
    match fruit_prices.get("orange") {
        Some(price) => println!("[2] Price of an orange: ${price}"),
        None => println!("[2] Orange price doesnt exist"),
    }
    println!("[2] fruit_prices[\"banana\"] = {}", fruit_prices["banana"]);
    // fruit_prices["orange"] → panic: "no entry found for key"
    println!(
        "[2] contains_key(\"cherry\") = {}",
        fruit_prices.contains_key("cherry")
    );

    // ── 3. Duyệt: thứ tự KHÔNG xác định ─────────────────────────────
    for (fruit, price) in &fruit_prices {
        // mượn (&) → map vẫn dùng được sau vòng lặp
        println!("[3] {fruit}: ${price}");
    }
    print!("[3] keys():");
    for k in fruit_prices.keys() {
        print!(" {k}");
    }
    print!(" | values():");
    for v in fruit_prices.values() {
        print!(" {v}");
    }
    println!();

    // Muốn thứ tự ổn định → sort keys, hoặc dùng BTreeMap (luôn sắp xếp theo key)
    let mut keys: Vec<_> = fruit_prices.keys().collect();
    keys.sort();
    println!("[3] keys đã sort: {keys:?}");
    let sorted: BTreeMap<_, _> = fruit_prices.iter().collect();
    println!("[3] BTreeMap: {sorted:?}");

    // ── 4. remove / len / is_empty ──────────────────────────────────
    let removed = fruit_prices.remove("kiwi"); // Option<giá trị bị xóa>
    println!(
        "[4] remove(\"kiwi\") → {removed:?}, len = {}, remove lần 2 → {:?}",
        fruit_prices.len(),
        fruit_prices.remove("kiwi")
    );

    // ── 5. Nested HashMap: học sinh → (môn → điểm) ──────────────────
    let mut students_scores: HashMap<&str, HashMap<&str, u32>> = HashMap::new();
    let mut alice = HashMap::new();
    alice.insert("Math", 90);
    alice.insert("English", 85);
    students_scores.insert("Alice", alice);
    let mut bob = HashMap::new();
    bob.insert("Math", 78);
    bob.insert("English", 93);
    students_scores.insert("Bob", bob);
    print_score_table(&students_scores);

    // ── 6. entry API: đếm số lần ────────────────────────────────────
    // Cách dài: contains_key + get_mut / insert (tra cứu 2 lần)
    let mut fruits: HashMap<&str, u32> = HashMap::new();
    for _ in 0..2 {
        if fruits.contains_key("apple") {
            let count = fruits.get_mut("apple").unwrap();
            *count += 1;
        } else {
            fruits.insert("apple", 1);
        }
    }
    println!("[6] cách dài, 2 lần: {fruits:?}");

    // Cách ngắn: entry().or_insert() (tra cứu 1 lần)
    let mut counts: HashMap<&str, u32> = HashMap::new();
    *counts.entry("apple").or_insert(0) += 1; // Vacant → chèn 0, rồi +1 → 1
    println!("[6] entry lần 1: {counts:?}");
    *counts.entry("apple").or_insert(0) += 1; // Occupied → giữ 1, rồi +1 → 2
    println!("[6] entry lần 2: {counts:?}");

    // Entry là enum: Occupied hoặc Vacant
    use std::collections::hash_map::Entry;
    for key in ["apple", "mango"] {
        match counts.entry(key) {
            Entry::Occupied(e) => println!("[6] {key}: Occupied, giá trị = {}", e.get()),
            Entry::Vacant(_) => println!("[6] {key}: Vacant"),
        }
    }

    // ── 7. or_insert (eager) vs or_insert_with (lazy) ───────────────
    let mut data = HashMap::new();
    data.insert("key", 10);
    println!("[7] or_insert(expensive_computation()) với key ĐÃ CÓ:");
    data.entry("key").or_insert(expensive_computation()); // hàm VẪN bị gọi
    println!("[7] or_insert_with(|| ...) với key ĐÃ CÓ:");
    #[allow(clippy::redundant_closure)]
    // giữ `|| f()` như slide; clippy khuyên viết gọn: or_insert_with(expensive_computation)
    data.entry("key").or_insert_with(|| expensive_computation()); // KHÔNG gọi
    println!("[7] or_insert_with(|| ...) với key MỚI:");
    data.entry("new_key").or_insert_with(expensive_computation); // gọi (truyền tên hàm = closure)
    let mut sorted: Vec<_> = data.iter().collect();
    sorted.sort();
    println!("[7] HashMap contents: {sorted:?}");

    // ── 8. Ownership: key/value kiểu String bị MOVE vào map ──────────
    let name = String::from("ESP32");
    let mut boards: HashMap<String, u32> = HashMap::new();
    boards.insert(name, 240); // `name` đã bị move
    // println!("{name}");
    //     ⛔ error[E0382]: borrow of moved value: `name`
    println!("[8] boards = {boards:?}");

    // ── 9. Key là struct: cần Eq + Hash ─────────────────────────────
    let mut devices: HashMap<I2cAddr, &str> = HashMap::new();
    devices.insert(I2cAddr { bus: 0, addr: 0x68 }, "MPU6050");
    devices.insert(I2cAddr { bus: 0, addr: 0x76 }, "BME280");
    devices.insert(I2cAddr { bus: 1, addr: 0x3C }, "SSD1306");
    let query = I2cAddr { bus: 0, addr: 0x76 };
    println!(
        "[9] thiết bị tại bus {} addr {:#04X}: {:?}",
        query.bus,
        query.addr,
        devices.get(&query)
    );
}

/// Bỏ #[derive(PartialEq, Eq, Hash)]:
///   ⛔ error[E0277]: the trait bound `I2cAddr: Eq` is not satisfied
///   ⛔ error[E0277]: the trait bound `I2cAddr: Hash` is not satisfied
#[derive(PartialEq, Eq, Hash)]
struct I2cAddr {
    bus: u8,
    addr: u8,
}

fn expensive_computation() -> i32 {
    println!("      → expensive_computation called!");
    42
}

/// In bảng điểm. Sort key để thứ tự in ra luôn giống nhau.
fn print_score_table(scores: &HashMap<&str, HashMap<&str, u32>>) {
    println!("[5] Student   Subject   Score");
    println!("[5] {}", "-".repeat(25));
    let mut students: Vec<_> = scores.keys().collect();
    students.sort();
    for student in students {
        let subjects = &scores[student];
        let mut names: Vec<_> = subjects.keys().collect();
        names.sort();
        for subject in names {
            println!("[5] {:<10}{:<10}{}", student, subject, subjects[subject]);
        }
    }
}

fn type_of<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}

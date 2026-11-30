//! Section 14 - Bài 87: HashMap and its methods part-2
//!   Entry::and_modify · đếm từ (word count) · lọc ký tự bằng filter + collect
//!
//! Chạy:      cargo run -q -p s14_87_hashmap_word_count
//! Chạy test: cargo test -p s14_87_hashmap_word_count
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::collections::HashMap;

fn main() {
    // ── 1. and_modify + or_insert ───────────────────────────────────
    let mut fruits: HashMap<&str, i32> = HashMap::new();
    fruits.insert("apple", 1);
    fruits
        .entry("apple")
        .and_modify(|value| *value += 1) // key CÓ → sửa tại chỗ (value: &mut i32)
        .or_insert(1); // key KHÔNG có → chèn 1
    fruits
        .entry("apple")
        .and_modify(|value| *value += 1)
        .or_insert(1);
    fruits
        .entry("banana")
        .and_modify(|value| *value += 1)
        .or_insert(1);
    let mut view: Vec<_> = fruits.iter().collect();
    view.sort();
    println!("[1] {view:?}"); // apple: 1 → 2 → 3, banana: chèn 1

    // Lỗi trong bài giảng: lỡ đặt ; trước .or_insert
    // fruits.entry("apple").and_modify(|value| *value += 1);
    //     .or_insert(1);
    //     ⛔ error: expected expression, found `.`

    // ── 2. Đếm từ: phiên bản đầu (chưa lọc dấu câu) ─────────────────
    let text = "Hello, world! Hello Rust. Rust is fun, isn't it? rust";
    println!("[2] text = {text:?}");
    print_sorted("[2] count_word (thô)", &count_word(text));

    // ── 3. Lọc dấu câu bằng filter + collect ────────────────────────
    let buggy: String = text.chars().filter(|c| c.is_alphanumeric()).collect();
    println!("[3] chỉ is_alphanumeric (BUG: mất khoảng trắng): {buggy:?}");
    let processed_text = clean_text(text);
    println!("[3] + is_whitespace (đúng): {processed_text:?}");
    print_sorted("[3] count_word(clean)", &count_word(&processed_text));

    // ── 4. Bổ sung: không phân biệt hoa/thường + sắp xếp theo số lần ─
    let counts = count_word_normalized(text);
    println!("[4] top theo số lần (giảm dần, bằng nhau thì theo chữ cái):");
    for (word, n) in sorted_by_count(&counts) {
        println!("[4]   {word:<6} {n}");
    }

    // ── 5. Bổ sung: 3 cách viết tương đương ─────────────────────────
    let mut a: HashMap<&str, u32> = HashMap::new();
    let mut b: HashMap<&str, u32> = HashMap::new();
    let mut c: HashMap<&str, u32> = HashMap::new();
    for w in ["x", "y", "x"] {
        a.entry(w).and_modify(|n| *n += 1).or_insert(1);
        *b.entry(w).or_insert(0) += 1;
        *c.entry(w).or_default() += 1; // u32::default() = 0
    }
    println!(
        "[5] and_modify+or_insert == or_insert(0)+=1 == or_default()+=1 ? {}",
        a == b && b == c
    );

    // ── 6. Embedded: đếm mã lỗi từ log ──────────────────────────────
    let log = "E01 OK E03 E01 OK OK E07 E01";
    let errors = count_word(log);
    println!("[6] mã lỗi xuất hiện nhiều nhất:");
    for (code, n) in sorted_by_count(&errors).into_iter().take(2) {
        println!("[6]   {code} × {n}");
    }
}

/// Đếm số lần mỗi từ xuất hiện (tách theo khoảng trắng)
fn count_word(text: &str) -> HashMap<String, u32> {
    let mut word_count = HashMap::new();
    for word in text.split_whitespace() {
        // word: &str (một đoạn của text). Map cần String → to_string()
        // word_count.entry(word)...  → ⛔ error[E0308]: mismatched types
        //   expected `HashMap<String, u32>`, found `HashMap<&str, {integer}>`
        word_count
            .entry(word.to_string())
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }
    word_count
}

/// Giữ lại chữ/số và khoảng trắng, bỏ dấu câu
fn clean_text(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect()
}

/// Lọc dấu câu + chuyển chữ thường rồi đếm
fn count_word_normalized(text: &str) -> HashMap<String, u32> {
    count_word(&clean_text(text).to_lowercase())
}

/// Chuyển map → Vec rồi sort: số lần giảm dần, bằng nhau thì theo từ tăng dần
fn sorted_by_count(map: &HashMap<String, u32>) -> Vec<(&String, &u32)> {
    let mut v: Vec<_> = map.iter().collect();
    v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    v
}

fn print_sorted(label: &str, map: &HashMap<String, u32>) {
    let mut v: Vec<_> = map.iter().collect();
    v.sort();
    println!("{label}: {v:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_repeated_words() {
        let m = count_word("this is a sample text this text is just a sample");
        assert_eq!(m["this"], 2);
        assert_eq!(m["just"], 1);
        assert_eq!(m.len(), 6);
    }

    #[test]
    fn punctuation_makes_different_words_without_cleaning() {
        let m = count_word("Rust, Rust.");
        assert_eq!(m.get("Rust"), None); // "Rust," và "Rust." là 2 từ khác nhau
        assert_eq!(m.len(), 2);
    }

    #[test]
    fn cleaning_and_lowercase_merge_words() {
        let m = count_word_normalized("Rust, rust. RUST!");
        assert_eq!(m["rust"], 3);
        assert_eq!(m.len(), 1);
    }

    #[test]
    fn empty_and_whitespace_only_text_gives_empty_map() {
        assert!(count_word("").is_empty());
        assert!(count_word("   \t\n ").is_empty());
    }

    #[test]
    fn clean_text_keeps_spaces() {
        assert_eq!(clean_text("a, b!"), "a b");
    }
}

//! Section 19 - Bài 155–156: collect() với kiểu tự định nghĩa — FromIterator
//! Chạy:      cargo run -q -p s19_155_from_iterator_summary
//! Chạy test: cargo test -p s19_155_from_iterator_summary
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::collections::HashMap;

#[derive(Debug)]
struct Transaction {
    amount: f64,
    description: String,
}

// Chưa có impl này:
// let summary: (f64, usize) = transactions.into_iter().collect();
//     ⛔ error[E0277]: a value of type `(f64, usize)` cannot be built from an iterator over elements of type `Transaction`
//        help: the trait `FromIterator<Transaction>` is not implemented for `(f64, usize)`

// ── Bài 156 (giảng viên) ────────────────────────────────────────────
impl FromIterator<Transaction> for (f64, usize) {
    fn from_iter<T: IntoIterator<Item = Transaction>>(iter: T) -> Self {
        let mut total_amount = 0.0;
        let mut total_transactions = 0;
        for transaction in iter {
            total_amount += transaction.amount;
            total_transactions += 1;
        }
        (total_amount, total_transactions)
    }
}

// ── Bổ sung: bản cho &Transaction → collect từ iter(), không tiêu thụ ─
impl<'a> FromIterator<&'a Transaction> for (f64, usize) {
    fn from_iter<T: IntoIterator<Item = &'a Transaction>>(iter: T) -> Self {
        iter.into_iter()
            .fold((0.0, 0), |(t, c), tx| (t + tx.amount, c + 1))
    }
}

// ── Bài tập về nhà (lời giải): Vec<Transaction> → HashMap<String, f64> ─
impl FromIterator<Transaction> for HashMap<String, f64> {
    fn from_iter<T: IntoIterator<Item = Transaction>>(iter: T) -> Self {
        let mut map = HashMap::new();
        for t in iter {
            *map.entry(t.description).or_insert(0.0) += t.amount; // cùng mô tả → cộng dồn
        }
        map
    }
}

// ── Bổ sung: struct có tên rõ ràng thay cho tuple ───────────────────
#[derive(Debug, PartialEq)]
struct Summary {
    total: f64,
    count: usize,
}

impl FromIterator<Transaction> for Summary {
    fn from_iter<T: IntoIterator<Item = Transaction>>(iter: T) -> Self {
        let (total, count): (f64, usize) = iter.into_iter().collect(); // dùng lại impl tuple
        Summary { total, count }
    }
}

// ── Bổ sung (embedded): thống kê cảm biến, KHÔNG cần heap ───────────
#[derive(Debug, PartialEq)]
struct Stats {
    min: i16,
    max: i16,
    sum: i32,
    count: u16,
}

impl FromIterator<i16> for Stats {
    fn from_iter<T: IntoIterator<Item = i16>>(iter: T) -> Self {
        let mut s = Stats {
            min: i16::MAX,
            max: i16::MIN,
            sum: 0,
            count: 0,
        };
        for x in iter {
            s.min = s.min.min(x);
            s.max = s.max.max(x);
            s.sum += i32::from(x);
            s.count += 1;
        }
        s
    }
}

fn transactions() -> Vec<Transaction> {
    vec![
        Transaction {
            amount: 50.0,
            description: "Groceries".to_string(),
        },
        Transaction {
            amount: 120.0,
            description: "Electricity".to_string(),
        },
        Transaction {
            amount: 30.0,
            description: "Groceries".to_string(),
        },
    ]
}

fn main() {
    let all = transactions();
    let by_ref: (f64, usize) = all.iter().collect(); // không tiêu thụ
    let summary: (f64, usize) = all.into_iter().collect(); // tiêu thụ
    println!("[1] summary (theo giá trị) = {summary:?} · (theo &) = {by_ref:?}");

    let by_desc: HashMap<String, f64> = transactions().into_iter().collect();
    let mut keys: Vec<_> = by_desc.iter().collect();
    keys.sort_by(|a, b| a.0.cmp(b.0));
    println!("[2] HashMap (impl tự viết) = {keys:?}");

    let idiomatic: HashMap<String, f64> = transactions()
        .into_iter()
        .map(|t| (t.description, t.amount))
        .collect(); // ⚠️ khóa trùng → giá trị SAU ghi đè giá trị trước
    println!(
        "[2] map → (k, v) → collect: Groceries = {:?} (bị ghi đè, không cộng dồn)",
        idiomatic.get("Groceries")
    );
    // let m: HashMap<_, _> = vec![1, 2, 3].into_iter().collect();
    //     ⛔ error[E0277]: a value of type `HashMap<_, _>` cannot be built from an iterator over elements of type `{integer}`
    //        help: ... expected `(_, _)`, found `{integer}`

    let s: Summary = transactions().into_iter().collect();
    let fold = transactions()
        .iter()
        .fold((0.0, 0), |(t, c), tx| (t + tx.amount, c + 1));
    println!("[3] Summary = {s:?} · fold = {fold:?}");

    let stats: Stats = [235i16, 240, 228, 251].into_iter().collect();
    println!("[4] Stats nhiệt độ ×10 = {stats:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tuple_summary() {
        let s: (f64, usize) = transactions().into_iter().collect();
        assert_eq!((200.0, 3), s);
    }

    #[test]
    fn tuple_summary_by_ref_does_not_consume() {
        let all = transactions();
        let s: (f64, usize) = all.iter().collect();
        assert_eq!((200.0, 3), s);
        assert_eq!(3, all.len());
    }

    #[test]
    fn hashmap_accumulates_same_description() {
        let m: HashMap<String, f64> = transactions().into_iter().collect();
        assert_eq!(Some(&80.0), m.get("Groceries"));
        assert_eq!(Some(&120.0), m.get("Electricity"));
    }

    #[test]
    fn stats_from_samples() {
        let s: Stats = [5i16, -3, 10].into_iter().collect();
        assert_eq!(
            Stats {
                min: -3,
                max: 10,
                sum: 12,
                count: 3
            },
            s
        );
    }
}

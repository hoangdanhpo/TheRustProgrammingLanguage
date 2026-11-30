//! Section 14 - Bài 84: Vector comparison & prepend (insert / splice)
//! Chạy: cargo run -q -p s14_84_vec_compare_prepend
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug, PartialEq, PartialOrd)]
struct Person {
    name: String,
    age: u32,
}

/// Cùng dữ liệu nhưng ĐỔI THỨ TỰ field → thứ tự so sánh đổi theo
#[derive(Debug, PartialEq, PartialOrd)]
struct PersonByAge {
    age: u32,
    name: String,
}

fn main() {
    // ── 1. So sánh Vec: thứ tự từ điển ──────────────────────────────
    println!("[1] [1, 2] == [1, 2] ? {}", vec![1, 2] == vec![1, 2]);
    println!(
        "[1] [1, 2] <  [1, 2, 3] ? {} (tiền tố ngắn hơn → nhỏ hơn)",
        vec![1, 2] < vec![1, 2, 3]
    );
    println!(
        "[1] [4, 0] >  [1, 9, 9] ? {} (quyết định ở phần tử 0)",
        vec![4, 0] > vec![1, 9, 9]
    );

    // ── 2. Vec<struct>: cần derive PartialEq / PartialOrd ────────────
    // (không derive) vec1 == vec2
    //     ⛔ error[E0369]: binary operation `==` cannot be applied to type `Vec<Person>`
    //        help: consider annotating `Person` with `#[derive(PartialEq)]`
    let vec1 = vec![Person {
        name: "Alice".into(),
        age: 40,
    }];
    let vec2 = vec![Person {
        name: "Bob".into(),
        age: 20,
    }];
    println!("[2] vec1 == vec2 ? {}", vec1 == vec2);
    println!(
        "[2] vec1 <  vec2 ? {} (so name trước: \"Alice\" < \"Bob\")",
        vec1 < vec2
    );

    let p1 = PersonByAge {
        age: 40,
        name: "Alice".into(),
    };
    let p2 = PersonByAge {
        age: 20,
        name: "Bob".into(),
    };
    println!(
        "[2] đổi thứ tự field (age trước): p1 < p2 ? {} (40 > 20)",
        p1 < p2
    );

    // ── 3. f64 chỉ có PartialOrd (NaN) → sort() không dùng được ──────
    let mut f = vec![2.5, -1.0, 9.75, 0.5];
    // f.sort();
    //     ⛔ error[E0277]: the trait bound `{float}: Ord` is not satisfied
    f.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("[3] sort_by(partial_cmp) → {f:?}");
    let mut g = vec![2.5, f64::NAN, -1.0];
    g.sort_by(|a, b| a.total_cmp(b)); // NaN cũng có chỗ, không panic
    println!("[3] sort_by(total_cmp) với NaN → {g:?}");

    // ── 4. Prepend: insert(0, x) dịch TẤT CẢ phần tử → O(n) ─────────
    let mut v = vec![2, 3, 4];
    v.insert(0, 1);
    println!("[4] insert(0, 1) → {v:?}");
    let len = v.len();
    v.insert(len, 5); // chèn cuối → không phải dịch gì (giống push)
    println!("[4] insert(len, 5) → {v:?}");

    // ── 5. Prepend cả một Vec: splice(0..0, ...) ────────────────────
    let mut data = vec![4, 5, 6];
    let header = vec![1, 2, 3];
    data.splice(0..0, header); // khoảng rỗng ở đầu = chèn trước tất cả
    println!("[5] splice(0..0, header) → {data:?}");
}

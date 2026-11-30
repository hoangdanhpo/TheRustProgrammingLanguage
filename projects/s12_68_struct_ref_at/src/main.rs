//! Section 12 - Bài 68: ref and @ usage in pattern matching with Struct
//! Chạy: cargo run -q -p s12_68_struct_ref_at
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// Bài giảng cố ý dùng `match` để dạy pattern. Clippy sẽ khuyên:
//   single_match         → match chỉ 1 arm có ý nghĩa: dùng `if let`
//   match_single_binding → match chỉ 1 arm luôn khớp: dùng `let`
#![allow(clippy::single_match, clippy::match_single_binding)]

#[derive(Debug)]
struct Person {
    name: String,
    age: u8,
}

#[derive(Debug, Clone, Copy)]
struct Reading {
    sensor_id: u8,
    value: u16,
}

fn main() {
    let mut p = Person {
        name: String::from("Ram"),
        age: 35,
    };

    // ── 1. Vấn đề: pattern `name` MOVE String ra khỏi p ──────────────
    // match p {
    //     Person { name, age: 35 } => println!("{name}"),
    //     _ => {}
    // }
    // println!("{:?}", p);
    //     ⛔ error[E0382]: borrow of partially moved value: `p`
    //        help: borrow this binding in the pattern to avoid moving the value

    // ── 2. ref: gắn THAM CHIẾU thay vì move ──────────────────────────
    match p {
        Person { ref name, age: 35 } => println!("[2] ref name = {name} (name: &String)"),
        _ => println!("[2] không khớp"),
    }
    println!("[2] p vẫn dùng được: {p:?}");

    // ── 3. @: gắn tên cho giá trị VỪA KHỚP ───────────────────────────
    match p {
        Person {
            name: ref n,
            age: p_age @ 35,
        } => println!("[3] {n} khớp tuổi, p_age = {p_age}"),
        _ => {}
    }
    match p.age {
        a @ 0..=17 => println!("[3] {a}: trẻ em"),
        a @ 18..=60 => println!("[3] {a}: người lớn (@ với range)"),
        a => println!("[3] {a}: cao tuổi"),
    }

    // ── 4. ref mut: sửa field ngay trong pattern ─────────────────────
    match p {
        Person {
            ref mut name,
            age: 35,
        } => name.push_str(" Kumar"),
        _ => {}
    }
    println!("[4] sau ref mut: {p:?}");

    // ── 5. Cách hiện đại: match trên &p / &mut p (match ergonomics) ──
    match &p {
        Person { name, age: 35 } => println!("[5] match &p: name = {name} (tự là &String)"),
        _ => {}
    }
    match &mut p {
        Person { age, .. } => *age += 1, // age: &mut u8
    }
    println!("[5] match &mut p: age = {}", p.age);

    // ── 6. Gắn tên cho CẢ struct: whole @ Pattern ────────────────────
    let r = Reading {
        sensor_id: 2,
        value: 812,
    };
    match r {
        // Reading là Copy → vừa gắn whole vừa gắn value được
        whole @ Reading {
            value: v @ 800.., ..
        } => println!("[6] QUÁ NGƯỠNG: {whole:?} (v = {v})"),
        Reading { sensor_id, .. } => println!("[6] sensor {sensor_id} bình thường"),
    }
    // Với Person (có String): whole @ Person { ref name, age: 35 }
    //     ⛔ error: borrow of moved value — whole lấy p, name lại mượn p cùng lúc
    let q = Person {
        name: String::from("Sita"),
        age: 35,
    };
    match q {
        whole @ Person { age: 35, .. } => {
            println!("[6] whole @ (không gắn field String): {whole:?}")
        }
        _ => {}
    }
}

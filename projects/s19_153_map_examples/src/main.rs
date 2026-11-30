//! Section 19 - Bài 153: map() method explanation with examples
//! Chạy: cargo run -q -p s19_153_map_examples
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[allow(dead_code)] // field chỉ được đọc qua Debug
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

impl From<(i32, i32)> for Point {
    fn from((x, y): (i32, i32)) -> Self {
        Point { x, y }
    }
}

#[allow(dead_code)]
#[derive(Debug)]
struct Millivolts(u32); // tuple struct: tên kiểu cũng là một HÀM tạo

#[derive(Debug, PartialEq)]
enum Command {
    LedOn,
    LedOff,
    Unknown(u8),
}

impl Command {
    fn from_byte(b: u8) -> Self {
        match b {
            0x01 => Command::LedOn,
            0x02 => Command::LedOff,
            other => Command::Unknown(other),
        }
    }
}

fn main() {
    // ── 1. map đổi KIỂU: i32 → String ───────────────────────────────
    let numbers = vec![1, 2, 3];
    let strings: Vec<String> = numbers.iter().map(|&num| num.to_string()).collect();
    println!("[1] {numbers:?} → {strings:?}");

    // ── 2. Dùng sai map cho tác dụng phụ ────────────────────────────
    let mut numbers = vec![1, 2, 3];
    let _ = numbers.iter_mut().map(|n| *n += 1); // lười + `let _` NUỐT luôn warning!
    println!("[2] sau `let _ = iter_mut().map(..)`: {numbers:?} ← KHÔNG đổi");
    #[allow(clippy::unit_arg)]
    let units: Vec<()> = numbers.iter_mut().map(|n| *n += 1).collect();
    println!("[2] thêm .collect(): {numbers:?}, nhận về {units:?} ← chạy nhưng khó hiểu");
    numbers.iter_mut().for_each(|n| *n += 1); // ✅ cách đúng
    println!("[2] iter_mut().for_each: {numbers:?}");

    // ── 3. map sang kiểu tự định nghĩa ──────────────────────────────
    let coords = [(1, 2), (3, 4), (5, 6)];
    // coords.iter().map(|(x, y)| Point { x, y })
    //     ⛔ error[E0308]: mismatched types — help: consider dereferencing the borrow   (x, y là &i32)
    let p1: Vec<Point> = coords.iter().map(|(x, y)| Point { x: *x, y: *y }).collect();
    let p2: Vec<Point> = coords.iter().map(|&(x, y)| Point { x, y }).collect();
    let p3: Vec<Point> = coords.into_iter().map(Point::from).collect(); // From
    println!("[3] *x,*y = {p1:?}");
    println!("[3] |&(x, y)| = {p2:?}");
    println!("[3] map(Point::from) = {p3:?}");
    let mv: Vec<Millivolts> = [3300u32, 1650].into_iter().map(Millivolts).collect();
    println!("[3] map(Millivolts) = {mv:?}");

    // ── 4. inspect: nhìn trộm mà không lạm dụng map ─────────────────
    let total: i32 = [1, 2, 3]
        .iter()
        .inspect(|x| print!("[4] thấy {x} "))
        .map(|x| x * 10)
        .sum();
    println!("→ tổng = {total}");

    // ── 5. map trên Option / Result ─────────────────────────────────
    let maybe: Option<&str> = Some("42");
    let parsed: Result<i32, String> = "x".parse::<i32>().map_err(|e| e.to_string());
    println!(
        "[5] Some(\"42\").map(len) = {:?} · Err.map_err(to_string) = {parsed:?}",
        maybe.map(|s| s.len())
    );

    // ── 6. Embedded: byte nhận được → lệnh ──────────────────────────
    let rx = [0x01u8, 0x02, 0x7F];
    let cmds: Vec<Command> = rx.iter().copied().map(Command::from_byte).collect();
    println!("[6] {rx:02X?} → {cmds:?}");
}

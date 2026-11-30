//! Section 17 - Bài 111: Lifetime elision rules
//! Chạy: cargo run -q -p s17_111_lifetime_elision
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── Rule 2: đúng MỘT input lifetime → gán cho MỌI output ───────────
fn process_input(input: &str) -> (&str, &str) {
    (input, input) // ≡ fn process_input<'a>(input: &'a str) -> (&'a str, &'a str)
}

// ── &[&str] = HAI input lifetime → rule 2 không áp dụng ────────────
// fn find_biggest_item(strings: &[&str]) -> Option<&str> { ... }
//     ⛔ error[E0106]: missing lifetime specifier
//        help: ... the signature does not say which one of `strings`'s 2 lifetimes it is borrowed from

/// Cách A: output gắn với MẢNG (lifetime của & bên ngoài)
fn find_biggest_item_a<'a>(strings: &'a [&str]) -> Option<&'a str> {
    let mut biggest: Option<&str> = None;
    for &s in strings {
        if biggest.is_none_or(|b| s.len() > b.len()) {
            biggest = Some(s);
        }
    }
    biggest
}

/// Cách B: output gắn với PHẦN TỬ (lifetime của &str bên trong)
fn find_biggest_item_b<'a, 'b>(strings: &'a [&'b str]) -> Option<&'b str> {
    let mut biggest: Option<&'b str> = None;
    for &s in strings {
        if biggest.is_none_or(|b| s.len() > b.len()) {
            biggest = Some(s);
        }
    }
    biggest
}

// ── Rule 3: method có &self → output gắn với self ──────────────────
struct Sensor {
    name: String,
}

impl Sensor {
    fn label(&self, _prefix: &str) -> &str {
        &self.name // ≡ fn label<'s, 'p>(&'s self, _prefix: &'p str) -> &'s str
    }
}

// ── Embedded: bảng hằng trong flash → &'static str ────────────────
fn error_name(code: u8) -> &'static str {
    match code {
        0 => "OK",
        1 => "TIMEOUT",
        2 => "CRC_ERR",
        _ => "UNKNOWN",
    }
}

fn main() {
    println!("[1] process_input(\"hi\") = {:?}", process_input("hi"));

    // ── Thí nghiệm scope với chuỗi LITERAL (&'static str) ───────────
    // Cách A: kết quả gắn với `strings` (mảng trong block)
    // let result;
    // {
    //     let strings = ["Apple", "Banana", "Kiwi"];
    //     result = find_biggest_item_a(&strings);
    // }
    // println!("{:?}", result);
    //     ⛔ error[E0597]: `strings` does not live long enough
    let strings = ["Apple", "Banana", "Kiwi"];
    println!(
        "[2] A (dùng khi mảng còn sống) = {:?}",
        find_biggest_item_a(&strings)
    );

    // Cách B: kết quả gắn với phần tử ("Apple"... là &'static str) → sống tiếp
    let result;
    {
        let strings = ["Apple", "Banana", "Kiwi"];
        result = find_biggest_item_b(&strings);
    }
    println!("[2] B (dùng ngoài block)       = {result:?}");

    // Cách B với phần tử MƯỢN từ String trong block → 'b không còn là 'static
    // let result;
    // {
    //     let owned: Vec<String> = vec!["Apple".to_string(), "Banana".to_string()];
    //     let strings: Vec<&str> = owned.iter().map(|s| s.as_str()).collect();
    //     result = find_biggest_item_b(&strings);
    // }
    // println!("{:?}", result);
    //     ⛔ error[E0597]: `owned` does not live long enough

    // ── Rule 3 ──
    let s = Sensor {
        name: String::from("BME280"),
    };
    println!("[3] Sensor.label = {}", s.label("dev"));

    // ── Embedded ──
    let name;
    {
        let code = 2; // biến tạm
        name = error_name(code); // &'static: không phụ thuộc `code`
    }
    println!("[4] error_name(2) = {name}");
}

//! Section 17 - Bài 112: Lifetime annotations with structs
//! Chạy: cargo run -q -p s17_112_struct_lifetimes
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// struct S { data: &str }
//     ⛔ error[E0106]: missing lifetime specifier

/// Struct chứa reference → phải khai báo lifetime như generic <'a, 'b>
#[derive(Debug)]
struct MyStruct<'a, 'b> {
    data1: &'a str,
    data2: &'b str,
}

/// Zero-copy tokenizer: giữ slice của buffer, không cấp phát
struct Parser<'a> {
    input: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a [u8]) -> Self {
        Parser { input, pos: 0 }
    }

    /// Trả token tiếp theo (tách bởi ',') — slice gắn với BUFFER ('a), không gắn với parser
    fn next_token(&mut self) -> Option<&'a [u8]> {
        if self.pos >= self.input.len() {
            return None;
        }
        let rest = &self.input[self.pos..];
        let end = rest.iter().position(|&b| b == b',').unwrap_or(rest.len());
        self.pos += end + 1;
        Some(&rest[..end])
    }
}

fn main() {
    // ── 1. Ví dụ slide ──────────────────────────────────────────────
    let data1 = "Hello";
    let data2 = "World";
    #[allow(clippy::needless_borrow)] // giữ y hệt slide: &data1 với data1 đã là &str
    let my_struct = MyStruct {
        data1: &data1,
        data2: &data2,
    };
    println!("[1] Data 1: {}", my_struct.data1);
    println!("[1] Data 2: {}", my_struct.data2);

    // ── 2. Instance không được sống lâu hơn data nó trỏ tới ────────
    // let s;
    // {
    //     let text = String::from("x");
    //     s = MyStruct { data1: &text, data2: "lit" };
    // }
    // println!("{}", s.data1);
    //     ⛔ error[E0597]: `text` does not live long enough

    // Lifetime RIÊNG cho từng field: lấy data2 ('static) ra ngoài vẫn được
    let d2;
    {
        let text = String::from("tạm");
        let s = MyStruct {
            data1: &text,
            data2: "literal",
        };
        println!("[2] trong block: {s:?}");
        d2 = s.data2; // &'b str với 'b = 'static, không dính tới `text`
    }
    println!("[2] ngoài block: d2 = {d2}");

    // ── 3. Embedded: tách câu NMEA không cấp phát ──────────────────
    let rx = b"$GPGGA,123519,4807.038,N";
    let first;
    let mut tokens = Vec::new();
    {
        let mut p = Parser::new(rx);
        first = p.next_token();
        while let Some(t) = p.next_token() {
            tokens.push(String::from_utf8_lossy(t));
        }
    } // parser chết ở đây...
    println!(
        "[3] first = {:?} (vẫn dùng được sau khi parser bị drop), rest = {tokens:?}",
        first.map(String::from_utf8_lossy)
    );

    // ── 4. Will this code compile? (slide trang 166 — đáp án ở Bài 113) ─
    // struct MyStruct<'a, 'b> { data1: &'a str, data2: &'b str }
    // fn main() {
    //     let data1 = String::from("Hello");
    //     let data2 = String::from("World");
    //     let my_struct = MyStruct { data1: &data1, data2: &data2 };
    //     let ret = fun(&my_struct);
    //     println!("ret = {}", ret);
    // }
    // fn fun(data: &MyStruct) -> &str { data.data1 }
}

//! Section 17 - Bài 114: Lifetime annotations with struct methods
//! Chạy: cargo run -q -p s17_114_struct_method_lifetimes
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug)]
struct MyStruct<'a, 'b> {
    data1: &'a str,
    data2: &'b str,
}

// impl MyStruct { ... }
//     ⛔ error[E0726]: implicit elided lifetime not allowed here  → phải ghi lifetime

impl<'a, 'b> MyStruct<'a, 'b> {
    /// Rule 3: output gắn với &self (instance)
    fn get_data1_self(&self) -> &str {
        self.data1
    }

    /// Output gắn với 'a (dữ liệu) → sống được lâu hơn instance
    fn get_data1(&self) -> &'a str {
        self.data1
    }

    // fn set_data(&mut self, s1: &str, s2: &str) { self.data1 = s1; self.data2 = s2; }
    //     ⛔ error[E0621]: explicit lifetime required in the type of `s1`
    //     ⛔ error[E0621]: explicit lifetime required in the type of `s2`
    /// s1 phải sống ít nhất bằng data1 ('a), s2 bằng data2 ('b)
    fn set_data(&mut self, s1: &'a str, s2: &'b str) {
        self.data1 = s1;
        self.data2 = s2;
    }

    // fn get_longest(&self, s: &str) -> &str { ... trả self.dataX hoặc s ... }
    //     ⛔ error: lifetime may not live long enough
    //        method was supposed to return data with lifetime `'2` but it is returning data with lifetime `'1`
    /// Sửa: một lifetime chung 'c cho self và s
    fn get_longest<'c>(&'c self, s: &'c str) -> &'c str {
        let longest_self = if self.data1.len() > self.data2.len() {
            self.data1
        } else {
            self.data2
        };
        if longest_self.len() > s.len() {
            longest_self
        } else {
            s
        }
    }

    /// Nâng cao: không dính &self — chỉ cần dữ liệu 'a, 'b sống ít nhất bằng 'c
    fn get_longest_data<'c>(&self, s: &'c str) -> &'c str
    where
        'a: 'c,
        'b: 'c,
    {
        let longest_self = if self.data1.len() > self.data2.len() {
            self.data1
        } else {
            self.data2
        };
        if longest_self.len() > s.len() {
            longest_self
        } else {
            s
        }
    }
}

/// Lifetime không dùng tới → viết vô danh '_
impl MyStruct<'_, '_> {
    fn total_len(&self) -> usize {
        self.data1.len() + self.data2.len()
    }
}

/// Embedded: view trên bảng cấu hình trong flash (&'static)
struct Config<'a> {
    table: &'a [(&'a str, u32)],
}

impl<'a> Config<'a> {
    fn get(&self, key: &str) -> Option<&'a (&'a str, u32)> {
        self.table.iter().find(|(k, _)| *k == key)
    }
}

static CONFIG_TABLE: [(&str, u32); 3] = [("baud", 115_200), ("i2c_hz", 400_000), ("adc_bits", 12)];

fn main() {
    // ── 1. get_data1: gắn &self vs gắn 'a ───────────────────────────
    // let ret;
    // {
    //     let struct_ins = MyStruct { data1: "Hi", data2: "Hello" };
    //     ret = struct_ins.get_data1_self();
    // }
    // println!("{ret}");
    //     ⛔ error[E0597]: `struct_ins` does not live long enough
    let ret;
    {
        let struct_ins = MyStruct {
            data1: "Hi",
            data2: "Hello",
        };
        println!(
            "[1] get_data1_self (trong block) = {}",
            struct_ins.get_data1_self()
        );
        ret = struct_ins.get_data1(); // -> &'a str, 'a = 'static
    }
    println!("[1] get_data1 (ngoài block)       = {ret}");

    // ── 2. set_data ─────────────────────────────────────────────────
    let mut struct_ins = MyStruct {
        data1: "Hi",
        data2: "Hello",
    };
    struct_ins.set_data("bye", "world");
    println!(
        "[2] sau set_data: {struct_ins:?}, total_len = {}",
        struct_ins.total_len()
    );

    // ── 3. get_longest ──────────────────────────────────────────────
    println!(
        "[3] get_longest(\"abc\") = {}",
        struct_ins.get_longest("abc")
    );
    println!(
        "[3] get_longest(\"abcdefgh\") = {}",
        struct_ins.get_longest("abcdefgh")
    );
    let r;
    {
        let tmp = MyStruct {
            data1: "Hi",
            data2: "Hello",
        };
        r = tmp.get_longest_data("abc"); // không bị gắn với `tmp`
    }
    println!("[3] get_longest_data dùng ngoài block = {r}");

    // ── 4. Embedded: Config view ───────────────────────────────────
    let baud;
    {
        let cfg = Config {
            table: &CONFIG_TABLE,
        };
        baud = cfg.get("baud"); // &'static (&str, u32)
    } // view chết
    println!("[4] baud (cache sau khi view bị drop) = {baud:?}");
}

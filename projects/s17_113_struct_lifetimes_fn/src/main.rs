//! Section 17 - Bài 113: Lifetime annotations with structs contd.
//! Chạy: cargo run -q -p s17_113_struct_lifetimes_fn
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

struct MyStruct<'a, 'b> {
    data1: &'a str,
    data2: &'b str,
}

// ── Câu hỏi của Bài 112 ─────────────────────────────────────────────
// fn fun(data: &MyStruct) -> &str { data.data1 }
//     ⛔ error[E0106]: missing lifetime specifier
//        help: ... the signature does not say which one of `data`'s 3 lifetimes it is borrowed from
//   (&MyStruct thực chất là &'x MyStruct<'y, 'z> → 3 input lifetime)

/// Sửa (slide): output gắn với 'a = lifetime của reference tới INSTANCE
fn fun<'a, 'b, 'c>(data: &'a MyStruct<'b, 'c>) -> &'a str {
    data.data1
}

/// Output gắn với 'c = lifetime của DỮ LIỆU data2 (không phụ thuộc instance)
fn fun_data2<'a, 'b, 'c>(data: &'a MyStruct<'b, 'c>) -> &'c str {
    data.data2
}

/// Embedded: view tạm trên buffer RX; payload gắn với 'buf, không gắn với view
struct FrameView<'buf> {
    raw: &'buf [u8],
}

impl<'buf> FrameView<'buf> {
    fn payload(&self) -> &'buf [u8] {
        &self.raw[2..self.raw.len() - 1]
    }
}

fn main() {
    let s1 = String::from("hello");
    let s2 = String::from("world");

    // ── 1. Dùng trong cùng scope: OK ────────────────────────────────
    let my_struct = MyStruct {
        data1: &s1,
        data2: &s2,
    };
    println!("[1] fun(&my_struct) = {}", fun(&my_struct));

    // ── 2. Thí nghiệm scope ─────────────────────────────────────────
    // Output gắn 'a (instance) → instance chết trong block → lỗi
    // fn fun<'a, 'b, 'c>(data: &'a MyStruct<'b, 'c>) -> &'a str { data.data2 }
    // let ret;
    // {
    //     let my_struct = MyStruct { data1: &s1, data2: &s2 };
    //     ret = fun(&my_struct);
    // }
    // println!("{ret}");
    //     ⛔ error[E0597]: `my_struct` does not live long enough

    // Output gắn 'c (dữ liệu s2 sống ở main) → OK
    let ret;
    {
        let my_struct = MyStruct {
            data1: &s1,
            data2: &s2,
        };
        ret = fun_data2(&my_struct);
    }
    println!("[2] fun_data2 dùng ngoài block = {ret}");

    // ── 3. Embedded ─────────────────────────────────────────────────
    let rx_buf = [0xAA, 0x55, 0x10, 0x20, 0x30, 0x00];
    let payload;
    {
        let view = FrameView { raw: &rx_buf }; // view tạm
        payload = view.payload();
    } // view chết, rx_buf vẫn sống
    println!("[3] payload = {payload:02X?}");
}

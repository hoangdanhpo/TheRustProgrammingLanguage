//! Section 19 - Bài 151: iter(), iter_mut() and into_iter() explanation
//! Chạy: cargo run -q -p s19_151_iter_methods_by_collection
//!
//! In KIỂU THẬT của phần tử mà mỗi iterator trả ra.
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::collections::{BTreeMap, HashMap, LinkedList, VecDeque};

fn item_type<I: Iterator>(mut it: I) -> String {
    match it.next() {
        Some(x) => std::any::type_name_of_val(&x).replace("alloc::string::", ""),
        None => "(rỗng)".into(),
    }
}

static LOOKUP: &[u8] = &[0x00, 0x7F, 0xFF]; // bảng tra nằm trong Flash/.rodata

#[allow(clippy::into_iter_on_ref)] // cố ý: cho thấy into_iter() trên &[T] chỉ là iter()
fn main() {
    // ── Vec / VecDeque / LinkedList ─────────────────────────────────
    let mut v = vec![String::from("a")];
    println!(
        "[Vec]        iter → {:<18} iter_mut → {}",
        item_type(v.iter()),
        item_type(v.iter_mut())
    );
    let mut dq: VecDeque<i32> = VecDeque::from([1, 2]);
    dq.push_front(0);
    println!(
        "[VecDeque]   iter → {:<18} iter_mut → {} · thứ tự logic: {:?}",
        item_type(dq.iter()),
        item_type(dq.iter_mut()),
        dq.iter().collect::<Vec<_>>()
    );
    let mut ll: LinkedList<i32> = LinkedList::from([1]);
    println!(
        "[LinkedList] iter → {:<18} iter_mut → {}",
        item_type(ll.iter()),
        item_type(ll.iter_mut())
    );
    println!(
        "[Vec]        into_iter → {} (Vec bị tiêu thụ)",
        item_type(v.into_iter())
    );

    // ── Array: into_iter() chỉ "tiêu thụ" khi T không Copy ──────────
    let a = [1, 2, 3];
    for _x in a.into_iter() {}
    println!(
        "[Array i32]  into_iter → {} · a vẫn dùng được: {a:?}",
        item_type(a.into_iter())
    );
    let s = [String::from("x")];
    println!(
        "[Array Str]  into_iter → {} (mảng bị move)",
        item_type(s.into_iter())
    );
    // println!("{s:?}");  ⛔ error[E0382]: borrow of moved value: `s`

    // ── HashMap / BTreeMap ──────────────────────────────────────────
    let mut hm: HashMap<&str, i32> = HashMap::from([("temp", 25)]);
    println!(
        "[HashMap]    iter → {} · iter_mut → {}",
        item_type(hm.iter()),
        item_type(hm.iter_mut())
    );
    println!("[HashMap]    into_iter → {}", item_type(hm.into_iter()));
    let bt = BTreeMap::from([(3, 'c'), (1, 'a'), (2, 'b')]);
    println!(
        "[BTreeMap]   iter theo THỨ TỰ khóa: {:?}",
        bt.iter().collect::<Vec<_>>()
    );

    // ── Slice ───────────────────────────────────────────────────────
    let mut arr = [10, 20];
    let sl: &[i32] = &arr;
    println!(
        "[&[T]]       iter → {} · into_iter → {} (không tiêu thụ)",
        item_type(sl.iter()),
        item_type(sl.into_iter())
    );
    let msl: &mut [i32] = &mut arr;
    println!("[&mut [T]]   iter_mut → {}", item_type(msl.iter_mut()));

    // ── String / &str: KHÔNG có iter(); dùng chars() / bytes() ──────
    let text = String::from("Việt");
    // text.iter();
    //     ⛔ error[E0599]: no method named `iter` found for struct `String` in the current scope
    //        help: ... to obtain an `Iterator` over each of its codepoint use method `chars`
    let vec_of_bytes: Vec<u8> = text.bytes().collect();
    let vec_of_chars: Vec<char> = text.chars().collect();
    println!(
        "[String]     chars → {:?} ({} char) · bytes → {:02X?} ({} byte)",
        vec_of_chars,
        vec_of_chars.len(),
        vec_of_bytes,
        vec_of_bytes.len()
    );
    println!(
        "[String]     char_indices → {:?}",
        text.char_indices().collect::<Vec<_>>()
    );
    println!(
        "[String]     into_bytes → {}",
        std::any::type_name_of_val(&text.into_bytes())
    );

    // ── Embedded ────────────────────────────────────────────────────
    let cmd: &str = "AT\r\n";
    print!("[UART]       bytes():");
    cmd.bytes().for_each(|b| print!(" {b:02X}"));
    println!();
    println!(
        "[Flash]      LOOKUP.iter() → {} = {:?}",
        item_type(LOOKUP.iter()),
        LOOKUP
    );
}

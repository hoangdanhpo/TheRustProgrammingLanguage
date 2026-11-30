//! Section 21 - Bài 170: Box<String>
//! Chạy: cargo run -q -p s21_170_box_string
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. String trên stack: {ptr, len, cap} → dữ liệu ký tự trên heap ─
    let s = String::from("Good day");
    let data_before = s.as_ptr(); // địa chỉ các byte "Good day"
    let meta_on_stack = &raw const s; // địa chỉ bộ 3 {ptr,len,cap} (đang ở stack)
    println!("[1] s = {s:?}, len = {}, cap = {}", s.len(), s.capacity());
    println!("[1] metadata của s ở (stack) : {meta_on_stack:p}");
    println!("[1] dữ liệu ký tự ở (heap)  : {data_before:p}");

    // ── 2. Box::new(s): s bị MOVE vào box ───────────────────────────────
    let boxed_string: Box<String> = Box::new(s);
    println!("[2] boxed_string = {boxed_string}");
    // println!("{s}");
    //     ⛔ error[E0382]: borrow of moved value: `s`

    // ── 3. Metadata chuyển lên heap, dữ liệu ký tự KHÔNG bị chép ────────
    println!("[3] boxed_string (stack) ở  : {:p}", &boxed_string);
    println!("[3] metadata giờ ở (heap)   : {:p}", boxed_string);
    println!("[3] dữ liệu ký tự ở (heap)  : {:p}", boxed_string.as_ptr());
    println!(
        "[3] dữ liệu ký tự có bị chép? {}",
        if boxed_string.as_ptr() == data_before {
            "KHÔNG (cùng địa chỉ)"
        } else {
            "CÓ"
        }
    );

    // ── 4. Kích thước ──────────────────────────────────────────────────
    println!(
        "[4] size_of: String = {}, Box<String> = {}, Box<str> = {}, &str = {}",
        size_of::<String>(),
        size_of::<Box<String>>(),
        size_of::<Box<str>>(),
        size_of::<&str>()
    );

    // ── 5. (bổ sung) Box<str>: 1 lần cấp phát, không có capacity ────────
    let mut name = String::with_capacity(32);
    name.push_str("UART1");
    println!("[5] name: len = {}, cap = {}", name.len(), name.capacity());
    let frozen: Box<str> = name.into_boxed_str(); // co capacity về đúng len
    println!("[5] frozen = {frozen}, len = {}", frozen.len());
    // frozen.push_str("!");
    //     ⛔ error[E0599]: no method named `push_str` found for struct `Box<str>`
    let back: String = frozen.into_string(); // muốn sửa tiếp thì đổi lại String
    println!("[5] back = {back}, cap = {}", back.capacity());

    // ── 6. Deref: Box<String> dùng như &str ─────────────────────────────
    print_label(&boxed_string); // &Box<String> → &String → &str
    println!("[6] chữ hoa: {}", boxed_string.to_uppercase());
}

fn print_label(label: &str) {
    println!("[6] print_label nhận &str: {label}");
}

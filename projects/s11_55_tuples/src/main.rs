//! Section 11 - Bài 55: Tuple datatype
//! Chạy: cargo run -q -p s11_55_tuples
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Tạo tuple: gom nhiều giá trị KHÁC KIỂU, có thứ tự ─────────
    let my_tuple = (42, "hello", true); // kiểu suy ra: (i32, &str, bool)
    let typed: (i32, &str, bool) = (1, "hello", true); // ghi rõ kiểu
    println!("[1] my_tuple = {my_tuple:?}, typed = {typed:?}");
    println!("[1] kiểu: {}", std::any::type_name_of_val(&my_tuple));
    // println!("{}", my_tuple);
    //     ⛔ error[E0277]: `({integer}, &str, bool)` doesn't implement `std::fmt::Display`

    // ── 2. Truy cập theo vị trí: .0 .1 .2 ───────────────────────────
    let number = my_tuple.0;
    let message = my_tuple.1;
    let flag = my_tuple.2;
    println!("[2] .0 = {number}, .1 = {message:?}, .2 = {flag}");
    // let i = 1; my_tuple.i
    //     ⛔ error[E0609]: no field `i` on type `({integer}, &str, bool)`  (index phải là hằng số viết sẵn)

    // ── 3. Destructuring: tách tuple ra nhiều biến ──────────────────
    let (number, message, flag) = my_tuple;
    println!("[3] let (number, message, flag) = my_tuple → {number}, {message:?}, {flag}");
    let (_, only_msg, _) = my_tuple; // `_` bỏ qua phần tử không cần
    println!("[3] chỉ lấy phần giữa: {only_msg:?}");

    // ── 4. Copy hay Move tùy KIỂU của phần tử ────────────────────────
    let t = (1, String::from("owned"), true);
    let s = t.1; // String không có Copy → MOVE phần tử .1 ra ngoài
    println!(
        "[4] s = {s:?}; t.0 = {}, t.2 = {} vẫn dùng được (i32, bool là Copy)",
        t.0, t.2
    );
    // println!("{:?}", t);
    //     ⛔ error[E0382]: borrow of partially moved value: `t`

    // ── 5. Hàm trả về nhiều giá trị ─────────────────────────────────
    let result = my_function();
    println!("[5] my_function() = {result:?}");
    let (value, msg, is_ok) = result;
    println!("[5] tách ra: value = {value}, msg = {msg:?}, is_ok = {is_ok}");

    // ── 6. Truyền tuple bằng &mut ───────────────────────────────────
    let mut nums = (1, 2, 3);
    increment_numbers(&mut nums);
    println!("[6] increment_numbers(&mut (1, 2, 3)) → {nums:?}");
    increment_numbers_verbose(&mut nums);
    println!("[6] increment_numbers_verbose → {nums:?}");

    // ── 7. Tuple lồng nhau ──────────────────────────────────────────
    let grid = ((1, 2, 3), (4, 5, 6), (7, 8, 9));
    println!("[7] Middle element: {}", grid.1.1);

    // ── 8. Bổ sung: unit (), tuple 1 phần tử, so sánh, kích thước ───
    let unit: () = (); // tuple RỖNG = unit type
    let not_tuple = 5; // (5) chỉ là số 5 trong ngoặc
    let one = (5,); // tuple 1 phần tử: PHẢI có dấu phẩy
    println!(
        "[8] unit = {unit:?} ({} byte), 5 = {not_tuple}, (5,) = {one:?} : {}",
        size_of::<()>(),
        std::any::type_name_of_val(&one)
    );
    println!("[8] (1, 'a') < (1, 'b') ? {}", (1, 'a') < (1, 'b'));
    println!(
        "[8] size_of::<(u8, u32, u8)>() = {} byte (Rust tự sắp xếp lại) · #[repr(C)] struct cùng field = {} byte",
        size_of::<(u8, u32, u8)>(),
        size_of::<ReprC>()
    );

    // ── 9. Embedded: (status, value) và (min, max) ──────────────────
    let (ok, temp) = read_sensor(0x48);
    println!("[9] read_sensor(0x48) → ok = {ok}, temp = {temp}");
    let (min, max) = min_max(&[512, 498, 530, 470, 505]);
    println!("[9] min_max(adc samples) → ({min}, {max})");
}

fn my_function() -> (i32, String, bool) {
    let my_int = 42;
    let my_string = "hello".to_string();
    let my_bool = true;
    (my_int, my_string, my_bool) // biểu thức cuối = giá trị trả về (Bài 20)
}

/// Field access tự dereference: num_list.0 tương đương (*num_list).0
fn increment_numbers(num_list: &mut (i32, i32, i32)) {
    num_list.0 += 1;
    num_list.1 += 1;
    num_list.2 += 1;
}

/// Cách dài dòng: copy ra, sửa, ghi ngược lại
fn increment_numbers_verbose(num_list: &mut (i32, i32, i32)) {
    let (mut a, mut b, mut c) = *num_list; // copy được vì i32 là Copy
    a += 1;
    b += 1;
    c += 1;
    *num_list = (a, b, c);
}

#[repr(C)] // bố cục giống struct C: đúng thứ tự field, có padding
struct ReprC {
    _a: u8,
    _b: u32,
    _c: u8,
}

/// Giả lập đọc cảm biến I2C: trả (thành công?, giá trị)
fn read_sensor(addr: u8) -> (bool, i16) {
    if addr == 0x48 {
        (true, 2531)
    } else {
        (false, 0)
    }
}

/// Quét buffer 1 lần, trả về (min, max)
fn min_max(samples: &[u16]) -> (u16, u16) {
    let mut min = u16::MAX;
    let mut max = u16::MIN;
    for &s in samples {
        if s < min {
            min = s;
        }
        if s > max {
            max = s;
        }
    }
    (min, max)
}

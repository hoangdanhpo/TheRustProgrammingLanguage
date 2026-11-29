//! Section 6 - Bài 31: Std. library functions of the slice data type
//! Chạy: cargo run -q -p s06_31_slice_methods
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. reverse(): đảo ngược TẠI CHỖ → cần &mut ──────────────────
    let mut my_array = [10, -67, 88, -5, -2, 99, 132, 42];
    let s = &mut my_array[..]; // cách 1: tạo slice &mut rồi gọi
    s.reverse();
    println!("[1] reverse (qua slice) : {my_array:?}");

    my_array.reverse(); // cách 2: gọi thẳng — compiler tự truyền &mut my_array
    println!("[1] reverse (gọi thẳng) : {my_array:?}");
    // let a = [1, 2, 3]; a.reverse();
    //     ⛔ error[E0596]: cannot borrow `a` as mutable, as it is not declared as mutable

    // ── 2. sort(): sắp xếp tăng dần tại chỗ ─────────────────────────
    my_array.sort();
    println!("[2] sort               : {my_array:?}");

    // ── 3. Phần tử lớn nhất: sort rồi lấy phần tử cuối ──────────────
    let len = my_array.len();
    println!(
        "[3] biggest (sort)     : {} (len = {len})",
        my_array[len - 1]
    );
    // Cách khác (bổ sung): không cần sort, không cần mut
    let data = [3, 555, -1, 42];
    println!(
        "[3] max() / last()     : {:?} / {:?}",
        data.iter().max(),
        my_array.last()
    );

    // ── 4. concat(): nối nhiều mảng → tạo dữ liệu MỚI (Vec) ─────────
    let array1 = [1, 2, 3];
    let array2 = [4, 5, 6];
    let array3 = [array1, array2].concat();
    println!(
        "[4] concat             : {array3:?}  : {}",
        type_of(&array3)
    );

    // ── 5. split_at(mid): chia làm 2 slice (KHÔNG copy) ─────────────
    let my_array = [10, -67, 88, -5, -2, 99];
    let (l, r) = my_array.split_at(2); // tuple destructuring (học sau)
    println!("[5] split_at(2)        : left = {l:?}, right = {r:?}");
    println!("[5] kiểu của l         : {}", type_of(&l));

    // ── 6. contains(): có chứa giá trị không ────────────────────────
    println!(
        "[6] contains(&99) = {}, contains(&7) = {}",
        my_array.contains(&99),
        my_array.contains(&7)
    );

    // ── 7. Bổ sung: vài method hay dùng trong embedded ──────────────
    let mut buf = [0_u8; 8];
    buf.fill(0xFF); // ≈ memset(buf, 0xFF, 8)
    println!("[7] fill(0xFF)         : {buf:02X?}");
    let src = [0xAA, 0xBB, 0xCC];
    buf[2..5].copy_from_slice(&src); // ≈ memcpy(&buf[2], src, 3) — có kiểm tra độ dài
    println!("[7] copy_from_slice    : {buf:02X?}");
    println!(
        "[7] starts_with([0xFF, 0xFF]) = {}, iter().position(0xBB) = {:?}",
        buf.starts_with(&[0xFF, 0xFF]),
        buf.iter().position(|&b| b == 0xBB)
    );
    let frame = [0x7E, 0x01, 0x02, 0x7E, 0x03];
    for chunk in frame.split(|&b| b == 0x7E) {
        // tách frame theo byte phân cách
        if !chunk.is_empty() {
            println!("[7] split(0x7E) chunk  : {chunk:02X?}");
        }
    }
}

fn type_of<T: ?Sized>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}

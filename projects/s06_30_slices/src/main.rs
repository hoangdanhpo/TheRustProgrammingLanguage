//! Section 6 - Bài 30: slice data type
//! Chạy: cargo run -q -p s06_30_slices
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Tạo slice bằng &array[range] ─────────────────────────────
    let my_array: [i32; 4] = [1, 2, 3, 4];
    let s1 = &my_array[1..3]; // index 1, 2 (end LOẠI TRỪ)
    let s1_incl = &my_array[1..=3]; // index 1, 2, 3 (end BAO GỒM)
    let s2 = &my_array[..]; // toàn bộ mảng
    let s3 = &my_array[0..=1]; // 0, 1
    println!("[1] &my_array[1..3]  = {s1:?}  : {}", type_of(&s1));
    println!("[1] &my_array[1..=3] = {s1_incl:?}");
    println!("[1] &my_array[..]    = {s2:?}");
    println!("[1] &my_array[0..=1] = {s3:?}");
    // let s = my_array[0..2];
    //     ⛔ error[E0277]: the size for values of type `[i32]` cannot be known at compilation time
    //        (slice luôn phải đứng sau reference: &[T])
    // println!("{}", s1);
    //     ⛔ error[E0277]: `[i32]` doesn't implement `std::fmt::Display` → dùng {:?}

    // ── 2. Các dạng range (slide) ───────────────────────────────────
    let array1 = [10, -67, 88, -5, -2, 99, 132, 42];
    println!("[2] [1..5]  = {:?}", &array1[1..5]);
    println!("[2] [..]    = {:?}", &array1[..]);
    println!("[2] [0..]   = {:?}", &array1[0..]);
    println!("[2] [5..]   = {:?}", &array1[5..]);
    println!("[2] [..=2]  = {:?}", &array1[..=2]);
    println!("[2] [2..6]  = {:?}  (4 phần tử: 6 - 2)", &array1[2..6]);

    // ── 3. Fat pointer: con trỏ + độ dài ────────────────────────────
    let slice1 = &array1[1..5];
    println!(
        "[3] size_of::<&i32>() = {} byte, size_of::<&[i32]>() = {} byte (con trỏ + len)",
        size_of::<&i32>(),
        size_of::<&[i32]>()
    );
    println!(
        "[3] array1 bắt đầu tại {:p}, slice1 trỏ tới {:p} (+4 byte = phần tử [1]), len = {}",
        array1.as_ptr(),
        slice1.as_ptr(),
        slice1.len()
    );

    // ── 4. Index vào slice ──────────────────────────────────────────
    let arr = [11, 22, 33, 444, 55];
    let s = &arr[1..4]; // [22, 33, 444]
    println!("[4] s = {s:?}, s[0] = {}, s[2] = {}", s[0], s[2]);
    // s[5] → panic: index out of bounds: the len is 3 but the index is 5
    match s.get(5) {
        Some(x) => println!("[4] s.get(5) = {x}"),
        None => println!("[4] s.get(5) = None (an toàn, không panic)"),
    }

    // ── 5. Slice mutable: &mut array[range] ─────────────────────────
    let mut my_array = [10, -67, 88, -5, -2, 99, 132, 42];
    // let s = &my_array[1..4]; s[2] = 100;
    //     ⛔ error[E0594]: cannot assign to `s[_]`, which is behind a `&` reference
    let len = my_array.len();
    let slice6 = &mut my_array[3..len]; // kiểu &mut [i32]
    slice6[0] = 77; // sửa phần tử [3] của MẢNG GỐC
    println!("[5] slice6 = {slice6:?}  : {}", type_of(&slice6));
    println!("[5] my_array = {my_array:?}  ← mảng gốc đã đổi");

    // ── 6. Duyệt slice: i là &i32 ───────────────────────────────────
    let my_array = [10, -67, 88, -5, -2, 99, 132, 42];
    let slice = &my_array[..=3]; // 4 phần tử đầu
    let mut sum = 0;
    for i in slice {
        // i: &i32 (reference tới từng phần tử)
        sum += *i; // deref thủ công
    }
    println!("[6] sum (dùng *i)  = {sum}");

    let mut sum = 0;
    #[allow(clippy::assign_op_pattern)] // giữ y hệt slide: sum = sum + i
    for i in slice {
        sum = sum + i; // i32 + &i32 → OK nhờ impl Add<&i32> for i32
    }
    println!("[6] sum (i32 + &i32) = {sum}");

    // Pattern &i: bóc reference ra → i là i32
    let mut sum = 0;
    for &i in slice {
        sum += i;
        if sum == 10 {
            println!("[6] trong `for &i in slice`, i có kiểu: {}", type_of(&i));
        }
    }
    println!("[6] sum (for &i)   = {sum}");
}

fn type_of<T: ?Sized>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}

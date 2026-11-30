//! Section 9 - Bài 49: Call by value and Call by reference
//! Chạy: cargo run -q -p s09_49_call_by_value_reference
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Call by value vs call by reference (ví dụ trên slide) ────
    let arr = [10, 20, 30, 40, 50];

    // Call by value: CẢ MẢNG được copy vào tham số (mảng i32 là Copy)
    let max_value = find_greatest_value_by_value(arr);
    println!("[1] Maximum value by value: {max_value}");

    // Call by reference: chỉ truyền tham chiếu (fat pointer 16 byte), không copy dữ liệu
    let max_value = find_greatest_value_by_reference(&arr);
    println!("[1] Maximum value by reference: {max_value}");
    println!("[1] arr sau 2 lời gọi: {arr:?}  (không đổi)");
    println!(
        "[1] Kích thước truyền vào: by value = {} byte, by reference = {} byte",
        size_of::<[i32; 5]>(),
        size_of::<&[i32]>()
    );

    // ── 2. Sửa trong hàm: by value KHÔNG ảnh hưởng, &mut thì CÓ ──────
    let mut data = [1, 2, 3];
    zero_by_value(data);
    println!("[2] sau zero_by_value:     {data:?}");
    zero_by_mut_reference(&mut data);
    println!("[2] sau zero_by_mut_reference: {data:?}");

    // Với String (không Copy): by value = MOVE quyền sở hữu
    let s = String::from("firmware v1");
    print_len_by_ref(&s); // mượn
    println!("[2] s vẫn dùng được: {s}");
    consume(s); // move
    // println!("{s}");
    //     ⛔ error[E0382]: borrow of moved value: `s`

    // ── 3. Tham chiếu tới tham chiếu ────────────────────────────────
    let a = 42;
    let ref1 = &a; // &i32
    let ref2 = &ref1; // &&i32
    let ref3 = &ref2; // &&&i32
    println!("[3] {ref1} {ref2} {ref3}  (println! tự dereference mọi cấp)");
    println!("[3] {} {} {}", *ref1, **ref2, ***ref3); // dereference tường minh
    println!(
        "[3] kiểu: {}, {}, {}",
        std::any::type_name_of_val(&ref1),
        std::any::type_name_of_val(&ref2),
        std::any::type_name_of_val(&ref3)
    );
    println!("[3] địa chỉ a = {:p}, ref2 trỏ tới ref1 ở {:p}", ref1, ref2);

    // ── 4. So sánh tham chiếu: so GIÁ TRỊ, không so địa chỉ ─────────
    let x = 42;
    let x_ref = &x;
    let y = 42;
    let y_ref = &y;
    if x_ref == y_ref {
        // = *x_ref == *y_ref → 42 == 42
        println!("[4] values are the same");
    }
    println!(
        "[4] cùng địa chỉ? std::ptr::eq = {}",
        std::ptr::eq(x_ref, y_ref)
    ); // muốn so địa chỉ thì phải nói rõ

    let x_ref_2 = &x_ref; // &&i32
    // if x_ref == x_ref_2 { }
    //     ⛔ error[E0277]: can't compare `{integer}` with `&{integer}`
    if x_ref == *x_ref_2 {
        // &i32 == &i32 ✅
        println!("[4] x_ref == *x_ref_2");
    }
}

/// Nhận NGUYÊN MẢNG (bản copy) — bài tập của giảng viên
fn find_greatest_value_by_value(arr: [i32; 5]) -> i32 {
    let mut max = arr[0];
    for n in arr {
        if n > max {
            max = n;
        }
    }
    max
}

/// Nhận THAM CHIẾU tới mảng (slice) — dùng được cho mảng mọi độ dài
fn find_greatest_value_by_reference(arr: &[i32]) -> i32 {
    let mut max = arr[0];
    for &n in arr {
        // pattern &n: lấy luôn giá trị i32 (Bài 30)
        if n > max {
            max = n;
        }
    }
    max
}

fn zero_by_value(mut arr: [i32; 3]) {
    arr[0] = 0; // sửa BẢN COPY
    println!("[2]   trong zero_by_value: {arr:?}");
}

fn zero_by_mut_reference(arr: &mut [i32]) {
    arr[0] = 0; // sửa MẢNG GỐC qua tham chiếu
}

fn print_len_by_ref(s: &str) {
    println!("[2] độ dài (mượn): {}", s.len());
}

#[allow(clippy::needless_pass_by_value)] // cố ý nhận String để minh họa move
fn consume(s: String) {
    println!("[2] consume nhận quyền sở hữu: {s} → drop khi hàm kết thúc");
}

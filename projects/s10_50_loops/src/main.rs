//! Section 10 - Bài 50: Loop statements in Rust
//! Chạy: cargo run -q -p s10_50_loops
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. loop + break ──────────────────────────────────────────────
    let mut i = 0;
    loop {
        // không có break → lặp vô hạn (giống while(1) / for(;;) trong C)
        if i == 3 {
            break; // thoát loop, chạy tiếp lệnh SAU loop
        }
        print!("[1] i = {i}  ");
        i += 1;
    }
    println!("→ thoát loop khi i = {i}");

    // ── 2. loop là EXPRESSION: break trả về giá trị ──────────────────
    let mut i = 0;
    let result = loop {
        if i == 3 {
            break i * 2; // giá trị của cả khối loop
        }
        i += 1;
    }; // `;` này kết thúc câu lệnh `let`
    println!("[2] result = {result}");

    // break trả giá trị trong hàm (slide 224)
    let numbers = [1, 3, 5, 8, 9];
    println!(
        "[2] index của số chẵn đầu tiên trong {numbers:?} = {:?}",
        find_index_of_first_even_number(&numbers)
    );
    println!(
        "[2] với [1, 3, 5]: {:?}",
        find_index_of_first_even_number(&[1, 3, 5])
    );

    // ── 3. Label: break / continue vòng lặp NGOÀI ────────────────────
    // Code y hệt slide 225. Clippy báo LỖI (deny) `never_loop` vì mỗi vòng chỉ chạy 1 lần,
    // rustc báo `unused_labels` vì 'inner không được dùng → cố ý tắt để giữ ví dụ
    #[allow(clippy::never_loop, unused_labels)]
    let result = 'outer: loop {
        println!("[3] Outer loop");
        'inner: loop {
            println!("[3]   Inner loop-1");
            loop {
                println!("[3]     Inner loop-2");
                break 'outer 20; // thoát thẳng ra 'outer, kèm giá trị
            } // inner-2 loop ends
        } // inner-1 loop ends
    }; // outer loop ends
    println!("[3] Exited outer loop with result = {result}");

    // continue 'label: bỏ phần còn lại, sang vòng tiếp theo của vòng NGOÀI
    'rows: for row in 0..3 {
        for col in 0..3 {
            if col > row {
                continue 'rows; // sang hàng tiếp theo
            }
            print!("({row},{col}) ");
        }
    }
    println!("← tam giác dưới (continue 'rows)");

    // ── 4. for .. in với range ───────────────────────────────────────
    print!("[4] 2..=5   :");
    for i in 2..=5 {
        print!(" {i}"); // i: i32, chỉ sống trong thân for
    }
    println!();

    print!("[4] -5..=5  :");
    for i in -5..=5 {
        print!(" {i}");
    }
    println!();

    print!("[4] 0..   (break 'outer ở 10):");
    'outer: for i in 0.. {
        print!(" {i}");
        if i == 10 {
            break 'outer; // for KHÔNG được break kèm giá trị
        }
    }
    println!();
    // let r = for i in 0..5 { if i == 3 { break i; } };
    //     ⛔ error[E0571]: `break` with value from a `for` loop

    print!("[4] (0..=20).step_by(4):");
    for i in (0..=20).step_by(4) {
        // 0..=20.step_by(4)
        //     ⛔ error[E0689]: can't call method `step_by` on type `{integer}`
        //        help: you must surround the range in parentheses
        print!(" {i}");
    }
    println!();

    // ── 5. for với mảng: mảng duyệt trực tiếp được (IntoIterator) ────
    let array = [1, 2, 3];
    print!("[5] for i in array:");
    for i in array {
        print!(" {i}");
    }
    println!();

    // ── 6. &str KHÔNG duyệt trực tiếp được → .chars() ────────────────
    let message = "Hello World";
    let target_char = 'l';
    let mut count = 0;
    // for c in message { }
    //     ⛔ error[E0277]: `&str` is not an iterator
    for c in message.chars() {
        if c == target_char {
            count += 1;
        }
    }
    println!("[6] '{target_char}' xuất hiện {count} lần trong \"{message}\"");

    // ── 7. Iterator: next() trả Some(..) rồi None → for dừng ─────────
    let words = ["hello", "world", "how", "are", "you"];
    let mut iterator = words.iter();
    println!("[7] {iterator:?}");
    let first = iterator.next();
    println!("[7] next() = {first:?}");
    println!("[7] {iterator:?}");
}

/// Trả về Some(index) của số chẵn đầu tiên, None nếu không có
fn find_index_of_first_even_number(numbers: &[i32]) -> Option<usize> {
    let mut index = 0;
    loop {
        if index >= numbers.len() {
            break None; // giá trị của loop = giá trị trả về của hàm
        }
        if numbers[index] % 2 == 0 {
            break Some(index);
        }
        index += 1;
    }
}

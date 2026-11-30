//! Section 19 - Bài 149: Iterator Methods
//! Chạy: cargo run -q -p s19_149_iterator_methods
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Bình phương từng phần tử: kiểu index ─────────────────────
    let mut numbers = vec![1, 2, 3, 4, 5];
    #[allow(clippy::needless_range_loop)] // giữ như bài giảng để so sánh
    for i in 0..numbers.len() {
        numbers[i] = numbers[i] * numbers[i];
    }
    println!("[1] vòng index: {numbers:?}");

    // ── 2. Cùng việc đó với iter_mut().for_each ─────────────────────
    let mut numbers = vec![1, 2, 3, 4, 5];
    // numbers.iter_mut().for_each(|number| number *= number);
    //     ⛔ error[E0368]: binary assignment operation `*=` cannot be applied to type `&mut {integer}`
    numbers.iter_mut().for_each(|number| *number *= *number); // number: &mut i32 → phải *
    println!("[2] iter_mut().for_each: {numbers:?}");

    // Chỉ đọc → iter() là đủ
    print!("[2] > 10 ?");
    numbers
        .iter()
        .for_each(|number| print!(" {}", *number > 10));
    println!();

    // ── 3. Adaptor LƯỜI: không tiêu thụ thì không chạy ──────────────
    let v = [1, 2, 3];
    #[allow(unused_must_use)] // cố ý: để thấy map không chạy (bình thường: warning unused `Map`)
    {
        v.iter().map(|x| {
            println!("    map {x}");
            x * 2
        });
    }
    println!("[3] gọi .map() mà không tiêu thụ → không in gì ở trên");
    let doubled: Vec<i32> = v
        .iter()
        .map(|x| {
            println!("    map {x}");
            x * 2
        })
        .collect(); // consumer → giờ mới chạy
    println!("[3] sau .collect(): {doubled:?}");

    // ── 4. Consumer dùng một lần là hết ─────────────────────────────
    let it = v.iter();
    let count = it.count(); // count() lấy self → iterator bị tiêu thụ
    // it.count();
    //     ⛔ error[E0382]: use of moved value: `it`
    println!(
        "[4] count = {count}, sum = {}, max = {:?}",
        v.iter().sum::<i32>(),
        v.iter().max()
    );

    // ── 5. Chuỗi adaptor + consumer ─────────────────────────────────
    let total: i32 = (1..=10).filter(|x| x % 2 == 0).map(|x| x * x).sum();
    println!("[5] tổng bình phương các số chẵn 1..=10 = {total}");

    // ── 6. Embedded: trừ offset ADC tại chỗ (không âm) ──────────────
    let mut samples = [100u16, 30, 2048, 15];
    let offset = 20;
    samples
        .iter_mut()
        .for_each(|s| *s = s.saturating_sub(offset));
    println!("[6] sau khi trừ offset {offset}: {samples:?}");
}

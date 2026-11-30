//! Section 19 - Bài 141: Iterating over custom iterator by value, mutable and immutable borrow
//! Chạy: cargo run -q -p s19_141_iterate_by_value_ref
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug)]
struct Booking {
    date: String,
    guest_name: String,
}

impl Booking {
    fn new(date: &str, guest_name: &str) -> Self {
        Booking {
            date: date.to_string(),
            guest_name: guest_name.to_string(),
        }
    }
}

struct BookingOnDate<'a> {
    date: &'a str,
    all_bookings: &'a [Booking],
    index: usize,
}

impl<'a> BookingOnDate<'a> {
    fn new(date: &'a str, all_bookings: &'a [Booking]) -> Self {
        BookingOnDate {
            date,
            all_bookings,
            index: 0,
        }
    }
}

impl<'a> Iterator for BookingOnDate<'a> {
    type Item = &'a Booking;
    fn next(&mut self) -> Option<Self::Item> {
        while self.index < self.all_bookings.len() {
            let booking = &self.all_bookings[self.index];
            self.index += 1;
            if self.date == booking.date {
                return Some(booking);
            }
        }
        None
    }
}

fn names(it: impl Iterator<Item = impl std::ops::Deref<Target = Booking>>) -> Vec<String> {
    it.map(|b| b.guest_name.clone()).collect()
}

#[allow(clippy::match_single_binding)] // cố ý viết dạng desugar của for
fn main() {
    let all = vec![
        Booking::new("2024-08-24", "Alice"),
        Booking::new("2024-08-25", "Bob"),
        Booking::new("2024-08-24", "Charlie"),
        Booking::new("2024-08-24", "Diana"),
    ];

    // ── 1. Theo giá trị: vòng for TIÊU THỤ iterator ─────────────────
    let bookings = BookingOnDate::new("2024-08-24", &all); // binding KHÔNG mut
    for b in bookings {
        println!("[1] {}", b.guest_name);
    }
    // println!("{}", bookings.date);
    //     ⛔ error[E0382]: borrow of moved value: `bookings`
    //        `bookings` moved due to this implicit call to `.into_iter()`
    // bookings.next();   (binding không mut)
    //     ⛔ error[E0596]: cannot borrow `bookings` as mutable, as it is not declared as mutable

    // ── 2. Vì sao for chạy được trên binding KHÔNG mut? Dạng "bóc vỏ": ─
    let bookings = BookingOnDate::new("2024-08-24", &all);
    match IntoIterator::into_iter(bookings) {
        mut iter => loop {
            // giá trị được MOVE vào biến mới `mut iter`
            match Iterator::next(&mut iter) {
                None => break,
                Some(b) => println!("[2] (desugar) {}", b.guest_name),
            }
        },
    }

    // ── 3. Theo &mut: iterator KHÔNG bị tiêu thụ ────────────────────
    let mut bookings = BookingOnDate::new("2024-08-24", &all);
    for b in &mut bookings {
        // impl<I: Iterator> Iterator for &mut I
        println!("[3] lần 1: {}", b.guest_name);
    }
    println!(
        "[3] bookings vẫn dùng được: date = {}, index = {}",
        bookings.date, bookings.index
    );
    let again = names(&mut bookings);
    println!("[3] lần 2 → {again:?} (index đã ở cuối nên không còn gì)");

    // ── 4. Theo & : không được ──────────────────────────────────────
    // for b in &bookings { }
    //     ⛔ error[E0277]: `&BookingOnDate<'_>` is not an iterator
    //        note: required for `&BookingOnDate<'_>` to implement `IntoIterator`
    //   → next() cần &mut self để cập nhật index

    // ── 5. by_ref(): mượn iterator, lấy một phần rồi đi tiếp ─────────
    let mut it = BookingOnDate::new("2024-08-24", &all);
    let first = names(it.by_ref().take(1));
    let rest = names(it);
    println!("[5] by_ref().take(1) → {first:?}, phần còn lại → {rest:?}");

    // ── 6. Embedded: parser đọc dở buffer UART rồi đọc tiếp ──────────
    let rx = b"AT+A\nAT+B\nAT+C\n";
    let mut lines = rx.split(|&c| c == b'\n').filter(|l| !l.is_empty());
    let header: Vec<_> = lines.by_ref().take(1).collect();
    let body: Vec<_> = lines.collect();
    println!(
        "[6] header = {:?}, body = {:?}",
        header
            .iter()
            .map(|l| String::from_utf8_lossy(l))
            .collect::<Vec<_>>(),
        body.iter()
            .map(|l| String::from_utf8_lossy(l))
            .collect::<Vec<_>>()
    );
}

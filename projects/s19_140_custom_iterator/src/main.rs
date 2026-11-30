//! Section 19 - Bài 140: Creating a custom iterator (Hotel bookings)
//! Chạy:      cargo run -q -p s19_140_custom_iterator
//! Chạy test: cargo test -p s19_140_custom_iterator
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug)] // thiếu → ⛔ error[E0277]: `Booking` doesn't implement `Debug`
struct Booking {
    date: String,
    guest_name: String,
    room_number: u32,
}

impl Booking {
    fn new(date: &str, guest_name: &str, room_number: u32) -> Self {
        Booking {
            date: date.to_string(),
            guest_name: guest_name.to_string(),
            room_number,
        }
    }
}

/// Iterator: chỉ trả các booking của một ngày
struct BookingOnDate<'a> {
    date: &'a str,
    #[allow(clippy::ptr_arg)] // giữ kiểu như bài giảng; &'a [Booking] sẽ tổng quát hơn
    all_bookings: &'a Vec<Booking>,
    index: usize, // TRẠNG THÁI: đã duyệt tới đâu
}

impl<'a> BookingOnDate<'a> {
    #[allow(clippy::ptr_arg)]
    fn new(date: &'a str, all_bookings: &'a Vec<Booking>) -> Self {
        BookingOnDate {
            date,
            all_bookings,
            index: 0,
        }
    }
}

// Chưa có impl này mà viết `for b in bookings`:
//     ⛔ error[E0277]: `BookingOnDate<'_>` is not an iterator
//        help: the trait `Iterator` is not implemented for `BookingOnDate<'_>`
impl<'a> Iterator for BookingOnDate<'a> {
    type Item = &'a Booking; // trả THAM CHIẾU vào Vec gốc, sống theo 'a

    fn next(&mut self) -> Option<Self::Item> {
        while self.index < self.all_bookings.len() {
            let booking = &self.all_bookings[self.index];
            self.index += 1; // lần gọi next() sau sẽ TIẾP TỤC từ đây
            if self.date == booking.date {
                return Some(booking);
            }
        }
        None // hết danh sách
    }
}

/// Xem trước bài sau: cách "idiomatic" một dòng
fn bookings_on<'a>(all: &'a [Booking], date: &'a str) -> impl Iterator<Item = &'a Booking> {
    all.iter().filter(move |b| b.date == date)
}

#[allow(clippy::vec_init_then_push)] // giữ như bài giảng: Vec::new() rồi push
fn sample() -> Vec<Booking> {
    let mut all_bookings = Vec::new();
    all_bookings.push(Booking::new("2024-08-24", "Alice", 101));
    all_bookings.push(Booking::new("2024-08-25", "Bob", 102));
    all_bookings.push(Booking::new("2024-08-24", "Charlie", 103));
    all_bookings.push(Booking::new("2024-08-24", "Diana", 104));
    all_bookings
}

fn main() {
    let all_bookings = sample();

    for date in ["2024-08-24", "2024-08-25", "2024-12-31"] {
        println!("[1] Booking ngày {date}:");
        let bookings = BookingOnDate::new(date, &all_bookings);
        let mut found = false;
        for booking in bookings {
            found = true;
            println!(
                "    {} – phòng {} ({:?})",
                booking.guest_name, booking.room_number, booking
            );
        }
        if !found {
            println!("    (không có)");
        }
    }

    // Lần theo index qua từng lần gọi next()
    let mut it = BookingOnDate::new("2024-08-24", &all_bookings);
    for call in 1..=4 {
        let r = it.next().map(|b| b.guest_name.as_str());
        println!("[2] next() lần {call}: {r:?} → index = {}", it.index);
    }

    let names: Vec<&str> = bookings_on(&all_bookings, "2024-08-24")
        .map(|b| b.guest_name.as_str())
        .collect();
    println!("[3] cách idiomatic (filter): {names:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_bookings_on_a_date() {
        let all = sample();
        assert_eq!(3, BookingOnDate::new("2024-08-24", &all).count());
        assert_eq!(1, BookingOnDate::new("2024-08-25", &all).count());
    }

    #[test]
    fn no_match_returns_none_immediately() {
        let all = sample();
        let mut it = BookingOnDate::new("1999-01-01", &all);
        assert!(it.next().is_none());
        assert_eq!(all.len(), it.index); // đã duyệt hết
    }

    #[test]
    fn iterator_resumes_where_it_stopped() {
        let all = sample();
        let mut it = BookingOnDate::new("2024-08-24", &all);
        assert_eq!("Alice", it.next().unwrap().guest_name);
        assert_eq!("Charlie", it.next().unwrap().guest_name); // bỏ qua Bob
        assert_eq!("Diana", it.next().unwrap().guest_name);
        assert!(it.next().is_none());
    }

    #[test]
    fn idiomatic_version_matches() {
        let all = sample();
        let a: Vec<u32> = BookingOnDate::new("2024-08-24", &all)
            .map(|b| b.room_number)
            .collect();
        let b: Vec<u32> = bookings_on(&all, "2024-08-24")
            .map(|b| b.room_number)
            .collect();
        assert_eq!(a, b);
    }
}

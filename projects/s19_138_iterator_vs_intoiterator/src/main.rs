//! Section 19 - Bài 138: Trait 'Iterator' Vs Trait 'IntoIterator'
//! (tiếp nối bài tập Hotel bookings ở Bài 140)
//! Chạy: cargo run -q -p s19_138_iterator_vs_intoiterator
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug)]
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

// ── 1. Iterator chỉ đọc (như Bài 140) ───────────────────────────────
struct BookingOnDate<'a> {
    date: &'a str,
    iter: std::slice::Iter<'a, Booking>,
}

impl<'a> Iterator for BookingOnDate<'a> {
    type Item = &'a Booking;
    fn next(&mut self) -> Option<Self::Item> {
        self.iter.by_ref().find(|b| b.date == self.date)
    }
}

// for b in BookingOnDate { b.guest_name = ... }
//     ⛔ error[E0594]: cannot assign to `b.guest_name`, which is behind a `&` reference
// Không thể thêm impl thứ hai cho cùng struct:
// impl Iterator for BookingOnDate<'_> { type Item = &mut Booking; ... }
//     ⛔ error[E0119]: conflicting implementations of trait `Iterator`

// ── 2. Struct RIÊNG cho bản sửa được: BookingOnDateMut ──────────────
struct BookingOnDateMut<'a> {
    date: &'a str,
    iter: std::slice::IterMut<'a, Booking>, // từ iter_mut()
}

impl<'a> Iterator for BookingOnDateMut<'a> {
    type Item = &'a mut Booking;
    fn next(&mut self) -> Option<Self::Item> {
        let date = self.date;
        self.iter.by_ref().find(|b| b.date == date)
    }
}

// ── 3. Bộ sưu tập + IntoIterator cho T / &T / &mut T ────────────────
struct Bookings {
    list: Vec<Booking>,
}

impl Bookings {
    fn on<'a>(&'a self, date: &'a str) -> BookingOnDate<'a> {
        BookingOnDate {
            date,
            iter: self.list.iter(),
        }
    }
    fn on_mut<'a>(&'a mut self, date: &'a str) -> BookingOnDateMut<'a> {
        BookingOnDateMut {
            date,
            iter: self.list.iter_mut(),
        }
    }
}

impl IntoIterator for Bookings {
    type Item = Booking; // theo GIÁ TRỊ: tiêu thụ cả bộ sưu tập
    type IntoIter = std::vec::IntoIter<Booking>;
    fn into_iter(self) -> Self::IntoIter {
        self.list.into_iter()
    }
}

impl<'a> IntoIterator for &'a Bookings {
    type Item = &'a Booking; // mượn chỉ đọc
    type IntoIter = std::slice::Iter<'a, Booking>;
    fn into_iter(self) -> Self::IntoIter {
        self.list.iter()
    }
}

impl<'a> IntoIterator for &'a mut Bookings {
    type Item = &'a mut Booking; // mượn để sửa
    type IntoIter = std::slice::IterMut<'a, Booking>;
    fn into_iter(self) -> Self::IntoIter {
        self.list.iter_mut()
    }
}

fn main() {
    // let bookings = Bookings { .. }; for b in bookings.on_mut(..) { .. }
    //     ⛔ error[E0596]: cannot borrow `bookings` as mutable, as it is not declared as mutable
    let mut bookings = Bookings {
        list: vec![
            Booking::new("2024-08-24", "Alice", 101),
            Booking::new("2024-08-25", "Bob", 102),
            Booking::new("2024-08-24", "Charlie", 103),
        ],
    };

    println!("[1] Đọc (BookingOnDate):");
    for b in bookings.on("2024-08-24") {
        println!("    {} – phòng {}", b.guest_name, b.room_number);
    }

    for b in bookings.on_mut("2024-08-24") {
        b.room_number += 100; // đổi phòng tầng 2
        b.guest_name.push_str(" (VIP)");
    }
    println!("[2] Sau khi sửa qua BookingOnDateMut:");
    for b in &bookings {
        // &Bookings → IntoIterator for &Bookings
        println!(
            "    {} – {} – phòng {}",
            b.date, b.guest_name, b.room_number
        );
    }

    for b in &mut bookings {
        // &mut Bookings → IntoIterator for &mut Bookings
        b.date = b.date.replace("2024", "2025");
    }
    println!("[3] for b in &mut bookings → đổi năm:");

    let mut it = (&bookings).into_iter(); // gọi tường minh
    println!("[3] next() tường minh: {:?}", it.next().map(|b| &b.date));

    let names: Vec<String> = bookings.into_iter().map(|b| b.guest_name).collect(); // tiêu thụ
    println!("[4] for theo giá trị (tiêu thụ) → {names:?}");

    // ── Mọi Iterator đều tự có IntoIterator (blanket impl) ──────────
    let it = vec![1, 2, 3].into_iter().map(|x| x * 10);
    print!("[5] for x in <một iterator>:");
    for x in it {
        print!(" {x}");
    }
    println!();
}

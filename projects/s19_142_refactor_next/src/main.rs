//! Section 19 - Bài 142: Creating a custom iterator: Refactoring 'next' method
//! Chạy: cargo run -q -p s19_142_refactor_next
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

// ── Phần B: next() gọn lại — iterator chuẩn giữ luôn trạng thái ──────
struct BookingOnDate<'a> {
    date: &'a str,
    booking_iter: std::slice::Iter<'a, Booking>, // thay cho index
}

impl<'a> BookingOnDate<'a> {
    #[allow(clippy::ptr_arg)] // giữ &Vec như bài giảng (&[Booking] tổng quát hơn)
    fn new(date: &'a str, all_bookings: &'a Vec<Booking>) -> Self {
        Self {
            date,
            booking_iter: all_bookings.iter(),
        }
    }
}

impl<'a> Iterator for BookingOnDate<'a> {
    type Item = &'a Booking;
    fn next(&mut self) -> Option<Self::Item> {
        // find: dừng ở phần tử khớp ĐẦU TIÊN; lần gọi sau đi tiếp từ đó
        self.booking_iter.find(|booking| booking.date == self.date)
    }
}

/// Bổ sung: bỏ hẳn struct — trả về iterator dựng từ filter
fn bookings_on<'a>(all: &'a [Booking], date: &'a str) -> impl Iterator<Item = &'a Booking> + 'a {
    all.iter().filter(move |b| b.date == date)
}

fn main() {
    // ── Phần A: iter / iter_mut / into_iter trên mảng String ─────────
    let mut arr = [
        String::from("UART"),
        String::from("SPI"),
        String::from("I2C"),
    ];
    let iterate_by_immutable_borrow = arr[..2].iter(); // chỉ 2 phần tử đầu, &String
    for s in iterate_by_immutable_borrow {
        print!("[A] {s} ");
    }
    println!("· arr còn: {arr:?}");
    for s in arr.iter_mut() {
        s.push_str("_EN"); // &mut String → sửa tại chỗ
    }
    println!("[A] sau iter_mut: {arr:?}");
    for s in arr.into_iter() {
        print!("[A] sở hữu {s} ");
    }
    println!();
    // println!("{arr:?}");
    //     ⛔ error[E0382]: borrow of moved value: `arr`   (`arr` moved due to this method call)

    // find: closure nhận &&i32 (Item = &i32, find thêm 1 lớp &)
    let ret = [1, 2, -1, 4].iter().find(|x| **x < 0);
    let ret2 = [1, 2, -1, 4].iter().find(|&&x| x < 0); // pattern bóc 2 lớp
    println!("[A] find(**x < 0) = {ret:?}, find(|&&x| x < 0) = {ret2:?}");
    // [1, 2, -1, 4].iter().find(|x| *x < 0)
    //     ⛔ error[E0308]: mismatched types — help: consider dereferencing the borrow
    let copied = [1, 2, -1, 4].iter().copied().find(|x| *x < 0); // copied(): &i32 → i32
    println!("[A] .copied().find(*x < 0) = {copied:?}");

    // ── Phần B ──────────────────────────────────────────────────────
    let all_bookings = vec![
        Booking::new("2024-08-24", "Alice"),
        Booking::new("2024-08-25", "Bob"),
        Booking::new("2024-08-24", "Charlie"),
        Booking::new("2024-08-25", "Diana"),
    ];
    for date in ["2024-08-24", "2024-08-25"] {
        let names: Vec<&str> = BookingOnDate::new(date, &all_bookings)
            .map(|b| b.guest_name.as_str())
            .collect();
        println!("[B] {date}: {names:?}");
    }
    let idiomatic: Vec<&str> = bookings_on(&all_bookings, "2024-08-25")
        .map(|b| b.guest_name.as_str())
        .collect();
    println!("[B] bookings_on (filter) 2024-08-25: {idiomatic:?}");

    // ── Embedded: tìm cuối frame & tìm thiết bị ─────────────────────
    let rx_buf = b"TEMP=25\nHUM";
    let end = rx_buf.iter().position(|&b| b == b'\n');
    let devices = [(0x48u8, "TMP117"), (0x76, "BME280"), (0x3C, "SSD1306")];
    let dev = devices.iter().find(|&&(addr, _)| addr == 0x76);
    println!("[C] '\\n' ở vị trí {end:?} · thiết bị 0x76 = {dev:?}");
}

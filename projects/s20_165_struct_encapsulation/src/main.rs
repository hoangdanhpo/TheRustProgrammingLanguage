//! Section 20 - Bài 165: Struct encapsulation
//! Chạy: cargo run -q -p s20_165_struct_encapsulation
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

mod car {
    /// struct PUB, field PRIVATE → bên ngoài chỉ đi qua method
    #[derive(Debug)]
    pub struct Car {
        make: String,
        model: String,
        year: u32,
    }

    // `impl` không cần (và không được) gắn pub; từng method mới cần pub
    impl Car {
        pub fn new(make: &str, model: &str, year: u32) -> Self {
            Car {
                make: make.to_string(),
                model: model.to_string(),
                year,
            }
        }
        // getter: chỉ đọc
        pub fn make(&self) -> &str {
            &self.make
        }
        pub fn model(&self) -> &str {
            &self.model
        }
        pub fn year(&self) -> u32 {
            self.year
        }
        /// setter có KIỂM TRA → dữ liệu luôn hợp lệ
        pub fn set_year(&mut self, year: u32) {
            if (1886..=2030).contains(&year) {
                self.year = year;
            } else {
                println!("    [set_year] bỏ qua năm không hợp lệ: {year}");
            }
        }
    }
}

// ── Embedded: cấu hình PWM, setter trả Result ────────────────────────
mod pwm {
    #[derive(Debug)]
    pub struct Pwm {
        freq_hz: u32,
        duty_percent: u8,
    }

    #[derive(Debug, PartialEq)]
    pub enum PwmError {
        FreqOutOfRange(u32),
        DutyOver100(u8),
    }

    impl Pwm {
        pub fn new(freq_hz: u32) -> Result<Self, PwmError> {
            let mut p = Pwm {
                freq_hz: 1_000,
                duty_percent: 0,
            };
            p.set_freq(freq_hz)?;
            Ok(p)
        }
        pub fn set_freq(&mut self, hz: u32) -> Result<(), PwmError> {
            if !(1..=100_000).contains(&hz) {
                return Err(PwmError::FreqOutOfRange(hz));
            }
            self.freq_hz = hz;
            Ok(())
        }
        pub fn set_duty(&mut self, pct: u8) -> Result<(), PwmError> {
            if pct > 100 {
                return Err(PwmError::DutyOver100(pct));
            }
            self.duty_percent = pct;
            Ok(())
        }
        /// Giá trị ghi vào thanh ghi so sánh (timer ARR = 999)
        pub fn compare_value(&self) -> u32 {
            999 * u32::from(self.duty_percent) / 100
        }
        pub fn freq_hz(&self) -> u32 {
            self.freq_hz
        }
    }
}

// mod CarModule {}
//     ⚠️ warning: module `CarModule` should have a snake case name

fn main() {
    let mut c = car::Car::new("Toyota", "Vios", 2020);
    println!("[1] {} {} ({})", c.make(), c.model(), c.year());
    // println!("{}", c.year);
    //     ⛔ error[E0616]: field `year` of struct `Car` is private
    // c.year = 9999;
    //     ⛔ error[E0616]: field `year` of struct `Car` is private
    c.set_year(2023);
    c.set_year(9999); // bị từ chối
    println!("[1] sau set_year: {c:?}");

    let mut p = pwm::Pwm::new(20_000).expect("20 kHz nằm trong dải hợp lệ");
    println!("[2] set_duty(75)  → {:?}", p.set_duty(75));
    println!("[2] set_duty(150) → {:?}", p.set_duty(150));
    println!("[2] set_freq(0)   → {:?}", p.set_freq(0));
    println!(
        "[2] PWM {} Hz, compare = {} (duty vẫn 75%)",
        p.freq_hz(),
        p.compare_value()
    );
    println!("[2] Pwm::new(500_000) → {:?}", pwm::Pwm::new(500_000));
}

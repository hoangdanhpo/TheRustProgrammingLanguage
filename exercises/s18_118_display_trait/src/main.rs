//! Section 18 - Bài 118–120: Exercise — Implementing Display trait for user defined structure
//! Chạy: cargo run -q -p s18_118_display_trait
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::fmt; // trait Display nằm trong module std::fmt

struct Dog {
    weight: u8,
    age: u8,
    name: String,
}

// ── Lời giải của giảng viên (Bài 120) ──────────────────────────────
impl fmt::Display for Dog {
    // fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result<()>
    //     ⛔ error[E0107]: type alias takes 0 generic arguments but 1 generic argument was supplied
    //        (fmt::Result đã là Result<(), fmt::Error>)
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let Some(w) = f.width() {
            // Người gọi có chỉ định width, vd println!("{:15}", dog)
            writeln!(f, "{:^w$}", "Dog details", w = w * 2)?;
            writeln!(f, "{:<w$}{:>w$}", "Age", self.age)?;
            writeln!(f, "{:<w$}{:>w$}", "Weight", self.weight)?;
            writeln!(f, "{:<w$}{:>w$}", "Name", self.name)
        } else {
            // Mặc định: cột rộng 8
            writeln!(f, "{:^17}", "Dog details")?;
            writeln!(f, "{:<8}{:>8}", "Age", self.age)?;
            writeln!(f, "{:<8}{:>8}", "Weight", self.weight)?;
            writeln!(f, "{:<8}{:>8}", "Name", self.name)
        }
    }
}

// ── Bổ sung: Display cho dữ liệu cảm biến (log UART dạng cột) ──────
struct SensorReading {
    id: u8,
    temp_c: f32,
    ok: bool,
}

impl fmt::Display for SensorReading {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let status = if self.ok { "OK" } else { "ERR" };
        write!(f, "#{:02} {:>6.1}C {:<3}", self.id, self.temp_c, status)
    }
}

// ── Bổ sung: enum cũng implement Display được ──────────────────────
enum WeatherCondition {
    Sunny,
    Rainy,
}

impl fmt::Display for WeatherCondition {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let s = match self {
            WeatherCondition::Sunny => "Nắng",
            WeatherCondition::Rainy => "Mưa",
        };
        f.pad(s) // pad tôn trọng width/fill/align của người gọi
    }
}

// ── Bổ sung: "UART" giả lập implement fmt::Write → dùng được write!() ─
struct UartWriter {
    tx: Vec<u8>, // trên MCU: ghi vào thanh ghi TX
}

impl fmt::Write for UartWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.tx.extend_from_slice(s.as_bytes());
        Ok(())
    }
}

fn main() {
    let dog = Dog {
        weight: 10,
        age: 2,
        name: "Nacho".to_string(),
    };

    // println!("{}", dog) khi CHƯA implement Display:
    //     ⛔ error[E0277]: `Dog` doesn't implement `std::fmt::Display`
    //        note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead

    println!("[A] println!(\"{{dog}}\"):");
    print!("{dog}");
    println!("[B] println!(\"{{dog:15}}\"):");
    print!("{dog:15}");

    let s = dog.to_string(); // Display → có sẵn to_string() (blanket impl ToString)
    println!("[C] to_string() có {} dòng", s.lines().count());

    println!("[D] Bổ sung — log cảm biến:");
    for r in [
        SensorReading {
            id: 1,
            temp_c: 24.56,
            ok: true,
        },
        SensorReading {
            id: 12,
            temp_c: -3.2,
            ok: false,
        },
    ] {
        println!("    |{r}|");
    }

    println!(
        "[E] Bổ sung — enum + f.pad(): [{}] [{:>8}] [{:*^10}]",
        WeatherCondition::Sunny,
        WeatherCondition::Rainy,
        WeatherCondition::Sunny
    );

    use std::fmt::Write as _; // cần trait Write trong scope để gọi write! trên UartWriter / String
    let mut uart = UartWriter { tx: Vec::new() };
    write!(uart, "T={:.1}\r\n", 24.56).unwrap();
    println!("[F] Bổ sung — UART TX bytes: {:02X?}", uart.tx);
}

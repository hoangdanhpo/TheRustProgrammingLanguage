//! Section 19 - Bài 134: Exercise on Closure — Tax calculator
//!
//! Đề: VAT = amount * 0.2, IncomeTax = amount * 0.3
//!     Mỗi công thức là một closure, lưu trong struct TaxCalculator, chọn lúc chạy.
//!
//! Chạy:      cargo run -q -p s19_134_tax_calculator
//! Chạy test: cargo test -p s19_134_tax_calculator

/// Lời giải của bài giảng: closure trong Box<dyn Fn>
struct TaxCalculator {
    calculation: Box<dyn Fn(f32) -> f32>,
}

impl TaxCalculator {
    fn new(calculation: Box<dyn Fn(f32) -> f32>) -> Self {
        Self { calculation }
    }

    /// API gọn hơn: nhận closure "trần", tự Box bên trong (bổ sung)
    fn from_fn(calculation: impl Fn(f32) -> f32 + 'static) -> Self {
        Self {
            calculation: Box::new(calculation),
        }
    }

    fn calculate(&self, amount: f32) -> f32 {
        (self.calculation)(amount)
    }
}

/// Bản dùng tiền nguyên (cents) để tránh sai số số thực (bổ sung)
struct TaxCalculatorCents {
    name: &'static str,
    calculation: Box<dyn Fn(u64) -> u64>,
}

/// Embedded: chiến lược hiệu chuẩn cảm biến chọn lúc chạy
struct Sensor {
    name: &'static str,
    calibrate: Box<dyn Fn(u16) -> f32>,
}

fn main() {
    // ── 1. Lời giải của bài giảng ──────────────────────────────────
    let vat_calculator = TaxCalculator::new(Box::new(|amount| amount * 0.2));
    let income_tax_calculator = TaxCalculator::new(Box::new(|amount| amount * 0.3));
    println!(
        "[1] VAT on 1000        = {}",
        vat_calculator.calculate(1000.0)
    );
    println!(
        "[1] Income tax on 1000 = {}",
        income_tax_calculator.calculate(1000.0)
    );
    // Với amount: i32:
    //   let amount: i32 = 1000; amount * 0.2
    //   ⛔ error[E0277]: cannot multiply `i32` by `{float}`

    // ── 2. Closure capture cấu hình + nhiều quy tắc trong 1 Vec ────
    let rate = 0.07_f32;
    let rules: Vec<(&str, TaxCalculator)> = vec![
        ("VAT 20%", TaxCalculator::from_fn(|a| a * 0.2)),
        ("Income 30%", TaxCalculator::from_fn(|a| a * 0.3)),
        ("Local 7%", TaxCalculator::from_fn(move |a| a * rate)),
        (
            "Progressive",
            TaxCalculator::from_fn(|a| if a <= 500.0 { 0.0 } else { (a - 500.0) * 0.25 }),
        ),
    ];
    for (name, calc) in &rules {
        println!("[2] {name:<12} on 1000 = {}", calc.calculate(1000.0));
    }

    // ── 3. ⚠️ Sai số số thực khi tính tiền ──────────────────────────
    println!(
        "[3] 0.1 + 0.2 = {} (f64), 0.1_f32 + 0.2_f32 = {}",
        0.1 + 0.2,
        0.1_f32 + 0.2_f32
    );
    println!(
        "[3] VAT on 1234.56 (f32) = {}",
        vat_calculator.calculate(1234.56)
    );
    let cents_rules = [
        TaxCalculatorCents {
            name: "VAT 20%",
            calculation: Box::new(|c| c * 20 / 100), // tính trên cents, làm tròn xuống
        },
        TaxCalculatorCents {
            name: "Income 30%",
            calculation: Box::new(|c| c * 30 / 100),
        },
    ];
    let amount_cents = 123_456_u64; // 1234.56
    for r in &cents_rules {
        let tax = (r.calculation)(amount_cents);
        println!(
            "[3] {:<10} on 1234.56 = {}.{:02} (cents chính xác)",
            r.name,
            tax / 100,
            tax % 100
        );
    }

    // ── 4. Embedded: chiến lược hiệu chuẩn cảm biến ────────────────
    let offset_mv = 12.0_f32;
    let sensors = [
        Sensor {
            name: "TMP36 (linear)",
            calibrate: Box::new(move |raw| {
                (f32::from(raw) * 3300.0 / 4095.0 - 500.0 - offset_mv) / 10.0
            }),
        },
        Sensor {
            name: "raw percent",
            calibrate: Box::new(|raw| f32::from(raw) * 100.0 / 4095.0),
        },
    ];
    for s in &sensors {
        println!("[4] {:<15} raw 1000 → {:.2}", s.name, (s.calibrate)(1000));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vat_is_20_percent() {
        let vat = TaxCalculator::new(Box::new(|a| a * 0.2));
        assert_eq!(200.0, vat.calculate(1000.0));
    }

    #[test]
    fn income_tax_is_30_percent() {
        let it = TaxCalculator::new(Box::new(|a| a * 0.3));
        assert_eq!(300.0, it.calculate(1000.0));
    }

    #[test]
    fn captured_rate_is_used() {
        let rate = 0.5;
        let c = TaxCalculator::from_fn(move |a| a * rate);
        assert_eq!(50.0, c.calculate(100.0));
    }

    #[test]
    fn cents_version_is_exact() {
        let vat = TaxCalculatorCents {
            name: "VAT",
            calculation: Box::new(|c| c * 20 / 100),
        };
        assert_eq!(24_691, (vat.calculation)(123_456)); // 246.91
        assert_eq!("VAT", vat.name);
    }
}

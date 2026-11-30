//! Section 19 - Bài 135: Closures as Struct member fields [Using Generics]
//! Chạy: cargo run -q -p s19_135_closure_field_generic
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::mem::size_of_val;

// ── Cách 2: struct GENERIC — closure lưu trực tiếp, không Box ───────
struct TaxCalculator<F: Fn(f32) -> f32> {
    calculation: F,
}

impl<T: Fn(f32) -> f32> TaxCalculator<T> {
    fn new(calculation: T) -> TaxCalculator<T> {
        TaxCalculator { calculation }
    }

    fn calculate(&self, amount: f32) -> f32 {
        (self.calculation)(amount) // gọi TRỰC TIẾP (static dispatch), không qua vtable
    }
}

// ── So sánh: Box<dyn Fn> (Bài 131/134) ──────────────────────────────
struct DynTaxCalculator {
    calculation: Box<dyn Fn(f32) -> f32>,
}

// ── Cách 3: con trỏ hàm (chỉ closure KHÔNG capture) ─────────────────
struct FnPtrTaxCalculator {
    calculation: fn(f32) -> f32,
}

// ── Embedded: debouncer gọi callback khi trạng thái nút đổi ─────────
struct Debouncer<F: FnMut(bool)> {
    stable: bool,
    counter: u8,
    threshold: u8,
    on_change: F,
}

impl<F: FnMut(bool)> Debouncer<F> {
    fn new(threshold: u8, on_change: F) -> Self {
        Self {
            stable: false,
            counter: 0,
            threshold,
            on_change,
        }
    }

    /// Gọi mỗi 1 ms với mức logic đọc từ GPIO
    fn sample(&mut self, level: bool) {
        if level == self.stable {
            self.counter = 0;
            return;
        }
        self.counter += 1;
        if self.counter >= self.threshold {
            self.stable = level;
            self.counter = 0;
            (self.on_change)(level);
        }
    }
}

fn main() {
    // ── 1. Dùng generic struct ─────────────────────────────────────
    let vat_calculator = TaxCalculator::new(|amount| amount * 0.2);
    let income_tax_calculator = TaxCalculator::new(|amount| amount * 0.3);
    println!(
        "[1] VAT on 1000        = {}",
        vat_calculator.calculate(1000.0)
    );
    println!(
        "[1] Income tax on 1000 = {}",
        income_tax_calculator.calculate(1000.0)
    );

    // ── 2. Hạn chế: mỗi closure một kiểu → TaxCalculator<khác nhau> ─
    // let v = vec![vat_calculator, income_tax_calculator];
    //   ⛔ error[E0308]: mismatched types
    //      expected `TaxCalculator<{closure@..}>`, found `TaxCalculator<{closure@..}>`
    //      note: no two closures, even if identical, have the same type
    // let mut c = TaxCalculator::new(|a| a * 0.2);  c = TaxCalculator::new(|a| a * 0.3);
    //   ⛔ error[E0308]: mismatched types — expected closure, found a different closure

    // ── 3. Kích thước ──────────────────────────────────────────────
    let rate = 0.07_f32;
    let local = TaxCalculator::new(move |a| a * rate);
    let dyn_calc = DynTaxCalculator {
        calculation: Box::new(|a| a * 0.2),
    };
    let ptr_calc = FnPtrTaxCalculator {
        calculation: |a| a * 0.2,
    };
    println!(
        "[3] size: generic (không capture) = {}, generic (capture f32) = {}, Box<dyn Fn> = {}, fn ptr = {}",
        size_of_val(&vat_calculator),
        size_of_val(&local),
        size_of_val(&dyn_calc),
        size_of_val(&ptr_calc)
    );
    println!(
        "[3] local 7% on 1000 = {}, dyn = {}, ptr = {}",
        local.calculate(1000.0),
        (dyn_calc.calculation)(1000.0),
        (ptr_calc.calculation)(1000.0)
    );

    // ── 4. fn pointer: cùng kiểu → Vec được, gán lại được ──────────
    let mut rules = vec![
        FnPtrTaxCalculator {
            calculation: |a| a * 0.2,
        },
        FnPtrTaxCalculator {
            calculation: |a| a * 0.3,
        },
    ];
    rules[0].calculation = |a| a * 0.1; // đổi quy tắc lúc chạy
    for r in &rules {
        println!("[4] fn-ptr rule on 1000 = {}", (r.calculation)(1000.0));
    }

    // ── 5. Embedded: Debouncer generic — không heap ────────────────
    let mut presses = 0;
    {
        // deb mượn &mut presses → để trong block riêng, ra khỏi block thì trả lại
        let mut deb = Debouncer::new(3, |pressed| {
            if pressed {
                presses += 1;
            }
            println!(
                "[5]   on_change → {}",
                if pressed { "PRESSED" } else { "RELEASED" }
            );
        });
        // tín hiệu thô có dội (bounce): 1 0 1 1 1 1 ... 0 1 0 0 0
        let raw = [
            true, false, true, true, true, true, false, true, false, false, false,
        ];
        for (ms, level) in raw.into_iter().enumerate() {
            print!("[5] t={ms:2} ms level={} ", u8::from(level));
            deb.sample(level);
            println!();
        }
    }
    println!("[5] presses = {presses}");
}

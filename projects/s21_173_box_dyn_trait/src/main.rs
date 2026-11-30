//! Section 21 - Bài 173: Box<dyn Trait>
//! Chạy: cargo run -q -p s21_173_box_dyn_trait
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

trait InterestCalculator {
    fn calculate_interest(&self) -> f64;
}

struct SavingsAccount {
    balance: f64,
    rate: f64, // %/năm
}

struct FixedDeposit {
    principal: f64,
    rate: f64, // %/năm
    years: u32,
}

impl InterestCalculator for SavingsAccount {
    fn calculate_interest(&self) -> f64 {
        self.balance * self.rate / 100.0
    }
}

impl InterestCalculator for FixedDeposit {
    fn calculate_interest(&self) -> f64 {
        self.principal * self.rate * f64::from(self.years) / 100.0
    }
}

// ── Phiên bản 1: nhận &dyn Trait (mượn) ────────────────────────────────
fn display_interest_ref(account: &dyn InterestCalculator) {
    println!("[1] Interest: {:.2}", account.calculate_interest());
}

// ── Phiên bản 2: nhận Box<dyn Trait> (lấy quyền sở hữu) ────────────────
#[allow(clippy::boxed_local)] // cố ý nhận Box theo bài giảng
fn display_interest(account: Box<dyn InterestCalculator>) {
    println!("[2] Interest: {:.2}", account.calculate_interest());
}

// ── (bổ sung) Generic thật sự: static dispatch ─────────────────────────
fn display_interest_generic<T: InterestCalculator>(account: &T) {
    println!(
        "[3] Interest (generic): {:.2}",
        account.calculate_interest()
    );
}

// ── (bổ sung) Factory chọn kiểu lúc chạy → bắt buộc Box<dyn Trait> ─────
fn open_account(kind: &str, amount: f64) -> Box<dyn InterestCalculator> {
    match kind {
        "fd" => Box::new(FixedDeposit {
            principal: amount,
            rate: 7.0,
            years: 2,
        }),
        _ => Box::new(SavingsAccount {
            balance: amount,
            rate: 4.0,
        }),
    }
}
// fn open_account(kind: &str) -> impl InterestCalculator { if .. { SavingsAccount{..} } else { FixedDeposit{..} } }
//     ⛔ error[E0308]: `if` and `else` have incompatible types
//        help: you could change the return type to be a boxed trait object

fn main() {
    let savings = SavingsAccount {
        balance: 10_000.0,
        rate: 4.0,
    };
    let fd = FixedDeposit {
        principal: 50_000.0,
        rate: 7.0,
        years: 3,
    };

    // 1. &dyn: &SavingsAccount → &dyn InterestCalculator (coercion)
    display_interest_ref(&savings);
    display_interest_ref(&fd);

    // 2. Box<dyn>: Box<SavingsAccount> → Box<dyn InterestCalculator> (unsized coercion)
    let savings_box = Box::new(SavingsAccount {
        balance: 10_000.0,
        rate: 4.0,
    });
    let fd_box = Box::new(FixedDeposit {
        principal: 50_000.0,
        rate: 7.0,
        years: 3,
    });
    display_interest_ref(&*savings_box); // mượn nội dung box, không move
    display_interest(savings_box); // move box vào hàm
    // display_interest(savings_box);
    //     ⛔ error[E0382]: use of moved value: `savings_box`
    display_interest(fd_box);

    // 3. (bổ sung) static dispatch
    display_interest_generic(&savings);
    display_interest_generic(&fd);

    // 4. (bổ sung) Kích thước: Box thường 8 B, Box<dyn> 16 B (data + vtable)
    println!(
        "[4] Box<SavingsAccount> = {} B, Box<dyn InterestCalculator> = {} B, &dyn = {} B",
        size_of::<Box<SavingsAccount>>(),
        size_of::<Box<dyn InterestCalculator>>(),
        size_of::<&dyn InterestCalculator>()
    );

    // 5. (bổ sung) Factory: kiểu cụ thể được chọn lúc chạy
    for kind in ["savings", "fd"] {
        let acc = open_account(kind, 1_000.0);
        println!(
            "[5] open_account({kind:?}) → interest {:.2}",
            acc.calculate_interest()
        );
    }
}

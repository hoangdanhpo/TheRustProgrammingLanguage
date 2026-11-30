//! Section 21 - Bài 179: Rc<T>: Weak and strong count
//! Chạy: cargo run -q -p s21_179_rc_weak
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::rc::{Rc, Weak};

/// Struct có Drop để thấy dữ liệu bị drop đúng lúc strong về 0
struct Sensor {
    name: &'static str,
}

impl Drop for Sensor {
    fn drop(&mut self) {
        println!("    drop Sensor {:?} (strong vừa về 0)", self.name);
    }
}

fn counts(rc: &Rc<String>) -> String {
    format!("{} - {}", Rc::strong_count(rc), Rc::weak_count(rc))
}

fn main() {
    // ── 1. Strong reference ─────────────────────────────────────────────
    let strong_rc = Rc::new(String::from("Hello, Rust!"));
    println!(
        "[1] Rc::new               strong - weak = {}",
        counts(&strong_rc)
    );
    let strong_rc_2 = strong_rc.clone(); // = Rc::clone(&strong_rc)
    println!(
        "[1] clone                 strong - weak = {}",
        counts(&strong_rc)
    );

    // ── 2. Weak reference: không sở hữu, không giữ dữ liệu sống ────────
    let weak_ref_1: Weak<String> = Rc::downgrade(&strong_rc);
    let weak_ref_2 = weak_ref_1.clone();
    println!(
        "[2] downgrade + clone     strong - weak = {}",
        counts(&strong_rc)
    );
    // println!("{}", weak_ref_1);
    //     ⛔ error[E0277]: `std::rc::Weak<String>` doesn't implement `std::fmt::Display`

    // ── 3. upgrade: Weak → Option<Rc<T>> ────────────────────────────────
    let strong_rc_3 = weak_ref_1.upgrade(); // Some(Rc) → strong +1
    println!(
        "[3] upgrade               strong - weak = {}",
        counts(&strong_rc)
    );
    if let Some(upgraded_rc) = weak_ref_1.upgrade() {
        println!("[3] Data is alive: {upgraded_rc}");
    } else {
        println!("[3] Data is not alive");
    }
    println!("[3] (upgrade không tiêu thụ weak_ref_1, vẫn dùng tiếp được)");

    // ── 4. (bổ sung) Drop hết strong → upgrade trả None ─────────────────
    drop(strong_rc_3);
    drop(strong_rc_2);
    println!(
        "[4] còn 1 strong: Weak::strong_count = {}, Weak::weak_count = {}",
        weak_ref_2.strong_count(),
        weak_ref_2.weak_count()
    );
    drop(strong_rc);
    println!(
        "[4] drop strong cuối: upgrade() = {:?}, Weak::strong_count = {}",
        weak_ref_1.upgrade(),
        weak_ref_1.strong_count()
    );

    // ── 5. (bổ sung) Thời điểm drop dữ liệu vs giải phóng RcInner ──────
    let s = Rc::new(Sensor { name: "BME280" });
    let w = Rc::downgrade(&s);
    println!("[5] trước drop(s): alive = {}", w.upgrade().is_some());
    drop(s); // strong 1 → 0: Sensor bị drop NGAY, dù w còn tồn tại
    println!(
        "[5] sau drop(s): alive = {} (RcInner còn giữ bộ đếm cho w)",
        w.upgrade().is_some()
    );
    drop(w); // weak → 0: RcInner được free (không có gì để in)

    // ── 6. get_mut: chỉ khi strong == 1 VÀ weak == 0 ────────────────────
    let mut rc = Rc::new(5);
    if let Some(r) = Rc::get_mut(&mut rc) {
        *r = 10;
    }
    println!("[6] 1 strong, 0 weak  → get_mut OK, rc = {rc}");

    let strong_2 = rc.clone();
    if let Some(r) = Rc::get_mut(&mut rc) {
        *r = 99;
    }
    println!("[6] 2 strong          → get_mut = None, rc = {rc}");
    drop(strong_2);

    let weak = Rc::downgrade(&rc);
    println!(
        "[6] 1 strong, 1 weak  → get_mut = {:?}",
        Rc::get_mut(&mut rc)
    );
    drop(weak);
    println!(
        "[6] drop weak         → get_mut = {:?}",
        Rc::get_mut(&mut rc)
    );

    // ── 7. (bổ sung) Registry quan sát giữ Weak (không giữ đối tượng sống)
    let display = Rc::new(Sensor { name: "OLED" });
    let led = Rc::new(Sensor { name: "LED" });
    let listeners: Vec<Weak<Sensor>> = vec![Rc::downgrade(&display), Rc::downgrade(&led)];
    drop(led); // LED bị gỡ ở nơi khác
    for l in &listeners {
        match l.upgrade() {
            Some(s) => println!("[7] notify {}", s.name),
            None => println!("[7] listener đã chết → bỏ qua"),
        }
    }
}

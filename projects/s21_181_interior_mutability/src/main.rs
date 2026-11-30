//! Section 21 - Bài 181: Interior mutability
//! Chạy:          cargo run -q -p s21_181_interior_mutability
//! Xem panic:     cargo run -q -p s21_181_interior_mutability -- panic
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Reading {
    sensor: &'static str,
    value: i32,
}

/// (bổ sung) "Driver" giữ log dùng chung
struct Driver {
    name: &'static str,
    log: Rc<RefCell<Vec<Reading>>>,
}

impl Driver {
    fn sample(&self, value: i32) {
        // &self (chỉ đọc) nhưng vẫn ghi được vào log nhờ RefCell
        self.log.borrow_mut().push(Reading {
            sensor: self.name,
            value,
        });
    }
}

/// (bổ sung) Cây cha–con: con giữ Weak tới cha (tiếp nối Bài 179)
#[derive(Debug)]
struct TreeNode {
    name: &'static str,
    parent: RefCell<Weak<TreeNode>>,
    children: RefCell<Vec<Rc<TreeNode>>>,
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("panic") {
        // Vi phạm quy tắc mượn LÚC CHẠY → panic
        let data = Rc::new(RefCell::new(100));
        let owner1 = Rc::clone(&data);
        let owner2 = Rc::clone(&data);
        let _b1 = owner1.borrow_mut(); // giữ RefMut
        *owner2.borrow_mut() += 20; // 💥 panic
        return;
    }

    // ── 1. Rc<RefCell<T>>: nhiều owner + sửa được ───────────────────────
    let data = Rc::new(RefCell::new(100));
    let owner1 = Rc::clone(&data);
    let owner2 = Rc::clone(&data);
    *owner1.borrow_mut() += 10; // RefMut tạm, drop cuối câu lệnh
    *owner2.borrow_mut() += 20;
    println!("[1] data = {}", data.borrow());

    // ── 2. borrow nhiều cùng lúc: OK; try_borrow_mut báo lỗi thay vì panic
    {
        let r1 = data.borrow();
        let r2 = owner1.borrow();
        println!("[2] hai borrow() cùng lúc: {} {}", *r1, *r2);
        match owner2.try_borrow_mut() {
            Ok(mut v) => *v += 1,
            Err(e) => println!("[2] try_borrow_mut khi đang có borrow(): Err({e})"),
        }
    } // r1, r2 drop ở đây
    match owner2.try_borrow_mut() {
        Ok(mut v) => {
            *v += 1;
            println!("[2] sau khi r1, r2 drop: try_borrow_mut OK → {}", *v);
        }
        Err(e) => println!("[2] Err({e})"),
    }

    // ── 3. Sửa lỗi bằng drop sớm ────────────────────────────────────────
    let b1 = owner1.borrow_mut();
    drop(b1); // trả "khóa" trước khi owner2 mượn
    *owner2.borrow_mut() += 1000;
    println!("[3] sau drop(b1): data = {}", data.borrow());

    // ── 4. (bổ sung) Cell<T>: cho kiểu Copy, get/set, không mượn ────────
    let tick = Cell::new(0u32);
    let inc = || tick.set(tick.get() + 1); // closure chỉ cần &tick
    inc();
    inc();
    println!("[4] Cell tick = {}", tick.get());
    println!(
        "[4] size_of: i32 = {}, Cell<i32> = {}, RefCell<i32> = {} (thêm cờ mượn)",
        size_of::<i32>(),
        size_of::<Cell<i32>>(),
        size_of::<RefCell<i32>>()
    );

    // ── 5. (bổ sung) Hai driver ghi chung một log ───────────────────────
    let log = Rc::new(RefCell::new(Vec::new()));
    let temp = Driver {
        name: "temp",
        log: Rc::clone(&log),
    };
    let hum = Driver {
        name: "hum",
        log: Rc::clone(&log),
    };
    temp.sample(25);
    hum.sample(60);
    temp.sample(26);
    println!(
        "[5] log có {} bản ghi, strong = {}",
        log.borrow().len(),
        Rc::strong_count(&log)
    );
    for r in log.borrow().iter() {
        println!("[5]   {:>4}: {}", r.sensor, r.value);
    }

    // ── 6. (bổ sung) Cây cha–con với Weak ───────────────────────────────
    let leaf = Rc::new(TreeNode {
        name: "uart_rx",
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });
    let branch = Rc::new(TreeNode {
        name: "uart",
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });
    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
    println!(
        "[6] cha của {} = {:?}, branch có {} con",
        leaf.name,
        leaf.parent.borrow().upgrade().map(|p| p.name),
        branch.children.borrow().len()
    );
    println!(
        "[6] branch: strong = {}, weak = {} | leaf: strong = {}, weak = {}",
        Rc::strong_count(&branch),
        Rc::weak_count(&branch),
        Rc::strong_count(&leaf),
        Rc::weak_count(&leaf)
    );

    // ── 7. RefCell không chia sẻ được giữa các thread ───────────────────
    // let c = RefCell::new(1);
    // std::thread::scope(|s| { s.spawn(|| *c.borrow_mut() += 1); });
    //     ⛔ error[E0277]: `RefCell<i32>` cannot be shared between threads safely
}

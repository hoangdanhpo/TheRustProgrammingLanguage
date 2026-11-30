//! Section 19 - Bài 131: Closures as Struct member fields [Using Trait Object]
//! Chạy: cargo run -q -p s19_131_closure_field_dyn
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// struct MyStruct { val: i32, action: Fn(i32) -> i32 }
//   ⛔ error[E0782]: expected a type, found a trait — help: you can add the `dyn` keyword
// struct MyStruct { val: i32, action: dyn Fn(i32) -> i32 }
//   ⛔ error[E0277]: the size for values of type `(dyn Fn(i32) -> i32 + 'static)` cannot be known at compilation time
// struct MyStruct { val: i32, action: &dyn Fn(i32) -> i32 }
//   ⛔ error[E0106]: missing lifetime specifier

/// Cách 1: Box<dyn Fn> — closure nằm trên heap, gọi qua vtable
struct MyStruct {
    val: i32,
    action: Box<dyn Fn(i32) -> i32>,
}

/// Cách 1b: &dyn Fn — không cấp phát heap, nhưng struct cần lifetime
struct MyStructRef<'a> {
    val: i32,
    action: &'a dyn Fn(i32) -> i32,
}

/// FnOnce trong Box: gọi được đúng 1 lần (lấy quyền sở hữu Box)
struct OneShot {
    action: Box<dyn FnOnce(i32) -> i32>,
}

/// FnMut: gọi cần &mut self
struct Counter {
    on_tick: Box<dyn FnMut() -> u32>,
}

impl Counter {
    fn tick(&mut self) -> u32 {
        (self.on_tick)()
    }
}

/// Embedded: danh sách callback cho sự kiện nút nhấn
struct ButtonEvents {
    handlers: Vec<Box<dyn Fn(u8)>>, // nhiều handler, KHÁC kiểu closure
    on_long_press: Option<Box<dyn FnMut()>>, // callback tùy chọn
}

fn make_struct() -> MyStruct {
    let y = 10;
    // MyStruct { val: 1, action: Box::new(|x| x * y) }
    //   ⛔ error[E0597]: `y` does not live long enough
    //      note: due to object lifetime defaults, `Box<dyn Fn(i32) -> i32>` actually means
    //            `Box<(dyn Fn(i32) -> i32 + 'static)>`
    MyStruct {
        val: 1,
        action: Box::new(move |x| x * y), // ✅ move → closure sở hữu y
    }
}

fn main() {
    // ── 1. Box<dyn Fn> ─────────────────────────────────────────────
    let y = 10;
    let c = move |x: i32| x * y;
    let s = MyStruct {
        val: 10,
        action: Box::new(c),
    };
    // s.action(10)
    //   ⛔ error[E0599]: no method named `action` found for struct `MyStruct`
    //      help: to call the trait object stored in `action`, surround the field access with parentheses
    println!("[1] (s.action)(s.val) = {}", (s.action)(s.val));
    let s2 = make_struct();
    println!("[1] make_struct → (s2.action)(7) = {}", (s2.action)(7));

    // ── 2. &dyn Fn (không heap) ────────────────────────────────────
    let local_rate = 3;
    let triple = |x: i32| x * local_rate;
    let r = MyStructRef {
        val: 5,
        action: &triple,
    };
    println!("[2] (r.action)(r.val) = {}", (r.action)(r.val));

    // ── 3. Box<dyn FnOnce>: gọi 1 lần ──────────────────────────────
    let once = OneShot {
        action: Box::new(move |x| x * y),
    };
    println!("[3] (once.action)(10) = {}", (once.action)(10));
    // (once.action)(10) lần 2
    //   ⛔ error[E0382]: use of moved value: `once.action`
    //      note: this value implements `FnOnce`, which causes it to be moved when called

    // ── 4. Box<dyn FnMut> + &mut self ──────────────────────────────
    let mut n = 0;
    let mut counter = Counter {
        on_tick: Box::new(move || {
            n += 1;
            n
        }),
    };
    println!(
        "[4] tick → {}, {}, {}",
        counter.tick(),
        counter.tick(),
        counter.tick()
    );

    // ── 5. Embedded: Vec<Box<dyn Fn>> các handler + Option<callback> ─
    let led_pin = 13;
    let mut events = ButtonEvents {
        handlers: vec![
            Box::new(|pin| println!("[5] log: button on pin {pin} pressed")),
            Box::new(move |pin| println!("[5] toggle LED on pin {led_pin} (from button {pin})")),
        ],
        on_long_press: None,
    };
    for h in &events.handlers {
        h(2);
    }
    let mut long_presses = 0;
    events.on_long_press = Some(Box::new(move || {
        long_presses += 1;
        println!("[5] long press #{long_presses} → enter config mode");
    }));
    for _ in 0..2 {
        if let Some(cb) = events.on_long_press.as_mut() {
            cb();
        }
    }
}

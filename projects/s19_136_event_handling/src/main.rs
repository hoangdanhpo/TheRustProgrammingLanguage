//! Section 19 - Bài 136: Closures and event handling
//! Chạy: cargo run -q -p s19_136_event_handling
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug)]
enum ButtonData {
    Count(u32),
    Message(String),
}

/// Nút bấm: lưu closure xử lý click + dữ liệu của nút
struct Button<F>
where
    F: Fn(&mut ButtonData),
{
    click_handler: F,
    button_data: ButtonData,
}

impl<F> Button<F>
where
    F: Fn(&mut ButtonData),
{
    fn new(click_handler: F, button_data: ButtonData) -> Self {
        Self {
            click_handler,
            button_data,
        }
    }

    fn click(&mut self) {
        (self.click_handler)(&mut self.button_data);
    }

    fn set_message(&mut self, msg: String) {
        self.button_data = ButtonData::Message(msg);
    }
}

/// Handler dạng trait object: chứa được closure bất kỳ có chữ ký này
type Handler = Box<dyn FnMut(&mut ButtonData)>;

/// Event loop đơn giản: các handler KHÁC kiểu → Box<dyn FnMut>
struct EventBus {
    handlers: Vec<(&'static str, Handler)>,
}

impl EventBus {
    fn dispatch(&mut self, event: &str, data: &mut ButtonData) {
        for (name, handler) in self.handlers.iter_mut() {
            if *name == event {
                handler(data);
            }
        }
    }
}

fn main() {
    // ── 1. Nút Subscribe ───────────────────────────────────────────
    let mut subscribe_btn = Button::new(
        |btn_data| {
            if let ButtonData::Count(sub_count) = btn_data {
                *sub_count += 1;
                // sub_count += 1;
                //   ⛔ error[E0368]: binary assignment operation `+=` cannot be applied to type `&mut u32`
                //      help: `+=` can be used on `u32` if you dereference the left-hand side
                println!("[1] Subscriber count: {sub_count}");
            }
        },
        ButtonData::Count(0),
    );
    subscribe_btn.click();
    subscribe_btn.click();
    // let subscribe_btn = ...; subscribe_btn.click();   (thiếu mut)
    //   ⛔ error[E0596]: cannot borrow `subscribe_btn` as mutable, as it is not declared as mutable

    // ── 2. Nút Send ────────────────────────────────────────────────
    let mut send_btn = Button::new(
        |btn_data| {
            if let ButtonData::Message(msg) = btn_data {
                println!("[2] Your message sent: {msg}");
            }
        },
        ButtonData::Message(String::new()),
    );
    send_btn.set_message("Hello".to_string());
    send_btn.click();
    send_btn.set_message("Hi, please call me".to_string());
    send_btn.click();

    // ── 3. Cách khác: closure FnMut TỰ giữ trạng thái ──────────────
    let mut count = 0;
    let mut on_subscribe = move || {
        count += 1;
        println!("[3] (closure tự đếm) Subscriber count: {count}");
    };
    on_subscribe();
    on_subscribe();

    // ── 4. Event loop: nhiều handler khác kiểu trong 1 Vec ─────────
    let mut log_count = 0;
    let mut bus = EventBus {
        handlers: vec![
            (
                "subscribe",
                Box::new(|d: &mut ButtonData| {
                    if let ButtonData::Count(c) = d {
                        *c += 1;
                        println!("[4] subscribe → count = {c}");
                    }
                }),
            ),
            (
                "subscribe",
                Box::new(move |_d: &mut ButtonData| {
                    log_count += 1;
                    println!("[4] logger: subscribe event #{log_count}");
                }),
            ),
            (
                "send",
                Box::new(|d: &mut ButtonData| {
                    if let ButtonData::Message(m) = d {
                        println!("[4] send → {m}");
                    }
                }),
            ),
        ],
    };
    let mut counter = ButtonData::Count(10);
    let mut msg = ButtonData::Message("Ping".to_string());
    for (event, data) in [
        ("subscribe", &mut counter),
        ("send", &mut msg),
        ("unknown", &mut ButtonData::Count(0)),
    ] {
        bus.dispatch(event, data);
    }
    bus.dispatch("subscribe", &mut counter);
    println!("[4] counter cuối = {counter:?}");

    // ── 5. Embedded: bảng handler theo chân GPIO ───────────────────
    let mut pin_handlers: [Option<Box<dyn FnMut()>>; 4] = [None, None, None, None];
    let mut presses = 0;
    pin_handlers[2] = Some(Box::new(move || {
        presses += 1;
        println!("[5] EXTI2: button pressed {presses} time(s)");
    }));
    pin_handlers[3] = Some(Box::new(|| println!("[5] EXTI3: door sensor opened")));
    for pin in [2_usize, 0, 3, 2] {
        match pin_handlers[pin].as_mut() {
            Some(handler) => handler(),
            None => println!("[5] EXTI{pin}: no handler registered"),
        }
    }
}

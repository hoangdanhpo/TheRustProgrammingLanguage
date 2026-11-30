//! Section 19 - Bài 127: Traits associated with closures (Fn, FnMut, FnOnce)
//! Chạy: cargo run -q -p s19_127_closure_traits
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn call_fn<F: Fn()>(f: F) {
    f(); // gọi qua &self → gọi bao nhiêu lần cũng được
    f();
}

fn call_fn_mut<F: FnMut()>(mut f: F) {
    f(); // gọi qua &mut self → cần `mut f`
    f();
}

fn call_fn_once<F: FnOnce()>(f: F) {
    f(); // gọi qua self (move) → chỉ 1 lần
}

fn hello() {
    println!("    hello from fn item");
}

fn main() {
    // ── 1. Closure Fn: chỉ ĐỌC biến capture ─────────────────────────
    let name = String::from("sensor-1");
    let greet = || println!("    reading {name}");
    println!("[1] Fn closure → call_fn / call_fn_mut / call_fn_once:");
    call_fn(greet); // greet chỉ giữ &String → Copy → dùng lại được
    call_fn_mut(greet);
    call_fn_once(greet);

    // ── 2. Closure FnMut: SỬA biến capture ──────────────────────────
    let mut count = 0;
    let mut tick = || {
        count += 1;
        println!("    tick → count = {count}");
    };
    println!("[2] FnMut closure → call_fn_mut(&mut tick):");
    call_fn_mut(&mut tick); // truyền &mut → tick vẫn dùng được sau đó
    tick();
    // call_fn(tick);
    //   ⛔ error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnMut`
    //      closure is `FnMut` because it mutates the variable `count` here
    call_fn_once(tick); // FnMut cũng là FnOnce → OK
    println!("[2] count = {count}");

    // ── 3. Closure chỉ FnOnce: TIÊU THỤ biến capture ────────────────
    let log = String::from("boot ok");
    let flush = || {
        let owned = log; // move log ra khỏi môi trường → chỉ gọi được 1 lần
        println!("    flushed: {owned}");
    };
    println!("[3] FnOnce closure → call_fn_once:");
    // call_fn_mut(flush);
    //   ⛔ error[E0525]: expected a closure that implements the `FnMut` trait, but this closure only implements `FnOnce`
    //      closure is `FnOnce` because it moves the variable `log` out of its environment
    call_fn_once(flush);

    // ── 4. Hàm thường (fn item / fn pointer) có đủ cả 3 trait ───────
    println!("[4] fn item → cả 3:");
    call_fn(hello);
    call_fn_mut(hello);
    call_fn_once(hello);

    // ── 5. Embedded: scheduler giữ các task FnMut ───────────────────
    let mut led_toggles = 0;
    let mut adc_reads = 0;
    {
        let mut led_task = || led_toggles += 1;
        let mut adc_task = || adc_reads += 1;
        for _tick in 0..5 {
            run_every(&mut led_task); // mỗi tick
        }
        for _tick in 0..2 {
            run_every(&mut adc_task);
        }
    }
    println!("[5] led_toggles = {led_toggles}, adc_reads = {adc_reads}");

    // One-shot init: FnOnce
    let config = vec![0x20_u8, 0x07];
    init_once(move || println!("[5] init: write {config:02X?} to sensor (chạy đúng 1 lần)"));

    // Bộ lọc chỉ đọc: Fn (retain gọi predicate nhiều lần)
    let threshold = 100;
    let mut samples = vec![50, 120, 99, 300];
    samples.retain(|&s| s >= threshold);
    println!("[5] retain(|&s| s >= {threshold}) → {samples:?}");
}

fn run_every<F: FnMut()>(task: &mut F) {
    task();
}

fn init_once<F: FnOnce()>(init: F) {
    init();
}

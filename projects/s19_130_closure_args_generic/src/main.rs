//! Section 19 - Bài 130: Passing closure as arguments to a function (part 2: generic + trait bound)
//! Chạy: cargo run -q -p s19_130_closure_args_generic
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── Fn: chỉ đọc môi trường ──────────────────────────────────────────
fn apply<F>(f: F, arg: i32) -> i32
where
    F: Fn(i32) -> i32,
{
    f(arg)
}

// ── FnMut: được sửa môi trường → tham số phải `mut f` ───────────────
fn apply_mut<F: FnMut(i32) -> i32>(mut f: F, arg: i32) -> i32 {
    // (thiếu `mut f`)  ⛔ error[E0596]: cannot borrow `f` as mutable, as it is not declared as mutable
    f(arg);
    f(arg) // gọi nhiều lần được
}

// ── FnMut nhận qua &mut → closure vẫn dùng được sau khi gọi hàm ─────
fn apply_ref<F: FnMut(i32) -> i32>(f: &mut F, arg: i32) -> i32 {
    f(arg)
}

// ── FnOnce: chỉ gọi MỘT lần bên trong ──────────────────────────────
fn execute_closure<F: FnOnce()>(f: F) {
    f();
    // f();
    //   ⛔ error[E0382]: use of moved value: `f` — `f` moved due to this call
    //      note: `FnOnce` closures can only be called once
}

fn execute_fn<F: Fn()>(f: F) {
    f();
    f(); // Fn → bao nhiêu lần cũng được
}

fn execute_once_returning<F: FnOnce() -> String>(f: F) -> String {
    f()
}

// ── Cú pháp rút gọn: impl Trait ở vị trí tham số ───────────────────
fn apply_impl(f: impl Fn(i32) -> i32, arg: i32) -> i32 {
    f(arg)
}

// ── Trait object: không generic, dispatch lúc chạy qua vtable ──────
fn apply_dyn(f: &dyn Fn(i32) -> i32, arg: i32) -> i32 {
    f(arg)
}

// ── Embedded: retry một thao tác có thể lỗi (vd đọc I2C) ────────────
fn retry<T, E: std::fmt::Debug, F: FnMut() -> Result<T, E>>(
    attempts: u32,
    mut op: F,
) -> Result<T, E> {
    let mut last = op();
    for n in 2..=attempts {
        match last {
            Ok(_) => break,
            Err(ref e) => println!("[6]   attempt {} failed: {e:?} → retry", n - 1),
        }
        last = op();
    }
    last
}

fn main() {
    // ── 1. Fn: closure capture y (chỉ đọc) ─────────────────────────
    let y = 2;
    let multiply = |x| x * y;
    println!("[1] apply(multiply, 4) = {}", apply(multiply, 4));
    println!(
        "[1] apply(multiply, 5) = {} (Fn chỉ mượn → Copy → dùng lại được)",
        apply(multiply, 5)
    );

    // ── 2. FnMut: closure sửa y ────────────────────────────────────
    let mut y = 2;
    let multiply = |x| {
        y += x;
        y
    };
    // apply(multiply, 4)
    //   ⛔ error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnMut`
    println!(
        "[2] apply_mut(multiply, 4) = {} (gọi 2 lần bên trong: 2+4+4)",
        apply_mut(multiply, 4)
    );
    // apply_mut(multiply, 4) lần 2
    //   ⛔ error[E0382]: use of moved value: `multiply` (giữ &mut y → không Copy)
    println!("[2] y = {y}");

    // ── 3. Truyền &mut để dùng lại closure FnMut ───────────────────
    let mut total = 0;
    let mut accumulate = |x| {
        total += x;
        total
    };
    println!(
        "[3] apply_ref(&mut accumulate, 4) = {}",
        apply_ref(&mut accumulate, 4)
    );
    println!(
        "[3] apply_ref(&mut accumulate, 6) = {}",
        apply_ref(&mut accumulate, 6)
    );
    println!("[3] total = {total}");

    // ── 4. FnOnce / Fn với closure move String ─────────────────────
    let s = String::from("hello");
    let greet = move || println!("[4] {s}");
    execute_closure(greet); // Fn closure truyền vào FnOnce: OK
    let s = String::from("hello");
    execute_fn(move || println!("[4] (Fn) {s}"));

    let mut s = String::from("hello");
    let finish = move || {
        s.push('!');
        s // trả s ra ngoài → chỉ FnOnce
    };
    // apply FnMut cho `finish`:
    //   ⛔ error[E0525]: expected a closure that implements the `FnMut` trait, but this closure only implements `FnOnce`
    println!(
        "[4] execute_once_returning → {:?}",
        execute_once_returning(finish)
    );

    // ── 5. impl Fn và &dyn Fn ──────────────────────────────────────
    let k = 3;
    println!(
        "[5] apply_impl(|x| x * k, 7) = {}, apply_dyn(&|x| x - k, 7) = {}",
        apply_impl(|x| x * k, 7),
        apply_dyn(&|x| x - k, 7)
    );

    // ── 6. Embedded: retry đọc I2C (giả lập: lỗi 2 lần rồi thành công) ─
    let mut calls = 0;
    let result = retry(5, || {
        calls += 1;
        if calls < 3 { Err("NACK") } else { Ok(0x42_u8) }
    });
    println!("[6] result = {result:?} sau {calls} lần gọi");
    let mut calls = 0;
    let result: Result<u8, &str> = retry(2, || {
        calls += 1;
        Err("bus busy")
    });
    println!("[6] result = {result:?} sau {calls} lần gọi");
}

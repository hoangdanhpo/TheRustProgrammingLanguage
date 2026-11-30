//! Section 12 - Bài 65: Writing Struct methods
//! Chạy: cargo run -q -p s12_65_struct_methods
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug)]
struct Point {
    x: f32,
    y: f32,
}

// ── 1. Hàm tự do (chưa phải method) ──────────────────────────────────
fn distance_from_origin(point: &Point) -> f32 {
    (point.x.powi(2) + point.y.powi(2)).sqrt()
}

// ── 2. impl block: gắn hành vi vào struct ────────────────────────────
impl Point {
    // (1) &self — mượn để ĐỌC   (&self = self: &Self = self: &Point)
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
    // Nếu viết `fn distance_from_origin(point: &Point)` (không có self) thì đây là
    // associated function, gọi p.distance_from_origin() →
    //     ⛔ error[E0599]: no method named `distance_from_origin` found for struct `Point`
    //        help: use associated function syntax instead

    // (2) &mut self — mượn để SỬA
    fn translate(&mut self, dx: f32, dy: f32) {
        self.x += dx;
        self.y += dy;
    }

    // (3) self — LẤY quyền sở hữu (tiêu thụ instance)
    fn into_tuple(self) -> (f32, f32) {
        (self.x, self.y)
    }
}

// ── 3. Bản Copy: `self` chỉ là bản sao, instance gốc vẫn dùng được ──
#[derive(Debug, Clone, Copy)]
struct PointCopy {
    x: f32,
    y: f32,
}

impl PointCopy {
    fn into_tuple(self) -> (f32, f32) {
        (self.x, self.y)
    }
}

// ── 4. Embedded: driver LED ──────────────────────────────────────────
struct Led {
    pin: u8,
    on: bool,
}

impl Led {
    fn on(&mut self) {
        self.on = true; // thật: ghi thanh ghi GPIO BSRR
    }
    fn toggle(&mut self) {
        self.on = !self.on;
    }
    fn is_on(&self) -> bool {
        self.on
    }
    /// "Giải phóng" driver, trả lại số chân — mẫu release()/free() của embedded-hal
    fn release(self) -> u8 {
        self.pin
    }
}

fn main() {
    // ── 1. Hàm tự do ─────────────────────────────────────────────────
    let p = Point { x: 3.0, y: 4.0 };
    println!(
        "[1] distance_from_origin(&p) = {}",
        distance_from_origin(&p)
    );

    // ── 2. Method &self ──────────────────────────────────────────────
    println!(
        "[2] p.distance_from_origin() = {}",
        p.distance_from_origin()
    );
    // gọi kiểu đầy đủ (UFCS): y hệt dòng trên
    println!(
        "[2] Point::distance_from_origin(&p) = {}",
        Point::distance_from_origin(&p)
    );

    // ── 3. Method &mut self: instance phải `mut` ─────────────────────
    let mut p = p;
    p.translate(1.0, 1.0); // = Point::translate(&mut p, 1.0, 1.0)
    // (p không mut) p.translate(1.0, 1.0);
    //     ⛔ error[E0596]: cannot borrow `p` as mutable, as it is not declared as mutable
    println!("[3] sau translate(1, 1): {p:?}");

    // ── 4. Method self: tiêu thụ instance ────────────────────────────
    let t = p.into_tuple();
    println!("[4] into_tuple() = {t:?}");
    // println!("{:?}", p);
    //     ⛔ error[E0382]: borrow of moved value: `p`
    //        note: `Point::into_tuple` takes ownership of the receiver `self`, which moves `p`

    let pc = PointCopy { x: 1.5, y: 2.5 };
    let t2 = pc.into_tuple(); // PointCopy là Copy → self là BẢN SAO
    println!("[4] PointCopy: {t2:?}, pc vẫn dùng được: {pc:?}");

    // ── 5. Embedded ──────────────────────────────────────────────────
    let mut led = Led { pin: 13, on: false };
    led.on();
    println!("[5] LED on? {}", led.is_on());
    led.toggle();
    println!("[5] sau toggle: {}", led.is_on());
    let pin = led.release(); // led bị tiêu thụ, không dùng tiếp được
    println!("[5] release() trả lại chân {pin}");
}

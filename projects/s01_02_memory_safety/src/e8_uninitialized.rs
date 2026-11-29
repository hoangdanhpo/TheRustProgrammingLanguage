//! 8. UNINITIALIZED MEMORY ACCESS
//!
//! ❌ C:
//! ```c
//! int x;
//! if (sensor_ok) x = read_sensor();
//! printf("%d", x);         // 💥 nếu sensor_ok == 0 → in ra giá trị rác trên stack
//!
//! uint8_t buf[16];
//! send_uart(buf, 16);      // 💥 gửi đi dữ liệu rác (có thể lộ dữ liệu cũ trên stack)
//! ```
//! 🔧 Cách fix C: bật -Wall, luôn khởi tạo. Nhưng đó chỉ là WARNING.
//!
//! ✅ Rust: dùng biến chưa chắc chắn được gán là LỖI COMPILE.

fn read_sensor() -> i32 {
    25
}

pub fn run() {
    let sensor_ok = std::env::args().count() < 100; // giả lập giá trị chỉ biết lúc chạy

    // ⛔ Chỉ gán trong 1 nhánh:
    // let x: i32;
    // if sensor_ok {
    //     x = read_sensor();
    // }
    // println!("{x}");
    //     error[E0381]: used binding `x` is possibly-uninitialized

    // ✅ Cách 1: `if` trong Rust là BIỂU THỨC → trả về giá trị, phải có đủ 2 nhánh
    let x = if sensor_ok { read_sensor() } else { -1 };
    println!("[if expr] x = {x}");

    // ✅ Cách 2: khai báo trước cũng được, miễn MỌI nhánh đều gán
    #[allow(clippy::needless_late_init)] // cố ý viết kiểu khai báo trước để minh họa
    let y: i32;
    if sensor_ok {
        y = read_sensor();
    } else {
        y = 0;
    }
    println!("[assign]  y = {y}");

    // ✅ Mảng phải có giá trị khởi tạo: [giá_trị; số_phần_tử]
    let buf = [0u8; 16];
    println!("[array]   buf = {buf:?}");
}

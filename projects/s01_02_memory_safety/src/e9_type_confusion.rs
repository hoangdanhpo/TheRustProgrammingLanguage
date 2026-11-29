//! 9. TYPE CONFUSION (nhầm kiểu dữ liệu)
//!
//! ❌ C:
//! ```c
//! typedef enum { INT, FLOAT } Kind;
//! typedef struct { Kind kind; union { int i; float f; }; } Value;
//!
//! Value v = { .kind = INT, .i = 42 };
//! printf("%f", v.f);       // 💥 đọc int như float → giá trị vô nghĩa
//!
//! void *p = &v;
//! char *s = (char *)p;     // 💥 cast tùy ý, compiler không cản
//! ```
//! 🔧 Cách fix C: tự kiểm tra `kind` trước khi đọc union. Quên thì compiler vẫn cho qua.
//!
//! ✅ Rust:
//!    • Không có ép kiểu ngầm (implicit cast).
//!    • `enum` = "union có gắn nhãn": dữ liệu và nhãn đi liền nhau,
//!      `match` chỉ cho lấy đúng dữ liệu của nhãn đó.
//!    • Ép kiểu nguy hiểm (`transmute`, deref raw pointer) chỉ có trong `unsafe`.

/// Tương đương struct + union + kind ở trên, nhưng không thể đọc nhầm.
enum Value {
    Int(i32),
    Float(f32),
    Text(String),
}

fn describe(v: &Value) -> String {
    // match bắt buộc xử lý MỌI variant.
    // Bỏ 1 nhánh → error[E0004]: non-exhaustive patterns: `Value::Text(_)` not covered
    match v {
        Value::Int(i) => format!("Int   = {i}"),
        Value::Float(f) => format!("Float = {f}"),
        Value::Text(s) => format!("Text  = \"{s}\""),
    }
}

pub fn run() {
    // ⛔ Không gán ngầm giữa các kiểu:
    // let x: i32 = 3.5;
    //     error[E0308]: mismatched types

    let values = [
        Value::Int(42),
        Value::Float(3.5),
        Value::Text("hello".to_string()),
    ];
    for v in &values {
        println!("[enum]  {}", describe(v));
    }

    // ✅ Muốn đổi kiểu phải viết RÕ bằng `as` → người đọc code thấy ngay
    let big: i32 = 300;
    let small = big as u8; // 300 không vừa u8 → bị cắt còn 300 - 256 = 44
    let f = 3.99_f32 as i32; // float → int: cắt phần thập phân
    println!("[as]    300 as u8 = {small}, 3.99 as i32 = {f}");

    // ✅ Chuyển đổi an toàn: báo lỗi thay vì âm thầm cắt
    match u8::try_from(big) {
        Ok(v) => println!("[try]   {big} → u8 = {v}"),
        Err(_) => println!("[try]   {big} không vừa u8 → trả về lỗi"),
    }
}

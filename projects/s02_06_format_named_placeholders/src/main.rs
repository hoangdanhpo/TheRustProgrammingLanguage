//! Section 2 - Bài 6: format!() and named placeholders
//! Chạy: cargo run -q -p s02_06_format_named_placeholders

fn main() {
    let name = "John";
    let age = 30;

    // ── 1. In giá trị một biến ─────────────────────────────────────────
    // println!(name);                 // ⛔ error: format argument must be a string literal
    println!("{}", name); // ✅ phải có placeholder {} trong chuỗi định dạng

    // ── 2. format! KHÔNG in, chỉ tạo và trả về một String ──────────────
    #[allow(clippy::useless_format)] // giữ đúng ví dụ bài giảng; thực tế nên dùng name.to_string()
    let message = format!("{}", name);
    println!("[1] {}", message);

    // ── 3. Positional placeholder: thay theo THỨ TỰ ────────────────────
    // let msg = format!("My name is {} and I am {} years old");
    //     ⛔ error: 2 positional arguments in format string, but no arguments were given
    let message = format!("My name is {} and I am {} years old", name, age);
    println!("[2] {}", message);

    // Có thể ghi rõ số thứ tự {0}, {1} → dùng lại 1 tham số nhiều lần
    println!("[3] {0} is {1}. Yes, {0} is {1}!", name, age);

    // ── 4. Inline: ghi thẳng TÊN BIẾN vào {} (Rust 2021+) ──────────────
    let message = format!("My name is {name} and I am {age} years old");
    println!("[4] {message}");

    // ── 5. Named placeholder: đặt TÊN cho placeholder ──────────────────
    let message = format!(
        "My name is {user_name} and I am {user_age} years old",
        user_age = age, // đổi thứ tự tham số thoải mái
        user_name = name,
    );
    println!("[5] {message}");

    // ── 6. Tip: câu lệnh dài → xuống dòng sau dấu ( và sau mỗi dấu , ──
    let msg_new = format!(
        "My name is {} and I am {} years old",
        name, // cargo fmt / rustfmt tự sắp xếp kiểu này khi lưu file
        age,
    );
    println!("[6] {msg_new}");

    // ── 7. Chuỗi quá dài → ngắt dòng trong chuỗi ───────────────────────
    // ❌ Ngắt dòng bình thường: dấu xuống dòng VÀ các dấu cách thụt lề đều nằm trong chuỗi
    let distorted = format!(
        "My name is {name} and I am {age} years old,
        I live in Vietnam"
    );
    println!("[7a] {distorted}");

    // ✅ Thêm \ ở cuối dòng: bỏ qua dấu xuống dòng VÀ các dấu cách ở đầu dòng tiếp theo
    let correct = format!(
        "My name is {name} and I am {age} years old, \
         I live in Vietnam"
    );
    println!("[7b] {correct}");
}

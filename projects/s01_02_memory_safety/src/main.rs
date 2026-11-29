//! Section 1 - Bài 2: Rust's memory safety — 9 loại lỗi bộ nhớ
//!
//! Chạy tất cả : cargo run -p s01_02_memory_safety
//! Chạy 1 bài  : cargo run -p s01_02_memory_safety -- 4     (4 = double free)
//!
//! Mỗi file có 3 phần:
//!   ❌ C      : code C bị lỗi (trong comment, để so sánh)
//!   ⛔ Rust   : code Rust tương tự bị compiler CHẶN (trong comment, kèm mã lỗi thật)
//!              → bỏ comment để tự xem thông báo lỗi
//!   ✅ Rust   : cách viết đúng, chạy được

mod e1_null_pointer;
mod e2_use_after_free;
mod e3_dangling_pointer;
mod e4_double_free;
mod e5_buffer_overflow;
mod e6_memory_leak;
mod e7_data_race;
mod e8_uninitialized;
mod e9_type_confusion;

fn main() {
    let demos: [(&str, fn()); 9] = [
        ("Null pointer dereference", e1_null_pointer::run),
        ("Use after free", e2_use_after_free::run),
        ("Dangling pointer", e3_dangling_pointer::run),
        ("Double free", e4_double_free::run),
        ("Buffer overflow", e5_buffer_overflow::run),
        ("Memory leak", e6_memory_leak::run),
        ("Data race", e7_data_race::run),
        ("Uninitialized memory access", e8_uninitialized::run),
        ("Type confusion", e9_type_confusion::run),
    ];

    // Đọc số bài từ dòng lệnh (nếu có)
    let pick: Option<usize> = std::env::args().nth(1).and_then(|s| s.parse().ok());

    for (i, (name, run)) in demos.iter().enumerate() {
        let no = i + 1;
        if pick.is_none_or(|p| p == no) {
            println!("\n========== {no}. {name} ==========");
            run();
        }
    }
}

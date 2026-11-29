# 00 - Thiết lập môi trường

- Toolchain: `rustup` + `stable-x86_64-pc-windows-gnu` (mặc định)
- Kiểm tra: `rustc --version`, `cargo --version`
- Cập nhật: `rustup update`
- Tài liệu offline: `rustup doc --book`

## Lệnh Cargo hay dùng
| Lệnh | Ý nghĩa |
|------|---------|
| `cargo new projects/<ten>` | Tạo crate mới cho bài học |
| `cargo run -p <ten>` | Build & chạy crate trong workspace |
| `cargo build --release` | Build tối ưu |
| `cargo check` | Kiểm tra lỗi nhanh, không tạo binary |
| `cargo fmt` | Format code |
| `cargo clippy` | Lint, gợi ý cải thiện code |
| `cargo test` | Chạy test |

# The Rust Programming Language — Ghi chú học tập

Kho lưu trữ tài liệu và source code khi học khóa **Master The Rust Programming Language: Beginner To Advanced** (FastBit Embedded Brain Academy).

## Cấu trúc

```
.
├── Cargo.toml          # Cargo workspace gom tất cả crate
├── rust-toolchain.toml # Ghim toolchain stable + rustfmt/clippy
├── notes/              # Ghi chú theo từng section (Markdown)
├── projects/           # Code demo theo bài giảng (mỗi bài một crate)
└── exercises/          # Bài tập tự làm
```

## Bắt đầu nhanh

```sh
cargo run -p s01_04_hello_world       # chạy crate hello world
cargo new projects/s02_variables      # tạo crate cho bài mới (tự vào workspace)
cargo new --lib exercises/ex01_xxx    # tạo crate dạng thư viện cho bài tập
cargo fmt && cargo clippy             # format + lint toàn bộ workspace
```

## Mục lục ghi chú

- [00 - Thiết lập môi trường](notes/00-setup.md)
- [Section 1: Introduction](notes/section01-introduction.md): memory safety, Cargo, Hello World, VS Code
- [Section 2: Prints](notes/section02-prints.md): print!/eprintln!/format!/write!, stdout vs stderr

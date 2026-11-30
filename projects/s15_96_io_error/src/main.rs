//! Section 15 - Bài 96: Handling std::io::Error
//! Chạy: cargo run -q -p s15_96_io_error
//!
//! Demo tạo file tạm trong thư mục temp của hệ điều hành rồi dọn sạch — không để lại file trong repo.
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

use std::fs; // thiếu dòng này: fs::rename → ⛔ error[E0433]: cannot find module or crate `fs` in this scope
use std::io;
use std::io::ErrorKind;
use std::path::Path;

/// Bản dài: match rồi trả lại
#[allow(clippy::question_mark, clippy::needless_question_mark)] // cố ý viết dài để so sánh
fn rename_file_verbose(from: &str, to: &str) -> Result<(), io::Error> {
    match fs::rename(from, to) {
        Ok(_) => Ok(()),
        Err(e) => Err(e),
    }
}

/// Bản gọn: ? + kiểu alias io::Result<()> (= Result<(), io::Error>)
fn rename_file(from: &str, to: &str) -> io::Result<()> {
    fs::rename(from, to)?;
    Ok(())
}

/// Phục hồi theo ErrorKind: thiếu file nguồn thì tạo file rỗng rồi thử lại
fn rename_or_create(from: &str, to: &str) -> io::Result<&'static str> {
    match fs::rename(from, to) {
        Ok(()) => Ok("đổi tên ngay"),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            fs::write(from, b"")?; // tạo file
            fs::rename(from, to)?;
            Ok("tạo file mới rồi đổi tên")
        }
        Err(e) => Err(e), // lỗi khác: đẩy lên trên
    }
}

// clippy::unnecessary_unwrap: bài giảng kiểm tra is_err() rồi unwrap_err() → clippy khuyên `if let Err(e)`.
#[allow(clippy::unnecessary_unwrap)]
fn main() -> io::Result<()> {
    let dir = std::env::temp_dir().join(format!("rust_s15_96_{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let p = |name: &str| dir.join(name).to_string_lossy().into_owned();
    let (log, output) = (p("log.txt"), p("output.txt"));

    // ── 1. Đổi tên khi file KHÔNG tồn tại (như bài giảng) ────────────
    let res = rename_file(&log, &output);
    if res.is_err() {
        println!("[1] Rename failed");
        let error = res.unwrap_err();
        println!("[1] Error Kind: {:?}", error.kind());
        println!("[1] Error details: {error}"); // Display — câu chữ phụ thuộc HĐH
        println!("[1] Debug: {error:?}");
        println!("[1] raw_os_error() = {:?}", error.raw_os_error());
    } else {
        println!("[1] Rename successful");
    }

    // ── 2. Tạo log.txt rồi đổi tên → thành công ───────────────────────
    fs::write(&log, "hello log")?;
    match rename_file_verbose(&log, &output) {
        Ok(()) => println!(
            "[2] Rename successful → output.txt tồn tại: {}",
            Path::new(&output).exists()
        ),
        Err(e) => println!("[2] Rename failed: {e}"),
    }

    // ── 3. Phục hồi theo ErrorKind ───────────────────────────────────
    let msg = rename_or_create(&p("missing.txt"), &p("renamed.txt"))?;
    println!("[3] rename_or_create: {msg}");

    // ── 4. Tự tạo io::Error ──────────────────────────────────────────
    let e1 = io::Error::new(ErrorKind::InvalidData, "checksum mismatch");
    let e2 = io::Error::other("custom failure");
    println!("[4] new(InvalidData): kind = {:?}, \"{e1}\"", e1.kind());
    println!("[4] other(..):        kind = {:?}, \"{e2}\"", e2.kind());

    // ── 5. Dọn dẹp ───────────────────────────────────────────────────
    fs::remove_dir_all(&dir)?;
    println!("[5] Đã xóa thư mục tạm: {}", !dir.exists());
    Ok(())
}

//! Section 15 - Bài 93: unwrap() and expect() methods
//!
//! Chạy (không panic):     cargo run -q -p s15_93_unwrap_expect
//! Chạy từng case panic:   cargo run -q -p s15_93_unwrap_expect -- <case>
//!   case: opt-unwrap | opt-expect | res-unwrap | res-expect

fn add_strings_opt(s1: &str, s2: &str) -> Option<String> {
    if s1.is_empty() || s2.is_empty() {
        return None;
    }
    Some(format!("{s1}{s2}"))
}

fn add_strings_res(s1: &str, s2: &str) -> Result<String, String> {
    if s1.is_empty() || s2.is_empty() {
        return Err("Strings cannot be empty".to_string());
    }
    Ok(format!("{s1}{s2}"))
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        // ── Các case PANIC (exit code 101) ───────────────────────────
        Some("opt-unwrap") => {
            add_strings_opt("", "b").unwrap();
        }
        Some("opt-expect") => {
            add_strings_opt("", "b").expect("Strings cannot be empty");
        }
        Some("res-unwrap") => {
            add_strings_res("", "b").unwrap();
        }
        Some("res-expect") => {
            add_strings_res("", "b").expect("add_strings should get two non-empty strings");
        }
        _ => demo(),
    }
}

// clippy::unnecessary_unwrap: đã kiểm tra is_some() rồi unwrap() → clippy khuyên `if let Some(x)`.
// Giữ để minh họa "unwrap an toàn sau khi kiểm tra".
#[allow(clippy::unnecessary_unwrap)]
fn demo() {
    // ── 1. unwrap / expect khi CHẮC CHẮN là Some/Ok ──────────────────
    let res = add_strings_opt("a", "b").unwrap();
    println!("[1] Option unwrap  = {res}");
    let res = add_strings_res("a", "b").expect("both strings are non-empty literals");
    println!("[1] Result expect  = {res}");

    // ── 2. Thay thế KHÔNG panic (chi tiết ở Bài 94) ───────────────────
    println!(
        "[2] unwrap_or         = {}",
        add_strings_opt("", "b").unwrap_or("<default>".to_string())
    );
    println!(
        "[2] unwrap_or_default = {:?}",
        add_strings_opt("", "b").unwrap_or_default()
    );
    println!(
        "[2] unwrap_or_else    = {}",
        add_strings_res("", "b").unwrap_or_else(|e| format!("<lỗi: {e}>"))
    );

    // ── 3. unwrap "an toàn" sau khi đã kiểm tra ───────────────────────
    let v = add_strings_opt("x", "y");
    if v.is_some() {
        println!("[3] đã kiểm tra is_some() → unwrap an toàn: {}", v.unwrap());
    }
}

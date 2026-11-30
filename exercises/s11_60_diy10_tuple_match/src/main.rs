//! Section 11 - Bài 60: Exercise-diy-10 — Refactor if-else-if ladder thành match trên tuple
//!
//! Chạy:      cargo run -q -p s11_60_diy10_tuple_match
//! Chạy test: cargo test -p s11_60_diy10_tuple_match

/// Logic GỐC (if-else-if ladder), tách ra trả về &'static str để test được
fn message_original(mode: &str, status: &str) -> &'static str {
    if mode == "admin" && status == "active" {
        "Admin privileges granted. Executing active command."
    } else if (mode == "normal" && status == "pending") || (mode == "normal" && status == "active")
    {
        "Normal operation. Execute pending or active commands."
    } else if mode == "maintenance" && status == "complete" {
        "System maintenance complete. Ready for normal operation."
    } else {
        "No action needed or invalid mode/status."
    }
}

/// Lời giải: match trên tuple (mode, status)
fn message_refactored(mode: &str, status: &str) -> &'static str {
    match (mode, status) {
        ("admin", "active") => "Admin privileges granted. Executing active command.",
        ("normal", "pending" | "active") => "Normal operation. Execute pending or active commands.",
        // tương đương: ("normal", "pending") | ("normal", "active") => ...
        ("maintenance", "complete") => "System maintenance complete. Ready for normal operation.",
        _ => "No action needed or invalid mode/status.",
    }
}

/// Giữ API của đề: hàm in ra màn hình
fn execute_command_original(mode: &str, status: &str) {
    println!("{}", message_original(mode, status));
}

fn execute_command_refactored(mode: &str, status: &str) {
    println!("{}", message_refactored(mode, status));
}

fn main() {
    execute_command_refactored("admin", "active");
    execute_command_refactored("normal", "pending");
    execute_command_refactored("maintenance", "complete");
    execute_command_refactored("admin", "pending");
    print!("(original, để đối chiếu) ");
    execute_command_original("admin", "pending");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refactored_equals_original_for_all_combinations() {
        let modes = ["admin", "normal", "maintenance", "guest"];
        let statuses = ["active", "pending", "complete", "x"];
        for mode in modes {
            for status in statuses {
                assert_eq!(
                    message_original(mode, status),
                    message_refactored(mode, status),
                    "khác nhau ở ({mode}, {status})"
                );
            }
        }
    }
}

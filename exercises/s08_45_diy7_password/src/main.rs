//! Bài 45: Exercise-diy-7 (Part 1) — Kiểm tra mật khẩu bằng TDD
//!
//! Trạng thái code ở CUỐI Part 1:
//!   - is_password_match: xong (đã refactor)
//!   - check_password_strength: mới là stub trả về WEAK (0) — Part 2 sẽ viết logic thật
//!
//! Chạy test: cargo test -p s08_45_diy7_password

// Tasks to be completed
// 1. take user input
// 2. check the password strength      ← Part 1: mới có test "weak"
// 3. match the passwords               ← Part 1: COMPLETED
// 4. output the status

fn main() {
    println!("Part 1 chỉ có logic + test. Chạy: cargo test -p s08_45_diy7_password");
    println!(
        "is_password_match(\"abc\", \"abc\") = {}",
        is_password_match("abc", "abc")
    );
    println!(
        "check_password_strength(\"abc\") = {} (weak = 0, strong = 1)",
        check_password_strength("abc")
    );
}

fn is_password_match(passwd_1: &str, passwd_2: &str) -> bool {
    // Bản đầu (verbose):
    // if passwd_1 == passwd_2 {
    //     true
    // } else {
    //     false
    // }
    passwd_1 == passwd_2 // refactor: phép so sánh đã là bool
}

/// weak = 0, strong = 1
fn check_password_strength(password: &str) -> i32 {
    let _ = password; // Part 1: chưa dùng tới (tránh warning unused variable)
    0 // stub: "code vừa đủ để test pass"
}

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)] // giữ assert_eq!(true/false, ...) như bài giảng
mod tests {
    mod password_match {
        use crate::*; // lấy MỌI item ở gốc crate vào scope (thay cho super::super::)

        #[test]
        fn test_when_both_the_passwords_are_same_function_returns_true() {
            assert_eq!(true, is_password_match("abc", "abc"));
        }

        #[test]
        fn test_when_both_the_passwords_are_not_same_function_returns_false() {
            assert_eq!(false, is_password_match("abc", "abcd"));
        }
    }

    mod password_strength {
        use crate::*;

        // weak = 0, strong = 1
        #[test]
        fn test_when_password_is_empty_string_function_returns_weak() {
            assert_eq!(0, check_password_strength(""));
        }

        #[test]
        fn test_when_password_contains_only_a_to_z_letters_function_returns_weak() {
            assert_eq!(0, check_password_strength("abc"));
        }

        #[test]
        fn test_when_password_contains_only_uppercase_letters_function_returns_weak() {
            assert_eq!(0, check_password_strength("ABC"));
        }

        #[test]
        fn test_when_password_contains_only_digits_function_returns_weak() {
            assert_eq!(0, check_password_strength("123"));
        }

        #[test]
        fn test_when_password_length_is_less_than_6_function_returns_weak() {
            assert_eq!(0, check_password_strength("aB1$"));
        }

        #[test]
        fn test_when_password_length_is_greater_than_12_function_returns_weak() {
            assert_eq!(0, check_password_strength("abcdEF@123456789"));
        }
    }
}

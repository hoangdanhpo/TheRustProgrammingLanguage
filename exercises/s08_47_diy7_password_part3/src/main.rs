//! Bài 47: Exercise-diy-7 (Part 3) — In trạng thái + chương trình hoàn chỉnh
//!
//! Chạy (nhập 2 dòng: mật khẩu mới, nhập lại):
//!   printf 'Abc12$\nAbc12$\n' | cargo run -q -p s08_47_diy7_password_part3   (bash)
//!   "Abc12`$`nAbc12`$" | cargo run -q -p s08_47_diy7_password_part3          (PowerShell)
//! Chạy test:
//!   cargo test -p s08_47_diy7_password_part3

// Tasks to be completed
// 1. take user input             ← COMPLETED (lời giải, phần cuối bài)
// 2. check the password strength ← COMPLETED
// 3. match the passwords         ← COMPLETED
// 4. output the status           ← COMPLETED

use std::io;

const WEAK: i32 = 0;
const STRONG: i32 = 1;

fn main() {
    let (passwd, re_entered_passwd) = prompt_passwd_change_message();
    println!(
        "{}",
        print_status(
            check_password_strength(&passwd),
            is_password_match(&passwd, &re_entered_passwd)
        )
    );
}

// ── Task 1: nhập liệu (I/O mỏng, không unit test) ───────────────────
fn prompt_passwd_change_message() -> (String, String) {
    println!(
        r"###### Set New Password ######
1. At least 1 letter between [a-z]
2. At least 1 number between [0-9]
3. At least 1 letter between [A-Z]
4. At least 1 character from [$#@]
5. Minimum length of transaction password: 6
6. Maximum length of transaction password: 12
"
    );
    println!("Enter New Password:");
    let passwd = read_line_trimmed();
    println!("Re-enter New Password:");
    let re_entered = read_line_trimmed();
    (passwd, re_entered) // tuple: trả về 2 giá trị (học sau)
}

fn read_line_trimmed() -> String {
    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .expect("Error while reading from stdin");
    line.trim().to_string()
}

// ── Task 3: so khớp ─────────────────────────────────────────────────
fn is_password_match(passwd_1: &str, passwd_2: &str) -> bool {
    passwd_1 == passwd_2
}

// ── Task 2: độ mạnh ─────────────────────────────────────────────────
fn is_password_contain_lower_case_letters(password: &str) -> bool {
    for ch in password.chars() {
        if ch.is_ascii_lowercase() {
            return true;
        }
    }
    false
}

fn is_password_contain_upper_case_letters(password: &str) -> bool {
    for ch in password.chars() {
        if ch.is_ascii_uppercase() {
            return true;
        }
    }
    false
}

fn is_password_contains_digits(password: &str) -> bool {
    for ch in password.chars() {
        if ch.is_ascii_digit() {
            return true;
        }
    }
    false
}

/// Refactor của giảng viên: gom phép so sánh lặp lại vào 1 hàm
fn is_allowed_special_chars(ch: char) -> bool {
    ch == '$' || ch == '@' || ch == '#'
}

fn is_password_contains_allowed_special_chars(password: &str) -> bool {
    for ch in password.chars() {
        if is_allowed_special_chars(ch) {
            return true;
        }
    }
    false
}

fn is_password_contains_illegal_special_chars(password: &str) -> bool {
    for ch in password.chars() {
        if ch.is_ascii_alphanumeric() || is_allowed_special_chars(ch) {
            continue; // ký tự hợp lệ → bỏ qua phần còn lại, sang ký tự kế tiếp
        }
        return true; // tới được đây = ký tự không hợp lệ
    }
    false
}

fn is_password_length_valid(password: &str) -> bool {
    (6..=12).contains(&password.len())
}

fn check_password_strength(password: &str) -> i32 {
    if is_password_contain_lower_case_letters(password)
        && is_password_contain_upper_case_letters(password)
        && is_password_contains_digits(password)
        && is_password_contains_allowed_special_chars(password)
        && !is_password_contains_illegal_special_chars(password)
        && is_password_length_valid(password)
    {
        STRONG
    } else {
        WEAK
    }
}

// ── Task 4: trạng thái ──────────────────────────────────────────────
// fn print_status(weak_or_strong: i32, match_status: bool) -> &str
//   ⛔ error[E0106]: missing lifetime specifier — expected named lifetime parameter
/// Chuỗi trả về là literal → nằm trong .rodata/flash suốt chương trình → &'static str
fn print_status(weak_or_strong: i32, match_status: bool) -> &'static str {
    if !match_status {
        // phải kiểm tra KHỚP trước (bài tập về nhà)
        "Passwords do not match and password change was unsuccessful"
    } else if weak_or_strong == STRONG {
        "Password is strong and password change was successful"
    } else {
        "Password is weak and password change was unsuccessful"
    }
}

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)] // giữ assert_eq!(true/false, ...) như bài giảng
mod tests {
    mod password_match {
        use crate::*;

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

        #[test]
        fn weak_cases() {
            for pw in [
                "",
                "abc",
                "ABC",
                "123",
                "aB1$",
                "abcdEF@123456789",
                "Abc12$_x",
            ] {
                assert_eq!(WEAK, check_password_strength(pw), "password = {pw:?}");
            }
        }

        #[test]
        fn strong_cases() {
            for pw in ["Abc12$", "Zz9#Zz9@Zz9$"] {
                assert_eq!(STRONG, check_password_strength(pw), "password = {pw:?}");
            }
        }

        #[test]
        fn test_digits() {
            assert_eq!(true, is_password_contains_digits("abc1"));
            assert_eq!(false, is_password_contains_digits("abc$"));
        }

        #[test]
        fn test_allowed_special_chars() {
            assert_eq!(true, is_password_contains_allowed_special_chars("ab@c"));
            assert_eq!(false, is_password_contains_allowed_special_chars("abc_1"));
        }

        #[test]
        fn test_when_password_contains_illegal_special_chars_function_returns_true() {
            assert_eq!(
                true,
                is_password_contains_illegal_special_chars("12345abc###_")
            );
        }

        #[test]
        fn test_when_password_does_not_contain_illegal_special_chars_function_returns_false() {
            assert_eq!(
                false,
                is_password_contains_illegal_special_chars("12345abc###")
            );
        }

        #[test]
        fn test_length() {
            assert_eq!(false, is_password_length_valid("12345"));
            assert_eq!(true, is_password_length_valid("123456"));
            assert_eq!(true, is_password_length_valid("123456789012"));
            assert_eq!(false, is_password_length_valid("1234567890123"));
        }
    }

    mod output_status {
        use crate::*;

        #[test]
        fn test_when_passwords_match_and_it_is_strong_print_strong_and_successful() {
            assert_eq!(
                "Password is strong and password change was successful",
                print_status(STRONG, true)
            );
        }

        #[test]
        fn test_when_weak_passwords_match_print_weak_and_unsuccessful() {
            assert_eq!(
                "Password is weak and password change was unsuccessful",
                print_status(WEAK, true)
            );
        }

        // Bài tập về nhà — lời giải
        #[test]
        fn test_when_passwords_do_not_match_print_do_not_match_and_unsuccessful() {
            assert_eq!(
                "Passwords do not match and password change was unsuccessful",
                print_status(STRONG, false)
            );
            assert_eq!(
                "Passwords do not match and password change was unsuccessful",
                print_status(WEAK, false)
            );
        }
    }
}

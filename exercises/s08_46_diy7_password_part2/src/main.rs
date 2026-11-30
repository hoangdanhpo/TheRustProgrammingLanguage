//! Bài 46: Exercise-diy-7 (Part 2) — Hoàn thiện check_password_strength bằng TDD
//!
//! Tiêu chí mật khẩu (theo đề):
//!   1. Ít nhất 1 chữ thường [a-z]
//!   2. Ít nhất 1 chữ số [0-9]
//!   3. Ít nhất 1 chữ hoa [A-Z]
//!   4. Ít nhất 1 ký tự trong [$#@]
//!   5. Dài tối thiểu 6
//!   6. Dài tối đa 12
//!
//! Thêm: không chứa ký tự đặc biệt nào KHÁC $#@.
//!
//! Chạy:      cargo run -q -p s08_46_diy7_password_part2
//! Chạy test: cargo test -p s08_46_diy7_password_part2

fn main() {
    // weak = 0, strong = 1
    for pw in ["abc", "Abc123", "Abc12$", "Abc12$_x", "Abcdef12$xyz9"] {
        println!(
            "{pw:<15} → {}",
            if check_password_strength(pw) == 1 {
                "STRONG"
            } else {
                "weak"
            }
        );
    }
    println!(
        "match(\"Abc12$\", \"Abc12$\") = {}",
        is_password_match("Abc12$", "Abc12$")
    );
}

fn is_password_match(passwd_1: &str, passwd_2: &str) -> bool {
    passwd_1 == passwd_2
}

// ── Giảng viên làm trong bài ────────────────────────────────────────

fn is_password_contain_lower_case_letters(password: &str) -> bool {
    for ch in password.chars() {
        // chars(): "hộp" chứa từng ký tự; for lấy lần lượt ra
        if ch.is_ascii_lowercase() {
            return true; // gặp 1 chữ thường là đủ → thoát sớm
        }
    }
    false
    // Cách gọn (closure — học sau): password.chars().any(|c| c.is_ascii_lowercase())
}

fn is_password_contain_upper_case_letters(password: &str) -> bool {
    for ch in password.chars() {
        if ch.is_ascii_uppercase() {
            return true;
        }
    }
    false
}

// ── Bài tập về nhà của giảng viên — lời giải ────────────────────────

fn is_password_contains_digits(password: &str) -> bool {
    for ch in password.chars() {
        if ch.is_ascii_digit() {
            return true;
        }
    }
    false
}

/// Ký tự đặc biệt được phép: $ # @
fn is_allowed_special_char(ch: char) -> bool {
    ch == '$' || ch == '#' || ch == '@'
}

fn is_password_contains_allowed_special_chars(password: &str) -> bool {
    for ch in password.chars() {
        if is_allowed_special_char(ch) {
            return true;
        }
    }
    false
}

/// Có ký tự nào KHÔNG phải chữ/số và cũng KHÔNG phải $#@ không? (vd '_', '!', ' ', 'é')
fn is_password_contains_not_allowed_special_chars(password: &str) -> bool {
    for ch in password.chars() {
        if !ch.is_ascii_alphanumeric() && !is_allowed_special_char(ch) {
            return true;
        }
    }
    false
}

fn is_password_length_valid(password: &str) -> bool {
    // .len() = số BYTE; mọi ký tự hợp lệ ở đây đều là ASCII (1 byte) nên = số ký tự
    (6..=12).contains(&password.len())
}

/// weak = 0, strong = 1
fn check_password_strength(password: &str) -> i32 {
    // Bước refactor trung gian trong bài giảng (dùng biến, giả định trường hợp xấu nhất):
    // let contains_lower_case_letters = false;
    // let contains_upper_case_letters = false;
    // let contains_digits = false;
    // let contains_allowed_special_chars = false;
    // let contains_not_allowed_special_chars = true;
    // → lần lượt thay từng biến bằng lời gọi hàm helper (mỗi hàm có test riêng)
    if is_password_contain_lower_case_letters(password)
        && is_password_contain_upper_case_letters(password)
        && is_password_contains_digits(password)
        && is_password_contains_allowed_special_chars(password)
        && !is_password_contains_not_allowed_special_chars(password)
        && is_password_length_valid(password)
    {
        1
    } else {
        0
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

        // ── Part 1: các trường hợp weak ──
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

        // ── Part 2: test STRONG — buộc phải có logic thật ──
        #[test]
        fn test_when_password_meets_all_criteria_function_returns_strong() {
            assert_eq!(1, check_password_strength("Abc12$"));
            assert_eq!(1, check_password_strength("Zz9#Zz9@Zz9$")); // đúng 12 ký tự
        }

        #[test]
        fn test_when_password_has_not_allowed_special_char_function_returns_weak() {
            assert_eq!(0, check_password_strength("Abc12$_x"));
        }

        // ── Part 2: helper chữ thường / chữ hoa (giảng viên) ──
        #[test]
        fn test_when_password_contains_lower_case_letters_function_returns_true() {
            assert_eq!(true, is_password_contain_lower_case_letters("abc"));
        }

        #[test]
        fn test_when_password_does_not_contain_lower_case_letters_function_returns_false() {
            assert_eq!(false, is_password_contain_lower_case_letters("ABC123"));
        }

        #[test]
        fn test_when_password_contains_upper_case_letters_function_returns_true() {
            assert_eq!(true, is_password_contain_upper_case_letters("12345A"));
        }

        #[test]
        fn test_when_password_does_not_contain_upper_case_letters_function_returns_false() {
            assert_eq!(false, is_password_contain_upper_case_letters("12345abc###"));
        }

        // ── Bài tập về nhà — lời giải ──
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
        fn test_not_allowed_special_chars() {
            assert_eq!(
                true,
                is_password_contains_not_allowed_special_chars("12345abc###_")
            );
            assert_eq!(
                false,
                is_password_contains_not_allowed_special_chars("12345abc###")
            );
            assert_eq!(true, is_password_contains_not_allowed_special_chars("ab c")); // dấu cách
        }

        #[test]
        fn test_length() {
            assert_eq!(false, is_password_length_valid("12345")); // 5
            assert_eq!(true, is_password_length_valid("123456")); // 6 (biên dưới)
            assert_eq!(true, is_password_length_valid("123456789012")); // 12 (biên trên)
            assert_eq!(false, is_password_length_valid("1234567890123")); // 13
        }
    }
}

//! Section 10 - Bài 54: Exercise-diy-8 — mảng ký tự có phải palindrome?
//!
//! Chạy:      cargo run -q -p s10_54_diy8_palindrome
//! Chạy test: cargo test -p s10_54_diy8_palindrome

/// &[char]: nhận slice → dùng được cho mảng MỌI độ dài
fn is_palindrome(chars: &[char]) -> bool {
    let len = chars.len();
    for i in 0..len / 2 {
        // chỉ cần đi nửa mảng
        if chars[i] != chars[len - 1 - i] {
            return false; // một cặp khác nhau là đủ kết luận
        }
    }
    true
}

/// Cách gọn (bổ sung): so dãy xuôi với dãy ngược
fn is_palindrome_idiomatic(chars: &[char]) -> bool {
    chars.iter().eq(chars.iter().rev())
}

fn main() {
    let char_array_1 = ['r', 'a', 'd', 'a', 'r'];
    if is_palindrome(&char_array_1) {
        // &[char; 5] tự chuyển (coerce) thành &[char]
        println!("given array is a palindrome.");
    } else {
        println!("given array is not a palindrome");
    }

    let char_array_2 = ['b', 'a', 'd', 'a', 'r'];
    if is_palindrome(&char_array_2) {
        println!("given array is a palindrome.");
    } else {
        println!("given array is not a palindrome");
    }

    println!(
        "(idiomatic) radar: {}, badar: {}",
        is_palindrome_idiomatic(&char_array_1),
        is_palindrome_idiomatic(&char_array_2)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_length_palindrome() {
        assert!(is_palindrome(&['r', 'a', 'd', 'a', 'r']));
    }

    #[test]
    fn even_length_palindrome() {
        assert!(is_palindrome(&['a', 'b', 'b', 'a']));
    }

    #[test]
    fn not_palindrome() {
        assert!(!is_palindrome(&['b', 'a', 'd', 'a', 'r']));
        assert!(!is_palindrome(&['a', 'b']));
    }

    #[test]
    fn empty_and_single_are_palindromes() {
        assert!(is_palindrome(&[]));
        assert!(is_palindrome(&['x']));
    }

    #[test]
    fn idiomatic_matches_loop_version() {
        let cases: [&[char]; 5] = [
            &['r', 'a', 'd', 'a', 'r'],
            &['a', 'b', 'b', 'a'],
            &['b', 'a', 'd', 'a', 'r'],
            &[],
            &['x'],
        ];
        for c in cases {
            assert_eq!(
                is_palindrome(c),
                is_palindrome_idiomatic(c),
                "input = {c:?}"
            );
        }
    }
}

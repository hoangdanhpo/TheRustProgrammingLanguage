//! Section 15 - Bài 90: Exercise on Result<T, E>
//!
//! Đề (Bài 89): refactor add_strings để trả Result<String, AddStringError>,
//!   và viết method description() cho AddStringError.
//!
//! Chạy:      cargo run -q -p s15_90_result_exercise
//! Chạy test: cargo test -p s15_90_result_exercise

use std::fmt;

#[derive(Debug, PartialEq)] // Debug + PartialEq để test dùng assert_eq! trên Result
enum AddStringError {
    EmptyString,
    LengthMismatch,
}

impl AddStringError {
    /// &self: chỉ đọc · trả &'static str: chuỗi literal sống suốt chương trình
    fn description(&self) -> &'static str {
        match self {
            Self::EmptyString => "Empty string detected",
            Self::LengthMismatch => "Length did not match",
        }
    }
}

/// Bổ sung (cách idiomatic): cài Display → in bằng {} / .to_string()
impl fmt::Display for AddStringError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.description())
    }
}

fn add_strings(s1: &str, s2: &str) -> Result<String, AddStringError> {
    if s1.is_empty() || s2.is_empty() {
        return Err(AddStringError::EmptyString);
    }
    if s1.len() != s2.len() {
        return Err(AddStringError::LengthMismatch);
    }
    Ok(format!("{s1}{s2}"))
}

fn main() {
    for (s1, s2) in [("", "x"), ("hello", "World"), ("hi", "World")] {
        match add_strings(s1, s2) {
            Ok(s) => println!("({s1:?}, {s2:?}) → {s}"),
            // (chưa có impl) e.description()
            //     ⛔ error[E0599]: no method named `description` found for enum `AddStringError`
            Err(e) => println!("({s1:?}, {s2:?}) → Error reason: {}", e.description()),
        }
    }

    // Nhờ Display: in thẳng bằng {}
    if let Err(e) = add_strings("ab", "c") {
        println!("Display: {e} · Debug: {e:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_when_same_length() {
        assert_eq!(Ok("helloWorld".to_string()), add_strings("hello", "World"));
    }

    #[test]
    fn empty_string_error() {
        assert_eq!(Err(AddStringError::EmptyString), add_strings("", "a"));
        assert_eq!(Err(AddStringError::EmptyString), add_strings("a", ""));
    }

    #[test]
    fn length_mismatch_error() {
        assert_eq!(
            Err(AddStringError::LengthMismatch),
            add_strings("hi", "World")
        );
    }

    #[test]
    fn descriptions_and_display() {
        assert_eq!(
            "Empty string detected",
            AddStringError::EmptyString.description()
        );
        assert_eq!(
            "Length did not match",
            AddStringError::LengthMismatch.to_string()
        );
    }
}

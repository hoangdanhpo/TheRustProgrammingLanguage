//! Section 7 - Bài 34: Exercise-diy-6 — Xếp loại điểm (A/B/C/D/F)
//!
//! Đề: đọc điểm (u32) từ bàn phím, xếp loại bằng
//!     1) if..else if..else ladder   2) match
//!     90–100: A · 80–89: B · 70–79: C · 60–69: D · dưới 60: F
//!
//! Chạy:      echo 85 | cargo run -q -p s07_34_diy6_grades
//! Chạy test: cargo test -p s07_34_diy6_grades

use std::io;

fn main() {
    let mut input = String::new();

    println!("Enter student's test score(Valid score: 0 to 100):");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let score: u32 = input.trim().parse().expect("Invalid input");

    // Cách 1: if..else if
    match grade_if_else(score) {
        Some(grade) => println!("[if-else] The student's grade is: {grade}"),
        None => println!("[if-else] Score cannot be higher than 100"),
    }
    // Cách 2: match
    match grade_match(score) {
        Some(grade) => println!("[match]   The student's grade is: {grade}"),
        None => println!("[match]   Score cannot be higher than 100"),
    }
}

/// Cách 1: if..else if..else ladder — kiểm tra từ CAO xuống THẤP
/// Trả về None nếu điểm > 100 (không hợp lệ)
fn grade_if_else(score: u32) -> Option<char> {
    if score > 100 {
        None
    } else if score >= 90 {
        Some('A') // tới đây chắc chắn score <= 100
    } else if score >= 80 {
        Some('B') // tới đây chắc chắn score < 90
    } else if score >= 70 {
        Some('C')
    } else if score >= 60 {
        Some('D')
    } else {
        Some('F')
    }
}

/// Cách 2: match + range pattern (a..=b là khoảng ĐÓNG, gồm cả b)
fn grade_match(score: u32) -> Option<char> {
    match score {
        90..=100 => Some('A'),
        80..=89 => Some('B'),
        70..=79 => Some('C'),
        60..=69 => Some('D'),
        0..=59 => Some('F'),
        _ => None, // 101..=u32::MAX
    }
}

#[cfg(test)]
mod tests {
    use super::{grade_if_else, grade_match};

    /// (điểm, kết quả mong đợi) — tập trung vào GIÁ TRỊ BIÊN
    const CASES: [(u32, Option<char>); 12] = [
        (0, Some('F')),
        (59, Some('F')),
        (60, Some('D')),
        (69, Some('D')),
        (70, Some('C')),
        (79, Some('C')),
        (80, Some('B')),
        (89, Some('B')),
        (90, Some('A')),
        (100, Some('A')),
        (101, None),
        (u32::MAX, None),
    ];

    #[test]
    fn if_else_boundaries() {
        for (score, expected) in CASES {
            assert_eq!(expected, grade_if_else(score), "score = {score}");
        }
    }

    #[test]
    fn match_boundaries() {
        for (score, expected) in CASES {
            assert_eq!(expected, grade_match(score), "score = {score}");
        }
    }

    #[test]
    fn both_versions_agree_for_every_score() {
        for score in 0..=200 {
            assert_eq!(grade_if_else(score), grade_match(score), "score = {score}");
        }
    }
}

//! Section 2 - Bài 7: Exercise-diy-1 — Máy tính EMI (trả góp hàng tháng)
//!
//! Đề: Sửa 4 chỗ `println!(TODOs)` trong khung code của khóa
//!     (niekiran-Rust/examples/emi_calulator_005) để chương trình:
//!     hỏi số tiền vay, lãi suất năm (%), số tháng → in ra số tiền trả mỗi tháng.
//!
//! Chạy: cargo run -q -p s02_07_diy1_emi
//! Chạy không cần gõ tay (PowerShell / bash):
//!     "500000000`n10`n12" | cargo run -q -p s02_07_diy1_emi        (PowerShell)
//!     printf '500000000\n10\n12\n' | cargo run -q -p s02_07_diy1_emi (bash)

use std::io;

fn main() {
    let mut input = String::new();
    let currency_symbol = '₫'; // char 4 byte nên chứa được ký hiệu Unicode: $, £, ¥, ₹, ₫

    // TODO 1 ✅
    println!("Enter the loan amount (principal):");
    io::stdin()
        .read_line(&mut input) // đọc 1 dòng (kèm cả '\n') NỐI vào cuối `input`
        .expect("Failed to read line");
    let principal: f64 = input.trim().parse().expect("Input number only!");
    input.clear(); // xóa buffer, nếu không lần đọc sau sẽ bị nối thêm vào

    // TODO 2 ✅
    println!("Enter the annual interest rate (as a percentage, e.g., 7 for 7%):");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let annual_rate: f64 = input.trim().parse().expect("Input number only!");
    input.clear();

    // TODO 3 ✅
    println!("Enter the number of months for repayment:");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let months: u32 = input.trim().parse().expect("Input number only!");
    input.clear();

    let emi = calculate_emi(principal, annual_rate, months);
    // TODO 4 ✅
    println!("The monthly EMI is: {currency_symbol}{emi:.2}");
}

/// EMI = [P x R x (1+R)^N] / [(1+R)^N - 1]
/// P: số tiền vay, R: lãi suất THÁNG (dạng thập phân), N: số tháng
fn calculate_emi(principal: f64, annual_rate: f64, months: u32) -> f64 {
    let monthly_rate = annual_rate / 12.0 / 100.0; // 10%/năm → 0.10/12 mỗi tháng
    let numerator = principal * monthly_rate * (1.0 + monthly_rate).powf(months as f64);
    let denominator = (1.0 + monthly_rate).powf(months as f64) - 1.0;
    numerator / denominator
}

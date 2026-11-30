//! Thư viện "cũ" viết theo edition 2015: `async` CHƯA là từ khóa → đặt tên hàm được.

/// Hàm tên `async` — hợp lệ ở edition 2015
pub fn async() -> &'static str {
    "gọi từ thư viện edition 2015"
}

/// Hàm bình thường
pub fn checksum(data: &[u8]) -> u8 {
    data.iter().fold(0u8, |acc, b| acc ^ b)
}

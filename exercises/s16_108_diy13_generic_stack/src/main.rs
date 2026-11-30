//! Section 16 - Bài 108: Exercise-diy-13 — Generic Stack
//!
//! Chạy:      cargo run -q -p s16_108_diy13_generic_stack
//! Chạy test: cargo test -p s16_108_diy13_generic_stack

use std::fmt::Debug;

/// Stack generic: chứa phần tử kiểu T bất kỳ
#[derive(Default)] // clippy new_without_default: có new() không tham số thì nên có Default
struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    /// Tạo stack rỗng
    fn new() -> Self {
        Stack { items: Vec::new() }
    }

    /// Thêm vào đỉnh (cần &mut self vì thay đổi stack)
    fn push(&mut self, item: T) {
        self.items.push(item);
    }

    /// Lấy ra phần tử đỉnh — None nếu rỗng (trả quyền sở hữu T cho người gọi)
    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    /// Xem phần tử đỉnh, KHÔNG lấy ra → trả &T (không cần T: Copy)
    fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    /// Sửa phần tử đỉnh tại chỗ (bổ sung)
    fn peek_mut(&mut self) -> Option<&mut T> {
        self.items.last_mut()
    }

    fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    fn size(&self) -> usize {
        self.items.len()
    }

    fn clear(&mut self) {
        self.items.clear();
    }
}

impl<T: Debug> Stack<T> {
    /// Chỉ có khi T in được bằng {:?} — in từ ĐỈNH xuống đáy
    fn print(&self) {
        let top_down: Vec<&T> = self.items.iter().rev().collect();
        println!("    (đỉnh → đáy) {top_down:?}");
    }
}

// ── Mở rộng (embedded): stack dung lượng cố định, không heap ────────
struct FixedStack<T, const N: usize> {
    items: [Option<T>; N],
    len: usize,
}

impl<T, const N: usize> FixedStack<T, N> {
    fn new() -> Self {
        Self {
            items: [const { None }; N],
            len: 0,
        }
    }
    /// Đầy → trả lại item trong Err (không panic, không mất dữ liệu)
    fn push(&mut self, item: T) -> Result<(), T> {
        if self.len == N {
            return Err(item);
        }
        self.items[self.len] = Some(item);
        self.len += 1;
        Ok(())
    }
    fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        self.items[self.len].take()
    }
}

fn main() {
    // Demo của khóa
    let mut stack = Stack::new();
    stack.push(1);
    stack.push(2);
    println!("Top element is: {:?}", stack.peek());
    println!("Stack size: {}", stack.size());

    // Stack<String>: chứng minh generic, không cần Copy
    let mut words: Stack<String> = Stack::new();
    for w in ["init", "config", "run"] {
        words.push(w.to_string());
    }
    words.print();
    if let Some(top) = words.peek_mut() {
        top.push('!');
    }
    println!("pop → {:?}, pop → {:?}", words.pop(), words.pop());
    println!("size = {}, is_empty = {}", words.size(), words.is_empty());
    words.clear();
    println!(
        "sau clear: is_empty = {}, pop → {:?}",
        words.is_empty(),
        words.pop()
    );

    // RPN (ký pháp Ba Lan ngược) "3 4 + 2 *" = 14
    let mut rpn: Stack<i32> = Stack::new();
    for tok in "3 4 + 2 *".split_whitespace() {
        match tok {
            "+" | "*" => {
                let b = rpn.pop().expect("thiếu toán hạng");
                let a = rpn.pop().expect("thiếu toán hạng");
                rpn.push(if tok == "+" { a + b } else { a * b });
            }
            n => rpn.push(n.parse().expect("số không hợp lệ")),
        }
    }
    println!("RPN \"3 4 + 2 *\" = {:?}", rpn.pop());

    // FixedStack<u8, 2>
    let mut fs: FixedStack<u8, 2> = FixedStack::new();
    println!(
        "FixedStack<u8, 2>: push 1 → {:?}, push 2 → {:?}, push 3 → {:?}, pop → {:?}",
        fs.push(1),
        fs.push(2),
        fs.push(3),
        fs.pop()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_stack_is_empty() {
        let s: Stack<i32> = Stack::new();
        assert!(s.is_empty());
        assert_eq!(s.size(), 0);
        assert_eq!(s.peek(), None);
    }

    #[test]
    fn lifo_order() {
        let mut s = Stack::new();
        s.push('a');
        s.push('b');
        s.push('c');
        assert_eq!(s.pop(), Some('c'));
        assert_eq!(s.pop(), Some('b'));
        assert_eq!(s.pop(), Some('a'));
        assert_eq!(s.pop(), None);
    }

    #[test]
    fn peek_does_not_remove() {
        let mut s = Stack::new();
        s.push(String::from("x"));
        assert_eq!(s.peek(), Some(&String::from("x")));
        assert_eq!(s.size(), 1);
    }

    #[test]
    fn clear_empties_stack() {
        let mut s = Stack::new();
        s.push(33.3);
        s.push(34.9);
        s.clear();
        assert!(s.is_empty());
        assert_eq!(s.pop(), None);
    }

    #[test]
    fn fixed_stack_full_returns_err() {
        let mut fs: FixedStack<u8, 1> = FixedStack::new();
        assert_eq!(fs.push(7), Ok(()));
        assert_eq!(fs.push(8), Err(8));
        assert_eq!(fs.pop(), Some(7));
        assert_eq!(fs.pop(), None);
    }
}

//! Section 19 - Bài 139: About Trait 'Iterator'
//! Chạy: cargo run -q -p s19_139_iterator_trait

/// Iterator tự viết: đếm từ 1 tới max
struct Counter {
    count: u32,
    max: u32,
}

impl Counter {
    fn new(max: u32) -> Self {
        Counter { count: 0, max }
    }
}

impl Iterator for Counter {
    type Item = u32; // associated type (Bài 117)

    // Method BẮT BUỘC duy nhất
    fn next(&mut self) -> Option<Self::Item> {
        if self.count < self.max {
            self.count += 1;
            Some(self.count)
        } else {
            None // hết → vòng for dừng
        }
    }
}

/// Embedded: duyệt chỉ số của ring buffer từ phần tử cũ nhất tới mới nhất
struct RingIndices {
    pos: usize,
    remaining: usize,
    cap: usize,
}

impl Iterator for RingIndices {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        if self.remaining == 0 {
            return None;
        }
        let i = self.pos;
        self.pos = (self.pos + 1) % self.cap; // quay vòng (Bài 19)
        self.remaining -= 1;
        Some(i)
    }
}

fn main() {
    // ── 1. Dùng trong for ───────────────────────────────────────────
    print!("[1] for n in Counter::new(5):");
    for n in Counter::new(5) {
        print!(" {n}");
    }
    println!();

    // ── 2. Gọi next() bằng tay ──────────────────────────────────────
    let mut c = Counter::new(2);
    println!(
        "[2] next() → {:?}, {:?}, {:?}, {:?}",
        c.next(),
        c.next(),
        c.next(),
        c.next()
    );

    // ── 3. Chỉ viết next() → có sẵn hàng chục method khác ────────────
    let sum: u32 = Counter::new(5).sum();
    let squares: Vec<u32> = Counter::new(5).map(|x| x * x).collect();
    let first3: Vec<u32> = Counter::new(100).take(3).collect();
    let evens = Counter::new(10).filter(|x| x % 2 == 0).count();
    println!(
        "[3] sum = {sum}, map(x²) = {squares:?}, take(3) = {first3:?}, số chẵn ≤ 10 = {evens}"
    );

    // ── 4. Embedded: duyệt ring buffer từ cũ → mới ──────────────────
    let ring = [40, 50, 10, 20, 30]; // head = 2 (phần tử cũ nhất), đầy 5
    let order: Vec<i32> = RingIndices {
        pos: 2,
        remaining: ring.len(),
        cap: ring.len(),
    }
    .map(|i| ring[i])
    .collect();
    println!("[4] ring {ring:?}, head = 2 → theo thời gian: {order:?}");
}

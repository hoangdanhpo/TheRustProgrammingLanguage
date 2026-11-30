//! Section 19 - Bài 150: for_each() as an alternate to for loop
//! Chạy: cargo run -q -p s19_150_for_each_vs_for

/// UART giả lập: ghi từng byte
struct MockUart {
    tx: Vec<u8>,
}

impl MockUart {
    fn write(&mut self, b: u8) {
        self.tx.push(b);
    }
}

/// Dừng sớm: for cho phép `return` khỏi HÀM
#[allow(clippy::manual_find)] // cố ý viết for + return (clippy khuyên v.iter().find(..))
fn first_negative_for(v: &[i32]) -> Option<i32> {
    for &x in v {
        if x < 0 {
            return Some(x); // thoát luôn hàm
        }
    }
    None
}

fn main() {
    let v = vec![1, 2, 3, 4, 5];

    // ── 1. for_each ở cuối chuỗi adaptor ────────────────────────────
    print!("[1] chẵn × 10:");
    v.iter()
        .filter(|x| *x % 2 == 0)
        .map(|x| x * 10)
        .for_each(|x| print!(" {x}"));
    println!();

    // ── 2. BẪY: `return` trong closure của for_each = continue ──────
    print!("[2] for_each với return khi x == 3:");
    v.iter().for_each(|x| {
        if *x == 3 {
            return; // chỉ thoát CLOSURE cho phần tử này
        }
        print!(" {x}");
    });
    println!("  ← vẫn chạy tiếp tới 5");

    print!("[2] for với break khi x == 3:");
    for x in &v {
        if *x == 3 {
            break; // dừng hẳn vòng lặp
        }
        print!(" {x}");
    }
    println!();

    // ── 3. Dừng sớm bằng method của iterator ────────────────────────
    let r = v
        .iter()
        .try_for_each(|x| if *x > 3 { Err(*x) } else { Ok(()) });
    println!(
        "[3] try_for_each → {r:?} · find(>3) = {:?} · any(>3) = {} · position(>3) = {:?}",
        v.iter().find(|x| **x > 3),
        v.iter().any(|x| *x > 3),
        v.iter().position(|x| *x > 3)
    );
    println!(
        "[3] first_negative_for([4, -2, -7]) = {:?}",
        first_negative_for(&[4, -2, -7])
    );

    // ── 4. Sở hữu: iter() vs into_iter() ────────────────────────────
    let names = vec![String::from("A"), String::from("B")];
    names.iter().for_each(|n| print!("[4] mượn {n} "));
    println!("· names còn: {names:?}");
    names.into_iter().for_each(|n| print!("[4] sở hữu {n} "));
    println!("· names đã bị tiêu thụ");

    // ── 5. Embedded ─────────────────────────────────────────────────
    let mut uart = MockUart { tx: Vec::new() };
    b"AT\r\n".iter().for_each(|&b| uart.write(b)); // gửi từng byte: for_each hợp
    println!("[5] UART TX = {:02X?}", uart.tx);

    let responses = ["BUSY", "BUSY", "OK", "never reached"];
    let mut tries = 0;
    for r in responses {
        // chờ ACK: cần break → dùng for
        tries += 1;
        if r == "OK" {
            break;
        }
    }
    println!("[5] nhận ACK sau {tries} lần đọc");
}

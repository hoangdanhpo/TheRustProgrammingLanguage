//! Section 22 - Bài 189: Writing repetition pattern contd.
//! Chạy: cargo run -q -p s22_189_repetition_3plus

// ── 1. Phiên bản của giảng viên: in nhãn để biết rule nào chạy ──────
macro_rules! hello {
    () => {
        println!("[1] Hello1 world");
    };
    ($name:literal) => {
        println!("[1] Hello2 {}", $name);
    };
    ($name1:literal, $name2:literal) => {
        println!("[1] Hello3 {} and {}", $name1, $name2);
    };
    ($name1:literal, $name2:literal, $( $name:literal ),+) => {
        println!("[1] Hello4 {}", $name1);
        println!("[1] Hello4 {}", $name2);
        $( println!("[1] Hello4 {}", $name); )+
    };
}

// ── 2. Đưa rule 3+ lên ĐẦU: vẫn đúng (vì nó cần tối thiểu 3) ────────
macro_rules! three_first {
    ($a:literal, $b:literal, $( $c:literal ),+) => {
        "rule 3+"
    };
    ($a:literal, $b:literal) => {
        "rule 2"
    };
    ($a:literal) => {
        "rule 1"
    };
}

// ── 3. Đưa rule `*` lên ĐẦU: nuốt tất cả ────────────────────────────
macro_rules! star_first {
    ($( $n:literal ),*) => {
        "rule *"
    };
    ($a:literal) => {
        "rule 1"
    };
}

fn main() {
    println!("[1] -- 0 tham số");
    hello!();
    println!("[1] -- 1 tham số");
    hello!("a");
    println!("[1] -- 2 tham số");
    hello!("a", "b");
    println!("[1] -- 3 tham số");
    hello!("a", "b", "c");
    println!("[1] -- 5 tham số");
    hello!("a", "b", "c", "d", "e");

    println!("[2] three_first!(1)       = {}", three_first!(1));
    println!("[2] three_first!(1, 2)    = {}", three_first!(1, 2));
    println!("[2] three_first!(1, 2, 3) = {}", three_first!(1, 2, 3));

    println!("[3] star_first!(1)    = {}", star_first!(1));
    println!("[3] star_first!(1, 2) = {}", star_first!(1, 2));
}

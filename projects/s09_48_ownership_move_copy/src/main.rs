//! Section 9 - Bài 48: Ownership, Move, and Copy semantics
//! Chạy: cargo run -q -p s09_48_ownership_move_copy
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. Move (String) vs Copy (i32) ──────────────────────────────
    let s1 = String::from("hello");
    let s2 = s1; // MOVE: quyền sở hữu heap chuyển sang s2, s1 bị vô hiệu
    // println!("{s1}");
    //     ⛔ error[E0382]: borrow of moved value: `s1`
    //        move occurs because `s1` has type `String`, which does not implement the `Copy` trait
    println!("[1] s2 = {s2}");

    let num1 = 36;
    let num2 = num1; // COPY: i32 implement Copy → tạo bản sao trên stack
    println!("[1] num1 = {num1}, num2 = {num2}  (cả hai đều dùng được)");

    // ── 2. Move qua lời gọi hàm và giá trị trả về ───────────────────
    let s1 = String::from("hello");
    let s2 = takes_and_gives_back(s1); // s1 move VÀO hàm, kết quả move RA cho s2
    // println!("{s1}");
    //     ⛔ error[E0382]: borrow of moved value: `s1`
    println!("[2] s2 = {s2}");

    // ── 3. Struct: Copy hay Move tùy các field ──────────────────────
    let p1 = Point { x: 1, ok: true }; // chỉ gồm i32 + bool → derive(Copy) được
    let p2 = p1; // COPY
    println!(
        "[3] p1 = {p1:?}, p2 = {p2:?}  (p1.x = {}, p1.ok = {})",
        p1.x, p1.ok
    );
    // #[derive(Clone, Copy)] struct Named { name: String }
    //     ⛔ error[E0204]: the trait `Copy` cannot be implemented for this type

    // ── 4. Indexing: mảng Copy vs mảng KHÔNG Copy ───────────────────
    let array1 = [5, 6, 7, 8]; // [i32; 4] → phần tử Copy
    let item = array1[1]; // copy số 6 ra
    println!("[4] item = {item}, array1 vẫn nguyên: {array1:?}");

    let array2 = [
        String::from("foo"),
        String::from("bar"),
        String::from("bat"),
    ]; // [String; 3]
    // let str_item = array2[1];
    //     ⛔ error[E0508]: cannot move out of type `[String; 3]`, a non-copy array
    let str_item = &array2[1]; // ✅ MƯỢN thay vì lấy quyền sở hữu — str_item: &String
    println!("[4] str_item = {str_item}");

    // ── 5. for loop: by value (consume) vs by reference (borrow) ────
    let words = [String::from("foo"), String::from("bar")];
    for s in &words {
        // s: &String — chỉ mượn
        print!("[5] {s} ");
    }
    println!("→ sau vòng lặp words vẫn dùng được: {words:?}");
    for s in words {
        // s: String — mỗi phần tử bị MOVE vào s, mảng bị "tiêu thụ"
        print!("[5] {s} ");
    }
    println!();
    // println!("{:?}", words);
    //     ⛔ error[E0382]: borrow of moved value: `words`

    // ── 6. &T là Copy, &mut T là Move ───────────────────────────────
    let message = String::from("hi");
    let ref1 = &message;
    let ref2 = ref1; // COPY tham chiếu bất biến: cả hai vẫn dùng được
    println!(
        "[6] ref1 = {ref1}, ref2 = {ref2}, ref1 == ref2? {}",
        ref1 == ref2
    );

    let mut message = String::from("hi");
    let ref1 = &mut message;
    let ref2 = ref1; // MOVE tham chiếu khả biến: ref1 hết hiệu lực
    ref2.push('!');
    // println!("{ref1}");
    //     ⛔ error[E0382]: borrow of moved value: `ref1`
    //        move occurs because `ref1` has type `&mut String`, which does not implement the `Copy` trait
    println!("[6] ref2 = {ref2}");

    // ── 7. Drop: ra khỏi scope → giải phóng (bổ sung) ───────────────
    {
        let _guard = Noisy("buffer A");
        let b = Noisy("buffer B");
        let _c = b; // move: chỉ drop MỘT lần (không double free)
        println!("[7] sắp ra khỏi scope...");
    } // ← compiler tự chèn drop() ở đây, theo thứ tự ngược
    println!("[7] đã ra khỏi scope");
}

#[allow(clippy::needless_pass_by_value)] // cố ý nhận String để minh họa move vào hàm
fn takes_and_gives_back(mut s: String) -> String {
    println!("[2] trong hàm: {s}");
    s.push_str(" world"); // s là chủ sở hữu (mut) → được sửa
    s // move ra ngoài
}

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    ok: bool,
}

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("[7] 🧹 drop {}", self.0);
    }
}

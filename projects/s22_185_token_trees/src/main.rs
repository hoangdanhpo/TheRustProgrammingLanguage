//! Section 22 - Bài 185: Tokens and Token Trees
//! Chạy: cargo run -q -p s22_185_token_trees
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// (xem trước) `$($t:tt)*` = "0 hay nhiều token tree"; stringify! biến mỗi tt thành chuỗi
macro_rules! token_trees {
    ($($t:tt)*) => {
        [$(stringify!($t)),*]
    };
}

fn show(label: &str, tts: &[&str]) {
    println!("{label:<34} -> {} tt: {tts:?}", tts.len());
}

fn main() {
    // [1] Token đơn: mỗi token là một token tree
    show("[1] a + 1", &token_trees!(a + 1));
    show("[1] -1", &token_trees!(-1));
    // [1] Token nhiều ký tự vẫn là MỘT token
    show(
        "[1] a => b :: c ..= d 'a",
        &token_trees!(a => b :: c ..= d 'a),
    );

    // [2] Nhóm (), [], {} = MỘT token tree (bên trong chứa tt khác)
    show("[2] (a + 1)", &token_trees!((a + 1)));
    show("[2] x [1,2] {y}", &token_trees!(x [1,2] {y}));
    show(
        "[2] a + 1, [x, y] { z }",
        &token_trees!(a + 1, [x, y] { z }),
    );

    // [3] Ví dụ của bài: lời gọi macro và hàm main
    show("[3] hello!(\"kiran\");", &token_trees!(hello!("kiran");));
    show(
        "[3] fn main() { hello!(\"kiran\"); }",
        &token_trees!(
            fn main() {
                hello!("kiran");
            }
        ),
    );
    // token_trees!(a, (b);
    //     ⛔ error: mismatched closing delimiter — delimiter phải cân bằng
}

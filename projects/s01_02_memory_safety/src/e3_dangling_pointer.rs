//! 3. DANGLING POINTER (con trỏ treo)
//!
//! ❌ C — ví dụ trong slide:
//! ```c
//! int *original_ptr = malloc(sizeof(int));
//! *original_ptr = 42;
//! int *copied_ptr = original_ptr;   // 2 con trỏ cùng trỏ 1 vùng nhớ
//! free(original_ptr);
//! printf("%d", *copied_ptr);        // 💥 UB: copied_ptr đang "treo"
//! ```
//! ❌ C++ — vector cấp phát lại bộ nhớ khi đầy:
//! ```cpp
//! std::vector<int> v = {1, 2, 3};
//! int *first = &v[0];
//! v.push_back(4);           // vector có thể chuyển sang vùng nhớ mới, free vùng cũ
//! std::cout << *first;      // 💥 first trỏ vào vùng nhớ cũ đã free
//! ```
//! 🔧 Cách fix của C/C++: gán NULL sau free — nhưng chỉ NULL được 1 bản copy.
//!
//! ✅ Rust — BORROW CHECKER + LIFETIMES:
//!    • Không được giải phóng/thay đổi dữ liệu khi còn người đang mượn.
//!    • Reference không được sống lâu hơn dữ liệu nó trỏ tới.

/// ✅ Muốn trả dữ liệu tạo trong hàm ra ngoài → trả về chính giá trị (chuyển quyền sở hữu),
/// KHÔNG trả về reference tới biến cục bộ.
#[allow(clippy::let_and_return)] // cố ý tách `let` ra để thấy rõ biến cục bộ được trả về
fn make_greeting() -> String {
    let s = String::from("Xin chào");
    s // chuyển quyền sở hữu ra ngoài, không bị free
}

pub fn run() {
    // --- Ví dụ 1: giải phóng khi đang bị mượn (slide) ---
    let original_ptr = Box::new(42);
    let copied_ptr = &original_ptr;
    // drop(original_ptr);
    // println!("{copied_ptr}");
    //     error[E0505]: cannot move out of `original_ptr` because it is borrowed
    println!("[box]      copied_ptr = {copied_ptr}");

    // --- Ví dụ 2: reference sống lâu hơn dữ liệu (LIFETIMES) ---
    // let r;
    // {
    //     let x = 5;
    //     r = &x;
    // }                        // x bị giải phóng ở đây
    // println!("{r}");         // r trỏ vào x đã chết
    //     error[E0597]: `x` does not live long enough
    let x = 5;
    let r = &x; // ✅ x sống lâu hơn r
    println!("[lifetime] r = {r}");

    // --- Ví dụ 3: Vec cấp phát lại bộ nhớ (giống C++ ở trên) ---
    let mut v = vec![1, 2, 3];
    // let first = &v[0];
    // v.push(4);               // có thể cấp phát lại → first sẽ treo
    // println!("{first}");
    //     error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
    v.push(4);
    let first = &v[0]; // ✅ mượn SAU khi đã thay đổi xong
    println!("[vec]      first = {first}, v = {v:?}");

    // --- Ví dụ 4: trả về giá trị thay vì reference tới biến cục bộ ---
    let g = make_greeting();
    println!("[return]   {g}");
}

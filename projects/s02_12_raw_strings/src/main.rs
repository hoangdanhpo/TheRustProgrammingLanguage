//! Section 2 - Bài 12: r and r# tagging of strings
//! Chạy: cargo run -q -p s02_12_raw_strings

fn main() {
    // ── 1. Cách 1: escape từng ký tự đặc biệt bằng \ ─────────────────
    // println!("David says, "Programming is fun"");   // ⛔ " thứ 2 kết thúc chuỗi quá sớm
    println!("[1] David says, \"Programming is fun\"");
    // println!("C:\My computer\My folder");           // ⛔ error: unknown character escape: `M`
    println!("[1] C:\\My computer\\My folder");

    // ── 2. Cách 2: raw string r"..." — KHÔNG xử lý escape ────────────
    println!(r"[2] C:\My computer\My folder");
    let path = r"C:\My computer\My folder\";
    println!("[2] {}", path);
    let message = r"\ \ \ \ Today is holiday \ \ \ \";
    println!("[2] {}", message);
    println!(r"[2] \n \t ở đây chỉ là chữ thường, không xuống dòng");

    // ── 3. r"..." KHÔNG chứa được dấu " ──────────────────────────────
    // let message = r"\ \ \ \ "Today is holiday" \ \ \ \";
    //     ⛔ dấu " trước Today đã kết thúc chuỗi
    // let message = r"\ \ \ \ \"Today is holiday\" \ \ \ \";
    //     ⛔ \" cũng không giúp được: trong raw string, \ không phải escape

    // ── 4. r#"..."# — chứa được cả dấu " ─────────────────────────────
    let message = r#"\ \ \ \ "Today is holiday" \ \ \ \"#;
    println!("[4] {}", message);
    let message = r####"\ \ \ \ "Today is holiday" \ \ \ \"####; // số # đầu = số # cuối
    println!("[4] {}", message);
    // Cần nhiều # khi chuỗi có chứa "# : phải dùng r##"..."##
    let tricky = r##"Chuỗi này có "# ở giữa"##;
    println!("[4] {}", tricky);

    // ── 5. Đoạn văn dài, nhiều dòng: copy nguyên văn vào r#"..."# ─────
    let passage = r#"David says, " Programming is fun !"
 **Conditions apply , "Offers valid until tomorrow"
C:\My computer\My folder\
\ \ \ \ Today is holiday \ \ \ \
This is a triple quoted string """ This month has 30 days """"#;
    println!("[5]\n{}", passage);

    // ── 6. ⚠️ Raw string vẫn đi qua macro format: {} vẫn là placeholder ─
    let user = "Danh";
    println!(r"[6] C:\Users\{user}"); // {user} vẫn được thay bằng giá trị biến
    println!(r"[6] Muốn in dấu ngoặc nhọn: {{ }}"); // vẫn phải viết {{ }}
}

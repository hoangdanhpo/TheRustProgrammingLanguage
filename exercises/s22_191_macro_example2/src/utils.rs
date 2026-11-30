//! utils.rs — chứa macro show! dùng cho toàn crate

/// In tên field + giá trị: show!(point.x, point.y) → "x = 10", "y = 20"
///
/// `#[macro_export]` đặt macro ở GỐC crate → gọi được `show!` / `crate::show!`
/// ở mọi nơi trong crate (và từ crate khác: `ten_crate::show!`).
#[macro_export]
macro_rules! show {
    // Lời giải bài tập: tách `point.x` thành ident `.` ident
    ($( $obj:ident . $field:ident ),* $(,)?) => {
        $( println!("{} = {}", stringify!($field), $obj.$field); )*
    };
}

/// Phiên bản dùng expr: stringify! cho ra "point.x" (cả biểu thức)
#[macro_export]
macro_rules! show_expr {
    ($( $e:expr ),* $(,)?) => {
        $( println!("{} = {}", stringify!($e), $e); )*
    };
}

/// (bổ sung) Nhận cả `obj.field` lẫn biến đơn `var`
#[macro_export]
macro_rules! show_any {
    ($obj:ident . $field:ident) => {
        println!("{} = {}", stringify!($field), $obj.$field)
    };
    ($var:ident) => {
        println!("{} = {}", stringify!($var), $var)
    };
}

/// (bổ sung) Kiểu Debug: Point { x = 10, y = 20 }
#[macro_export]
macro_rules! show_struct {
    ($obj:ident { $( $field:ident ),* $(,)? }) => {{
        let parts: Vec<String> = vec![$( format!("{} = {}", stringify!($field), $obj.$field) ),*];
        println!("{} {{ {} }}", stringify!($obj), parts.join(", "));
    }};
}

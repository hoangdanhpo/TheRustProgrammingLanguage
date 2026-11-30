//! Section 20 - Bài 161: [dependencies] section, features
//!
//! Chạy (không feature):  cargo run -q -p s20_161_features
//! Bật 1 feature:         cargo run -q -p s20_161_features --features json
//! Bật nhiều:             cargo run -q -p s20_161_features --features "json verbose"
//! Feature gộp:           cargo run -q -p s20_161_features --features all

struct Reading {
    sensor: &'static str,
    value: f32,
}

/// Luôn có
fn to_text(r: &Reading) -> String {
    format!("{} = {:.1}", r.sensor, r.value)
}

/// Chỉ được biên dịch khi bật feature "json"
#[cfg(feature = "json")]
fn to_json(r: &Reading) -> String {
    format!(r#"{{"sensor":"{}","value":{:.1}}}"#, r.sensor, r.value)
}

/// Macro log chỉ in khi bật "verbose" — tắt thì code log biến mất khỏi binary
macro_rules! vlog {
    ($($arg:tt)*) => {
        if cfg!(feature = "verbose") {
            println!("  [verbose] {}", format!($($arg)*));
        }
    };
}

fn main() {
    let r = Reading {
        sensor: "temp0",
        value: 26.48,
    };
    vlog!("đọc cảm biến {}", r.sensor);

    println!("text : {}", to_text(&r));

    #[cfg(feature = "json")]
    println!("json : {}", to_json(&r));

    #[cfg(not(feature = "json"))]
    println!("json : (feature \"json\" đang TẮT)");

    // Gọi thẳng to_json(&r) ở đây khi KHÔNG bật feature:
    //     ⛔ error[E0425]: cannot find function `to_json` in this scope
    //        note: found an item that was configured out ... the item is gated behind the `json` feature

    println!(
        "features bật: json={}, verbose={}",
        cfg!(feature = "json"),
        cfg!(feature = "verbose")
    );
}

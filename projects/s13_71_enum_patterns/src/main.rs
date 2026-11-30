//! Section 13 - Bài 71: Pattern matching using Enums
//! Chạy: cargo run -q -p s13_71_enum_patterns
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug, Clone, Copy)]
enum LightState {
    On { brightness: u8 },
    Off,
}

#[derive(Debug)]
enum MyEnum {
    VariantA(i32, i32),
    VariantB(String),
    VariantC(bool, f64),
}

#[derive(Debug)]
enum Cmd {
    SetPwm { channel: u8, duty: u8 },
    Stop,
}

#[derive(Debug)]
enum Reading {
    Temp(i16),
    Humidity(u8),
}

fn main() {
    // ── 1. Khớp GIÁ TRỊ CỤ THỂ trong variant ───────────────────────
    for bulb in [
        LightState::On { brightness: 180 },
        LightState::On { brightness: 30 },
        LightState::Off,
    ] {
        match bulb {
            LightState::On { brightness: 180 } => {
                println!("[1] The light is on at brightness 180")
            }
            // Thiếu arm dưới đây:
            //   ⛔ error[E0004]: non-exhaustive patterns:
            //      `LightState::On { brightness: 0_u8..=179_u8 }` and
            //      `LightState::On { brightness: 181_u8..=u8::MAX }` not covered
            LightState::On { brightness: level } => {
                println!("[1] The light is on at brightness {level}")
            }
            LightState::Off => println!("[1] The light is off"),
        }
    }

    // ── 2. Khoảng (range) + @ trong pattern của enum ───────────────
    for bulb in [
        LightState::On { brightness: 20 },
        LightState::On { brightness: 120 },
        LightState::On { brightness: 250 },
        LightState::Off,
    ] {
        let desc = match bulb {
            LightState::On { brightness: 0..=50 } => "dim".to_string(),
            LightState::On {
                brightness: b @ 51..=200,
            } => format!("normal ({b})"),
            LightState::On { .. } => "bright".to_string(),
            LightState::Off => "off".to_string(),
        };
        println!(
            "[2] {bulb:?} → {desc}, matches!(200..=255) = {}",
            matches!(
                bulb,
                LightState::On {
                    brightness: 200..=255
                }
            )
        );
    }

    // ── 3. if let: chỉ quan tâm MỘT pattern ─────────────────────────
    let state = LightState::On { brightness: 200 };
    if let LightState::On { brightness: 200 } = state {
        println!("[3] if let: brightness is exactly 200");
    } else {
        println!("[3] if let: something else");
    }

    // ── 4. Wildcard: _ và .. với dữ liệu kiểu tuple ────────────────
    let items = [
        MyEnum::VariantA(10, 20),
        MyEnum::VariantA(1, 2),
        MyEnum::VariantB("Sunday".to_string()),
        MyEnum::VariantB("Monday".to_string()),
        MyEnum::VariantC(true, 2.5),
        MyEnum::VariantC(false, 9.75),
    ];
    for item in &items {
        // item: &MyEnum → mọi biến bind ra đều là reference, KHÔNG move dữ liệu
        match item {
            MyEnum::VariantA(_, b @ 20) => println!("[4] VariantA: second field is exactly {b}"),
            MyEnum::VariantA(first, ..) => {
                println!("[4] VariantA: first field {first}, rest ignored")
            }
            // MyEnum::VariantB("Sunday") => ...
            //   ⛔ error[E0308]: mismatched types — expected `String`, found `&str`
            MyEnum::VariantB(s) if s == "Sunday" => println!("[4] VariantB: it's Sunday!"),
            MyEnum::VariantB(s) => println!("[4] VariantB: just {s}"),
            MyEnum::VariantC(true, _) => println!("[4] VariantC with first field true"),
            MyEnum::VariantC(false, f) => println!("[4] VariantC with second field {f}"),
        }
    }
    println!(
        "[4] items vẫn dùng được sau match (vì match trên &items): {}",
        items.len()
    );

    // ── 5. Bỏ qua TOÀN BỘ dữ liệu: VariantA(..) / VariantA(_, _) ────
    let count_a = items
        .iter()
        .filter(|e| matches!(e, MyEnum::VariantA(..)))
        .count();
    println!("[5] số VariantA = {count_a}");

    // ── 6. Embedded: kiểm tra hợp lệ NGAY TRONG pattern ─────────────
    for cmd in [
        Cmd::SetPwm {
            channel: 2,
            duty: 75,
        },
        Cmd::SetPwm {
            channel: 7,
            duty: 50,
        },
        Cmd::SetPwm {
            channel: 1,
            duty: 150,
        },
        Cmd::Stop,
    ] {
        let result = match cmd {
            Cmd::SetPwm {
                channel: ch @ 0..=3,
                duty: d @ 0..=100,
            } => format!("PWM{ch} = {d}%"),
            Cmd::SetPwm { channel: 4.., .. } => "invalid channel".to_string(),
            Cmd::SetPwm { duty, .. } => format!("invalid duty {duty}"),
            Cmd::Stop => "all PWM off".to_string(),
        };
        println!("[6] {cmd:?} → {result}");
    }

    for r in [
        Reading::Temp(25),
        Reading::Temp(300),
        Reading::Humidity(55),
        Reading::Humidity(130),
    ] {
        let msg = match r {
            Reading::Temp(t @ -40..=125) => format!("temp OK {t}°C"),
            Reading::Temp(t) => format!("temp sensor fault ({t})"),
            Reading::Humidity(h @ 0..=100) => format!("humidity OK {h}%"),
            Reading::Humidity(h) => format!("humidity sensor fault ({h})"),
        };
        println!("[6] {r:?} → {msg}");
    }
}
